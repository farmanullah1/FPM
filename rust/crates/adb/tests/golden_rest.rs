// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the V10-R4-07 package and catalog golden vectors.

use std::path::Path;

use fpm_adb::catalog::{
    FpmPackageEntry, FpmPackageListSource, FpmRemovalTier, create_from_device_packages,
    load_embedded,
};
use fpm_adb::package::{
    AndroidPackage, PackageAction, PackageActionResult, PackageResultStatus, PackageState,
    already_in_state, build_summary, can_apply, dependency_warnings, process_message,
};
use fpm_adb::service::{AdbProcessResult, is_device_disconnect};
use fpm_golden::load_golden_dir;
use serde_json::{Value, json};

fn expected(behaviour: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../contracts/golden");
    let files = load_golden_dir(root).expect("golden load");
    files
        .into_iter()
        .find(|file| file.component == "fpm-adb" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden behaviour {behaviour}"))
        .vectors[0]
        .expected
        .clone()
}

#[test]
#[allow(clippy::too_many_lines)]
fn adb_packages_match_oracle() {
    let want = expected("adb-packages");
    let check_contains = |items: &Value| -> Vec<Value> {
        items
            .as_array()
            .unwrap()
            .iter()
            .map(|item| {
                let id = item["id"].as_str().unwrap();
                json!({"id": id, "contains": fpm_adb::package::is_denylisted(id)})
            })
            .collect()
    };
    assert_eq!(
        json!(check_contains(&want["denylist"]["criticalSample"])),
        want["denylist"]["criticalSample"]
    );
    assert_eq!(
        json!(check_contains(&want["denylist"]["nonCritical"])),
        want["denylist"]["nonCritical"]
    );
    assert_eq!(
        fpm_adb::package::DENYLIST_MESSAGE,
        want["denylist"]["message"].as_str().unwrap()
    );
    let metadata = FpmPackageEntry {
        id: "com.example.a".to_owned(),
        description: "Example A".to_owned(),
        tier: FpmRemovalTier::Advanced,
        source: FpmPackageListSource::BuiltIn,
        dependencies: vec![
            "com.example.b".to_owned(),
            "com.example.b".to_owned(),
            " ".to_owned(),
        ],
        needed_by: vec!["com.example.c".to_owned()],
        labels: Vec::new(),
    };
    let selected = vec![
        AndroidPackage {
            id: "com.example.a".to_owned(),
            state: PackageState::Enabled,
            is_system: false,
            metadata: Some(metadata.clone()),
        },
        AndroidPackage {
            id: "com.example.b".to_owned(),
            state: PackageState::Disabled,
            is_system: true,
            metadata: None,
        },
    ];
    let warning_rows: Vec<Value> = dependency_warnings(&selected)
        .into_iter()
        .map(|warning| {
            json!({
                "kind": format!("{:?}", warning.kind), "packageId": warning.package_id,
                "relatedIds": warning.related_ids, "message": warning.message,
            })
        })
        .collect();
    assert_eq!(json!(warning_rows), want["warnings"]);
    let expert = FpmPackageEntry {
        id: "com.example.expert".to_owned(),
        description: String::new(),
        tier: FpmRemovalTier::Expert,
        source: FpmPackageListSource::Imported,
        dependencies: Vec::new(),
        needed_by: Vec::new(),
        labels: Vec::new(),
    };
    let packages = [
        selected[0].clone(),
        selected[1].clone(),
        AndroidPackage {
            id: "com.android.systemui".to_owned(),
            state: PackageState::Enabled,
            is_system: true,
            metadata: None,
        },
        AndroidPackage {
            id: "com.example.expert".to_owned(),
            state: PackageState::Enabled,
            is_system: false,
            metadata: Some(expert),
        },
    ];
    let rows: Vec<Value> = packages
        .iter()
        .map(|package| json!({
            "id": package.id, "listText": package.list_text(), "tierText": package.tier_text(),
            "description": package.description(), "stateText": package.state_text(),
            "denylisted": package.is_denylisted(), "selectableNormal": package.is_selectable(false),
            "selectableExpert": package.is_selectable(true),
        }))
        .collect();
    assert_eq!(json!(rows), want["packages"]);
    let make = |state: PackageState| AndroidPackage {
        id: "p".to_owned(),
        state,
        is_system: false,
        metadata: None,
    };
    let rule = |package: &AndroidPackage, action: PackageAction| {
        let (already, message) = already_in_state(package, action);
        let (can, can_message) = can_apply(package, action);
        json!({"already": already, "message": message, "canApply": can, "canMessage": can_message})
    };
    assert_eq!(
        rule(&make(PackageState::Uninstalled), PackageAction::Uninstall),
        want["rules"]["alreadyUninstalled"]
    );
    assert_eq!(
        rule(&make(PackageState::Disabled), PackageAction::Disable),
        want["rules"]["alreadyDisabled"]
    );
    assert_eq!(
        rule(&make(PackageState::Enabled), PackageAction::Restore),
        want["rules"]["alreadyInstalled"]
    );
    assert_eq!(
        rule(&make(PackageState::Enabled), PackageAction::Enable),
        want["rules"]["alreadyEnabled"]
    );
    let result = |status: PackageResultStatus| PackageActionResult {
        package_id: "x".to_owned(),
        requested_action: PackageAction::Disable,
        action: PackageAction::Disable,
        before: PackageState::Enabled,
        after: None,
        status,
        message: String::new(),
    };
    let results = vec![
        result(PackageResultStatus::Ok),
        result(PackageResultStatus::Already),
        result(PackageResultStatus::Failed),
        result(PackageResultStatus::BlockedDenylist),
    ];
    assert_eq!(
        build_summary(&results),
        want["rules"]["summary"].as_str().unwrap()
    );
    let failure = |value: AdbProcessResult| process_message(&value);
    assert_eq!(
        json!({
            "cancelled": failure(AdbProcessResult { exit_code: -1, cancelled: true, ..AdbProcessResult::default() }),
            "timedOut": failure(AdbProcessResult { exit_code: -1, timed_out: true, ..AdbProcessResult::default() }),
            "combined": failure(AdbProcessResult { exit_code: 1, standard_output: " out ".to_owned(), standard_error: " err ".to_owned(), ..AdbProcessResult::default() }),
            "exitCode": failure(AdbProcessResult { exit_code: 7, ..AdbProcessResult::default() }),
        }),
        want["rules"]["failureMessages"]
    );
    assert_eq!(
        json!({
            "offline": is_device_disconnect(&AdbProcessResult { exit_code: 1, standard_error: "error: device offline".to_owned(), ..AdbProcessResult::default() }),
            "closed": is_device_disconnect(&AdbProcessResult { exit_code: 1, standard_output: "error: closed".to_owned(), ..AdbProcessResult::default() }),
            "normalFailure": is_device_disconnect(&AdbProcessResult { exit_code: 1, standard_error: "pm: not found".to_owned(), ..AdbProcessResult::default() }),
            "cancelled": is_device_disconnect(&AdbProcessResult { exit_code: -1, cancelled: true, ..AdbProcessResult::default() }),
            "successWithMarker": is_device_disconnect(&AdbProcessResult { exit_code: 0, standard_output: "device offline".to_owned(), ..AdbProcessResult::default() }),
        }),
        want["rules"]["disconnect"]
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn adb_catalog_matches_oracle() {
    let want = expected("adb-catalog");
    let loaded = load_embedded();
    let catalog = loaded.catalog.expect("built-in catalog");
    assert_eq!(loaded.status, fpm_adb::catalog::FpmPackageLoadStatus::Ready);
    assert_eq!(loaded.message, want["builtIn"]["message"].as_str().unwrap());
    assert_eq!(
        catalog.version,
        want["builtIn"]["version"].as_str().unwrap()
    );
    assert_eq!(catalog.sha256, want["builtIn"]["sha256"].as_str().unwrap());
    assert_eq!(
        catalog.packages.len(),
        want["builtIn"]["count"]
            .as_u64()
            .and_then(|value| usize::try_from(value).ok())
            .unwrap()
    );
    for tier in [
        FpmRemovalTier::Safe,
        FpmRemovalTier::Advanced,
        FpmRemovalTier::Expert,
        FpmRemovalTier::Critical,
        FpmRemovalTier::Unlisted,
    ] {
        let key = format!("{tier:?}");
        assert_eq!(
            catalog.count_tier(tier),
            want["builtIn"]["tiers"][&key]
                .as_u64()
                .and_then(|value| usize::try_from(value).ok())
                .unwrap()
        );
    }
    for source in [
        FpmPackageListSource::BuiltIn,
        FpmPackageListSource::Imported,
        FpmPackageListSource::Device,
    ] {
        let key = format!("{source:?}");
        assert_eq!(
            catalog.count_source(source),
            want["builtIn"]["sources"][&key]
                .as_u64()
                .and_then(|value| usize::try_from(value).ok())
                .unwrap()
        );
    }
    let samples: Vec<Value> = want["builtIn"]["samples"].as_array().unwrap().iter().map(|sample| {
        let id = sample["id"].as_str().unwrap();
        match catalog.find(id) {
            None => json!({"id": id, "found": false}),
            Some(entry) => json!({
                "id": entry.id, "found": true, "description": entry.description,
                "tier": format!("{:?}", entry.tier), "source": format!("{:?}", entry.source),
                "dependencies": entry.dependencies, "neededBy": entry.needed_by, "labels": entry.labels,
                "tierText": entry.tier_text(), "sourceText": entry.source_text(),
            }),
        }
    }).collect();
    assert_eq!(json!(samples), want["builtIn"]["samples"]);
    let uad_json = "[\n  { \"id\": \"com.example.a\", \"list\": \"Oem\", \"description\": \"First\", \"removal\": \"Recommended\", \"labels\": [\"oem\"] },\n  { \"id\": \"com.example.a\", \"list\": \"Oem\", \"description\": \"Second\", \"removal\": \"Recommended\" },\n  { \"id\": \"com.example.b\", \"list\": \"Aosp\", \"removal\": \"Unsafe\" },\n  { \"id\": \"com.example.c\", \"description\": \" Expert \", \"removal\": \"expert\", \"dependencies\": [\"com.example.a\"], \"neededBy\": [\"com.example.d\"] }\n]";
    let uad = fpm_adb::catalog::try_parse_uad_list(uad_json).expect("uad");
    assert_eq!(uad.version, want["uad"]["version"].as_str().unwrap());
    assert_eq!(uad.sha256, want["uad"]["sha256"].as_str().unwrap());
    let uad_rows: Vec<Value> = uad.packages.iter().map(|entry| json!({
        "id": entry.id, "description": entry.description, "tier": format!("{:?}", entry.tier),
        "source": format!("{:?}", entry.source), "dependencies": entry.dependencies,
        "neededBy": entry.needed_by, "labels": entry.labels,
    })).collect();
    assert_eq!(json!(uad_rows), want["uad"]["packages"]);
    let parse_error = |text: &str| fpm_adb::catalog::try_parse(text).expect_err("error");
    let uad_error = |text: &str| fpm_adb::catalog::try_parse_uad_list(text).expect_err("error");
    assert_eq!(
        json!({
            "empty": parse_error("   "),
            "noPackages": parse_error("{\"version\":\"1.0.0\",\"packages\":[]}"),
            "missingVersion": parse_error("{\"packages\":[{\"id\":\"a.b\",\"tier\":\"Safe\",\"source\":\"BuiltIn\"}]}"),
            "missingId": parse_error("{\"version\":\"1.0.0\",\"packages\":[{\"id\":\"\",\"tier\":\"Safe\",\"source\":\"BuiltIn\"}]}"),
            "duplicateId": parse_error("{\"version\":\"1.0.0\",\"packages\":[{\"id\":\"a.b\",\"tier\":\"Safe\",\"source\":\"BuiltIn\"},{\"id\":\"a.b\",\"tier\":\"Safe\",\"source\":\"BuiltIn\"}]}"),
            "badTier": parse_error("{\"version\":\"1.0.0\",\"packages\":[{\"id\":\"a.b\",\"tier\":\"Bogus\",\"source\":\"BuiltIn\"}]}"),
            "badSource": parse_error("{\"version\":\"1.0.0\",\"packages\":[{\"id\":\"a.b\",\"tier\":\"Safe\",\"source\":\"Bogus\"}]}"),
            "uadEmpty": uad_error("[]"),
            "uadNotObject": uad_error("[1]"),
            "uadMissingId": uad_error("[{\"removal\":\"Safe\"}]"),
            "uadMissingRemoval": uad_error("[{\"id\":\"a.b\"}]"),
            "uadBadRemoval": uad_error("[{\"id\":\"a.b\",\"removal\":\"Bogus\"}]"),
            "uadBadDescription": uad_error("[{\"id\":\"a.b\",\"removal\":\"Safe\",\"description\":3}]"),
            "uadBadDependencies": uad_error("[{\"id\":\"a.b\",\"removal\":\"Safe\",\"dependencies\":\"x\"}]"),
            "uadBadList": uad_error("[{\"id\":\"a.b\",\"removal\":\"Safe\",\"list\":3}]"),
        }),
        want["errors"]
    );
    let device_catalog = create_from_device_packages(&[
        "com.example.two".to_owned(),
        "com.example.one".to_owned(),
        "com.example.two".to_owned(),
    ]);
    assert_eq!(
        device_catalog.version,
        want["device"]["version"].as_str().unwrap()
    );
    assert_eq!(
        device_catalog.sha256,
        want["device"]["sha256"].as_str().unwrap()
    );
    let device_rows: Vec<Value> = device_catalog.packages.iter().map(|entry| json!({
        "id": entry.id, "tier": format!("{:?}", entry.tier), "source": format!("{:?}", entry.source),
    })).collect();
    assert_eq!(json!(device_rows), want["device"]["packages"]);
    assert_eq!(
        json!({
            "description": device_catalog.packages[0].description,
            "dependencies": device_catalog.packages[0].dependencies,
            "labels": device_catalog.packages[0].labels,
        }),
        want["device"]["summary"]
    );
}
