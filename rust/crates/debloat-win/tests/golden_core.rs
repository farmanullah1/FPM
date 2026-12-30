// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays `fpm-debloat-win` core golden vectors exported from the C# oracle (V10-R4-05).

use std::path::{Path, PathBuf};

use fpm_debloat_win::catalog::{
    ALLOWED_HIVES, ALLOWED_VALUE_TYPES, PROTECTED_PACKAGES, load_embedded, validate,
};
use fpm_debloat_win::command_line::{is_debloat_command, parse as parse_cli};
use fpm_debloat_win::model::{
    DebloatAction, DebloatCatalog, DebloatProbe, DebloatTweak, RegistryValueState,
};
use fpm_debloat_win::planner::plan;
use fpm_debloat_win::preset_file::{parse as parse_preset, serialize as serialize_preset};
use fpm_debloat_win::presets::{all as all_presets, select as select_preset};
use fpm_debloat_win::restore_guard::validate as validate_restore;
use fpm_debloat_win::targets::resolve;
use fpm_golden::load_golden_dir;
use serde_json::{Value, json};

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn vector_expected(behaviour: &str) -> Value {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == "fpm-debloat-win" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden behaviour {behaviour}"));
    file.vectors[0].expected.clone()
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("array")
        .iter()
        .map(|item| item.as_str().expect("string").to_owned())
        .collect()
}

fn parse_catalog(value: &Value) -> DebloatCatalog {
    serde_json::from_value(value.clone()).expect("catalog json")
}

#[test]
#[allow(clippy::too_many_lines)]
fn catalog_and_validator_match_oracle() {
    let expected = vector_expected("debloat-catalog");
    let catalog = load_embedded().expect("embedded catalog loads");
    assert_eq!(
        catalog.version,
        expected["version"].as_str().expect("version")
    );
    assert_eq!(catalog.source, expected["source"].as_str().expect("source"));
    assert_eq!(
        catalog.generated_by,
        expected["generatedBy"].as_str().expect("generatedBy")
    );
    assert_eq!(
        catalog
            .categories
            .iter()
            .map(|c| c.name.clone())
            .collect::<Vec<_>>(),
        strings(&expected["categoryNames"])
    );
    assert_eq!(
        catalog
            .tweaks
            .iter()
            .map(|t| t.id.clone())
            .collect::<Vec<_>>(),
        strings(&expected["tweakIds"])
    );
    assert_eq!(
        catalog.tweaks.len(),
        usize::try_from(expected["tweakCount"].as_u64().expect("tweakCount")).expect("usize")
    );
    assert_eq!(
        catalog.apps.len(),
        usize::try_from(expected["appCount"].as_u64().expect("appCount")).expect("usize")
    );
    assert_eq!(
        catalog
            .apps
            .iter()
            .filter(|a| a.selected_by_default)
            .count(),
        usize::try_from(
            expected["appSelectedByDefault"]
                .as_u64()
                .expect("appSelectedByDefault")
        )
        .expect("usize")
    );
    assert_eq!(
        catalog
            .app_presets
            .iter()
            .map(|p| p.name.clone())
            .collect::<Vec<_>>(),
        strings(&expected["appPresetNames"])
    );
    assert_eq!(
        catalog
            .excluded_features
            .iter()
            .map(|f| f.feature_id.clone())
            .collect::<Vec<_>>(),
        strings(&expected["excludedFeatureIds"])
    );
    assert_eq!(
        PROTECTED_PACKAGES.to_vec(),
        strings(&expected["protectedPackages"])
    );
    assert_eq!(ALLOWED_HIVES.to_vec(), strings(&expected["allowedHives"]));
    assert_eq!(
        ALLOWED_VALUE_TYPES.to_vec(),
        strings(&expected["allowedValueTypes"])
    );

    for case in expected["validatorCases"]
        .as_array()
        .expect("validatorCases")
    {
        let name = case["name"].as_str().expect("name");
        let candidate = match name {
            "valid-embedded" => catalog.clone(),
            "tampered-path" => {
                let mut mutated = catalog.clone();
                match &mut mutated.tweaks[0].actions[0] {
                    DebloatAction::RegistrySet { path, .. }
                    | DebloatAction::RegistryDelete { path, .. }
                    | DebloatAction::RegistryKeyDelete { path, .. } => *path = "Run".to_owned(),
                    other => panic!("unexpected first action {other:?}"),
                }
                mutated
            }
            "protected-app" => {
                let mut mutated = catalog.clone();
                mutated.apps[0].id = "Microsoft.SecHealthUI".to_owned();
                mutated
            }
            "duplicate-id" => {
                let mut mutated = catalog.clone();
                let first = &mutated.tweaks[0];
                let delete = DebloatAction::RegistryDelete {
                    hive: "HKCU".to_owned(),
                    path: "Software\\X".to_owned(),
                    name: "Y".to_owned(),
                };
                let duplicate = DebloatTweak {
                    id: first.id.clone(),
                    category: first.category.clone(),
                    title: "Duplicate".to_owned(),
                    risk: "Low".to_owned(),
                    applies_to: "CurrentUser".to_owned(),
                    actions: vec![delete.clone()],
                    revert: vec![delete],
                    detect: vec![DebloatProbe::RegistryAbsent {
                        hive: "HKCU".to_owned(),
                        path: "Software\\X".to_owned(),
                        name: "Y".to_owned(),
                    }],
                    ..DebloatTweak::default()
                };
                mutated.tweaks.push(duplicate);
                mutated
            }
            other => panic!("unexpected validator case {other}"),
        };
        let actual: Vec<String> = validate(&candidate);
        assert_eq!(actual, strings(&case["errors"]), "{name}: validator errors");
    }
}

#[test]
fn planner_matches_oracle() {
    for behaviour in ["debloat-planner-embedded", "debloat-planner-synthetic"] {
        let expected = vector_expected(behaviour);
        for case in expected["cases"].as_array().expect("cases") {
            let name = case["name"].as_str().expect("name");
            let input = &case["input"];
            let catalog = if input["source"].as_str() == Some("embedded") {
                load_embedded().expect("embedded catalog")
            } else {
                parse_catalog(&input["catalog"])
            };
            let tweak_ids = strings(&input["tweakIds"]);
            let result = plan(
                &catalog,
                &tweak_ids,
                input["osBuild"].as_i64().expect("osBuild"),
                input["isWindows11"].as_bool().expect("isWindows11"),
            );
            let expected_result = &case["expected"];
            let expected_items = expected_result["items"].as_array().expect("items");
            assert_eq!(
                result.items.len(),
                expected_items.len(),
                "{name}: item count"
            );
            for (item, expected_item) in result.items.iter().zip(expected_items) {
                assert_eq!(
                    item.tweak.id,
                    expected_item["id"].as_str().expect("id"),
                    "{name}: id"
                );
                assert_eq!(
                    item.status.as_str(),
                    expected_item["status"].as_str().expect("status"),
                    "{name}: status"
                );
                assert_eq!(
                    item.reason,
                    expected_item["reason"].as_str().expect("reason"),
                    "{name}: reason"
                );
            }
            assert_eq!(
                result.runnable().map(|t| t.id.clone()).collect::<Vec<_>>(),
                strings(&expected_result["runnableIds"]),
                "{name}: runnable"
            );
            assert_eq!(
                result.requires_reboot(),
                expected_result["requiresReboot"].as_bool().expect("reboot"),
                "{name}"
            );
            assert_eq!(
                result.requires_explorer_restart(),
                expected_result["requiresExplorerRestart"]
                    .as_bool()
                    .expect("explorer"),
                "{name}"
            );
            assert_eq!(
                result.has_high_risk(),
                expected_result["hasHighRisk"].as_bool().expect("high"),
                "{name}"
            );
        }
    }
}

#[test]
fn presets_and_preset_file_match_oracle() {
    let expected = vector_expected("debloat-presets");
    let catalog = load_embedded().expect("catalog");
    let definitions: Vec<Value> = all_presets()
        .iter()
        .map(|preset| json!({"id": preset.id, "name": preset.name, "description": preset.description}))
        .collect();
    assert_eq!(Value::Array(definitions), expected["definitions"]);
    for selection in expected["selections"].as_array().expect("selections") {
        let id = selection["id"].as_str().expect("id");
        assert_eq!(
            select_preset(&catalog, id),
            strings(&selection["tweakIds"]),
            "{id}"
        );
    }
    let tweaks = vec![
        "win11debloat.HideMusic".to_owned(),
        "win11debloat.DisableStartRecommended".to_owned(),
        "win11debloat.HideMusic".to_owned(),
    ];
    let apps = vec!["Microsoft.549981C3F5F10".to_owned()];
    assert_eq!(
        serialize_preset(&tweaks, &apps),
        expected["serialize"].as_str().expect("serialize")
    );
    for case in expected["parseCases"].as_array().expect("parseCases") {
        let name = case["name"].as_str().expect("name");
        let input = case["input"].as_str().expect("input");
        let outcome = parse_preset(input, &catalog);
        if case["success"].as_bool().expect("success") {
            let parsed = outcome.unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(json!(parsed.tweak_ids), case["tweakIds"], "{name}: tweaks");
            assert_eq!(json!(parsed.app_ids), case["appIds"], "{name}: apps");
            assert_eq!(json!(parsed.warnings), case["warnings"], "{name}: warnings");
        } else {
            let error = outcome.expect_err("expected parse error");
            assert_eq!(json!(error), case["error"], "{name}: error");
        }
    }
}

#[test]
fn restore_guard_and_cli_match_oracle() {
    let expected = vector_expected("debloat-restore-guard");
    for case in expected["restoreGuard"].as_array().expect("restoreGuard") {
        let name = case["name"].as_str().expect("name");
        let tweak: DebloatTweak =
            serde_json::from_value(case["input"]["tweak"].clone()).expect("tweak");
        let state: RegistryValueState =
            serde_json::from_value(case["input"]["state"].clone()).expect("state");
        assert_eq!(
            validate_restore(&tweak, &[state]).as_deref(),
            case["refusal"].as_str(),
            "{name}: refusal"
        );
    }

    let expected = vector_expected("debloat-cli");
    for case in expected["isDebloatCommand"]
        .as_array()
        .expect("isDebloatCommand")
    {
        let args = strings(&case["args"]);
        assert_eq!(
            is_debloat_command(&args),
            case["result"].as_bool().expect("result"),
            "{args:?}"
        );
    }
    for case in expected["commandLine"].as_array().expect("commandLine") {
        let name = case["name"].as_str().expect("name");
        let args = strings(&case["args"]);
        let parsed = parse_cli(&args);
        assert_eq!(
            parsed.success(),
            case["success"].as_bool().expect("success"),
            "{name}"
        );
        assert_eq!(
            parsed.error.as_deref().map(Value::from),
            case["error"].as_str().map(Value::from),
            "{name}: error"
        );
        let actual_options = parsed.options.map(|o| {
            json!({
                "dryRun": o.dry_run,
                "silent": o.silent,
                "acceptRisk": o.accept_risk,
                "preset": o.preset,
                "tweaks": o.tweaks,
                "apps": o.apps,
                "user": o.user,
            })
        });
        assert_eq!(
            actual_options.unwrap_or(Value::Null),
            case["options"],
            "{name}: options"
        );
    }
}

#[test]
fn targets_match_oracle() {
    let expected = vector_expected("debloat-targets");
    let profiles: Vec<fpm_debloat_win::model::DebloatUserProfile> =
        serde_json::from_value(expected["profiles"].clone()).expect("profiles");
    for case in expected["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let input = &case["input"];
        let result = resolve(
            input["token"].as_str(),
            &profiles,
            input["currentSid"].as_str().expect("currentSid"),
            input["osBuild"].as_i64().expect("osBuild"),
            input["defaultHiveFile"].as_str(),
        );
        assert_eq!(
            result.target.is_some(),
            case["success"].as_bool().expect("success"),
            "{name}"
        );
        assert_eq!(
            result.message,
            case["message"].as_str().expect("message"),
            "{name}: message"
        );
        let actual_target = result.target.map(|target| {
            json!({
                "token": target.token,
                "kind": target.kind.as_str(),
                "displayName": target.display_name,
                "mountRoot": target.mount_root,
                "needsLoad": target.needs_load,
                "hiveFile": target.hive_file,
                "warning": target.warning,
            })
        });
        assert_eq!(
            actual_target.unwrap_or(Value::Null),
            case["target"],
            "{name}: target"
        );
    }
}
