// SPDX-License-Identifier: GPL-3.0-or-later
//! The client side of the download sidecar contract (`docs/dev/DOWNLOADS_IPC.md`).
//!
//! [`message`] carries the commands and events exactly as the contract names them, and
//! [`discovery`] is the `ipc.json` file the sidecar publishes so a client can find its pipe.
//! Framing and the token comparison live in `fpm-dl-framing`; this crate never touches the pipe
//! itself, so it can be tested without one.

pub mod discovery;
pub mod message;
pub mod validate;

pub use discovery::Discovery;
pub use message::{
    ClientMessage, DownloadItem, DownloadKind, DownloadState, ErrorCode, PROTOCOL_VERSION,
    ProtocolError, ServerMessage, parse_client, parse_server, to_line,
};
pub use validate::{check_checksum, check_dir, check_url};
