// SPDX-License-Identifier: GPL-3.0-or-later
//! The contract's three-line handshake (`docs/dev/DOWNLOADS_IPC.md`, "Handshake").
//!
//! `hello` → `init` → `ready`. A wrong token, a protocol mismatch, or no `init` within the timeout
//! ends the connection; a protocol mismatch also tells the caller to exit with code 3, because
//! retrying against a half-upgraded install would only fail again.

use std::io;
use std::time::Duration;

use fpm_dl_ipc::{ClientMessage, ServerMessage, parse_client, to_line};

use crate::PipeConnection;

/// How long a client has to answer `hello` with `init`.
pub const INIT_TIMEOUT: Duration = Duration::from_secs(5);

/// The exit code the sidecar uses for a protocol mismatch, so the installer and the client can tell
/// "different versions" from "crashed".
pub const EXIT_PROTOCOL_MISMATCH: i32 = 3;

/// Why a connection was refused.
#[derive(Debug)]
pub enum HandshakeError {
    /// The client sent something other than `init`, or not valid JSON for it.
    BadInit,
    /// The token did not match the one in `ipc.json`.
    Unauthorized,
    /// The client speaks a different protocol number.
    Protocol {
        /// The number the client announced.
        client: u32,
        /// The number this engine speaks.
        ours: u32,
    },
    /// No `init` arrived within the timeout.
    Timeout,
    /// The pipe failed while reading or writing.
    Io(io::Error),
}

impl HandshakeError {
    /// The code the process should exit with: 3 for a protocol mismatch, 0 for everything else,
    /// which only closes the connection and keeps the sidecar listening.
    #[must_use]
    pub const fn exit_code(&self) -> i32 {
        match self {
            Self::Protocol { .. } => EXIT_PROTOCOL_MISMATCH,
            _ => 0,
        }
    }
}

impl From<io::Error> for HandshakeError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl std::fmt::Display for HandshakeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadInit => formatter.write_str("the client did not answer hello with init"),
            Self::Unauthorized => formatter.write_str("the client presented the wrong token"),
            Self::Protocol { client, ours } => {
                write!(
                    formatter,
                    "client speaks protocol {client}, this engine speaks {ours}"
                )
            }
            Self::Timeout => formatter.write_str("the client sent no init in time"),
            Self::Io(error) => write!(formatter, "the pipe failed: {error}"),
        }
    }
}

impl std::error::Error for HandshakeError {}

/// Runs `hello` → `init` → `ready` on `connection`, using this crate's protocol number.
///
/// # Errors
///
/// [`HandshakeError`] for every refusal the contract lists; the connection is the caller's to close.
pub async fn greet(
    connection: &mut PipeConnection,
    token: &str,
    version: &str,
    timeout: Duration,
) -> Result<(), HandshakeError> {
    greet_with(
        connection,
        token,
        version,
        fpm_dl_ipc::PROTOCOL_VERSION,
        timeout,
    )
    .await
}

/// [`greet`] with an explicit protocol number, so a mismatch can be tested without patching a
/// constant.
///
/// # Errors
///
/// The same refusals as [`greet`].
pub async fn greet_with(
    connection: &mut PipeConnection,
    token: &str,
    version: &str,
    protocol: u32,
    timeout: Duration,
) -> Result<(), HandshakeError> {
    // `to_line` already ends with the newline: adding one would send an empty line, which a client
    // would read as an empty answer and give up on.
    connection
        .send_message(&to_line(&ServerMessage::Hello {
            protocol,
            version: version.to_owned(),
        }))
        .await?;

    let line = match tokio::time::timeout(timeout, connection.next_line()).await {
        Err(_elapsed) => return Err(HandshakeError::Timeout),
        Ok(Ok(Some(line))) => line,
        Ok(Ok(None)) => return Err(HandshakeError::BadInit),
        Ok(Err(error)) => return Err(HandshakeError::Io(io::Error::other(error))),
    };

    let Ok(ClientMessage::Init {
        protocol: client,
        token: presented,
    }) = parse_client(&line)
    else {
        return Err(HandshakeError::BadInit);
    };

    if client != protocol {
        return Err(HandshakeError::Protocol {
            client,
            ours: protocol,
        });
    }

    if !fpm_dl_framing::token_matches(token, &presented) {
        return Err(HandshakeError::Unauthorized);
    }

    connection
        .send_message(&to_line(&ServerMessage::Ready { protocol }))
        .await?;

    Ok(())
}
