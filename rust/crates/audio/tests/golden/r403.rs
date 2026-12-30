// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays V10-R4-03 golden vectors: hotkey parsing, tray state and opt-in sign-in sync.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use fpm_audio::{
    AudioGuardState, HotkeyChord, RUN_VALUE_NAME, RunValueStore, is_registered, parse_hotkey,
    sync_auto_start, tray_color, tray_tooltip, validate_hotkey,
};
use serde_json::{Value, json};

use crate::common::support::{assert_json_eq, golden_expected, text};

const PORTABLE_FAKE_REASON: &str = "Portable mode keeps startup registration off.";

#[test]
fn hotkey_golden_is_replayed() {
    let expected = golden_expected("audio-guard-hotkey");
    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let input = case.get("text").and_then(Value::as_str);
        let capture = case.get("capture").and_then(Value::as_str);
        let parsed = parse_hotkey(input);
        let chord = parsed.as_ref().copied().unwrap_or_default();
        let validated = validate_hotkey(input, capture);
        let valid = validated.is_ok();
        let error = match &validated {
            Ok(_) => String::new(),
            Err(message) => message.clone(),
        };
        let display = if valid {
            validated.as_ref().map_or_default(HotkeyChord::display)
        } else {
            String::new()
        };
        let actual = json!({
            "valid": valid,
            "modifiers": chord.modifiers,
            "virtualKey": chord.virtual_key,
            "display": display,
            "error": error,
        });
        assert_json_eq(&actual, &case["expected"], name);
    }
}

#[test]
fn tray_golden_is_replayed() {
    let expected = golden_expected("audio-guard-tray");
    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let state = AudioGuardState::parse(text(case, "state")).expect("state");
        let tooltip = tray_tooltip(state);
        let actual = json!({
            "tooltip": tooltip,
            "tooltipLength": tooltip.chars().count(),
            "color": tray_color(state),
        });
        assert_json_eq(&actual, &case["expected"], name);
    }
}

struct GoldenStore {
    values: RefCell<BTreeMap<String, String>>,
    set_result: bool,
    delete_result: bool,
    delete_called: Cell<bool>,
}

impl RunValueStore for GoldenStore {
    fn get(&self, name: &str) -> Option<String> {
        self.values.borrow().get(name).cloned()
    }

    fn set(&self, name: &str, value: &str) -> bool {
        if !self.set_result {
            return false;
        }
        self.values
            .borrow_mut()
            .insert(name.to_owned(), value.to_owned());
        true
    }

    fn delete(&self, name: &str) -> bool {
        self.delete_called.set(true);
        if !self.delete_result {
            return false;
        }
        self.values.borrow_mut().remove(name);
        true
    }
}

#[test]
fn autostart_golden_is_replayed() {
    let expected = golden_expected("audio-guard-autostart");
    assert_eq!(text(&expected, "runValueName"), RUN_VALUE_NAME);
    for case in expected["cases"].as_array().expect("cases") {
        let name = text(case, "name");
        let mut values = BTreeMap::new();
        if let Some(existing) = case.get("existing").and_then(Value::as_str) {
            values.insert(RUN_VALUE_NAME.to_owned(), existing.to_owned());
        }
        let store = GoldenStore {
            values: RefCell::new(values),
            set_result: case
                .get("setResult")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            delete_result: case
                .get("deleteResult")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            delete_called: Cell::new(false),
        };
        let enabled = case
            .get("enabled")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let portable = case
            .get("portableBlocked")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let executable = case.get("executable").and_then(Value::as_str);
        let outcome = sync_auto_start(&store, portable, PORTABLE_FAKE_REASON, executable, enabled);
        let actual = json!({
            "success": outcome.success,
            "message": outcome.message,
            "registered": is_registered(&store),
            "stored": store.get(RUN_VALUE_NAME),
            "deleted": store.delete_called.get(),
        });
        assert_json_eq(&actual, &case["expected"], name);
    }
}
