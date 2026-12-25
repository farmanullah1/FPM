// SPDX-License-Identifier: GPL-3.0-or-later
//! Quarantine service (card V10-R2-04), ported from C# `QuarantineService`.
//!
//! Files are **moved** to `<data folder>/quarantine/files/<id>-<name>` and recorded in
//! `manifest.json` with one atomic write per batch. Every move in a batch is rolled back when
//! the manifest cannot be written. Restore and purge live in `quarantine_ops`.
//!
//! Databases, credentials, cookies and session files are refused, and Windows, Program Files
//! and the quarantine itself are never touched.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::quarantine_fs::{
    file_name, forbidden_roots, full_path, is_forbidden_file, is_forbidden_location, is_inside,
    join_relative, move_file, read_manifest, try_hash, write_manifest,
};
use crate::quarantine_models::{QuarantineEntry, QuarantineFileResult, QuarantineRefusalKind};

/// Maximum entries kept in the manifest, matching C# `MaximumEntries`.
const MAXIMUM_ENTRIES: usize = 20_000;
/// Maximum hashed bytes per batch, matching C# `HashBudgetPerBatch`.
const HASH_BUDGET_PER_BATCH: u64 = 128 * 1024 * 1024;
static NEXT_ENTRY: AtomicU64 = AtomicU64::new(1);

/// Retention and size policy for one [`QuarantineService::purge`] pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuarantinePolicy {
    /// Days a quarantined file is kept before eviction.
    pub retention_days: u32,
    /// Maximum total bytes kept in quarantine.
    pub max_bytes: u64,
}

struct Attempt {
    path: String,
    entry: Option<QuarantineEntry>,
    stored_full: Option<PathBuf>,
    refusal: QuarantineRefusalKind,
    error: Option<String>,
}

/// Moves eligible files into FPM's quarantine and restores them later.
#[derive(Debug)]
pub struct QuarantineService {
    pub(crate) root: PathBuf,
    pub(crate) forbidden_roots: Vec<String>,
    pub(crate) lock: Mutex<()>,
}

impl QuarantineService {
    /// Creates a service rooted at `<data_dir>/quarantine`.
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self::with_root(data_dir.join("quarantine"))
    }

    /// Creates a service at an explicit quarantine root (used by tests).
    #[must_use]
    pub fn with_root(root: PathBuf) -> Self {
        Self {
            root,
            forbidden_roots: forbidden_roots(),
            lock: Mutex::new(()),
        }
    }

    /// Quarantine root folder.
    #[must_use]
    pub fn root_path(&self) -> &Path {
        &self.root
    }

    /// Path of `manifest.json`.
    #[must_use]
    pub fn manifest_path(&self) -> PathBuf {
        self.root.join("manifest.json")
    }

    pub(crate) fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// All entries, newest first. A manifest that cannot be read reports an empty list.
    #[must_use]
    pub fn get_entries(&self) -> Vec<QuarantineEntry> {
        let _guard = self.lock();
        let mut entries = self.read_manifest(false).unwrap_or_default();
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.quarantined_utc));
        entries
    }

    pub(crate) fn read_manifest(&self, for_write: bool) -> Result<Vec<QuarantineEntry>, String> {
        let manifest = self.manifest_path();
        match read_manifest(&manifest) {
            Ok(entries) => Ok(entries),
            Err(error) => {
                if for_write {
                    Err(format!(
                        "The quarantine manifest could not be read, so nothing was changed. Inspect {}.",
                        manifest.display()
                    ))
                } else {
                    Err(error)
                }
            }
        }
    }

    /// Moves `paths` into quarantine and returns one result per distinct path.
    #[must_use]
    pub fn quarantine_files(
        &self,
        paths: &[String],
        rule_id: &str,
        reason: &str,
    ) -> Vec<QuarantineFileResult> {
        if paths.is_empty() {
            return Vec::new();
        }
        let _guard = self.lock();
        let mut entries = match self.read_manifest(true) {
            Ok(entries) => entries,
            Err(error) => {
                return paths
                    .iter()
                    .map(|path| QuarantineFileResult {
                        path: path.clone(),
                        entry: None,
                        refusal: QuarantineRefusalKind::Failed,
                        error: Some(error.clone()),
                    })
                    .collect();
            }
        };
        let mut attempts: Vec<Attempt> = Vec::new();
        let mut moved: Vec<usize> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        let mut budget = HASH_BUDGET_PER_BATCH;

        for path in paths {
            let key = path.to_lowercase();
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let attempt = if entries.len() < MAXIMUM_ENTRIES {
                self.try_quarantine_one(path, rule_id, reason, &mut entries, &mut budget)
            } else {
                Attempt {
                    path: path.clone(),
                    entry: None,
                    stored_full: None,
                    refusal: QuarantineRefusalKind::Refused,
                    error: Some(
                        "The quarantine is full. Apply the retention policy first.".to_owned(),
                    ),
                }
            };
            if attempt.entry.is_some() {
                moved.push(attempts.len());
            }
            attempts.push(attempt);
        }

        if !moved.is_empty()
            && let Err(write_failure) = write_manifest(&self.manifest_path(), &entries)
        {
            for index in &moved {
                let attempt = &attempts[*index];
                if let (Some(stored), Some(entry)) = (&attempt.stored_full, &attempt.entry)
                    && let Some(original) = full_path(&entry.original_path)
                {
                    let _ = move_file(stored, &original);
                }
            }
            return attempts
                .iter()
                .map(|attempt| {
                    if attempt.entry.is_none() {
                        QuarantineFileResult {
                            path: attempt.path.clone(),
                            entry: None,
                            refusal: attempt.refusal,
                            error: attempt.error.clone(),
                        }
                    } else {
                        QuarantineFileResult {
                            path: attempt.path.clone(),
                            entry: None,
                            refusal: QuarantineRefusalKind::Failed,
                            error: Some(format!(
                                "The quarantine manifest could not be written, so the file was put back: {write_failure}"
                            )),
                        }
                    }
                })
                .collect();
        }

        attempts
            .into_iter()
            .map(|attempt| QuarantineFileResult {
                path: attempt.path,
                entry: attempt.entry,
                refusal: attempt.refusal,
                error: attempt.error,
            })
            .collect()
    }

    fn try_quarantine_one(
        &self,
        file_path: &str,
        rule_id: &str,
        reason: &str,
        entries: &mut Vec<QuarantineEntry>,
        budget: &mut u64,
    ) -> Attempt {
        let fail = |refusal: QuarantineRefusalKind, message: &str| Attempt {
            path: file_path.to_owned(),
            entry: None,
            stored_full: None,
            refusal,
            error: Some(message.to_owned()),
        };
        if file_path.trim().is_empty() {
            return fail(QuarantineRefusalKind::Failed, "No file was named.");
        }
        let Some(original) = full_path(file_path) else {
            return fail(QuarantineRefusalKind::Failed, "The path is not valid.");
        };
        if !original.is_file() {
            return fail(QuarantineRefusalKind::Locked, "The file no longer exists.");
        }
        let original_text = original.to_string_lossy().into_owned();
        if is_inside(&original_text, &self.root.to_string_lossy())
            || is_forbidden_location(&original_text, &self.forbidden_roots)
        {
            return fail(
                QuarantineRefusalKind::Refused,
                "Windows, Program Files and the quarantine itself are never quarantined.",
            );
        }
        if is_forbidden_file(&original_text) {
            return fail(
                QuarantineRefusalKind::Refused,
                "Databases, credentials and session files are never quarantined.",
            );
        }

        let Ok(metadata) = fs::metadata(&original) else {
            return fail(QuarantineRefusalKind::Locked, "The file could not be read.");
        };
        let bytes = metadata.len();
        let id = new_entry_id();
        let name = file_name_of_original(&original);
        let stored_relative = format!("files\\{id}-{name}");
        let stored_full = join_relative(&self.root, &stored_relative);
        if let Some(parent) = stored_full.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            return fail(QuarantineRefusalKind::Locked, &error.to_string());
        }
        if let Err(error) = move_file(&original, &stored_full) {
            return fail(QuarantineRefusalKind::Locked, &error.to_string());
        }
        let hash = try_hash(&stored_full, *budget);
        if !hash.is_empty() {
            *budget = budget.saturating_sub(bytes);
        }
        let entry = QuarantineEntry {
            id,
            original_path: original_text,
            stored_path: stored_relative,
            quarantined_utc: SystemTime::now(),
            sha256: hash,
            bytes,
            rule_id: rule_id.to_owned(),
            reason: reason.to_owned(),
        };
        entries.push(entry.clone());
        Attempt {
            path: file_path.to_owned(),
            entry: Some(entry),
            stored_full: Some(stored_full),
            refusal: QuarantineRefusalKind::None,
            error: None,
        }
    }
}

/// Implements the executor-facing quarantine interface.
impl crate::executor::QuarantineStore for QuarantineService {
    fn quarantine_files(
        &self,
        paths: &[String],
        rule_id: &str,
        reason: &str,
    ) -> Vec<QuarantineFileResult> {
        Self::quarantine_files(self, paths, rule_id, reason)
    }

    fn purge(&self, policy: QuarantinePolicy) -> crate::quarantine_models::QuarantinePurgeResult {
        Self::purge(
            self,
            std::time::Duration::from_secs(u64::from(policy.retention_days) * 86_400),
            policy.max_bytes,
        )
    }
}

fn file_name_of_original(path: &Path) -> String {
    let name = file_name(path);
    if name.is_empty() {
        "file".to_owned()
    } else {
        name
    }
}

fn new_entry_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |value| value.as_nanos());
    let sequence = NEXT_ENTRY.fetch_add(1, Ordering::Relaxed);
    let raw = format!("{}-{nanos:x}-{sequence}", std::process::id());
    let hash = try_hash_text(raw.as_bytes());
    hash[..32].to_lowercase()
}

fn try_hash_text(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest: [u8; 32] = hasher.finalize().into();
    let mut text = String::with_capacity(64);
    for byte in digest {
        let _ = write!(text, "{byte:02X}");
    }
    text
}
