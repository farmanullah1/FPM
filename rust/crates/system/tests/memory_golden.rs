// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `memory` golden vectors exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_golden::{Vector, VectorFile, load_golden_dir};
use fpm_system::{
    CLEAR_LABEL, CLOSE_SELECTED_LABEL, COMPLETED_STATUS, CONFIRM_TITLE,
    DEFAULT_PRESSURE_DESCRIPTION, HEALTHY_DESCRIPTION, HIGH_DESCRIPTION, MODERATE_DESCRIPTION,
    MemoryPage, MemoryPressureLevel, MemorySnapshot, NONE_STATUS, PAGE_SUBTITLE, PAGE_TITLE,
    PRESSURE_LABEL, PRIVATE_BYTES_TOOLTIP, PROTECTED_NOTE, ProcessMemoryItem,
    REFRESH_FAILED_STATUS, REFRESH_LABEL, RELIEF_HEADING, RELIEF_SUBTITLE, SELECT_SAFE_LABEL,
    SYSTEM_MEMORY_HEADING, WORKING_SET_TOOLTIP, pressure_for_load, relief_confirm_message,
    relief_report_text,
};
use serde_json::Value;

const COMPONENT: &str = "fpm-system";
const BEHAVIOUR: &str = "memory";
const EXPECTED_VECTORS: usize = 3;

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn golden_file() -> VectorFile {
    load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("memory golden file")
}

fn vector<'a>(file: &'a VectorFile, name: &str) -> &'a Vector {
    let found: Vec<&Vector> = file
        .vectors
        .iter()
        .filter(|vector| vector.name == name)
        .collect();
    assert_eq!(found.len(), 1, "one vector named {name}");
    assert_eq!(file.vectors.len(), EXPECTED_VECTORS);
    found[0]
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("string field {key}"))
}

fn u32_field(value: &Value, key: &str) -> u32 {
    u32::try_from(value.get(key).and_then(Value::as_u64).expect("u32")).expect("u32 range")
}

fn u64_field(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).expect("u64")
}

fn i64_field(value: &Value, key: &str) -> i64 {
    value.get(key).and_then(Value::as_i64).expect("i64")
}

fn snapshot(value: &Value) -> MemorySnapshot {
    MemorySnapshot {
        total_physical_bytes: value
            .get("totalPhysicalBytes")
            .map_or(0, |_| u64_field(value, "totalPhysicalBytes")),
        available_bytes: u64_field(value, "availableBytes"),
        load_percent: value.get("loadPercent").map_or(0, |load| {
            u32::try_from(load.as_u64().expect("load")).expect("load")
        }),
        committed_bytes: value
            .get("committedBytes")
            .map_or(0, |_| u64_field(value, "committedBytes")),
        commit_limit_bytes: value
            .get("commitLimitBytes")
            .map_or(0, |_| u64_field(value, "commitLimitBytes")),
    }
}

fn processes(value: &Value) -> Vec<ProcessMemoryItem> {
    value["processes"]
        .as_array()
        .expect("processes")
        .iter()
        .map(|row| ProcessMemoryItem {
            process_id: u32_field(row, "processId"),
            process_name: text(row, "processName").to_owned(),
            working_set_bytes: i64_field(row, "workingSetBytes"),
            private_bytes: i64_field(row, "privateBytes"),
            is_protected: row["isProtected"].as_bool().expect("protected"),
            can_relieve: row["canRelieve"].as_bool().expect("can relieve"),
        })
        .collect()
}

#[test]
#[allow(clippy::too_many_lines)]
fn memory_metrics_vector_matches_the_oracle() {
    let file = golden_file();
    let vector = vector(&file, "memory-metrics");
    let input = &vector.input;
    let expected = &vector.expected;

    let initial = MemoryPage::new();
    assert_eq!(
        initial.total_physical_text,
        text(&expected["initial"], "totalPhysicalText")
    );
    assert_eq!(
        initial.available_physical_text,
        text(&expected["initial"], "availablePhysicalText")
    );
    assert_eq!(
        initial.commit_charge_text,
        text(&expected["initial"], "commitChargeText")
    );
    assert_eq!(
        initial.pressure_text,
        text(&expected["initial"], "pressureText")
    );
    assert_eq!(
        initial.pressure_description,
        text(&expected["initial"], "pressureDescription")
    );

    let snapshots = input["snapshots"].as_array().expect("snapshots");
    let find = |name: &str| {
        snapshots
            .iter()
            .find(|item| text(item, "name") == name)
            .unwrap_or_else(|| panic!("snapshot {name}"))
    };
    let items = processes(input);

    let mut healthy = MemoryPage::new();
    healthy.refresh(&snapshot(find("healthy")), &items);
    let expected_healthy = &expected["healthy"];
    assert_eq!(
        healthy.total_physical_text,
        text(expected_healthy, "totalPhysicalText")
    );
    assert_eq!(
        healthy.available_physical_text,
        text(expected_healthy, "availablePhysicalText")
    );
    assert_eq!(
        healthy.commit_charge_text,
        text(expected_healthy, "commitChargeText")
    );
    assert_eq!(
        healthy.pressure_text,
        text(expected_healthy, "pressureText")
    );
    assert_eq!(
        healthy.pressure_description,
        text(expected_healthy, "pressureDescription")
    );
    assert_eq!(
        i64::from(healthy.load_percent),
        expected_healthy["loadPercent"].as_i64().expect("load")
    );

    for (name, expected_name) in [("moderate", "moderate"), ("high", "high")] {
        let mut page = MemoryPage::new();
        page.apply_snapshot(&snapshot(find(name)));
        assert_eq!(
            page.pressure_text,
            text(&expected[expected_name], "pressureText")
        );
        assert_eq!(
            page.pressure_description,
            text(&expected[expected_name], "pressureDescription")
        );
    }
    let mut at72 = MemoryPage::new();
    at72.apply_snapshot(&snapshot(find("moderate72")));
    assert_eq!(
        at72.pressure_text,
        expected["moderateAt72"].as_str().expect("72")
    );
    assert_eq!(
        pressure_for_load(69),
        MemoryPressureLevel::Healthy,
        "below 70 stays healthy"
    );
    assert_eq!(
        pressure_for_load(85),
        MemoryPressureLevel::High,
        "85 is high"
    );

    let order: Vec<&str> = healthy
        .rows()
        .iter()
        .map(|row| row.item.process_name.as_str())
        .collect();
    let expected_order: Vec<&str> = expected["processOrder"]
        .as_array()
        .expect("order")
        .iter()
        .map(|item| item.as_str().expect("name"))
        .collect();
    assert_eq!(order, expected_order);

    let expected_rows = expected["rows"].as_array().expect("rows");
    assert_eq!(healthy.rows().len(), expected_rows.len());
    for (row, want) in healthy.rows().iter().zip(expected_rows) {
        assert_eq!(row.item.process_name, text(want, "processName"));
        assert_eq!(row.item.process_id, u32_field(want, "processId"));
        assert_eq!(row.working_set_text(), text(want, "workingSetText"));
        assert_eq!(row.private_bytes_text(), text(want, "privateBytesText"));
        assert_eq!(
            row.item.can_relieve,
            want["canRelieve"].as_bool().expect("can relieve")
        );
        assert_eq!(
            row.item.is_protected,
            want["isProtected"].as_bool().expect("protected")
        );
    }

    healthy.select_all_safe();
    let selected: Vec<&str> = healthy
        .rows()
        .iter()
        .filter(|row| row.selected)
        .map(|row| row.item.process_name.as_str())
        .collect();
    let expected_selected: Vec<&str> = expected["selectedAfterSafe"]
        .as_array()
        .expect("selected")
        .iter()
        .map(|item| item.as_str().expect("name"))
        .collect();
    assert_eq!(selected, expected_selected);
    healthy.deselect_all();
    assert_eq!(
        healthy.rows().iter().filter(|row| row.selected).count(),
        usize::try_from(expected["selectedAfterClear"].as_u64().expect("count")).expect("count")
    );
}

#[test]
fn memory_relief_vector_matches_the_oracle() {
    let file = golden_file();
    let vector = vector(&file, "memory-relief");
    let input = &vector.input;
    let expected = &vector.expected;
    let items = processes(input);
    let before = snapshot(&input["before"]);
    let after = snapshot(&input["after"]);

    let mut page = MemoryPage::new();
    page.refresh(&before, &items);
    page.deselect_all();
    assert!(page.plan_relief().is_none());
    assert_eq!(page.status_message, text(expected, "noneStatus"));
    assert_eq!(NONE_STATUS, text(expected, "noneStatus"));
    assert_eq!(CONFIRM_TITLE, text(expected, "confirmTitle"));

    page.select_all_safe();
    let names = page.selected_names();
    assert_eq!(
        relief_confirm_message(&names),
        text(expected, "confirmMessage")
    );
    let plan = page.plan_relief().expect("plan");
    assert_eq!(
        i64::try_from(plan.process_ids_to_close.len()).expect("len"),
        expected["planCount"].as_i64().expect("count")
    );
    assert_eq!(
        plan.graceful_close_first,
        expected["gracefulFirst"].as_bool().expect("graceful")
    );
    page.begin_relief();
    assert_eq!(page.status_message, text(expected, "completedStatus"));
    assert_eq!(COMPLETED_STATUS, text(expected, "completedStatus"));
    page.finish_relief(
        u32::try_from(plan.process_ids_to_close.len()).expect("count"),
        &before,
        &after,
    );
    assert_eq!(page.relief_report_text, text(expected, "reportText"));
    assert_eq!(
        page.has_relief_report,
        expected["hasReport"].as_bool().expect("report")
    );
    assert_eq!(page.status_message, text(expected, "completedStatus"));

    let many: Vec<ProcessMemoryItem> = input["manyProcesses"]
        .as_array()
        .expect("many processes")
        .iter()
        .map(|row| ProcessMemoryItem {
            process_id: u32_field(row, "processId"),
            process_name: text(row, "processName").to_owned(),
            working_set_bytes: i64_field(row, "workingSetBytes"),
            private_bytes: i64_field(row, "privateBytes"),
            is_protected: row["isProtected"].as_bool().expect("protected"),
            can_relieve: row["canRelieve"].as_bool().expect("can relieve"),
        })
        .collect();
    let mut many_page = MemoryPage::new();
    many_page.refresh(&before, &many);
    many_page.select_all_safe();
    let many_names = many_page.selected_names();
    assert_eq!(
        relief_confirm_message(&many_names),
        text(expected, "manyConfirmMessage")
    );

    let shrink_after = snapshot(&input["shrinkAfter"]);
    assert_eq!(
        relief_report_text(
            u32::try_from(plan.process_ids_to_close.len()).expect("count"),
            &before,
            &shrink_after
        ),
        text(expected, "shrinkReportText")
    );
}

#[test]
fn memory_texts_vector_matches_the_oracle() {
    let file = golden_file();
    let expected = &vector(&file, "memory-texts").expected;
    assert_eq!(PAGE_TITLE, text(expected, "pageTitle"));
    assert_eq!(PAGE_SUBTITLE, text(expected, "pageSubtitle"));
    assert_eq!(REFRESH_LABEL, text(expected, "refreshLabel"));
    assert_eq!(SYSTEM_MEMORY_HEADING, text(expected, "systemMemoryHeading"));
    assert_eq!(PRESSURE_LABEL, text(expected, "pressureLabel"));
    assert_eq!(RELIEF_HEADING, text(expected, "reliefHeading"));
    assert_eq!(RELIEF_SUBTITLE, text(expected, "reliefSubtitle"));
    assert_eq!(SELECT_SAFE_LABEL, text(expected, "selectSafeLabel"));
    assert_eq!(CLEAR_LABEL, text(expected, "clearLabel"));
    assert_eq!(CLOSE_SELECTED_LABEL, text(expected, "closeSelectedLabel"));
    assert_eq!(WORKING_SET_TOOLTIP, text(expected, "workingSetTooltip"));
    assert_eq!(PRIVATE_BYTES_TOOLTIP, text(expected, "privateBytesTooltip"));
    assert_eq!(PROTECTED_NOTE, text(expected, "protectedNote"));
    assert_eq!(COMPLETED_STATUS, text(expected, "busyStatus"));
    assert_eq!(REFRESH_FAILED_STATUS, text(expected, "refreshFailedStatus"));
    assert_eq!(
        DEFAULT_PRESSURE_DESCRIPTION,
        text(expected, "defaultPressureDescription")
    );
    assert_eq!(HEALTHY_DESCRIPTION, text(expected, "healthyDescription"));
    assert_eq!(MODERATE_DESCRIPTION, text(expected, "moderateDescription"));
    assert_eq!(HIGH_DESCRIPTION, text(expected, "highDescription"));
}
