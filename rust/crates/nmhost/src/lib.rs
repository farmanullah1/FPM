// SPDX-License-Identifier: GPL-3.0-or-later
//! Browser Native Messaging framing and sidecar forwarding for `fpm-nmhost`.
//!
//! Browsers speak 4-byte little-endian length-prefixed UTF-8 JSON on `stdin`/`stdout` (up to
//! 1 MiB per message). This crate validates the request, connects to the running `fpm-downloads`
//! sidecar using `%LOCALAPPDATA%\FPM\downloads\ipc.json`, and forwards `add` commands.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use fpm_dl_framing::LineFramer;
use fpm_dl_ipc::{
    ClientMessage, Discovery, DownloadKind, PROTOCOL_VERSION, ServerMessage, check_dir, check_url,
    parse_server, to_line,
};
use serde::{Deserialize, Serialize};

/// Browser Native Messaging limit (1 MiB).
pub const MAX_NATIVE_MESSAGE_BYTES: usize = 1024 * 1024;

/// A request sent by the FPM browser extension over Native Messaging.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeRequest {
    /// `"ping"` or `"add"`.
    pub action: String,
    /// Target `http://` or `https://` URL for `"add"`.
    pub url: Option<String>,
    /// Optional page title for context/filename hints.
    pub page_title: Option<String>,
    /// Optional override folder (defaults to `%USERPROFILE%\Downloads\FPM`).
    pub dir: Option<String>,
    /// Optional filename override.
    pub name: Option<String>,
}

/// Response returned to the browser extension over Native Messaging.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeResponse {
    /// `true` when the command succeeded.
    pub ok: bool,
    /// Queued download id for `"add"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Human-readable reason when `ok` is `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl NativeResponse {
    /// Success response with an optional download id.
    #[must_use]
    pub const fn success(id: Option<String>) -> Self {
        Self {
            ok: true,
            id,
            error: None,
        }
    }

    /// Failure response with a user-facing sentence.
    #[must_use]
    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            id: None,
            error: Some(message.into()),
        }
    }
}

/// Reads one 4-byte little-endian length-prefixed Native Messaging frame.
///
/// Returns `Ok(None)` on clean EOF before the length header.
///
/// # Errors
///
/// Returns [`io::ErrorKind::InvalidData`] if the frame exceeds [`MAX_NATIVE_MESSAGE_BYTES`], or
/// [`io::ErrorKind::UnexpectedEof`] on a truncated header or payload.
pub fn read_native_frame<R: Read>(reader: &mut R) -> io::Result<Option<Vec<u8>>> {
    let mut len_buf = [0_u8; 4];
    let first = reader.read(&mut len_buf[..1])?;
    if first == 0 {
        return Ok(None);
    }
    reader.read_exact(&mut len_buf[1..])?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > MAX_NATIVE_MESSAGE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "native message exceeds 1 MiB limit",
        ));
    }
    let mut payload = vec![0_u8; len];
    reader.read_exact(&mut payload)?;
    Ok(Some(payload))
}

/// Writes one 4-byte little-endian length-prefixed Native Messaging frame.
///
/// # Errors
///
/// Returns [`io::ErrorKind::InvalidData`] if `payload` exceeds [`MAX_NATIVE_MESSAGE_BYTES`], or
/// any underlying write error.
pub fn write_native_frame<W: Write>(writer: &mut W, payload: &[u8]) -> io::Result<()> {
    let len = u32::try_from(payload.len()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "native message exceeds u32 length",
        )
    })?;
    if payload.len() > MAX_NATIVE_MESSAGE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "native message exceeds 1 MiB limit",
        ));
    }
    writer.write_all(&len.to_le_bytes())?;
    writer.write_all(payload)?;
    writer.flush()
}

/// Handles a single decoded request against the running `fpm-downloads` sidecar.
#[must_use]
pub fn handle_request(request: &NativeRequest, ipc_path: &Path) -> NativeResponse {
    match request.action.as_str() {
        "ping" => match Discovery::read_from(ipc_path) {
            Ok(d) if d.speaks_our_protocol() => NativeResponse::success(None),
            Ok(d) => NativeResponse::failure(format!(
                "FPM download engine protocol mismatch (expected {PROTOCOL_VERSION}, got {}).",
                d.protocol
            )),
            Err(_) => NativeResponse::failure("FPM download engine is not running."),
        },
        "add" => handle_add(request, ipc_path),
        _ => NativeResponse::failure("Unsupported native messaging action."),
    }
}

fn handle_add(request: &NativeRequest, ipc_path: &Path) -> NativeResponse {
    let Some(raw_url) = request.url.as_deref() else {
        return NativeResponse::failure("No download URL was provided.");
    };
    if let Err(err) = check_url(raw_url) {
        return NativeResponse::failure(format!("Invalid download URL ({err:?})."));
    }

    let dir = match resolve_download_dir(request.dir.as_deref()) {
        Ok(d) => d,
        Err(msg) => return NativeResponse::failure(msg),
    };
    if let Err(err) = check_dir(&dir) {
        return NativeResponse::failure(format!("Invalid download folder ({err:?})."));
    }

    let Ok(discovery) = Discovery::read_from(ipc_path) else {
        return NativeResponse::failure("FPM download engine is not running.");
    };
    if !discovery.speaks_our_protocol() {
        return NativeResponse::failure(format!(
            "FPM download engine protocol mismatch (expected {PROTOCOL_VERSION}, got {}).",
            discovery.protocol
        ));
    }

    match send_add_over_pipe(&discovery, raw_url, &dir, request.name.clone()) {
        Ok(id) => NativeResponse::success(Some(id)),
        Err(msg) => NativeResponse::failure(msg),
    }
}

fn send_add_over_pipe(
    discovery: &Discovery,
    url: &str,
    dir: &str,
    name: Option<String>,
) -> Result<String, String> {
    let mut pipe = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&discovery.pipe)
        .map_err(|err| format!("Could not connect to FPM download engine: {err}"))?;

    let mut framer = LineFramer::new();
    let hello = read_server_message(&mut pipe, &mut framer)?;
    match hello {
        ServerMessage::Hello { protocol, .. } if protocol == PROTOCOL_VERSION => {}
        ServerMessage::Hello { protocol, .. } => {
            return Err(format!(
                "FPM download engine protocol mismatch (expected {PROTOCOL_VERSION}, got {protocol})."
            ));
        }
        _ => return Err("Unexpected greeting from FPM download engine.".to_owned()),
    }

    let init_line = to_line(&ClientMessage::Init {
        protocol: PROTOCOL_VERSION,
        token: discovery.token.clone(),
    });
    pipe.write_all(init_line.as_bytes())
        .and_then(|()| pipe.flush())
        .map_err(|err| format!("Failed to send handshake to FPM download engine: {err}"))?;

    match read_server_message(&mut pipe, &mut framer)? {
        ServerMessage::Ready { .. } => {}
        ServerMessage::Error { message, .. } => return Err(message),
        _ => return Err("FPM download engine refused handshake.".to_owned()),
    }

    let add_line = to_line(&ClientMessage::Add {
        url: url.trim().to_owned(),
        dir: dir.to_owned(),
        name,
        checksum: None,
        kind: DownloadKind::Http,
        connections: None,
    });
    pipe.write_all(add_line.as_bytes())
        .and_then(|()| pipe.flush())
        .map_err(|err| format!("Failed to send download request: {err}"))?;

    loop {
        match read_server_message(&mut pipe, &mut framer)? {
            ServerMessage::Added { id } => return Ok(id),
            ServerMessage::Error { message, .. } => return Err(message),
            ServerMessage::Progress { .. } | ServerMessage::State { .. } => {}
            _ => return Err("Unexpected reply from FPM download engine.".to_owned()),
        }
    }
}

fn read_server_message<R: Read>(
    reader: &mut R,
    framer: &mut LineFramer,
) -> Result<ServerMessage, String> {
    if let Some(line) = framer
        .push(&[])
        .map_err(|err| format!("Malformed message from FPM download engine: {err:?}"))?
    {
        return parse_server(&line)
            .map_err(|err| format!("Invalid message from FPM download engine: {err:?}"));
    }
    let mut buf = [0_u8; 4096];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|err| format!("Connection to FPM download engine closed: {err}"))?;
        if n == 0 {
            return Err("FPM download engine closed the connection.".to_owned());
        }
        if let Some(line) = framer
            .push(&buf[..n])
            .map_err(|err| format!("Malformed message from FPM download engine: {err:?}"))?
        {
            return parse_server(&line)
                .map_err(|err| format!("Invalid message from FPM download engine: {err:?}"));
        }
    }
}

fn resolve_download_dir(explicit: Option<&str>) -> Result<String, String> {
    if let Some(dir) = explicit
        && !dir.trim().is_empty()
    {
        fs::create_dir_all(dir)
            .map_err(|err| format!("Could not create download folder: {err}"))?;
        return Ok(dir.trim().to_owned());
    }
    if let Ok(env_dir) = env::var("FPM_DOWNLOAD_DIR")
        && !env_dir.trim().is_empty()
    {
        fs::create_dir_all(&env_dir)
            .map_err(|err| format!("Could not create download folder: {err}"))?;
        return Ok(env_dir.trim().to_owned());
    }
    let home = env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .ok_or_else(|| "USERPROFILE is not set.".to_owned())?;
    let target = home.join("Downloads").join("FPM");
    fs::create_dir_all(&target)
        .map_err(|err| format!("Could not create download folder: {err}"))?;
    target
        .into_os_string()
        .into_string()
        .map_err(|_| "Download folder path is not valid UTF-8.".to_owned())
}

/// Default location of the sidecar's `ipc.json` discovery file.
#[must_use]
pub fn default_ipc_path() -> PathBuf {
    if let Ok(explicit) = env::var("FPM_IPC_PATH")
        && !explicit.trim().is_empty()
    {
        return PathBuf::from(explicit);
    }
    let base = env::var_os("LOCALAPPDATA").map_or_else(env::temp_dir, PathBuf::from);
    base.join("FPM").join("downloads").join("ipc.json")
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn native_frame_round_trips() {
        let mut wire = Vec::new();
        let payload = br#"{"action":"ping"}"#;
        write_native_frame(&mut wire, payload).expect("write frame");

        let mut cursor = Cursor::new(wire);
        let read_back = read_native_frame(&mut cursor)
            .expect("read frame")
            .expect("some frame");
        assert_eq!(read_back, payload);
        assert_eq!(
            read_native_frame(&mut cursor).expect("eof"),
            None,
            "clean EOF returns None"
        );
    }

    #[test]
    fn native_frame_rejects_oversized_length() {
        let oversized = u32::try_from(MAX_NATIVE_MESSAGE_BYTES + 1).expect("u32");
        let wire = oversized.to_le_bytes().to_vec();
        let mut cursor = Cursor::new(wire);
        let err = read_native_frame(&mut cursor).expect_err("must reject > 1 MiB");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn native_request_parses_add_and_rejects_unknown_fields() {
        let req: NativeRequest = serde_json::from_str(
            r#"{"action":"add","url":"https://example.test/a.zip","pageTitle":"Archive"}"#,
        )
        .expect("valid request");
        assert_eq!(req.action, "add");
        assert_eq!(req.page_title.as_deref(), Some("Archive"));

        let bad = serde_json::from_str::<NativeRequest>(
            r#"{"action":"add","url":"https://example.test/a.zip","cookies":"secret"}"#,
        );
        assert!(bad.is_err());
    }
}
