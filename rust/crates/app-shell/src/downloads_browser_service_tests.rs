// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden-vector replay for `BrowserIntegrationService` and extension manifest checks (V10-R5-03).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;

use crate::downloads_browser::FIREFOX_EXTENSION_ID;
use crate::downloads_browser_service::{BrowserIntegrationService, NativeMessagingRegistry};

#[derive(Default)]
struct FakeRegistry {
    values: BTreeMap<String, String>,
}

impl NativeMessagingRegistry for FakeRegistry {
    fn read(&self, key_path: &str) -> Option<String> {
        self.values.get(&key_path.to_ascii_lowercase()).cloned()
    }

    fn write(&mut self, key_path: &str, value: &str) -> Result<(), String> {
        self.values
            .insert(key_path.to_ascii_lowercase(), value.to_owned());
        Ok(())
    }

    fn delete(&mut self, key_path: &str) -> Result<bool, String> {
        Ok(self.values.remove(&key_path.to_ascii_lowercase()).is_some())
    }
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
}

#[test]
fn browser_integration_service_matches_oracle() {
    let golden_path = repo_root()
        .join("contracts")
        .join("golden")
        .join("fpm-dl-ui")
        .join("browser-integration-service.json");
    let array: Value =
        serde_json::from_str(&std::fs::read_to_string(golden_path).expect("read golden"))
            .expect("parse golden");
    let doc = &array[0]["expected"];

    let temp = std::env::temp_dir().join(format!("fpm-bi-rs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);
    std::fs::create_dir_all(&temp).expect("create temp");
    let host_path = temp.join("fpm-nmhost.exe");
    let manifest_folder = temp.join("nmhost");
    let mut registry = FakeRegistry::default();
    let mut service =
        BrowserIntegrationService::new(&mut registry, manifest_folder, host_path.clone());

    let missing_host = service.install("abcdefghijklmnopabcdefghijklmnop");
    assert_eq!(
        missing_host.succeeded,
        doc["missingHost"]["succeeded"].as_bool().unwrap()
    );
    assert_eq!(
        missing_host.message,
        doc["missingHost"]["message"].as_str().unwrap()
    );

    std::fs::write(&host_path, "").expect("create fake host");
    let bad_id = service.install("not-a-valid-id");
    assert_eq!(
        bad_id.succeeded,
        doc["badId"]["succeeded"].as_bool().unwrap()
    );
    assert_eq!(bad_id.message, doc["badId"]["message"].as_str().unwrap());

    let installed = service.install("abcdefghijklmnopabcdefghijklmnop");
    let status = service.read();
    assert_eq!(
        installed.succeeded,
        doc["installed"]["succeeded"].as_bool().unwrap()
    );
    assert_eq!(
        installed.message,
        doc["installed"]["message"].as_str().unwrap()
    );
    assert_eq!(
        status.any_registered(),
        doc["installed"]["anyRegistered"].as_bool().unwrap()
    );
    assert_eq!(
        status.chromium_extension_id.as_deref(),
        doc["installed"]["extensionId"].as_str()
    );
    assert_eq!(
        i64::try_from(status.browsers.len()).unwrap(),
        doc["installed"]["count"].as_i64().unwrap()
    );

    let removed = service.remove();
    assert_eq!(
        removed.succeeded,
        doc["removed"]["succeeded"].as_bool().unwrap()
    );
    assert_eq!(removed.message, doc["removed"]["message"].as_str().unwrap());

    let removed_again = service.remove();
    assert_eq!(
        removed_again.succeeded,
        doc["removedAgain"]["succeeded"].as_bool().unwrap()
    );
    assert_eq!(
        removed_again.message,
        doc["removedAgain"]["message"].as_str().unwrap()
    );

    let _ = std::fs::remove_dir_all(&temp);
}

#[test]
fn extension_manifests_match_native_messaging_contract() {
    let chromium_text =
        std::fs::read_to_string(repo_root().join("extensions/chromium/manifest.json"))
            .expect("chromium manifest");
    let chromium: Value = serde_json::from_str(&chromium_text).expect("parse chromium manifest");
    assert_eq!(chromium["manifest_version"].as_i64(), Some(3));
    assert!(
        chromium["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str() == Some("nativeMessaging"))
    );

    let firefox_text =
        std::fs::read_to_string(repo_root().join("extensions/firefox/manifest.json"))
            .expect("firefox manifest");
    let firefox: Value = serde_json::from_str(&firefox_text).expect("parse firefox manifest");
    assert_eq!(firefox["manifest_version"].as_i64(), Some(3));
    assert_eq!(
        firefox["browser_specific_settings"]["gecko"]["id"].as_str(),
        Some(FIREFOX_EXTENSION_ID)
    );
}
