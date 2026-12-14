// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden contract tests shared with `app/tests/PCManager.Tests`.
//!
//! Runtime parsing in `fpm_dl_ipc` ignores unknown properties as `docs/dev/DOWNLOADS_IPC.md`
//! specifies, so the golden tests here use strict `#[serde(deny_unknown_fields)]` mirror types
//! to ensure any field rename, addition, or removal in `contracts/v1/` fails both Rust and C#.

use std::fs;
use std::path::{Path, PathBuf};

use fpm_dl_ipc::{
    ClientMessage, Discovery, DownloadItem, DownloadKind, DownloadState, ErrorCode,
    PROTOCOL_VERSION, ServerMessage, parse_client, parse_server,
};
use serde::Deserialize;

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum StrictClientMessage {
    Init {
        protocol: u32,
        token: String,
    },
    Add {
        url: String,
        dir: String,
        name: Option<String>,
        checksum: Option<String>,
        kind: DownloadKind,
        connections: Option<u32>,
    },
    Pause {
        id: String,
    },
    Resume {
        id: String,
    },
    Cancel {
        id: String,
    },
    List,
    Limits {
        max_connections: Option<u32>,
        max_bytes_per_second: Option<u64>,
    },
    Shutdown,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StrictDownloadItem {
    id: String,
    url: String,
    dir: String,
    name: Option<String>,
    kind: DownloadKind,
    state: DownloadState,
    received: u64,
    total: Option<u64>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum StrictServerMessage {
    Hello {
        protocol: u32,
        version: String,
    },
    Ready {
        protocol: u32,
    },
    Added {
        id: String,
    },
    Items {
        items: Vec<StrictDownloadItem>,
    },
    State {
        id: String,
        state: DownloadState,
    },
    Limits {
        max_connections: u32,
        max_bytes_per_second: u64,
    },
    Progress {
        id: String,
        received: u64,
        total: Option<u64>,
        bytes_per_second: u64,
        connections: u32,
        state: DownloadState,
    },
    Completed {
        id: String,
        path: String,
        bytes: u64,
        sha256: String,
    },
    Failed {
        id: String,
        code: ErrorCode,
        message: String,
    },
    Error {
        code: ErrorCode,
        message: String,
    },
    Bye,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StrictDiscovery {
    pipe: String,
    token: String,
    pid: u32,
    protocol: u32,
}

fn contracts_v1_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("v1")
}

fn read_golden_files(subdir: &str) -> Vec<(String, String)> {
    let dir = contracts_v1_dir().join(subdir);
    let mut entries: Vec<_> = fs::read_dir(&dir)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", dir.display()))
        .map(|entry| entry.expect("dir entry").path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
        .collect();
    entries.sort();

    entries
        .into_iter()
        .map(|path| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .expect("utf-8 filename")
                .to_owned();
            let raw = fs::read_to_string(&path)
                .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
            (name, raw)
        })
        .collect()
}

#[test]
fn all_client_golden_files_match_strict_and_runtime_schema() {
    let files = read_golden_files("client");
    assert_eq!(
        files.len(),
        8,
        "expected all 8 client commands in contracts/v1/client"
    );

    for (name, raw) in files {
        let strict: StrictClientMessage = serde_json::from_str(&raw)
            .unwrap_or_else(|err| panic!("strict parse failed for {name}: {err}"));
        let parsed: ClientMessage = parse_client(raw.trim())
            .unwrap_or_else(|err| panic!("runtime parse failed for {name}: {err:?}"));

        match (strict, parsed) {
            (
                StrictClientMessage::Init { protocol, .. },
                ClientMessage::Init { protocol: p2, .. },
            ) => {
                assert_eq!(protocol, PROTOCOL_VERSION);
                assert_eq!(p2, PROTOCOL_VERSION);
            }
            (StrictClientMessage::Add { .. }, ClientMessage::Add { .. })
            | (StrictClientMessage::Pause { .. }, ClientMessage::Pause { .. })
            | (StrictClientMessage::Resume { .. }, ClientMessage::Resume { .. })
            | (StrictClientMessage::Cancel { .. }, ClientMessage::Cancel { .. })
            | (StrictClientMessage::List, ClientMessage::List)
            | (StrictClientMessage::Limits { .. }, ClientMessage::Limits { .. })
            | (StrictClientMessage::Shutdown, ClientMessage::Shutdown) => {}
            _ => panic!("strict and runtime variants diverged for {name}"),
        }
    }
}

#[test]
fn all_server_golden_files_match_strict_and_runtime_schema() {
    let files = read_golden_files("server");
    assert_eq!(
        files.len(),
        11,
        "expected all 11 server messages in contracts/v1/server"
    );

    for (name, raw) in files {
        let strict: StrictServerMessage = serde_json::from_str(&raw)
            .unwrap_or_else(|err| panic!("strict parse failed for {name}: {err}"));
        let parsed: ServerMessage = parse_server(raw.trim())
            .unwrap_or_else(|err| panic!("runtime parse failed for {name}: {err:?}"));

        match (strict, parsed) {
            (
                StrictServerMessage::Hello { protocol, .. },
                ServerMessage::Hello { protocol: p2, .. },
            )
            | (StrictServerMessage::Ready { protocol }, ServerMessage::Ready { protocol: p2 }) => {
                assert_eq!(protocol, PROTOCOL_VERSION);
                assert_eq!(p2, PROTOCOL_VERSION);
            }
            (
                StrictServerMessage::Items {
                    items: strict_items,
                },
                ServerMessage::Items {
                    items: parsed_items,
                },
            ) => {
                assert_eq!(strict_items.len(), parsed_items.len());
                for (s, p) in strict_items.iter().zip(parsed_items.iter()) {
                    let _: &DownloadItem = p;
                    assert_eq!(s.id, p.id);
                    assert_eq!(s.total, p.total);
                }
            }
            (StrictServerMessage::Added { .. }, ServerMessage::Added { .. })
            | (StrictServerMessage::State { .. }, ServerMessage::State { .. })
            | (StrictServerMessage::Limits { .. }, ServerMessage::Limits { .. })
            | (StrictServerMessage::Progress { .. }, ServerMessage::Progress { .. })
            | (StrictServerMessage::Completed { .. }, ServerMessage::Completed { .. })
            | (StrictServerMessage::Failed { .. }, ServerMessage::Failed { .. })
            | (StrictServerMessage::Error { .. }, ServerMessage::Error { .. })
            | (StrictServerMessage::Bye, ServerMessage::Bye) => {}
            _ => panic!("strict and runtime variants diverged for {name}"),
        }
    }
}

#[test]
fn discovery_golden_file_matches_strict_and_runtime_schema() {
    let files = read_golden_files("discovery");
    assert_eq!(files.len(), 1);
    let (name, raw) = &files[0];

    let strict: StrictDiscovery = serde_json::from_str(raw)
        .unwrap_or_else(|err| panic!("strict parse failed for {name}: {err}"));
    let parsed: Discovery = serde_json::from_str(raw)
        .unwrap_or_else(|err| panic!("runtime parse failed for {name}: {err}"));

    assert_eq!(strict.protocol, PROTOCOL_VERSION);
    assert_eq!(parsed.protocol, PROTOCOL_VERSION);
    assert_eq!(strict.pipe, parsed.pipe);
    assert_eq!(strict.pid, parsed.pid);
}

#[test]
fn strict_contract_rejects_unknown_or_renamed_fields() {
    let mutated_client = r#"{"type":"pause","downloadId":"dl-001"}"#;
    assert!(serde_json::from_str::<StrictClientMessage>(mutated_client).is_err());

    let mutated_server = r#"{"type":"ready","protocol":1,"unexpectedField":true}"#;
    assert!(serde_json::from_str::<StrictServerMessage>(mutated_server).is_err());

    let mutated_discovery =
        r#"{"pipe":"\\\\.\\pipe\\x","token":"t","pid":1,"protocol":1,"extra":1}"#;
    assert!(serde_json::from_str::<StrictDiscovery>(mutated_discovery).is_err());
}
