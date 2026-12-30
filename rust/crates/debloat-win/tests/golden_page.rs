// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays `fpm-debloat-win` page and journal golden vectors exported from the C# oracle.

use std::path::{Path, PathBuf};

use fpm_debloat_win::catalog::load_embedded;
use fpm_debloat_win::journal::reg_backup;
use fpm_debloat_win::model::{DebloatRunRecord, RegistryValueState};
use fpm_debloat_win::page::DebloatRunReport;
use fpm_debloat_win::page::{
    DebloatDriftItem, build_impact_summary, describe_actions, filter, summarize_drift,
};
use fpm_debloat_win::planner::plan;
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

fn state(
    hive: &str,
    path: &str,
    name: &str,
    existed: bool,
    value_type: &str,
    value: Value,
) -> RegistryValueState {
    RegistryValueState {
        hive: hive.to_owned(),
        path: path.to_owned(),
        name: name.to_owned(),
        existed,
        value_type: value_type.to_owned(),
        value: Some(value),
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn page_helpers_match_oracle() {
    let expected = vector_expected("debloat-page");
    let catalog = load_embedded().expect("catalog");
    assert_eq!(
        filter(&catalog, Some("Taskbar"), None)
            .iter()
            .map(|t| t.id.clone())
            .collect::<Vec<_>>(),
        strings(&expected["filter"]["category"])
    );
    assert_eq!(
        filter(&catalog, None, Some("Start"))
            .iter()
            .map(|t| t.id.clone())
            .collect::<Vec<_>>(),
        strings(&expected["filter"]["search"])
    );
    assert_eq!(
        filter(&catalog, Some("zzzz"), None)
            .iter()
            .map(|t| t.id.clone())
            .collect::<Vec<_>>(),
        strings(&expected["filter"]["no-match"])
    );

    let tweak = catalog
        .tweaks
        .iter()
        .find(|t| t.id == "win11debloat.DisableStartRecommended")
        .expect("tweak");
    assert_eq!(
        describe_actions(tweak),
        expected["describeActions"]
            .as_str()
            .expect("describeActions")
    );

    let ids = vec![
        "win11debloat.DisableStartRecommended".to_owned(),
        "win11debloat.DisableWidgets".to_owned(),
        "win11debloat.DisableStartAllApps".to_owned(),
    ];
    let planned = plan(&catalog, &ids, 19045, false);
    assert_eq!(
        build_impact_summary(&planned),
        expected["impact"].as_str().expect("impact")
    );
    assert_eq!(
        build_impact_summary(&fpm_debloat_win::model::DebloatPlan::default()),
        expected["emptyImpact"].as_str().expect("emptyImpact")
    );

    for report in expected["reports"].as_array().expect("reports") {
        let name = report["name"].as_str().expect("name");
        let record: DebloatRunRecord =
            serde_json::from_value(report["record"].clone()).expect("record");
        let selected =
            usize::try_from(report["selected"].as_u64().expect("selected")).expect("usize");
        let actual = DebloatRunReport::from_record(&record, selected);
        assert_eq!(
            actual.is_failure,
            report["isFailure"].as_bool().expect("isFailure"),
            "{name}"
        );
        assert_eq!(
            actual.rolled_back,
            report["rolledBack"].as_bool().expect("rolledBack"),
            "{name}"
        );
        assert_eq!(
            actual.requires_reboot,
            report["requiresReboot"].as_bool().expect("requiresReboot"),
            "{name}"
        );
        assert_eq!(
            actual.can_undo,
            report["canUndo"].as_bool().expect("canUndo"),
            "{name}"
        );
        assert_eq!(
            actual.headline,
            report["headline"].as_str().expect("headline"),
            "{name}: headline"
        );
        assert_eq!(
            actual.detail,
            report["detail"].as_str().expect("detail"),
            "{name}: detail"
        );
    }

    let drift = expected["drift"].as_array().expect("drift");
    let summary = summarize_drift(&[DebloatDriftItem {
        tweak_id: "a".to_owned(),
        title: "Telemetry".to_owned(),
        still_applied: true,
    }]);
    assert_eq!(Some(json!(summary)), Some(drift[0].clone()));
    let summary = summarize_drift(&[
        DebloatDriftItem {
            tweak_id: "a".to_owned(),
            title: "Telemetry".to_owned(),
            still_applied: true,
        },
        DebloatDriftItem {
            tweak_id: "b".to_owned(),
            title: "Taskbar search".to_owned(),
            still_applied: false,
        },
    ]);
    assert_eq!(Some(json!(summary)), Some(drift[1].clone()));
}

#[test]
fn journal_backup_matches_oracle() {
    let expected = vector_expected("debloat-journal");
    let states = vec![
        state(
            "HKCU",
            "Software\\Test",
            "Str\"Name",
            true,
            "String",
            json!("hello"),
        ),
        state("HKLM", "SOFTWARE\\Test", "Dword", true, "DWord", json!(26)),
        state(
            "HKLM",
            "SOFTWARE\\Test",
            "Qword",
            true,
            "QWord",
            json!(4_294_967_297_u64),
        ),
        state(
            "HKU",
            "Default\\Software\\Test",
            "Multi",
            true,
            "MultiString",
            json!(["a", "b"]),
        ),
        state(
            "HKCU",
            "Software\\Test",
            "Bin",
            true,
            "Binary",
            json!("00ff10"),
        ),
        state(
            "HKCU",
            "Software\\Test",
            "Expand",
            true,
            "ExpandString",
            json!("%TEMP%"),
        ),
        state(
            "HKCU",
            "Software\\Test",
            "Absent",
            false,
            "String",
            json!("skip"),
        ),
    ];
    assert_eq!(
        reg_backup(&states, "2026-12-30 10:11:12"),
        expected["backup"].as_str().expect("backup")
    );
}
