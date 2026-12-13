// SPDX-License-Identifier: GPL-3.0-or-later
//! The messages of `docs/dev/DOWNLOADS_IPC.md`: what the client sends and what the sidecar answers.
//!
//! Property names follow the contract (`type`, `protocol`, `maxBytesPerSecond`, …), which is why
//! the enums rename their variants and fields instead of relying on Rust's own names. The contract
//! ignores unknown properties, so nothing here denies them; an unknown `type` is different and is
//! answered as [`ErrorCode::UnknownType`] instead of a parse failure.

use serde::{Deserialize, Serialize};

/// The protocol number both sides announce in `hello` and `init`.
pub const PROTOCOL_VERSION: u32 = 1;

/// Every error code the contract allows. Nothing else may cross the pipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorCode {
    /// The line was not a JSON object this side could read.
    BadJson,
    /// The `type` value is not one the contract lists.
    UnknownType,
    /// The token did not match the one in `ipc.json`.
    Unauthorized,
    /// The two sides speak different protocol numbers.
    Protocol,
    /// The download folder is missing, relative or not writable.
    BadPath,
    /// The URL's scheme is not `http`, `https` or `magnet`.
    BadUrl,
    /// The checksum is neither `sha256:<hex>` nor a bare hex value.
    BadChecksum,
    /// A download with the same URL and folder is already queued.
    Duplicate,
    /// No download carries that id.
    NotFound,
    /// The volume ran out of space.
    DiskFull,
    /// The transfer stopped answering.
    Network,
    /// The user cancelled it.
    Cancelled,
    /// Anything the sidecar could not classify; the message says what happened.
    Internal,
}

/// What kind of download a client asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadKind {
    /// A plain `http`/`https` file.
    Http,
    /// A torrent, given a `magnet:` link.
    Torrent,
    /// A video taken out of a page by the user's own `yt-dlp`.
    Video,
    /// A gallery taken out of a page by the user's own `gallery-dl`.
    Gallery,
}

/// Where a download is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadState {
    /// Accepted, waiting for a worker.
    Queued,
    /// Transferring.
    Running,
    /// Stopped by the user, resume data kept.
    Paused,
    /// Finished and written.
    Done,
    /// Gave up; the `failed` event carries the code.
    Failed,
    /// Removed by the user.
    Cancelled,
}

/// A command from the client to the sidecar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum ClientMessage {
    /// The answer to `hello`, carrying the token from `ipc.json`.
    Init {
        /// The protocol number the client speaks.
        protocol: u32,
        /// The published token, compared without leaking its value.
        token: String,
    },
    /// Queues a download.
    Add {
        /// The URL, already checked by the client and re-checked by the sidecar.
        url: String,
        /// An absolute folder the client has validated.
        dir: String,
        /// The file name to save as; the server's own name when absent.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// `sha256:<hex>` or a bare hex value.
        #[serde(skip_serializing_if = "Option::is_none")]
        checksum: Option<String>,
        /// What is being downloaded.
        kind: DownloadKind,
        /// How many connections to use; the sidecar's limit when absent.
        #[serde(skip_serializing_if = "Option::is_none")]
        connections: Option<u32>,
    },
    /// Stops a download, keeping its resume data.
    Pause {
        /// The download's id.
        id: String,
    },
    /// Restarts a paused download.
    Resume {
        /// The download's id.
        id: String,
    },
    /// Removes a download and its partial data.
    Cancel {
        /// The download's id.
        id: String,
    },
    /// Asks for every known download.
    List,
    /// Sets the engine-wide limits; an absent field is left as it is.
    Limits {
        /// Connections per download.
        #[serde(skip_serializing_if = "Option::is_none")]
        max_connections: Option<u32>,
        /// Bytes per second for the whole engine.
        #[serde(skip_serializing_if = "Option::is_none")]
        max_bytes_per_second: Option<u64>,
    },
    /// Asks the sidecar to finish its state file and exit.
    Shutdown,
}

/// One download as `list` reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadItem {
    /// The download's id.
    pub id: String,
    /// What was requested.
    pub url: String,
    /// Where it is being written.
    pub dir: String,
    /// The file name, when it is already known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What is being downloaded.
    pub kind: DownloadKind,
    /// Where it is now.
    pub state: DownloadState,
    /// Bytes written so far.
    pub received: u64,
    /// The total when the server sent a length; absent means "size unknown".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
}

/// An answer or an event from the sidecar to the client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum ServerMessage {
    /// The first line after a connection is accepted.
    Hello {
        /// The protocol number the sidecar speaks.
        protocol: u32,
        /// The sidecar's own version, for the About page and logs.
        version: String,
    },
    /// The token and protocol were accepted.
    Ready {
        /// The protocol number both sides agreed on.
        protocol: u32,
    },
    /// A download was queued.
    Added {
        /// The id the client uses from now on.
        id: String,
    },
    /// Every known download.
    Items {
        /// The downloads, newest first.
        items: Vec<DownloadItem>,
    },
    /// A download changed state.
    State {
        /// The download's id.
        id: String,
        /// Its new state.
        state: DownloadState,
    },
    /// The limits in force after a `limits` command.
    Limits {
        /// Connections per download.
        max_connections: u32,
        /// Bytes per second for the whole engine, zero meaning no limit.
        max_bytes_per_second: u64,
    },
    /// Coalesced progress: at most one per download per 500 ms, plus one per state change.
    Progress {
        /// The download's id.
        id: String,
        /// Bytes written so far.
        received: u64,
        /// Absent when the server sent no length.
        #[serde(skip_serializing_if = "Option::is_none")]
        total: Option<u64>,
        /// Current speed.
        bytes_per_second: u64,
        /// Connections in use.
        connections: u32,
        /// The state the progress belongs to.
        state: DownloadState,
    },
    /// The download finished and its file is on disk.
    Completed {
        /// The download's id.
        id: String,
        /// The finished file.
        path: String,
        /// Its size in bytes.
        bytes: u64,
        /// Its digest, bare hex.
        sha256: String,
    },
    /// The download gave up.
    Failed {
        /// The download's id.
        id: String,
        /// Why, from the closed list.
        code: ErrorCode,
        /// The last error text, without a URL or a token.
        message: String,
    },
    /// A command that could not be accepted.
    Error {
        /// Why, from the closed list.
        code: ErrorCode,
        /// What the user can read.
        message: String,
    },
    /// The last line before the sidecar exits 0.
    Bye,
}

/// Why a line could not be turned into a [`ClientMessage`] or a [`ServerMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolError {
    /// The line is not a JSON object with a `type`, or does not match its shape.
    BadJson,
    /// The `type` is not one the contract lists.
    UnknownType,
}

impl ProtocolError {
    /// The contract code to answer with, keeping the connection open.
    #[must_use]
    pub const fn code(self) -> ErrorCode {
        match self {
            Self::BadJson => ErrorCode::BadJson,
            Self::UnknownType => ErrorCode::UnknownType,
        }
    }
}

/// The client command names the contract lists.
const CLIENT_TYPES: [&str; 8] = [
    "init", "add", "pause", "resume", "cancel", "list", "limits", "shutdown",
];

/// The sidecar message names the contract lists.
const SERVER_TYPES: [&str; 11] = [
    "hello",
    "ready",
    "added",
    "items",
    "state",
    "limits",
    "progress",
    "completed",
    "failed",
    "error",
    "bye",
];

/// Reads one client line.
///
/// # Errors
///
/// [`ProtocolError::BadJson`] when the line is not a JSON object with a `type` or does not match the
/// command's shape, and [`ProtocolError::UnknownType`] when the `type` is not one of the eight the
/// contract lists. Both are answered on the same connection; neither closes it.
pub fn parse_client(line: &str) -> Result<ClientMessage, ProtocolError> {
    parse_with(line, &CLIENT_TYPES)
}

/// Reads one sidecar line.
///
/// # Errors
///
/// The same two cases as [`parse_client`], for the eleven sidecar messages.
pub fn parse_server(line: &str) -> Result<ServerMessage, ProtocolError> {
    parse_with(line, &SERVER_TYPES)
}

fn parse_with<T>(line: &str, known: &[&str]) -> Result<T, ProtocolError>
where
    T: serde::de::DeserializeOwned,
{
    let value: serde_json::Value =
        serde_json::from_str(line).map_err(|_| ProtocolError::BadJson)?;
    let kind = value
        .get("type")
        .and_then(serde_json::Value::as_str)
        .ok_or(ProtocolError::BadJson)?;

    if !known.contains(&kind) {
        return Err(ProtocolError::UnknownType);
    }

    serde_json::from_value(value).map_err(|_| ProtocolError::BadJson)
}

/// Serialises a message as one contract line, with its trailing newline.
///
/// The message types here hold no map with a non-string key and no non-finite float, so
/// serialisation cannot fail; the fallback exists only so this returns a line instead of a `Result`.
#[must_use]
pub fn to_line<T: Serialize>(message: &T) -> String {
    let mut line = serde_json::to_string(message).unwrap_or_else(|_| {
        r#"{"type":"error","code":"internal","message":"message could not be serialised"}"#
            .to_owned()
    });
    line.push('\n');
    line
}
