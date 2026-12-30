// SPDX-License-Identifier: GPL-3.0-or-later
//! Behaviour tests for the catalog-scoped helper debloat commands (V10-R4-05).
//! Uses in-memory fakes only; never touches the real registry or DISM.

mod common;

use common::*;
use fpm_debloat_win::catalog::load_embedded;
use fpm_debloat_win::helper::{HelperDebloatCommand, MAX_RESTORE_ENTRIES};
use fpm_debloat_win::helper_registry::{RegData, RegRoot};
use fpm_debloat_win::model::{DebloatAction, RegistryValueState};
use serde_json::json;

#[test]
fn detect_and_apply_registry_tweak_match_helper_contract() {
    let catalog = load_embedded().expect("catalog");
    let tweak = catalog
        .tweaks
        .iter()
        .find(|t| t.id == "win11debloat.DisableStartRecommended")
        .expect("tweak");
    let action = &tweak.actions[0];
    let path = action.path().expect("path");
    let name = action.value_name().expect("name");
    let mut registry = FakeRegistry::default();
    let mut features = FakeFeatures::default();
    let mut hive = FakeHive::default();

    let outcome = call(
        &catalog,
        HelperDebloatCommand::Detect,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(outcome.success);
    assert_eq!(outcome.detected, Some(false));
    assert_eq!(outcome.message, "Not applied.");
    assert_eq!(outcome.target_user, "This account");
    assert_eq!(outcome.values.len(), 1);
    assert!(!outcome.values[0].existed);

    let outcome = call(
        &catalog,
        HelperDebloatCommand::Apply,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(outcome.success);
    assert_eq!(outcome.message, format!("Applied '{}'.", tweak.title));
    assert_eq!(outcome.target_user, "This account");
    assert_eq!(
        registry.get(RegRoot::CurrentUser, path, name),
        Some(RegData::DWord(1))
    );

    let outcome = call(
        &catalog,
        HelperDebloatCommand::Detect,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert_eq!(outcome.detected, Some(true));
    assert_eq!(outcome.message, "Already applied.");
}

#[test]
fn apply_failure_rolls_back_partial_changes() {
    let catalog = load_embedded().expect("catalog");
    let tweak = catalog
        .tweaks
        .iter()
        .find(|t| {
            t.actions.len() >= 2
                && t.actions.iter().all(|action| {
                    matches!(action, DebloatAction::RegistrySet { hive, .. } if hive == "HKCU")
                })
        })
        .expect("tweak with two HKCU sets");
    let first = match &tweak.actions[0] {
        DebloatAction::RegistrySet {
            path,
            name,
            value_type,
            value,
            ..
        } => (
            path.clone(),
            name.clone(),
            RegData::from_parts(value_type, Some(value)).expect("first data"),
        ),
        other => panic!("unexpected first action {other:?}"),
    };
    let mut registry = FakeRegistry::default();
    registry.seed(RegRoot::CurrentUser, &first.0, &first.1, RegData::DWord(77));
    registry.fail_on_write_call = Some(2);
    let mut features = FakeFeatures::default();
    let mut hive = FakeHive::default();
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Apply,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(!outcome.success);
    assert!(outcome.rolled_back);
    assert_eq!(
        outcome.message,
        format!("'{}' failed: write denied", tweak.title)
    );
    assert_eq!(
        registry.get(RegRoot::CurrentUser, &first.0, &first.1),
        Some(RegData::DWord(77)),
        "partial change is restored"
    );
}

#[test]
fn unsupported_action_is_refused_before_capture() {
    let catalog = load_embedded().expect("catalog");
    let tweak = catalog
        .tweaks
        .iter()
        .find(|t| {
            t.actions
                .iter()
                .any(|action| matches!(action, DebloatAction::RegistryKeyDelete { .. }))
        })
        .expect("key-delete tweak");
    let mut registry = FakeRegistry::default();
    let mut features = FakeFeatures::default();
    let mut hive = FakeHive::default();
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Apply,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(!outcome.success);
    assert_eq!(
        outcome.message,
        "This tweak's action type is not supported by the registry executor."
    );
    assert_eq!(outcome.target_user, "This account");
}

#[test]
fn revert_restores_guard_validated_state() {
    let catalog = load_embedded().expect("catalog");
    let tweak = catalog
        .tweaks
        .iter()
        .find(|t| t.id == "win11debloat.DisableStartRecommended")
        .expect("tweak");
    let action = &tweak.actions[0];
    let path = action.path().expect("path").to_owned();
    let name = action.value_name().expect("name").to_owned();
    let mut registry = FakeRegistry::default();
    registry.seed(RegRoot::CurrentUser, &path, &name, RegData::DWord(1));
    let restore = vec![RegistryValueState {
        hive: "HKCU".to_owned(),
        path: path.clone(),
        name: name.clone(),
        existed: true,
        value_type: "DWord".to_owned(),
        value: Some(json!(0)),
    }];
    let mut features = FakeFeatures::default();
    let mut hive = FakeHive::default();
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Revert,
        &tweak.id,
        &restore,
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(outcome.success);
    assert_eq!(
        outcome.message,
        format!("Restored '{}' to its previous state.", tweak.title)
    );
    assert_eq!(
        registry.get(RegRoot::CurrentUser, &path, &name),
        Some(RegData::DWord(0))
    );

    let foreign = vec![RegistryValueState {
        hive: "HKCU".to_owned(),
        path: path.clone(),
        name: "Other".to_owned(),
        existed: true,
        value_type: "DWord".to_owned(),
        value: Some(json!(0)),
    }];
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Revert,
        &tweak.id,
        &foreign,
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(!outcome.success);
    assert_eq!(
        outcome.message,
        format!("Restore value 'Other' is not a target of '{}'.", tweak.id)
    );
    let too_many = vec![foreign[0].clone(); MAX_RESTORE_ENTRIES + 1];
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Revert,
        &tweak.id,
        &too_many,
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert_eq!(
        outcome.message,
        "The restore state is larger than the allowed limit."
    );
}

#[test]
fn revert_without_restore_applies_reference_undo_actions() {
    let catalog = load_embedded().expect("catalog");
    let tweak = catalog
        .tweaks
        .iter()
        .find(|t| t.id == "win11debloat.DisableStartRecommended")
        .expect("tweak");
    let action = &tweak.actions[0];
    let path = action.path().expect("path").to_owned();
    let name = action.value_name().expect("name").to_owned();
    let mut registry = FakeRegistry::default();
    registry.seed(RegRoot::CurrentUser, &path, &name, RegData::DWord(1));
    let mut features = FakeFeatures::default();
    let mut hive = FakeHive::default();
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Revert,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(outcome.success);
    assert_eq!(
        outcome.message,
        format!("Applied the reference undo for '{}'.", tweak.title)
    );
    assert_eq!(
        registry.get(RegRoot::CurrentUser, &path, &name),
        Some(RegData::DWord(0))
    );
}

#[test]
fn optional_feature_detect_apply_and_reference_revert() {
    let catalog = load_embedded().expect("catalog");
    let tweak = catalog
        .tweaks
        .iter()
        .find(|t| t.id == "win11debloat.EnableWindowsSandbox")
        .expect("sandbox tweak");
    let mut registry = FakeRegistry::default();
    let mut features = FakeFeatures::default();
    let mut hive = FakeHive::default();
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Detect,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert_eq!(outcome.detected, Some(false));
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Apply,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(outcome.success);
    assert_eq!(outcome.values, Vec::<RegistryValueState>::new());
    assert_eq!(
        features.set_calls,
        vec![("Containers-DisposableClientVM".to_owned(), true)]
    );
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Detect,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert_eq!(outcome.detected, Some(true));
    let outcome = call(
        &catalog,
        HelperDebloatCommand::Revert,
        &tweak.id,
        &[],
        current_target(),
        &mut registry,
        &mut features,
        &mut hive,
    );
    assert!(outcome.success);
    assert_eq!(
        features
            .enabled
            .get("Containers-DisposableClientVM")
            .copied(),
        Some(false)
    );
}
