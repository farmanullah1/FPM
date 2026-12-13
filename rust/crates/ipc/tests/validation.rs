// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidecar's own re-checks: a client with the right token is still not trusted with a `file:`
//! URL, a relative folder or a checksum that is not a SHA-256.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use fpm_dl_ipc::{ErrorCode, check_checksum, check_dir, check_url};

static NEXT_DIR: AtomicU32 = AtomicU32::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fpm-validate-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&directory).expect("temp dir");
        Self(directory)
    }

    fn path(&self) -> String {
        self.0.display().to_string()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_three_allowed_schemes_pass() {
    for url in [
        "http://example.invalid/a.bin",
        "https://example.invalid/a.bin?x=1",
        "magnet:?xt=urn:btih:0",
    ] {
        assert_eq!(check_url(url), Ok(()), "{url}");
    }
}

#[test]
fn everything_else_is_a_bad_url() {
    for url in [
        "file:///C:/Windows/System32/calc.exe",
        "ftp://example.invalid/a",
        "data:text/plain,hi",
        "javascript:alert(1)",
        "//example.invalid/a",
        "HTTPS://EXAMPLE.INVALID/A",
        "C:\\Downloads\\a.bin",
        "",
    ] {
        assert_eq!(check_url(url), Err(ErrorCode::BadUrl), "{url}");
    }
}

#[test]
fn a_url_with_a_control_character_or_no_end_is_refused() {
    assert_eq!(
        check_url("https://example.invalid/a\r\nHost: x"),
        Err(ErrorCode::BadUrl)
    );
    assert_eq!(
        check_url(&format!("https://x/{}", "a".repeat(9000))),
        Err(ErrorCode::BadUrl)
    );
}

#[test]
fn a_writable_absolute_folder_passes() {
    let dir = TempDir::new();

    assert_eq!(check_dir(&dir.path()), Ok(()));
}

#[test]
fn a_relative_folder_is_a_bad_path() {
    assert_eq!(check_dir("Downloads"), Err(ErrorCode::BadPath));
    assert_eq!(check_dir("./Downloads"), Err(ErrorCode::BadPath));
}

#[test]
fn a_folder_that_walks_up_is_a_bad_path() {
    let dir = TempDir::new();
    let walked = format!("{}\\..", dir.path());

    assert_eq!(check_dir(&walked), Err(ErrorCode::BadPath));
}

#[test]
fn a_missing_folder_is_a_bad_path() {
    let dir = TempDir::new();
    let missing = dir.0.join("not-there").display().to_string();

    assert_eq!(check_dir(&missing), Err(ErrorCode::BadPath));
}

#[test]
fn a_file_instead_of_a_folder_is_a_bad_path() {
    let dir = TempDir::new();
    let file = dir.0.join("a.bin");
    std::fs::write(&file, b"x").expect("written");

    assert_eq!(
        check_dir(&file.display().to_string()),
        Err(ErrorCode::BadPath)
    );
}

#[test]
fn the_write_probe_leaves_nothing_behind() {
    let dir = TempDir::new();

    check_dir(&dir.path()).expect("writable");

    let left: Vec<_> = std::fs::read_dir(&dir.0)
        .expect("readable")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    assert!(left.is_empty(), "probe file left behind: {left:?}");
}

#[test]
fn both_checksum_spellings_of_a_sha256_pass() {
    let bare = "a".repeat(64);
    let upper = "ABCDEF0123456789".repeat(4);

    assert_eq!(check_checksum(&bare), Ok(()));
    assert_eq!(check_checksum(&upper), Ok(()));
    assert_eq!(check_checksum(&format!("sha256:{bare}")), Ok(()));
    assert_eq!(check_checksum(&format!("SHA256:{upper}")), Ok(()));
}

#[test]
fn anything_that_is_not_a_sha256_is_a_bad_checksum() {
    for checksum in [
        "",
        "abc",
        &"a".repeat(63),
        &"a".repeat(65),
        &"g".repeat(64),
        &format!("md5:{}", "a".repeat(32)),
        &format!("sha1:{}", "a".repeat(40)),
        &format!("sha256: {}", "a".repeat(64)),
    ] {
        assert_eq!(
            check_checksum(checksum),
            Err(ErrorCode::BadChecksum),
            "{checksum:?}"
        );
    }
}
