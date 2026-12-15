// SPDX-License-Identifier: GPL-3.0-or-later
//! Mark of the Web for finished downloads (`docs/dev/DOWNLOADS_IPC.md`, card V9-81 step 4).
//!
//! A file FPM downloaded came from the Internet, so it gets the same `Zone.Identifier` stream
//! Windows would have written had a browser saved it: Explorer shows the "from the Internet"
//! warning, Office opens it in `Protected View`, and `SmartScreen` judges it instead of trusting it. Nothing here runs, opens or modifies the downloaded file itself — the mark is written into a
//! separate NTFS stream, so the file's own bytes and hash stay exactly what the transfer produced.
//!
//! The mark is **not** a sandbox: it is a hint other programs are free to ignore.

use std::io;
use std::path::{Component, Path};

/// The stream Windows reads the mark from, appended to the file's own path.
pub const ZONE_STREAM: &str = ":Zone.Identifier";

/// The zone Explorer shows as "Internet". Files from a browser's download are zone 3.
pub const ZONE_INTERNET: u32 = 3;

/// The largest host URL this crate will write; longer values are refused rather than truncated.
pub const MAX_HOST_URL: usize = 2048;

/// What the `Zone.Identifier` stream records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneTransfer {
    /// The zone, [`ZONE_INTERNET`] for anything this crate marks.
    pub zone_id: u32,
    /// The address the file came from, when it is safe to record.
    pub host_url: Option<String>,
}

/// Why a URL cannot be recorded in the mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostUrlError {
    /// The URL is empty, longer than [`MAX_HOST_URL`], or holds a control character — a newline
    /// would forge a second line in the stream.
    Unusable,
    /// The scheme is not `http`, `https` or `magnet`.
    Scheme,
}

impl ZoneTransfer {
    /// A mark for a file that came from `host_url` over the Internet.
    ///
    /// # Errors
    ///
    /// [`HostUrlError::Scheme`] for anything but `http`, `https` or `magnet`, and
    /// [`HostUrlError::Unusable`] for an empty, over-long or control-bearing value.
    pub fn internet(host_url: &str) -> Result<Self, HostUrlError> {
        if host_url.is_empty() || host_url.len() > MAX_HOST_URL {
            return Err(HostUrlError::Unusable);
        }

        if host_url.chars().any(char::is_control) {
            return Err(HostUrlError::Unusable);
        }

        let scheme_ok = ["https://", "http://", "magnet:"]
            .iter()
            .any(|prefix| host_url.starts_with(prefix));

        if !scheme_ok {
            return Err(HostUrlError::Scheme);
        }

        Ok(Self {
            zone_id: ZONE_INTERNET,
            host_url: Some(host_url.to_owned()),
        })
    }

    /// The stream's own text: a `[ZoneTransfer]` section with one property per line.
    #[must_use]
    pub fn render(&self) -> String {
        let mut text = format!("[ZoneTransfer]\r\nZoneId={}\r\n", self.zone_id);

        if let Some(url) = &self.host_url {
            text.push_str("HostUrl=");
            text.push_str(url);
            text.push_str("\r\n");
        }

        text
    }

    /// Reads back a stream this crate (or Windows) wrote.
    ///
    /// Unknown properties are kept out of the result but do not make the stream unreadable, because
    /// Explorer, browsers and other download managers each add their own.
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::InvalidData`] when the text has no numeric `ZoneId` line.
    pub fn parse(text: &str) -> io::Result<Self> {
        let mut zone_id = None;
        let mut host_url = None;

        for line in text.lines() {
            let line = line.trim();

            if line.is_empty() || line.starts_with('[') {
                continue;
            }

            let Some((key, value)) = line.split_once('=') else {
                continue;
            };

            match key.trim() {
                "ZoneId" => {
                    zone_id = Some(value.trim().parse::<u32>().map_err(|_| {
                        io::Error::new(io::ErrorKind::InvalidData, "ZoneId is not a number")
                    })?);
                }
                "HostUrl" => host_url = Some(value.trim().to_owned()),
                _ => {}
            }
        }

        let zone_id = zone_id
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no ZoneId in the stream"))?;

        Ok(Self { zone_id, host_url })
    }
}

/// Writes the mark on `path`.
///
/// The file must already exist and `path` must be absolute: a relative path could, from a different
/// working directory, name a different file than the one that was just downloaded.
///
/// # Errors
///
/// [`io::ErrorKind::InvalidInput`] for a relative or parent-bearing path, and whatever the
/// filesystem reports when the file or the stream cannot be written.
pub fn mark(path: &Path, transfer: &ZoneTransfer) -> io::Result<()> {
    let path = checked_path(path)?;

    if !path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "the download must exist before it is marked",
        ));
    }

    std::fs::write(stream_path(&path), transfer.render())
}

/// Reads the mark on `path`, if there is one.
///
/// # Errors
///
/// [`io::ErrorKind::InvalidInput`] for a relative or parent-bearing path, and
/// [`io::ErrorKind::InvalidData`] when a stream exists but cannot be read as a mark.
pub fn read_mark(path: &Path) -> io::Result<Option<ZoneTransfer>> {
    let path = checked_path(path)?;

    match std::fs::read_to_string(stream_path(&path)) {
        Ok(text) => ZoneTransfer::parse(&text).map(Some),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn stream_path(path: &Path) -> std::path::PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(ZONE_STREAM);
    std::path::PathBuf::from(name)
}

fn checked_path(path: &Path) -> io::Result<std::path::PathBuf> {
    if !path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the download's path must be absolute",
        ));
    }

    if path
        .components()
        .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the download's path must not walk up to another folder",
        ));
    }

    Ok(path.to_path_buf())
}
