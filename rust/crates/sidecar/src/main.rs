// SPDX-License-Identifier: GPL-3.0-or-later
//! `fpm-downloads`: the Downloads sidecar (`docs/dev/DOWNLOADS_IPC.md`).
//!
//! It publishes `ipc.json`, serves one named pipe, and drives `mdm-engine` for the queue. It exits
//! 0 when another sidecar owns the pipe, when the client sends `shutdown`, and after 60 s with no
//! transfer running; 3 when the client speaks another protocol; 1 when it cannot start.

mod job;
mod paths;
mod queue;
mod session;
mod token;

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

use fpm_dl_ipc::{Discovery, ServerMessage};
use fpm_dl_pipe::{INIT_TIMEOUT, PipeServer};
use tokio::sync::{Notify, broadcast};

use crate::job::PROGRESS_EVERY;
use crate::queue::Queue;

/// What every connection and the ticker share.
pub struct Ctx {
    /// The queue every connection drives.
    pub queue: Arc<Queue>,
    /// The token `ipc.json` published, compared on every handshake.
    pub token: String,
    /// The events the ticker produces, forwarded to whichever client is connected.
    pub bus: broadcast::Sender<ServerMessage>,
    /// The exit code the process must end with.
    pub exit: AtomicU8,
    /// Set by `shutdown` or by a protocol mismatch: the accept loop stops.
    pub shutdown: Arc<Notify>,
}

impl Ctx {
    fn exit_code(&self) -> u8 {
        self.exit.load(Ordering::SeqCst)
    }
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    match run().await {
        Ok(code) => std::process::ExitCode::from(code),
        Err(message) => {
            eprintln!("fpm-downloads: {message}");
            std::process::ExitCode::from(1)
        }
    }
}

async fn run() -> Result<u8, String> {
    let dir = paths::data_dir()?;
    std::fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;

    let queue = Arc::new(Queue::open(
        &paths::state_path(&dir),
        &paths::resume_dir(&dir),
    )?);
    let token = token::new_token()?;

    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| dir.display().to_string());
    let pipe = paths::pipe_name(&profile);

    // One sidecar per user: whoever finds the name taken is the second one and leaves quietly.
    let Ok(mut server) = PipeServer::bind(&pipe) else {
        return Ok(0);
    };

    let ipc_path = paths::ipc_path(&dir);
    let discovery = Discovery::new(pipe.clone(), token.clone(), std::process::id());
    discovery
        .write_to(&ipc_path)
        .map_err(|error| format!("{}: {error}", ipc_path.display()))?;

    let (bus, _) = broadcast::channel(256);
    let ctx = Arc::new(Ctx {
        queue: queue.clone(),
        token,
        bus: bus.clone(),
        exit: AtomicU8::new(0),
        shutdown: Arc::new(Notify::new()),
    });

    let ticker = tokio::spawn(async move {
        let period = PROGRESS_EVERY / 2;
        let mut clock = tokio::time::interval(period);
        loop {
            clock.tick().await;
            for message in queue.tick(Instant::now()).await {
                // Nobody listening is the normal idle case, not an error.
                let _ = bus.send(message);
            }
        }
    });

    let code = serve(&mut server, &ctx).await;

    ticker.abort();
    let _ = Discovery::remove(&ipc_path);

    Ok(code)
}

/// Accepts connections until the client asks the sidecar to stop or it has been idle too long.
async fn serve(server: &mut PipeServer, ctx: &Arc<Ctx>) -> u8 {
    let idle_timeout = idle_timeout();
    let mut idle_since = Instant::now();

    loop {
        tokio::select! {
            accepted = server.accept() => {
                match accepted {
                    Ok(connection) => {
                        let ctx = ctx.clone();
                        tokio::spawn(async move { session::handle(connection, ctx).await });
                    }
                    Err(error) => {
                        eprintln!("fpm-downloads: the pipe failed: {error}");
                        return 1;
                    }
                }
            }
            () = ctx.shutdown.notified() => return ctx.exit_code(),
            () = tokio::time::sleep(Duration::from_secs(1)) => {
                if ctx.queue.has_active() {
                    idle_since = Instant::now();
                } else if idle_since.elapsed() >= idle_timeout {
                    return ctx.exit_code();
                }
            }
        }
    }
}

/// The contract's 60 s, shortened by `FPM_DOWNLOADS_IDLE_SECONDS` so a test does not wait a minute.
fn idle_timeout() -> Duration {
    std::env::var("FPM_DOWNLOADS_IDLE_SECONDS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .map_or(Duration::from_secs(60), Duration::from_secs)
}
