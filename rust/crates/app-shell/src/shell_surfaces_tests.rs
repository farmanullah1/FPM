// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden-vector replay tests for shell surfaces: Jump List, tray routes, hotkey, notifications (V10-R6-01).

use std::path::PathBuf;

use serde_json::Value;

use crate::shell_surfaces::{
    HEALTH_CHECK_HOTKEY, JUMP_LIST_TASKS, NotificationKind, QuietModeTrigger, TRAY_PAGES,
    build_show_pipe_message, decide_notification, hotkey_key_name, parse_show_pipe_message,
    resolve_startup_surface,
};

fn load_golden() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
        .join("fpm-shell-surfaces")
        .join("shell-surfaces.json");
    let text = std::fs::read_to_string(path).expect("read shell-surfaces.json");
    let array: Value = serde_json::from_str(&text).expect("parse shell-surfaces.json");
    array[0]["expected"].clone()
}

#[test]
fn shell_surfaces_golden_matches_oracle() {
    let doc = load_golden();

    let expected_tasks = doc["jumpListTasks"].as_array().expect("jumpListTasks");
    assert_eq!(JUMP_LIST_TASKS.len(), expected_tasks.len());
    for (actual, expected) in JUMP_LIST_TASKS.iter().zip(expected_tasks.iter()) {
        assert_eq!(actual.title, expected["title"].as_str().unwrap());
        assert_eq!(actual.arguments, expected["arguments"].as_str().unwrap());
        assert_eq!(
            actual.description,
            expected["description"].as_str().unwrap()
        );
    }

    for row in doc["startupCases"].as_array().expect("startupCases") {
        let args: Vec<String> = row["args"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect();
        assert_eq!(
            resolve_startup_surface(&args),
            row["surface"].as_str(),
            "args={args:?}"
        );
    }

    for row in doc["pipeCases"].as_array().expect("pipeCases") {
        let input = row["input"].as_str();
        let (ok, surface) = parse_show_pipe_message(input);
        assert_eq!(ok, row["ok"].as_bool().unwrap(), "input={input:?}");
        assert_eq!(surface, row["surface"].as_str(), "input={input:?}");
    }
    assert_eq!(build_show_pipe_message(Some("files")), "SHOW:files");
    assert_eq!(build_show_pipe_message(None), "SHOW");

    let expected_pages = doc["trayPages"].as_array().expect("trayPages");
    assert_eq!(TRAY_PAGES.len(), expected_pages.len());
    for (actual, expected) in TRAY_PAGES.iter().zip(expected_pages.iter()) {
        assert_eq!(actual.label, expected["label"].as_str().unwrap());
        assert_eq!(actual.key, expected["key"].as_str().unwrap());
        assert_eq!(actual.icon_key, expected["iconKey"].as_str().unwrap());
    }

    let hk = &doc["healthCheckHotkey"];
    assert_eq!(
        i64::from(HEALTH_CHECK_HOTKEY.modifiers),
        hk["modifiers"].as_i64().unwrap()
    );
    assert_eq!(
        i64::from(HEALTH_CHECK_HOTKEY.virtual_key),
        hk["virtualKey"].as_i64().unwrap()
    );
    assert_eq!(
        HEALTH_CHECK_HOTKEY.display(),
        hk["display"].as_str().unwrap()
    );
    assert_eq!(
        hotkey_key_name(0x48),
        doc["hotkeyKeyNames"]["H"].as_str().unwrap()
    );
    assert_eq!(
        hotkey_key_name(0x35),
        doc["hotkeyKeyNames"]["5"].as_str().unwrap()
    );
    assert_eq!(
        hotkey_key_name(0x70),
        doc["hotkeyKeyNames"]["F1"].as_str().unwrap()
    );

    let kinds = [
        NotificationKind::Boost,
        NotificationKind::HealthCheck,
        NotificationKind::Cleanup,
        NotificationKind::ResourceAlerts,
        NotificationKind::AudioGuard,
    ];
    let expected_notifs = doc["notifications"].as_array().expect("notifications");
    assert_eq!(kinds.len(), expected_notifs.len());
    for (kind, expected) in kinds.iter().zip(expected_notifs.iter()) {
        assert_eq!(kind.name(), expected["kind"].as_str().unwrap());
        assert_eq!(kind.label(), expected["label"].as_str().unwrap());
        let (page_key, surface_key) = kind.balloon_target();
        assert_eq!(page_key, expected["pageKey"].as_str());
        assert_eq!(surface_key, expected["surfaceKey"].as_str());
    }

    let cases = [
        (true, false, QuietModeTrigger::None),
        (false, false, QuietModeTrigger::None),
        (true, true, QuietModeTrigger::QuietHours),
        (true, true, QuietModeTrigger::FullscreenApp),
    ];
    let expected_policies = doc["policies"].as_array().expect("policies");
    assert_eq!(cases.len(), expected_policies.len());
    for ((enabled, quiet, trigger), expected) in cases.iter().zip(expected_policies.iter()) {
        let decision = decide_notification(*enabled, *quiet, *trigger);
        assert_eq!(
            decision.should_show,
            expected["shouldShow"].as_bool().unwrap()
        );
        assert_eq!(decision.reason, expected["reason"].as_str().unwrap());
    }
}
