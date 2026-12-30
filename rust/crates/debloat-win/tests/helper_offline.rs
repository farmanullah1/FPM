// SPDX-License-Identifier: GPL-3.0-or-later
//! Offline hive and resolver behaviour tests for helper debloat commands (V10-R4-05).
//! Uses in-memory fakes only; never touches the real registry or DISM.

mod common;

use common::*;
use fpm_debloat_win::catalog::load_embedded;
use fpm_debloat_win::helper::{HelperDebloatCommand, HelperDebloatRequest, handle_debloat};
use fpm_debloat_win::helper_registry::{RegData, RegRoot};

#[test]
fn offline_target_loads_and_always_unloads_hive() {
    let hive_file = TempHive::new();
    let catalog = load_embedded().expect("catalog");
    let tweak_id = "win11debloat.DisableStartRecommended";
    let target = offline_target(&hive_file.root.to_string_lossy());
    let mount = target
        .mount_root
        .strip_prefix("HKU\\")
        .expect("mount")
        .to_owned();
    let mut registry = FakeRegistry::default();
    let mut features = FakeFeatures::default();
    let mut hive = FakeHive::default();
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Detect,
        tweak_id,
        &[],
        target.clone(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(outcome.success);
    assert_eq!(outcome.target_user, "Carol");
    assert_eq!(hive.calls.len(), 2);
    assert!(hive.calls[0].starts_with(&format!("load:{mount}:")));
    assert_eq!(hive.calls[1], format!("unload:{mount}"));
    assert!(hive.loaded.is_empty());

    hive.unload_error = Some("busy".to_owned());
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Detect,
        tweak_id,
        &[],
        target.clone(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(!outcome.success);
    assert_eq!(
        outcome.message,
        "The target hive could not be unloaded: busy. The run's journal still records exactly what was changed."
    );
    assert_eq!(outcome.target_user, "");

    hive.unload_error = None;
    hive.loaded.insert(mount.clone());
    let before = hive.calls.len();
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Detect,
        tweak_id,
        &[],
        target,
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(!outcome.success);
    assert!(outcome.message.contains("already loaded"));
    assert_eq!(hive.calls.len(), before);
}

#[test]
fn offline_target_maps_hkcu_to_users_mount() {
    let hive_file = TempHive::new();
    let catalog = load_embedded().expect("catalog");
    let tweak = catalog
        .tweaks
        .iter()
        .find(|t| t.id == "win11debloat.DisableStartRecommended")
        .expect("tweak");
    let target = offline_target(&hive_file.root.to_string_lossy());
    let mount = target
        .mount_root
        .strip_prefix("HKU\\")
        .expect("mount")
        .to_owned();
    let action = &tweak.actions[0];
    let path = action.path().expect("path");
    let name = action.value_name().expect("name");
    let mut registry = FakeRegistry::default();
    registry.seed(
        RegRoot::Users,
        &format!("{mount}\\{path}"),
        name,
        RegData::DWord(1),
    );
    let mut features = FakeFeatures::default();
    let mut hive = FakeHive::default();
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Detect,
        &tweak.id,
        &[],
        target,
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(outcome.success);
    assert_eq!(outcome.detected, Some(true));
    assert_eq!(outcome.target_user, "Carol");
    assert_eq!(outcome.values[0].hive, "HKCU");
}

#[test]
fn unknown_tweak_and_resolver_failure_never_touch_hive() {
    let catalog = load_embedded().expect("catalog");
    let mut registry = FakeRegistry::default();
    let mut features = FakeFeatures::default();
    let mut hive = FakeHive::default();
    let request = HelperDebloatRequest {
        command: HelperDebloatCommand::Detect,
        tweak_id: "missing.id",
        restore: &[],
    };
    let mut log = |_: &str| {};
    let outcome = handle_debloat(
        &catalog,
        &request,
        || panic!("resolver must not run for an unknown tweak"),
        &mut registry,
        &mut features,
        &mut hive,
        &mut log,
    );
    assert_eq!(outcome.message, "Unknown tweak 'missing.id'.");
    assert_eq!(hive.calls, Vec::<String>::new());

    let outcome = handle_debloat(
        &catalog,
        &HelperDebloatRequest {
            command: HelperDebloatCommand::Detect,
            tweak_id: "win11debloat.DisableStartRecommended",
            restore: &[],
        },
        || Err("No local profile matches 'x'. Refresh the profile list and try again.".to_owned()),
        &mut registry,
        &mut features,
        &mut hive,
        &mut log,
    );
    assert_eq!(
        outcome.message,
        "No local profile matches 'x'. Refresh the profile list and try again."
    );
    assert_eq!(outcome.target_user, "");
    assert_eq!(hive.calls, Vec::<String>::new());
}
