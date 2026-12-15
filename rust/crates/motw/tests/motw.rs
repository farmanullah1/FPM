// SPDX-License-Identifier: GPL-3.0-or-later
//! The mark is checked against the two things that matter on a real PC: Explorer must see it, and
//! the downloaded file must be byte-for-byte what the transfer wrote.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use fpm_dl_motw::{HostUrlError, ZONE_INTERNET, ZoneTransfer, mark, read_mark};

static NEXT_DIR: AtomicU32 = AtomicU32::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fpm-motw-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&directory).expect("temp dir");
        Self(directory)
    }

    fn file(&self, name: &str, body: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, body).expect("written");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stream_of(path: &Path) -> String {
    format!("{}:Zone.Identifier", path.display())
}

#[test]
fn a_marked_file_reads_back_as_zone_internet() {
    let dir = TempDir::new();
    let path = dir.file("setup.exe", b"MZ");
    let transfer = ZoneTransfer::internet("https://example.invalid/setup.exe").expect("valid");

    mark(&path, &transfer).expect("marked");
    let read = read_mark(&path).expect("readable").expect("present");

    assert_eq!(read, transfer);
    assert_eq!(read.zone_id, ZONE_INTERNET);
    assert_eq!(
        read.host_url.as_deref(),
        Some("https://example.invalid/setup.exe")
    );
}

#[test]
fn the_stream_is_what_explorer_expects() {
    let dir = TempDir::new();
    let path = dir.file("a.bin", b"x");
    let transfer = ZoneTransfer::internet("https://example.invalid/a.bin").expect("valid");

    mark(&path, &transfer).expect("marked");

    let text = std::fs::read_to_string(stream_of(&path)).expect("stream exists");
    assert_eq!(
        text,
        "[ZoneTransfer]\r\nZoneId=3\r\nHostUrl=https://example.invalid/a.bin\r\n"
    );
}

#[test]
fn the_downloaded_bytes_are_untouched() {
    let dir = TempDir::new();
    let body = b"the file's own bytes, and its hash, must not move";
    let path = dir.file("payload.bin", body);

    mark(
        &path,
        &ZoneTransfer::internet("magnet:?xt=urn:btih:0").expect("valid"),
    )
    .expect("marked");

    assert_eq!(std::fs::read(&path).expect("read"), body);
    assert!(
        Path::new(&stream_of(&path)).exists(),
        "the mark is a second stream"
    );
}

#[test]
fn a_file_nobody_marked_reports_no_mark() {
    let dir = TempDir::new();
    let path = dir.file("plain.bin", b"x");

    assert_eq!(read_mark(&path).expect("readable"), None);
}

#[test]
fn a_magnet_and_a_plain_http_url_are_both_accepted() {
    assert!(ZoneTransfer::internet("magnet:?xt=urn:btih:abc").is_ok());
    assert!(ZoneTransfer::internet("http://example.invalid/x").is_ok());
}

#[test]
fn a_scheme_outside_the_allow_list_is_refused() {
    for url in [
        "file:///C:/Windows/System32/calc.exe",
        "ftp://example.invalid/x",
        "javascript:alert(1)",
        "data:text/html,hi",
        "//example.invalid/x",
    ] {
        assert_eq!(
            ZoneTransfer::internet(url),
            Err(HostUrlError::Scheme),
            "{url}"
        );
    }
}

#[test]
fn a_url_that_would_forge_a_line_is_refused() {
    for url in [
        "https://example.invalid/a\r\nZoneId=0",
        "https://example.invalid/a\nZoneId=0",
        "https://example.invalid/\u{0}",
        "",
    ] {
        assert_eq!(
            ZoneTransfer::internet(url),
            Err(HostUrlError::Unusable),
            "{url:?}"
        );
    }
}

#[test]
fn an_over_long_url_is_refused_rather_than_truncated() {
    let url = format!("https://example.invalid/{}", "a".repeat(4096));

    assert_eq!(ZoneTransfer::internet(&url), Err(HostUrlError::Unusable));
}

#[test]
fn the_render_omits_a_host_url_it_does_not_have() {
    let transfer = ZoneTransfer {
        zone_id: ZONE_INTERNET,
        host_url: None,
    };

    assert_eq!(transfer.render(), "[ZoneTransfer]\r\nZoneId=3\r\n");
}

#[test]
fn parsing_tolerates_the_properties_other_tools_add() {
    let text = "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://example.invalid/\r\nHostUrl=https://example.invalid/a.bin\r\n";

    let transfer = ZoneTransfer::parse(text).expect("readable");

    assert_eq!(transfer.zone_id, ZONE_INTERNET);
    assert_eq!(
        transfer.host_url.as_deref(),
        Some("https://example.invalid/a.bin")
    );
}

#[test]
fn a_stream_without_a_numeric_zone_is_invalid_data() {
    for text in [
        "[ZoneTransfer]\r\n",
        "[ZoneTransfer]\r\nZoneId=internet\r\n",
    ] {
        let error = ZoneTransfer::parse(text).expect_err("must be refused");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{text:?}");
    }
}

#[test]
fn a_relative_path_is_refused() {
    let transfer = ZoneTransfer::internet("https://example.invalid/a").expect("valid");

    let error = mark(Path::new("a.bin"), &transfer).expect_err("refused");

    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn a_path_that_walks_up_is_refused() {
    let transfer = ZoneTransfer::internet("https://example.invalid/a").expect("valid");
    let path = std::env::temp_dir().join("..").join("a.bin");

    let error = mark(&path, &transfer).expect_err("refused");

    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn marking_a_file_that_does_not_exist_says_so() {
    let dir = TempDir::new();
    let transfer = ZoneTransfer::internet("https://example.invalid/a").expect("valid");

    let error = mark(&dir.0.join("missing.bin"), &transfer).expect_err("refused");

    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}
