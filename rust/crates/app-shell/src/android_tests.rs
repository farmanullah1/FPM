// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure Android tab tests (card V10-R4-08).

use fpm_adb::catalog::{self, FpmPackageEntry, FpmPackageListSource, FpmRemovalTier};
use fpm_adb::model::AdbStatusKind;
use fpm_adb::package::{AndroidPackage, PackageState};
use fpm_adb::view;
use fpm_settings::AppSettings;

fn package(id: &str, tier: FpmRemovalTier, state: PackageState) -> AndroidPackage {
    AndroidPackage {
        id: id.to_owned(),
        state,
        is_system: true,
        metadata: Some(FpmPackageEntry {
            id: id.to_owned(),
            description: "Example package".to_owned(),
            tier,
            source: FpmPackageListSource::BuiltIn,
            dependencies: Vec::new(),
            needed_by: Vec::new(),
            labels: Vec::new(),
        }),
    }
}

#[test]
fn package_filters_match_oracle_rules() {
    let safe_enabled = package(
        "com.example.safe",
        FpmRemovalTier::Safe,
        PackageState::Enabled,
    );
    let advanced_disabled = package(
        "com.example.advanced",
        FpmRemovalTier::Advanced,
        PackageState::Disabled,
    );
    assert!(view::matches_filters(
        &safe_enabled,
        "",
        "All",
        "All",
        "All",
        false,
        false
    ));
    assert!(view::matches_filters(
        &safe_enabled,
        "example",
        "BuiltIn",
        "Safe",
        "Enabled",
        false,
        false
    ));
    assert!(!view::matches_filters(
        &safe_enabled,
        "other",
        "All",
        "All",
        "All",
        false,
        false
    ));
    assert!(!view::matches_filters(
        &advanced_disabled,
        "",
        "All",
        "Safe",
        "All",
        false,
        true
    ));
    assert!(view::matches_filters(
        &advanced_disabled,
        "",
        "All",
        "All",
        "All",
        true,
        true
    ));
    assert!(!view::matches_filters(
        &advanced_disabled,
        "",
        "All",
        "All",
        "All",
        true,
        false
    ));
}

#[test]
fn catalog_texts_use_commas_and_short_hash() {
    let loaded = catalog::load_embedded();
    let cat = loaded.catalog.as_ref().expect("embedded catalog");
    let (status, info) = view::catalog_texts(cat);
    assert!(status.starts_with("FPM package list: "));
    assert!(status.ends_with(" package entries ready."));
    assert!(info.contains(" built-in, "));
    assert!(info.contains("SHA-256 "));
    assert_eq!(view::format_count(1234), "1,234");
    assert_eq!(view::format_count(12), "12");
    assert_eq!(view::format_count(1_000_000), "1,000,000");
}

#[test]
fn review_and_status_texts_match_oracle() {
    let safe = package(
        "com.example.safe",
        FpmRemovalTier::Safe,
        PackageState::Enabled,
    );
    assert_eq!(
        view::review_text(&[safe]),
        "1 package(s) selected · 0 protected/Unsafe block(s)."
    );
    assert_eq!(view::review_text(&[]), "Nothing selected.");
    assert_eq!(view::status_name(AdbStatusKind::Missing), "Missing");
    assert_eq!(
        view::adb_status_text(AdbStatusKind::Missing, "not found"),
        "ADB status: Missing — not found"
    );
    assert_eq!(
        view::version_text(),
        "Google platform-tools 35.0.2 · SHA-256 2975a3eac0b1…"
    );
    assert!(view::NO_DOWNLOAD_NOTE.contains("does not download platform-tools"));
}

#[test]
fn settings_keep_android_path_and_safety_fields() {
    let mut settings = AppSettings::default();
    assert_eq!(settings.adb_path, "");
    assert!(!settings.android_safety_acknowledged);
    settings.adb_path = "C:\\platform-tools\\adb.exe".to_owned();
    settings.android_safety_acknowledged = true;
    let value = serde_json::to_value(&settings).expect("serialize settings");
    assert_eq!(value["AdbPath"], "C:\\platform-tools\\adb.exe");
    assert_eq!(value["AndroidSafetyAcknowledged"], true);
    let loaded: AppSettings = serde_json::from_value(value).expect("deserialize settings");
    assert_eq!(loaded.adb_path, settings.adb_path);
    assert!(loaded.android_safety_acknowledged);
}
