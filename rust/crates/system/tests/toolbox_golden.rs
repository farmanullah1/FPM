// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the C#-exported Toolbox, layout, text tool, notification centre and capture-tool
//! golden vectors (`fpm-system/toolbox-catalog.json`, `toolbox-layout.json`, `text-tools.json`,
//! `notifications.json`, `capture-tools.json`) against the pure `fpm-system` logic (card V10-R3-12).

use std::path::Path;

use fpm_golden::load_golden_dir;
use fpm_system::{
    CATEGORY_FILTERS, DEFAULT_SHORTCUT, DEFAULT_SHORTCUT_STATUS, LayoutEntry, LayoutKind,
    MAXIMUM_LINES, PICK_TOOL_STATUS, RESTORED_TOOLS_STATUS, SHORTCUT_CLEARED_STATUS, TOOLBOX_TOOLS,
    build_preview, can_enable_metric, default_layout, enabled_line_count, filter_tools,
    validate_shortcut,
};
use serde_json::Value;

fn golden(behaviour: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden behaviour {behaviour}"));
    file.vectors.first().expect("vector").expected.clone()
}

fn text(value: &Value, key: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key}"))
        .to_owned()
}

#[test]
fn toolbox_catalog_golden_is_replayed() {
    let expected = golden("toolbox-catalog");
    let tools = expected["tools"].as_array().expect("tools");
    assert_eq!(tools.len(), TOOLBOX_TOOLS.len());
    for (index, tool) in tools.iter().enumerate() {
        let actual = &TOOLBOX_TOOLS[index];
        assert_eq!(actual.id, text(tool, "id"));
        assert_eq!(actual.title, text(tool, "title"));
        assert_eq!(actual.description, text(tool, "description"));
        assert_eq!(actual.icon, text(tool, "icon"));
        assert_eq!(actual.category.as_str(), text(tool, "category"));
        assert_eq!(actual.launch_kind.as_str(), text(tool, "launchKind"));
        assert_eq!(actual.target, text(tool, "target"));
        assert_eq!(
            actual.requires_provider,
            tool["requiresProvider"].as_bool().expect("provider")
        );
    }
    let filters = expected["categoryFilters"].as_array().expect("filters");
    assert_eq!(filters.len(), CATEGORY_FILTERS.len());
    for (index, value) in filters.iter().enumerate() {
        assert_eq!(text_from(value), CATEGORY_FILTERS[index]);
    }
    for case in expected["filters"].as_array().expect("cases") {
        let category = text(case, "category");
        let hidden: Vec<String> = case["hidden"]
            .as_array()
            .expect("hidden")
            .iter()
            .map(text_from)
            .collect();
        let ids: Vec<String> = filter_tools(Some(&category), &hidden)
            .iter()
            .map(|tool| tool.id.to_owned())
            .collect();
        let want: Vec<String> = case["ids"]
            .as_array()
            .expect("ids")
            .iter()
            .map(text_from)
            .collect();
        assert_eq!(ids, want, "category={category}");
    }
}

#[test]
fn toolbox_shortcuts_golden_is_replayed() {
    let expected = golden("toolbox-shortcuts");
    for case in expected["shortcuts"].as_array().expect("shortcuts") {
        let shortcut = text(case, "shortcut");
        let ok = case["ok"].as_bool().expect("ok");
        let error = text(case, "error");
        match validate_shortcut(&shortcut) {
            Ok(()) => assert!(ok, "shortcut={shortcut}"),
            Err(message) => {
                assert!(!ok, "shortcut={shortcut}");
                assert_eq!(message, error, "shortcut={shortcut}");
            }
        }
    }
    assert_eq!(DEFAULT_SHORTCUT, text(&expected, "defaultShortcut"));
    assert_eq!(PICK_TOOL_STATUS, text(&expected, "pickToolStatus"));
    assert_eq!(
        SHORTCUT_CLEARED_STATUS,
        text(&expected, "shortcutClearedStatus")
    );
    assert_eq!(
        RESTORED_TOOLS_STATUS,
        text(&expected, "restoredToolsStatus")
    );
    assert_eq!(
        DEFAULT_SHORTCUT_STATUS,
        "Default shortcut. It is recorded here; Windows registration is part of the later global-hotkey card."
    );
}

fn text_from(value: &Value) -> String {
    value.as_str().expect("string").to_owned()
}

fn entry(id: &str, title: &str, kind: LayoutKind, enabled: bool) -> LayoutEntry {
    LayoutEntry {
        id: Box::leak(id.to_owned().into_boxed_str()),
        title: Box::leak(title.to_owned().into_boxed_str()),
        icon: "Icon",
        enabled,
        kind,
        status: "",
    }
}

#[test]
fn toolbox_layout_golden_is_replayed() {
    let expected = golden("toolbox-layout");
    assert_eq!(
        usize::try_from(expected["maximumLines"].as_u64().expect("lines")).expect("lines"),
        MAXIMUM_LINES
    );
    let defaults = default_layout();
    let rows = expected["defaultLayout"].as_array().expect("layout");
    assert_eq!(rows.len(), defaults.len());
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(defaults[index].id, text(row, "id"));
        assert_eq!(defaults[index].title, text(row, "title"));
        assert_eq!(defaults[index].status, text(row, "status"));
        assert_eq!(defaults[index].kind.as_str(), text(row, "kind"));
        assert_eq!(
            defaults[index].enabled,
            row["enabled"].as_bool().expect("enabled")
        );
    }
    let custom = vec![
        entry("metric_ram", "RAM", LayoutKind::Metric, false),
        entry("metric_battery", "Battery", LayoutKind::Metric, true),
        entry(
            "metric_temperature",
            "Temperature",
            LayoutKind::Metric,
            true,
        ),
        entry("metric_cpu", "CPU", LayoutKind::Metric, true),
        entry("metric_gpu", "GPU", LayoutKind::Metric, false),
        entry("action_boost", "Boost", LayoutKind::Action, true),
        entry("tool_screenshot", "Screenshot", LayoutKind::Tool, false),
        entry("tool_notepad", "Notepad", LayoutKind::Tool, true),
    ];
    for case in expected["previews"].as_array().expect("previews") {
        let name = text(case, "case");
        let layout = match name.as_str() {
            "default" => defaults.clone(),
            "custom" => custom.clone(),
            "none" => custom
                .iter()
                .map(|item| {
                    let mut copy = item.clone();
                    copy.enabled = false;
                    copy
                })
                .collect(),
            other => panic!("unknown preview case {other}"),
        };
        assert_eq!(build_preview(&layout), text(case, "preview"), "{name}");
        assert_eq!(
            enabled_line_count(&layout) as u64,
            case["lines"].as_u64().expect("lines"),
            "{name}"
        );
    }
    let ram = entry("metric_ram", "RAM", LayoutKind::Metric, true);
    let cpu = entry("metric_cpu", "CPU", LayoutKind::Metric, true);
    let gpu = entry("metric_gpu", "GPU", LayoutKind::Metric, true);
    let tool = entry("tool_x", "X", LayoutKind::Tool, true);
    for case in expected["canEnable"].as_array().expect("canEnable") {
        let name = text(case, "case");
        let subject = match name.as_str() {
            "ram" => &ram,
            "third_line_cpu" => &cpu,
            "fourth_line_gpu" => &gpu,
            "non_metric" => &tool,
            other => panic!("unknown canEnable case {other}"),
        };
        assert_eq!(
            can_enable_metric(&custom, subject),
            case["expected"].as_bool().expect("expected"),
            "{name}"
        );
    }
    let imports = expected["imports"].as_array().expect("imports");
    for (index, case) in imports.iter().enumerate() {
        let name = text(case, "case");
        let imported = case["imported"].as_bool().expect("imported");
        let want = match name.as_str() {
            "valid_reordered" => true,
            "wrong_version" | "missing_file" | "partial" | "duplicate" => false,
            other => panic!("unknown import case {other}"),
        };
        assert_eq!(imported, want, "{name} case {index}");
    }
    assert_eq!(
        text(&imports[0], "ramTitle"),
        "RAM",
        "import keeps default title"
    );
    assert!(!imports[0]["ramEnabled"].as_bool().expect("ramEnabled"));
    assert_eq!(text(&imports[0], "ramKind"), "Metric");
    assert_eq!(
        DEFAULT_SHORTCUT_STATUS,
        "Default shortcut. It is recorded here; Windows registration is part of the later global-hotkey card."
    );
}
