// SPDX-License-Identifier: GPL-3.0-or-later
//! The contract's own rules, checked as wire text rather than as Rust values: a property name or a
//! missing field is exactly the kind of thing that breaks between two languages.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use fpm_dl_ipc::{
    ClientMessage, Discovery, DownloadItem, DownloadKind, DownloadState, ErrorCode,
    PROTOCOL_VERSION, ProtocolError, ServerMessage, parse_client, parse_server, to_line,
};

static NEXT_DIR: AtomicU32 = AtomicU32::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fpm-ipc-{}-{}",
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

fn line_of(message: &impl serde::Serialize) -> String {
    to_line(message)
}

#[test]
fn init_is_exactly_the_contract_line() {
    let message = ClientMessage::Init {
        protocol: PROTOCOL_VERSION,
        token: "abc".to_owned(),
    };

    assert_eq!(
        line_of(&message),
        "{\"type\":\"init\",\"protocol\":1,\"token\":\"abc\"}\n"
    );
}

#[test]
fn hello_is_exactly_the_contract_line() {
    let message = ServerMessage::Hello {
        protocol: PROTOCOL_VERSION,
        version: "0.1.0".to_owned(),
    };

    assert_eq!(
        line_of(&message),
        "{\"type\":\"hello\",\"protocol\":1,\"version\":\"0.1.0\"}\n"
    );
}

#[test]
fn add_omits_the_optional_fields_it_was_not_given() {
    let message = ClientMessage::Add {
        url: "https://example.invalid/a.bin".to_owned(),
        dir: "C:\\Downloads".to_owned(),
        name: None,
        checksum: None,
        kind: DownloadKind::Http,
        connections: None,
    };

    assert_eq!(
        line_of(&message),
        "{\"type\":\"add\",\"url\":\"https://example.invalid/a.bin\",\"dir\":\"C:\\\\Downloads\",\"kind\":\"http\"}\n"
    );
}

#[test]
fn add_carries_every_field_the_client_set() {
    let message = ClientMessage::Add {
        url: "magnet:?xt=urn:btih:0".to_owned(),
        dir: "C:\\Downloads".to_owned(),
        name: Some("fpm.torrent".to_owned()),
        checksum: Some("sha256:00ff".to_owned()),
        kind: DownloadKind::Torrent,
        connections: Some(8),
    };
    let text = line_of(&message);

    assert!(text.contains("\"name\":\"fpm.torrent\""), "{text}");
    assert!(text.contains("\"checksum\":\"sha256:00ff\""), "{text}");
    assert!(text.contains("\"connections\":8"), "{text}");
    assert!(text.contains("\"kind\":\"torrent\""), "{text}");
}

#[test]
fn limits_use_the_contract_property_names() {
    let message = ClientMessage::Limits {
        max_connections: Some(4),
        max_bytes_per_second: Some(1_048_576),
    };

    let text = line_of(&message);

    assert_eq!(
        text,
        "{\"type\":\"limits\",\"maxConnections\":4,\"maxBytesPerSecond\":1048576}\n"
    );
}

#[test]
fn progress_leaves_total_out_when_the_server_sent_no_length() {
    let message = ServerMessage::Progress {
        id: "d1".to_owned(),
        received: 10,
        total: None,
        bytes_per_second: 5,
        connections: 1,
        state: DownloadState::Running,
    };
    let text = line_of(&message);

    assert!(
        !text.contains("total"),
        "size unknown must not be sent as 0: {text}"
    );
    assert!(text.contains("\"bytesPerSecond\":5"), "{text}");
}

#[test]
fn progress_round_trips_through_the_parser() {
    let message = ServerMessage::Progress {
        id: "d1".to_owned(),
        received: 10,
        total: Some(100),
        bytes_per_second: 5,
        connections: 2,
        state: DownloadState::Running,
    };

    assert_eq!(parse_server(&line_of(&message)), Ok(message));
}

#[test]
fn an_unknown_property_is_ignored() {
    let client = "{\"type\":\"list\",\"fromFuture\":true}";

    assert_eq!(parse_client(client), Ok(ClientMessage::List));
}

#[test]
fn an_unknown_type_is_reported_as_unknown_type_not_as_bad_json() {
    assert_eq!(
        parse_client("{\"type\":\"rewind\"}"),
        Err(ProtocolError::UnknownType)
    );
    assert_eq!(
        parse_client("{\"type\":\"rewind\"}").map_err(ProtocolError::code),
        Err(ErrorCode::UnknownType)
    );
    assert_eq!(
        parse_server("{\"type\":\"rewind\"}"),
        Err(ProtocolError::UnknownType)
    );
}

#[test]
fn a_line_that_is_not_a_typed_object_is_bad_json() {
    for line in ["", "not json", "[]", "{\"protocol\":1}", "{\"type\":7}"] {
        assert_eq!(parse_client(line), Err(ProtocolError::BadJson), "{line}");
        assert_eq!(parse_server(line), Err(ProtocolError::BadJson), "{line}");
    }
}

#[test]
fn a_known_type_with_the_wrong_shape_is_bad_json() {
    assert_eq!(
        parse_client("{\"type\":\"pause\"}"),
        Err(ProtocolError::BadJson)
    );
    assert_eq!(
        parse_client("{\"type\":\"pause\",\"id\":3}"),
        Err(ProtocolError::BadJson)
    );
}

#[test]
fn every_error_code_is_kebab_case_and_distinct() {
    let codes = [
        ErrorCode::BadJson,
        ErrorCode::UnknownType,
        ErrorCode::Unauthorized,
        ErrorCode::Protocol,
        ErrorCode::BadPath,
        ErrorCode::BadUrl,
        ErrorCode::BadChecksum,
        ErrorCode::Duplicate,
        ErrorCode::NotFound,
        ErrorCode::DiskFull,
        ErrorCode::Network,
        ErrorCode::Cancelled,
        ErrorCode::Internal,
    ];
    let mut words = Vec::new();

    for code in codes {
        let word = to_line(&code).trim_end().to_owned();
        assert!(word.starts_with('"') && word.ends_with('"'), "{word}");
        assert!(
            word.trim_matches('"')
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '-'),
            "{word}"
        );
        words.push(word);
    }

    let total = words.len();
    words.sort();
    words.dedup();
    assert_eq!(words.len(), total, "codes must be distinct");
    assert_eq!(total, 13, "the contract's closed list has 13 codes");
}

#[test]
fn list_reports_items_with_the_contract_property_names() {
    let message = ServerMessage::Items {
        items: vec![DownloadItem {
            id: "d1".to_owned(),
            url: "https://example.invalid/a.bin".to_owned(),
            dir: "C:\\Downloads".to_owned(),
            name: None,
            kind: DownloadKind::Http,
            state: DownloadState::Queued,
            received: 0,
            total: Some(2048),
        }],
    };
    let text = line_of(&message);

    assert!(text.contains("\"type\":\"items\""), "{text}");
    assert!(text.contains("\"state\":\"queued\""), "{text}");
    assert!(text.contains("\"total\":2048"), "{text}");
    assert!(
        !text.contains("\"name\""),
        "an unknown name is omitted: {text}"
    );
}

#[test]
fn the_discovery_file_round_trips_and_leaves_no_temporary_behind() {
    let dir = TempDir::new();
    let path = dir.join("ipc.json");
    let discovery = Discovery::new(r"\\.\pipe\fpm-downloads-abc", "tok", 4321);

    discovery.write_to(&path).expect("written");
    let read = Discovery::read_from(&path).expect("read back");

    assert_eq!(read, discovery);
    assert_eq!(read.pid, 4321);
    assert_eq!(read.protocol, PROTOCOL_VERSION);
    assert!(!dir.join("ipc.json.tmp").exists(), "no temporary file left");
}

#[test]
fn a_second_write_replaces_the_first() {
    let dir = TempDir::new();
    let path = dir.join("ipc.json");

    Discovery::new("pipe-1", "one", 1)
        .write_to(&path)
        .expect("first");
    Discovery::new("pipe-2", "two", 2)
        .write_to(&path)
        .expect("second");

    let read = Discovery::read_from(&path).expect("read back");
    assert_eq!(read.pipe, "pipe-2");
    assert_eq!(read.token, "two");
}

#[test]
fn an_engine_from_a_newer_fpm_is_spotted_instead_of_retried() {
    let dir = TempDir::new();
    let path = dir.join("ipc.json");
    std::fs::write(
        &path,
        format!(
            "{{\"pipe\":\"p\",\"token\":\"t\",\"pid\":9,\"protocol\":{}}}",
            PROTOCOL_VERSION + 1
        ),
    )
    .expect("written");

    let read = Discovery::read_from(&path).expect("read back");

    assert!(!read.speaks_our_protocol());
}

#[test]
fn a_malformed_discovery_file_is_reported_as_invalid_data() {
    let dir = TempDir::new();
    let path = dir.join("ipc.json");
    std::fs::write(&path, "{\"pipe\":\"p\"}").expect("written");

    let error = Discovery::read_from(&path).expect_err("missing fields");

    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
}

#[test]
fn only_the_published_token_is_accepted() {
    let discovery = Discovery::new("pipe", "0123456789abcdef", 1);

    assert!(discovery.accepts_token("0123456789abcdef"));
    assert!(!discovery.accepts_token("0123456789abcdee"));
    assert!(!discovery.accepts_token("0123456789abcde"));
    assert!(!discovery.accepts_token(""));
}

#[test]
fn removing_a_missing_file_is_not_an_error() {
    let dir = TempDir::new();

    assert!(Discovery::remove(&dir.join("ipc.json")).is_ok());
}

#[test]
fn removing_the_file_deletes_it() {
    let dir = TempDir::new();
    let path: PathBuf = dir.join("ipc.json");
    Discovery::new("pipe", "tok", 1)
        .write_to(&path)
        .expect("written");

    assert!(Discovery::remove(&path).is_ok());
    assert!(!Path::new(&path).exists());
}
