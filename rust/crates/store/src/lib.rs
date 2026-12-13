// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidecar's queue file (`docs/dev/DOWNLOADS_IPC.md`, "State on disk").
//!
//! The rules are the ones every FPM store follows after card V9-74, restated here because the
//! sidecar writes its own file:
//!
//! 1. The file carries `schemaVersion`; a file without one is version 0 and is upgraded.
//! 2. A file written by a **newer** FPM is never overwritten. It is read as far as this version
//!    understands it and the store reports itself read-only, so the newer engine's queue survives.
//! 3. A corrupt file is kept as a `.corrupt.bak` copy and the queue starts empty, instead of being
//!    silently wiped.
//! 4. Writes are atomic: a sibling `.tmp`, then a rename over the target.
//!
//! The items themselves are [`DownloadItem`], the same shape `list` answers with, so the file and
//! the protocol cannot drift apart.

use std::io;
use std::path::{Path, PathBuf};

use fpm_dl_ipc::DownloadItem;
use serde::{Deserialize, Serialize};

/// The version this build writes.
pub const SCHEMA_VERSION: u32 = 1;

/// What happened when the file was opened, for the user to be told once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreNotice {
    /// The file had no `schemaVersion` (version 0) and was read as this version's predecessor.
    MigratedFromVersionZero,
    /// The file was written by a newer FPM and will not be overwritten by this one.
    NewerFile(u32),
    /// The file could not be read; its bytes were kept beside it and the queue starts empty.
    Corrupt,
}

/// The file's own shape, as written by this build.
#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    items: Vec<DownloadItem>,
}

/// The queue on disk.
#[derive(Debug)]
pub struct Store {
    path: PathBuf,
    items: Vec<DownloadItem>,
    notice: Option<StoreNotice>,
    writable: bool,
}

impl Store {
    /// Opens `path`, keeping whatever it says about itself.
    ///
    /// A missing file is not an error: it means no download has been queued yet.
    #[must_use]
    pub fn open(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let mut store = Self {
            path,
            items: Vec::new(),
            notice: None,
            writable: true,
        };

        let Ok(body) = std::fs::read(&store.path) else {
            return store;
        };

        store.read_body(&body);
        store
    }

    /// The queue as last read or replaced.
    #[must_use]
    pub fn items(&self) -> &[DownloadItem] {
        &self.items
    }

    /// What the user should be told about this file, if anything.
    #[must_use]
    pub const fn notice(&self) -> Option<StoreNotice> {
        self.notice
    }

    /// False when the file belongs to a newer FPM; [`Store::save`] then refuses.
    #[must_use]
    pub const fn writable(&self) -> bool {
        self.writable
    }

    /// Replaces the queue in memory; the file changes on the next [`Store::save`].
    pub fn replace_items(&mut self, items: Vec<DownloadItem>) {
        self.items = items;
    }

    /// Writes the queue atomically.
    ///
    /// # Errors
    ///
    /// [`io::ErrorKind::PermissionDenied`] when the file was written by a newer FPM, and whatever
    /// the filesystem reports for the temporary file or the rename.
    pub fn save(&self) -> io::Result<()> {
        if !self.writable {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the download queue was written by a newer FPM and is not overwritten",
            ));
        }

        let envelope = Envelope {
            schema_version: SCHEMA_VERSION,
            items: self.items.clone(),
        };
        let body = serde_json::to_vec_pretty(&envelope)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let temporary = temporary_path(&self.path);
        std::fs::write(&temporary, body)?;
        std::fs::rename(&temporary, &self.path).inspect_err(|_| {
            let _ = std::fs::remove_file(&temporary);
        })
    }

    fn read_body(&mut self, body: &[u8]) {
        // A version 0 file is a bare array: the shape this store used before it carried a version.
        if let Ok(items) = serde_json::from_slice::<Vec<DownloadItem>>(body) {
            self.items = items;
            self.notice = Some(StoreNotice::MigratedFromVersionZero);
            return;
        }

        let Ok(value) = serde_json::from_slice::<serde_json::Value>(body) else {
            self.quarantine();
            return;
        };

        let version = value
            .get("schemaVersion")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);

        if version > u64::from(SCHEMA_VERSION) {
            self.read_newer(&value, u32::try_from(version).unwrap_or(u32::MAX));
            return;
        }

        match serde_json::from_value::<Envelope>(value) {
            Ok(envelope) => {
                self.items = envelope.items;

                if envelope.schema_version == 0 {
                    self.notice = Some(StoreNotice::MigratedFromVersionZero);
                }
            }
            Err(_) => self.quarantine(),
        }
    }

    /// A newer file: keep the items this build can read, refuse to write, and say why.
    fn read_newer(&mut self, value: &serde_json::Value, version: u32) {
        self.writable = false;
        self.notice = Some(StoreNotice::NewerFile(version));

        let readable = value
            .get("items")
            .and_then(|items| serde_json::from_value::<Vec<DownloadItem>>(items.clone()).ok())
            .unwrap_or_default();

        self.items = readable;
    }

    /// Keeps the unreadable bytes beside the file, so nothing the user had is lost silently.
    fn quarantine(&mut self) {
        let backup = self.path.with_extension("corrupt.bak");
        let _ = std::fs::copy(&self.path, &backup);
        self.items = Vec::new();
        self.notice = Some(StoreNotice::Corrupt);
    }
}

fn temporary_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map_or_else(|| "state.json".into(), std::ffi::OsStr::to_os_string);
    name.push(".tmp");
    path.with_file_name(name)
}
