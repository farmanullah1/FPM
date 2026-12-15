// SPDX-License-Identifier: GPL-3.0-or-later
//! Atomic file replace for the download sidecar.
//!
//! This crate exists because the engine upstream calls `craft-atomic`, which comes from a **git**
//! source (`storytold/craft-libs`) that FPM cannot vendor: `docs/legal/MDM_LICENCE_CHECK.md` excluded
//! the `craft-libs` git dependencies and `rust/deny.toml` denies unknown git sources. Upstream uses
//! exactly seven items from it — `atomic_write`, `retry_rename`, `RenameRetry`,
//! `WriteOptions`/`NewFilePermissions` — so the replacement is small enough to own.
//!
//! Two behaviours are kept on purpose, because they are what make the original worth using:
//!
//! - **A reader never sees half a file.** The bytes go to a sibling temporary file and are renamed
//!   over the target; a rename within one folder is the closest thing to a transaction the filesystem
//!   offers.
//! - **A locked target is retried, not failed.** On Windows an antivirus scanner or the search indexer
//!   holds a freshly written file open for a few milliseconds, and a rename then fails with a sharing
//!   violation. Retrying briefly is the difference between "sometimes the queue file is lost" and a
//!   download engine that works on a real PC.
//!
//! The ACL side of upstream's `WriteOptions` is **not** reproduced: it sets a private DACL with a
//! Windows security call, and this workspace forbids `unsafe`. FPM writes its data files inside
//! folders it creates with a user-only ACL, so the folder is the protection, and a comment here says
//! so rather than pretending the option exists.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// How many times a rename is tried before the error is returned.
pub const DEFAULT_ATTEMPTS: u32 = 20;

/// The wait before the second attempt; it doubles up to [`MAX_DELAY`].
pub const INITIAL_DELAY: Duration = Duration::from_millis(25);

/// The longest wait between two attempts.
pub const MAX_DELAY: Duration = Duration::from_millis(200);

static NEXT_TEMPORARY: AtomicU64 = AtomicU64::new(0);

/// How hard to try when a rename meets a file that is briefly locked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenameRetry {
    attempts: u32,
    initial_delay: Duration,
    max_delay: Duration,
}

impl RenameRetry {
    /// The policy a plain `rename` should use on a real PC: 20 attempts, 25 ms doubling to 200 ms —
    /// about 2.4 s of patience, which outlasts a scanner's lock without stalling the engine.
    #[must_use]
    pub const fn platform() -> Self {
        Self {
            attempts: DEFAULT_ATTEMPTS,
            initial_delay: INITIAL_DELAY,
            max_delay: MAX_DELAY,
        }
    }

    /// The same policy with a different budget, for tests and for callers that know better.
    #[must_use]
    pub const fn with_attempts(self, attempts: u32) -> Self {
        Self {
            attempts: if attempts == 0 { 1 } else { attempts },
            ..self
        }
    }

    /// Zero waits, so a test does not spend two seconds proving that it gives up.
    #[must_use]
    pub const fn with_delays(self, initial_delay: Duration, max_delay: Duration) -> Self {
        Self {
            initial_delay,
            max_delay,
            ..self
        }
    }

    /// The number of attempts this policy allows.
    #[must_use]
    pub const fn attempts(self) -> u32 {
        self.attempts
    }
}

/// Runs `rename` until it succeeds or the policy runs out of attempts.
///
/// Every error is retried, because the failures a rename meets on Windows (a sharing violation, an
/// access denial during a scan) are all "try again in a moment"; the last error is returned as it
/// came so the caller can still tell what went wrong.
///
/// # Errors
///
/// The final error from `rename` after the last attempt.
pub fn retry_rename<R>(retry: RenameRetry, mut rename: R) -> io::Result<()>
where
    R: FnMut() -> io::Result<()>,
{
    let mut delay = retry.initial_delay;

    for attempt in 1..=retry.attempts {
        match rename() {
            Ok(()) => return Ok(()),
            Err(error) if attempt == retry.attempts => return Err(error),
            Err(_) => {
                std::thread::sleep(delay);
                delay = (delay * 2).min(retry.max_delay);
            }
        }
    }

    // `retry.attempts` is never zero (`with_attempts` refuses it), so the loop always returns.
    unreachable!("retry_rename always returns from its loop")
}

/// Writes `bytes` to `path`, replacing whatever is there, without a reader ever seeing a partial file.
///
/// The parent folder is created when it is missing. The temporary file lives beside the target, so the
/// rename stays inside one volume and cannot fail for being a cross-device move.
///
/// # Errors
///
/// Whatever the filesystem reports for creating the folder, writing the temporary file or the rename.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }

    let temporary = temporary_path(path);
    std::fs::write(&temporary, bytes)?;

    retry_rename(RenameRetry::platform(), || {
        std::fs::rename(&temporary, path)
    })
    .inspect_err(|_| {
        let _ = std::fs::remove_file(&temporary);
    })
}

fn temporary_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map_or_else(|| "fpm.tmp".into(), std::ffi::OsStr::to_os_string);
    name.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed)
    ));
    path.with_file_name(name)
}
