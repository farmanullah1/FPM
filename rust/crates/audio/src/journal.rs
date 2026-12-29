// SPDX-License-Identifier: GPL-3.0-or-later
//! Ownership journal at `<data dir>/audio-guard/journal.json` (port of C#
//! `PCManager.Services.Audio.AudioGuardJournal`).
//!
//! Before FPM mutes or caps, it records the target, previous mute/volume, time and reason;
//! restore uses the entry and never overwrites a newer manual change (L19). The file uses the
//! versioned envelope, atomic temp-to-move writes, and malformed or newer files are left
//! untouched and block every later write for the lifetime of this journal instance.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use uuid::Uuid;

use crate::models::AudioGuardJournalEntry;
use crate::traits::AudioLogger;
use crate::versioned_list::{self, ReadProblem};

/// Logged when the existing journal was written by a newer FPM.
pub const NEWER_JOURNAL_MESSAGE: &str =
    "The audio guard journal was written by a newer FPM; it is left untouched and not used.";
/// Logged when the existing journal is malformed.
pub const UNREADABLE_JOURNAL_MESSAGE: &str =
    "The audio guard journal could not be read; it is left untouched and not used.";
/// Logged when reading the journal file failed with an I/O error.
pub const READ_FAILED_MESSAGE: &str =
    "Could not read the audio guard journal; it is left untouched and not used.";
/// Logged when writing the journal file failed.
pub const WRITE_FAILED_MESSAGE: &str = "Could not write the audio guard journal.";

/// File-backed ownership journal with atomic writes and blocked-file protection.
pub struct AudioGuardJournal {
    file_path: PathBuf,
    logger: Option<std::sync::Arc<dyn AudioLogger>>,
    gate: Mutex<bool>,
}

impl AudioGuardJournal {
    /// Creates a journal handle for `file_path`; no file is touched until an operation runs.
    #[must_use]
    pub fn new(
        file_path: impl Into<PathBuf>,
        logger: Option<std::sync::Arc<dyn AudioLogger>>,
    ) -> Self {
        Self {
            file_path: file_path.into(),
            logger,
            gate: Mutex::new(false),
        }
    }

    /// Path of the journal file.
    #[must_use]
    pub fn file_path(&self) -> &Path {
        &self.file_path
    }

    /// True when the existing file could not be read and is left untouched.
    #[must_use]
    pub fn is_blocked(&self) -> bool {
        *lock(&self.gate)
    }

    /// Current entries; empty when the file is missing, malformed or newer.
    #[must_use]
    pub fn entries(&self) -> Vec<AudioGuardJournalEntry> {
        let mut blocked = lock(&self.gate);
        self.read_locked(&mut blocked)
    }

    /// Adds one entry atomically. False when the journal is blocked or the write failed.
    pub fn try_add(&self, entry: &AudioGuardJournalEntry) -> bool {
        let mut blocked = lock(&self.gate);
        let mut entries = self.read_locked(&mut blocked);
        if *blocked {
            return false;
        }
        entries.push(entry.clone());
        self.try_write(&entries)
    }

    /// Removes every entry with this journal id atomically. True when it is gone (or absent).
    pub fn try_remove(&self, journal_id: &str) -> bool {
        let mut blocked = lock(&self.gate);
        let mut entries = self.read_locked(&mut blocked);
        if *blocked {
            return false;
        }
        let before = entries.len();
        entries.retain(|entry| entry.journal_id != journal_id);
        before == entries.len() || self.try_write(&entries)
    }

    fn read_locked(&self, blocked: &mut bool) -> Vec<AudioGuardJournalEntry> {
        if *blocked || !self.file_path.exists() {
            return Vec::new();
        }
        let Ok(json) = fs::read_to_string(&self.file_path) else {
            *blocked = true;
            self.log(READ_FAILED_MESSAGE);
            return Vec::new();
        };
        let result: versioned_list::ReadResult<AudioGuardJournalEntry> =
            versioned_list::read_list(&json);
        if result.ok {
            return result.entries;
        }
        *blocked = true;
        if result.problem == Some(ReadProblem::Newer) {
            self.log(NEWER_JOURNAL_MESSAGE);
        } else {
            self.log(UNREADABLE_JOURNAL_MESSAGE);
        }
        Vec::new()
    }

    fn try_write(&self, entries: &[AudioGuardJournalEntry]) -> bool {
        let temporary = temporary_path(&self.file_path);
        let written = self.write_atomic(&temporary, entries);
        if temporary.exists() {
            let _ = fs::remove_file(&temporary);
        }
        written
    }

    fn write_atomic(&self, temporary: &Path, entries: &[AudioGuardJournalEntry]) -> bool {
        if let Some(directory) = self.file_path.parent()
            && !directory.as_os_str().is_empty()
            && fs::create_dir_all(directory).is_err()
        {
            self.log(WRITE_FAILED_MESSAGE);
            return false;
        }
        let Ok(json) = versioned_list::write_list(entries) else {
            self.log(WRITE_FAILED_MESSAGE);
            return false;
        };
        if fs::write(temporary, json.as_bytes()).is_err()
            || fs::rename(temporary, &self.file_path).is_err()
        {
            self.log(WRITE_FAILED_MESSAGE);
            return false;
        }
        true
    }

    fn log(&self, message: &str) {
        if let Some(logger) = &self.logger {
            logger.error(message);
        }
    }
}

fn temporary_path(file_path: &Path) -> PathBuf {
    let mut name = file_path.as_os_str().to_os_string();
    name.push(format!(".{}.tmp", Uuid::new_v4().simple()));
    PathBuf::from(name)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
