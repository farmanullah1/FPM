// SPDX-License-Identifier: GPL-3.0-or-later
//! What the engine relies on: a replace that either happens completely or not at all, and a rename
//! that survives the brief lock an antivirus scanner puts on a freshly written file.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use fpm_dl_atomic::{RenameRetry, atomic_write, retry_rename};

static NEXT_DIR: AtomicU32 = AtomicU32::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fpm-atomic-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&directory).expect("temp dir");
        Self(directory)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn quick() -> RenameRetry {
    RenameRetry::platform().with_delays(Duration::from_millis(1), Duration::from_millis(2))
}

#[test]
fn writing_a_new_file_puts_the_bytes_there_and_leaves_no_temporary() {
    let dir = TempDir::new();
    let path = dir.join("state.json");

    atomic_write(&path, b"{\"a\":1}").expect("written");

    assert_eq!(std::fs::read(&path).expect("readable"), b"{\"a\":1}");
    let names: Vec<_> = std::fs::read_dir(&dir.0)
        .expect("readable")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(names.len(), 1, "temporary file left behind: {names:?}");
}

#[test]
fn writing_over_an_existing_file_replaces_it() {
    let dir = TempDir::new();
    let path = dir.join("state.json");

    atomic_write(&path, b"first").expect("first");
    atomic_write(&path, b"second").expect("second");

    assert_eq!(std::fs::read(&path).expect("readable"), b"second");
}

#[test]
fn binary_content_survives_unchanged() {
    let dir = TempDir::new();
    let path = dir.join("resume.bin");
    let bytes: Vec<u8> = (0..=255_u8).cycle().take(65_536).collect();

    atomic_write(&path, &bytes).expect("written");

    assert_eq!(std::fs::read(&path).expect("readable"), bytes);
}

#[test]
fn a_missing_parent_folder_is_created() {
    let dir = TempDir::new();
    let path = dir.0.join("downloads").join("nested").join("state.json");

    atomic_write(&path, b"x").expect("written");

    assert!(path.exists());
}

#[test]
fn a_rename_that_meets_a_lock_succeeds_on_a_later_attempt() {
    let mut attempts = 0;
    let started = Instant::now();

    retry_rename(quick(), || {
        attempts += 1;

        if attempts < 3 {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "locked"))
        } else {
            Ok(())
        }
    })
    .expect("eventually renamed");

    assert_eq!(attempts, 3);
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn a_rename_that_never_succeeds_returns_its_last_error() {
    let mut attempts = 0;

    let error = retry_rename(quick().with_attempts(3), || {
        attempts += 1;
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "still locked",
        ))
    })
    .expect_err("refused");

    assert_eq!(attempts, 3);
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn a_zero_attempt_budget_is_treated_as_one() {
    assert_eq!(RenameRetry::platform().with_attempts(0).attempts(), 1);

    let mut attempts = 0;
    let result = retry_rename(quick().with_attempts(0), || {
        attempts += 1;
        Ok(())
    });

    assert!(result.is_ok());
    assert_eq!(attempts, 1);
}

#[test]
fn the_platform_policy_is_patient_but_bounded() {
    let policy = RenameRetry::platform();

    assert_eq!(policy.attempts(), 20);
    assert_eq!(policy, RenameRetry::platform(), "the policy is a value");
}

#[test]
fn repeated_writes_never_leave_a_mixed_file() {
    let dir = TempDir::new();
    let path = dir.join("state.json");
    let first = vec![b'a'; 64 * 1024];
    let second = vec![b'b'; 64 * 1024];

    atomic_write(&path, &first).expect("first");

    for _ in 0..20 {
        atomic_write(&path, &second).expect("second");
        let body = std::fs::read(&path).expect("readable");
        assert!(
            body == first || body == second,
            "a reader saw {} bytes of neither version",
            body.len()
        );
        atomic_write(&path, &first).expect("first again");
    }
}
