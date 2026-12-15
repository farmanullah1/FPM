// SPDX-License-Identifier: GPL-3.0-or-later
//! The discovery file `%LOCALAPPDATA%\FPM\downloads\ipc.json`.
//!
//! The sidecar writes it when its pipe is listening and deletes it on exit, so a client that finds
//! no file knows the engine is not running instead of waiting on a pipe that will never answer.
//! The token inside it is the second factor after the pipe's own ACL, so it is compared without
//! leaking where it differs and is never written to a log.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::message::PROTOCOL_VERSION;

/// What the sidecar publishes so a client can reach it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Discovery {
    /// The pipe name, `\\.\pipe\fpm-downloads-<sid-hash>`.
    pub pipe: String,
    /// The token the client echoes in `init`.
    pub token: String,
    /// The sidecar's process id.
    pub pid: u32,
    /// The protocol number the sidecar speaks.
    pub protocol: u32,
}

impl Discovery {
    /// An entry for `pipe`, `token` and `pid`, announcing this crate's protocol number.
    #[must_use]
    pub fn new(pipe: impl Into<String>, token: impl Into<String>, pid: u32) -> Self {
        Self {
            pipe: pipe.into(),
            token: token.into(),
            pid,
            protocol: PROTOCOL_VERSION,
        }
    }

    /// True when the other side speaks this crate's protocol number.
    ///
    /// A mismatch is never retried silently: the client tells the user the two halves are
    /// different versions and stops.
    #[must_use]
    pub const fn speaks_our_protocol(&self) -> bool {
        self.protocol == PROTOCOL_VERSION
    }

    /// True when `presented` is the published token, compared without leaking where it differs.
    #[must_use]
    pub fn accepts_token(&self, presented: &str) -> bool {
        fpm_dl_framing::token_matches(&self.token, presented)
    }

    /// Writes the file: a sibling `.tmp`, flushed, then renamed over the target.
    ///
    /// A reader therefore sees either the previous file or the new one, never a half-written line.
    /// The caller owns the folder; the sidecar creates it with an ACL that admits only the user.
    ///
    /// # Errors
    ///
    /// Any I/O error from creating the temporary file, writing it, or the rename.
    pub fn write_to(&self, path: &Path) -> io::Result<()> {
        let temporary = temporary_path(path);
        let body = serde_json::to_vec(self)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

        fs::write(&temporary, body)?;
        fs::rename(&temporary, path).inspect_err(|_| {
            let _ = fs::remove_file(&temporary);
        })
    }

    /// Reads the file the sidecar published.
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::NotFound`] when the engine is not running, and
    /// [`io::ErrorKind::InvalidData`] when the file is not an object with all four properties.
    pub fn read_from(path: &Path) -> io::Result<Self> {
        let body = fs::read(path)?;
        serde_json::from_slice(&body)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    /// Deletes the file; a file that is already gone is not an error.
    ///
    /// # Errors
    ///
    /// An I/O error other than a missing file, such as a permission refusal.
    pub fn remove(path: &Path) -> io::Result<()> {
        match fs::remove_file(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }
}

fn temporary_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map_or_else(|| "ipc.json".into(), std::ffi::OsStr::to_os_string);
    name.push(".tmp");
    path.with_file_name(name)
}
