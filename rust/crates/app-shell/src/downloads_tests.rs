// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden-vector replay and unit tests for the Downloads page logic (card V10-R5-01).

use std::path::PathBuf;

use serde_json::Value;

use crate::downloads_browser::{
    BrowserFamily, TARGETS, build_chromium_manifest, build_firefox_manifest,
    is_chromium_extension_id, read_chromium_extension_id,
};
use crate::downloads_view::{
    self, DownloadState, FeatureGateStatus, check_request, display_name, format_bytes, fraction,
    parse_discovery, size_text,
};
use fpm_settings::AppSettings;

fn golden_path(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
        .join("fpm-dl-ui")
        .join(file)
}

fn load_golden(file: &str) -> Value {
    let text = std::fs::read_to_string(golden_path(file)).expect("read golden vector");
    let array: Value = serde_json::from_str(&text).expect("parse golden vector");
    array[0]["expected"].clone()
}

fn parse_state(text: &str) -> DownloadState {
    match text {
        "Queued" => DownloadState::Queued,
        "Running" => DownloadState::Running,
        "Paused" => DownloadState::Paused,
        "Done" => DownloadState::Done,
        "Failed" => DownloadState::Failed,
        "Cancelled" => DownloadState::Cancelled,
        _ => DownloadState::Unknown,
    }
}

#[test]
fn downloads_core_golden_matches_oracle() {
    let doc = load_golden("downloads-core.json");

    for row in doc["items"].as_array().expect("items") {
        let url = row["url"].as_str().expect("url");
        let name = row["name"].as_str();
        let state = parse_state(row["state"].as_str().expect("state"));
        let received = row["received"].as_i64().expect("received");
        let total = row["total"].as_i64();

        assert_eq!(
            display_name(name, url),
            row["displayName"].as_str().unwrap()
        );
        let expected_fraction = row["fraction"].as_f64();
        let actual_fraction = fraction(received, total);
        match (expected_fraction, actual_fraction) {
            (Some(e), Some(a)) => assert!((e - a).abs() < 1e-12),
            (None, None) => {}
            _ => {
                panic!("fraction mismatch for {url}: {expected_fraction:?} vs {actual_fraction:?}")
            }
        }
        assert_eq!(
            size_text(state, received, total),
            row["sizeText"].as_str().unwrap()
        );
    }

    for row in doc["byteSamples"].as_array().expect("byteSamples") {
        let bytes = row["bytes"].as_i64().expect("bytes");
        assert_eq!(format_bytes(bytes), row["text"].as_str().unwrap());
    }

    for row in doc["requestCases"].as_array().expect("requestCases") {
        let url = row["url"].as_str();
        let dir = row["dir"].as_str();
        let expected = row["error"].as_str();
        assert_eq!(check_request(url, dir).as_deref(), expected);
    }

    for row in doc["discoveryCases"].as_array().expect("discoveryCases") {
        let text = row["text"].as_str().expect("text");
        let ok = row["ok"].as_bool().expect("ok");
        let parsed = parse_discovery(text);
        assert_eq!(parsed.is_some(), ok, "discovery case: {text}");
        if let Some(entry) = parsed {
            assert_eq!(entry.pipe, row["pipe"].as_str().unwrap());
            assert_eq!(entry.token, row["token"].as_str().unwrap());
            assert_eq!(i64::from(entry.pid), row["pid"].as_i64().unwrap());
            assert_eq!(i64::from(entry.protocol), row["protocol"].as_i64().unwrap());
            assert_eq!(
                entry.speaks_supported_protocol(),
                row["supported"].as_bool().unwrap()
            );
        }
    }

    let gate = &doc["featureGate"];
    assert_eq!(
        downloads_view::FEATURES_DISABLED_MESSAGE,
        gate["disabledMessage"].as_str().unwrap()
    );
    assert_eq!(
        i64::from(downloads_view::FEATURES_DISABLED_EXIT_CODE),
        gate["disabledExitCode"].as_i64().unwrap()
    );
    let defaults = FeatureGateStatus::from_settings(&AppSettings::default());
    assert_eq!(defaults.videos, gate["defaultVideos"].as_bool().unwrap());
    assert_eq!(
        defaults.torrents,
        gate["defaultTorrents"].as_bool().unwrap()
    );
    assert_eq!(
        defaults.local_api,
        gate["defaultLocalApi"].as_bool().unwrap()
    );
    assert_eq!(defaults.mcp, gate["defaultMcp"].as_bool().unwrap());
    assert_eq!(defaults.any_enabled, gate["defaultAny"].as_bool().unwrap());
}

#[test]
fn browser_integration_golden_matches_oracle() {
    let doc = load_golden("browser-integration.json");
    assert_eq!(
        crate::downloads_browser::HOST_NAME,
        doc["hostName"].as_str().unwrap()
    );
    assert_eq!(
        crate::downloads_browser::FIREFOX_EXTENSION_ID,
        doc["firefoxExtensionId"].as_str().unwrap()
    );
    assert_eq!(
        crate::downloads_browser::HOST_EXECUTABLE_NAME,
        doc["hostExecutableName"].as_str().unwrap()
    );

    let targets = doc["targets"].as_array().expect("targets");
    assert_eq!(TARGETS.len(), targets.len());
    for (actual, expected) in TARGETS.iter().zip(targets.iter()) {
        assert_eq!(actual.browser, expected["browser"].as_str().unwrap());
        let expected_family = match expected["family"].as_str().unwrap() {
            "Firefox" => BrowserFamily::Firefox,
            _ => BrowserFamily::Chromium,
        };
        assert_eq!(actual.family, expected_family);
        assert_eq!(
            actual.registry_key_path,
            expected["registryKeyPath"].as_str().unwrap()
        );
    }

    for row in doc["idCases"].as_array().expect("idCases") {
        let id = row["id"].as_str().expect("id");
        assert_eq!(
            is_chromium_extension_id(id),
            row["valid"].as_bool().unwrap()
        );
    }

    let valid_id = "abcdefghijklmnopabcdefghijklmnop";
    let chromium = build_chromium_manifest(r"C:\Program Files\FPM\fpm-nmhost.exe", valid_id)
        .expect("chromium manifest");
    let firefox =
        build_firefox_manifest(r"C:\Program Files\FPM\fpm-nmhost.exe").expect("firefox manifest");

    let expected_chromium: Value =
        serde_json::from_str(doc["chromiumManifest"].as_str().unwrap()).unwrap();
    let actual_chromium: Value = serde_json::from_str(&chromium).unwrap();
    assert_eq!(actual_chromium, expected_chromium);

    let expected_firefox: Value =
        serde_json::from_str(doc["firefoxManifest"].as_str().unwrap()).unwrap();
    let actual_firefox: Value = serde_json::from_str(&firefox).unwrap();
    assert_eq!(actual_firefox, expected_firefox);

    assert_eq!(
        read_chromium_extension_id(&chromium).as_deref(),
        doc["readBackValid"].as_str()
    );
    assert_eq!(
        read_chromium_extension_id(&firefox).as_deref(),
        doc["readBackFirefox"].as_str()
    );
    assert_eq!(
        read_chromium_extension_id("{bad").as_deref(),
        doc["readBackBad"].as_str()
    );
}
