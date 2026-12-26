// SPDX-License-Identifier: GPL-3.0-or-later
//! Round-trip, unknown-field, schema-protection and alpha-isolation tests for `fpm-settings`.

use std::fs;

use fpm_settings::{
    AppSettings, BoostTempConsent, CURRENT_SCHEMA_VERSION, LoadNotice, SettingsError,
    SettingsStore, SettingsTarget, ThemeMode, try_upgrade_file,
};
use serde_json::json;
use tempfile::TempDir;

#[test]
fn missing_file_is_first_run_with_defaults() {
    let tmp = TempDir::new().unwrap();
    let store = SettingsStore::new(SettingsTarget::Custom {
        dir: tmp.path().to_path_buf(),
    });

    let loaded = store.load();
    assert!(loaded.is_first_run);
    assert!(loaded.notice.is_none());
    assert!(!loaded.settings.onboarding_completed);
    assert_eq!(loaded.settings.smart_boost_threshold_percent, 75);
    assert_eq!(loaded.settings.schema_version, CURRENT_SCHEMA_VERSION);
}

#[test]
fn legacy_file_is_backed_up_upgraded_and_keeps_unknown_fields() {
    let tmp = TempDir::new().unwrap();
    let store = SettingsStore::new(SettingsTarget::Custom {
        dir: tmp.path().to_path_buf(),
    });
    let raw = r#"{"SmartBoostThresholdPercent":66,"FutureFlag":true,"FutureObj":{"a":1}}"#;
    fs::write(store.settings_path(), raw).unwrap();

    let loaded = store.load();
    assert!(!loaded.is_first_run);
    assert!(loaded.notice.is_none());
    assert_eq!(loaded.settings.smart_boost_threshold_percent, 66);
    assert_eq!(loaded.settings.schema_version, CURRENT_SCHEMA_VERSION);
    assert_eq!(loaded.settings.extra.get("FutureFlag"), Some(&json!(true)));
    assert_eq!(
        loaded.settings.extra.get("FutureObj"),
        Some(&json!({"a": 1}))
    );

    let backup_path = tmp.path().join("settings.json.v0.bak");
    assert_eq!(fs::read_to_string(backup_path).unwrap(), raw);

    let written = fs::read_to_string(store.settings_path()).unwrap();
    assert!(written.contains("\"SchemaVersion\": 1"));
    assert!(written.contains("\"FutureFlag\": true"));
    assert!(written.contains("\"FutureObj\""));
}

#[test]
fn round_trip_keeps_csharp_fields_and_unknown_fields() {
    let tmp = TempDir::new().unwrap();
    let store = SettingsStore::new(SettingsTarget::Custom {
        dir: tmp.path().to_path_buf(),
    });

    let fixture = json!({
        "SchemaVersion": 1,
        "Theme": 2,
        "SmartBoostThresholdPercent": 80,
        "Language": "ur",
        "ReduceMotion": true,
        "AudioGuardEnabled": true,
        "PinnedAiToolIds": ["hash", "json"],
        "UnknownNested": { "enabled": true, "items": [1, 2, 3] }
    });
    fs::write(
        store.settings_path(),
        serde_json::to_string_pretty(&fixture).unwrap(),
    )
    .unwrap();

    let mut loaded = store.load();
    assert!(loaded.notice.is_none());
    assert_eq!(loaded.settings.theme, ThemeMode::Dark);
    assert_eq!(loaded.settings.language, "ur");
    assert!(loaded.settings.reduce_motion);
    assert!(loaded.settings.audio_guard_enabled);

    loaded.settings.smart_boost_threshold_percent = 85;
    store.save(&loaded.settings).unwrap();

    let reloaded = store.load();
    assert_eq!(reloaded.settings.smart_boost_threshold_percent, 85);
    assert_eq!(reloaded.settings.theme, ThemeMode::Dark);
    assert_eq!(reloaded.settings.language, "ur");
    assert_eq!(
        reloaded.settings.extra.get("PinnedAiToolIds"),
        Some(&json!(["hash", "json"]))
    );
    assert_eq!(
        reloaded.settings.extra.get("UnknownNested"),
        Some(&json!({"enabled": true, "items": [1, 2, 3]}))
    );
}

#[test]
fn newer_schema_file_is_never_overwritten_on_load_or_save() {
    const NEWER: &str = r#"{"schemaVersion":99,"SmartBoostThresholdPercent":66}"#;
    let tmp = TempDir::new().unwrap();
    let store = SettingsStore::new(SettingsTarget::Custom {
        dir: tmp.path().to_path_buf(),
    });
    fs::write(store.settings_path(), NEWER).unwrap();

    let loaded = store.load();
    assert_eq!(loaded.settings.smart_boost_threshold_percent, 75);
    assert_eq!(loaded.notice, Some(LoadNotice::NewerSchema { found: 99 }));
    assert_eq!(fs::read_to_string(store.settings_path()).unwrap(), NEWER);

    let err = store.save(&AppSettings::default()).unwrap_err();
    assert!(matches!(
        err,
        SettingsError::NewerSchemaOnDisk { found: 99, .. }
    ));
    assert_eq!(fs::read_to_string(store.settings_path()).unwrap(), NEWER);
}

#[test]
fn corrupt_file_falls_back_to_defaults_and_is_left_untouched() {
    const CORRUPT: &str = "{ this is not json";
    let tmp = TempDir::new().unwrap();
    let store = SettingsStore::new(SettingsTarget::Custom {
        dir: tmp.path().to_path_buf(),
    });
    fs::write(store.settings_path(), CORRUPT).unwrap();

    let loaded = store.load();
    assert_eq!(loaded.settings.smart_boost_threshold_percent, 75);
    assert_eq!(loaded.notice, Some(LoadNotice::CorruptFile));
    assert_eq!(fs::read_to_string(store.settings_path()).unwrap(), CORRUPT);
}

#[test]
fn failed_upgrade_restores_original_bytes_and_keeps_backup() {
    const ORIGINAL: &str = r#"{"value":1}"#;
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("store.json");
    fs::write(&path, ORIGINAL).unwrap();

    let err = try_upgrade_file(&path, 1, |p| {
        fs::write(p, "half-written").unwrap();
        Err("boom".to_owned())
    })
    .unwrap_err();

    assert!(matches!(err, SettingsError::UpgradeFailed { .. }));
    assert_eq!(fs::read_to_string(&path).unwrap(), ORIGINAL);
    assert_eq!(
        fs::read_to_string(tmp.path().join("store.json.v1.bak")).unwrap(),
        ORIGINAL
    );
}

#[test]
fn alpha_writes_only_to_its_own_folder() {
    let local_app_data = TempDir::new().unwrap();
    let stable = SettingsStore::new(SettingsTarget::Stable {
        local_app_data: local_app_data.path().to_path_buf(),
    });
    let legacy = SettingsStore::new(SettingsTarget::Legacy {
        local_app_data: local_app_data.path().to_path_buf(),
    });
    let alpha = SettingsStore::new(SettingsTarget::Alpha {
        local_app_data: local_app_data.path().to_path_buf(),
    });

    assert!(stable.data_dir().ends_with("FPM"));
    assert!(legacy.data_dir().ends_with("FarmanullahPCManager"));
    assert!(alpha.data_dir().ends_with("FPM Alpha"));

    let legacy_raw = r#"{"SchemaVersion":1,"SmartBoostThresholdPercent":61}"#;
    fs::create_dir_all(legacy.data_dir()).unwrap();
    fs::write(legacy.settings_path(), legacy_raw).unwrap();

    let mut alpha_settings = alpha.load().settings;
    alpha_settings.smart_boost_threshold_percent = 88;
    alpha.save(&alpha_settings).unwrap();

    assert!(alpha.settings_path().exists());
    assert!(!stable.settings_path().exists());
    assert_eq!(
        fs::read_to_string(legacy.settings_path()).unwrap(),
        legacy_raw
    );
    assert_eq!(alpha.load().settings.smart_boost_threshold_percent, 88);
}

#[test]
fn boost_temp_consent_matches_the_csharp_numeric_values() {
    let tmp = TempDir::new().unwrap();
    let store = SettingsStore::new(SettingsTarget::Custom {
        dir: tmp.path().to_path_buf(),
    });
    let mut settings = AppSettings::default();
    assert_eq!(settings.boost_temp_consent, BoostTempConsent::Ask);
    settings.boost_temp_consent = BoostTempConsent::SafeOnly;
    store.save(&settings).unwrap();
    assert!(
        fs::read_to_string(store.settings_path())
            .unwrap()
            .contains("\"BoostTempConsent\": 1")
    );
    assert_eq!(
        store.load().settings.boost_temp_consent,
        BoostTempConsent::SafeOnly
    );
    fs::write(
        store.settings_path(),
        r#"{"SchemaVersion":1,"BoostTempConsent":2}"#,
    )
    .unwrap();
    assert_eq!(
        store.load().settings.boost_temp_consent,
        BoostTempConsent::Never
    );
    fs::write(
        store.settings_path(),
        r#"{"SchemaVersion":1,"BoostTempConsent":"SafeOnly"}"#,
    )
    .unwrap();
    assert_eq!(
        store.load().settings.boost_temp_consent,
        BoostTempConsent::SafeOnly
    );
    fs::write(
        store.settings_path(),
        r#"{"SchemaVersion":1,"BoostTempConsent":99}"#,
    )
    .unwrap();
    assert_eq!(
        store.load().settings.boost_temp_consent,
        BoostTempConsent::Ask
    );
}
