// SPDX-License-Identifier: GPL-3.0-or-later
//! One client connection: the handshake, then commands in and answers and events out.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use fpm_dl_ipc::{ClientMessage, ErrorCode, ProtocolError, ServerMessage, parse_client, to_line};
use fpm_dl_pipe::{PipeConnection, greet};

use crate::Ctx;
use crate::INIT_TIMEOUT;

/// Serves one connection until either side closes it.
pub async fn handle(mut connection: PipeConnection, ctx: Arc<Ctx>) {
    if let Err(error) = greet(
        &mut connection,
        &ctx.token,
        env!("CARGO_PKG_VERSION"),
        INIT_TIMEOUT,
    )
    .await
    {
        // A protocol mismatch is the one refusal the process reports: the two installs disagree,
        // and the client is told to update, so exiting 3 is how the supervisor learns why.
        if error.exit_code() != 0 {
            ctx.exit.store(
                u8::try_from(error.exit_code()).unwrap_or(0),
                Ordering::SeqCst,
            );
            ctx.shutdown.notify_waiters();
        }
        return;
    }

    let mut events = ctx.bus.subscribe();

    loop {
        tokio::select! {
            line = connection.next_line() => {
                match line {
                    Ok(Some(text)) => {
                        let answer = dispatch(&ctx, &text);
                        if let Err(error) = connection.send_message(&to_line(&answer)).await {
                            eprintln!("fpm-downloads: the client stopped listening: {error}");
                            return;
                        }
                        if matches!(answer, ServerMessage::Bye) {
                            return;
                        }
                    }
                    Ok(None) => return,
                    Err(error) => {
                        eprintln!("fpm-downloads: the pipe failed: {error}");
                        return;
                    }
                }
            }
            event = events.recv() => {
                let Ok(event) = event else { return };
                if connection.send_message(&to_line(&event)).await.is_err() {
                    return;
                }
            }
        }
    }
}

/// Answers one command.
fn dispatch(ctx: &Ctx, text: &str) -> ServerMessage {
    let command = match parse_client(text) {
        Ok(command) => command,
        Err(error) => return refused(error),
    };

    match command {
        ClientMessage::Init { .. } => ServerMessage::Error {
            code: ErrorCode::Internal,
            message: "the handshake already happened on this connection".to_owned(),
        },
        ClientMessage::Add {
            url,
            dir,
            name,
            checksum,
            kind,
            connections,
        } => answered(ctx.queue.add(
            &url,
            &dir,
            name.as_deref(),
            checksum.as_deref(),
            kind,
            connections,
        )),
        ClientMessage::Pause { id } => answered(ctx.queue.pause(&id)),
        ClientMessage::Resume { id } => answered(ctx.queue.resume(&id)),
        ClientMessage::Cancel { id } => answered(ctx.queue.cancel(&id)),
        ClientMessage::List => ServerMessage::Items {
            items: ctx.queue.list(),
        },
        ClientMessage::Limits {
            max_connections,
            max_bytes_per_second,
        } => ctx.queue.set_limits(max_connections, max_bytes_per_second),
        ClientMessage::Shutdown => {
            ctx.shutdown.notify_waiters();
            ServerMessage::Bye
        }
    }
}

fn answered(result: Result<ServerMessage, crate::queue::Refusal>) -> ServerMessage {
    match result {
        Ok(answer) => answer,
        Err(refusal) => ServerMessage::Error {
            code: refusal.code,
            message: refusal.message,
        },
    }
}

fn refused(error: ProtocolError) -> ServerMessage {
    let code = match error {
        ProtocolError::UnknownType => ErrorCode::UnknownType,
        ProtocolError::BadJson => ErrorCode::BadJson,
    };

    ServerMessage::Error {
        code,
        message: match error {
            ProtocolError::UnknownType => "that type is not one this sidecar knows".to_owned(),
            ProtocolError::BadJson => "the line is not a message this sidecar reads".to_owned(),
        },
    }
}
