// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden-vector replay tests for dialogs, toasts, popups, and lifetime policy (V10-R6-04).

use std::path::PathBuf;

use serde_json::Value;

use crate::dialogs_toasts::{
    ExitPreference, UNDO_TOAST_LIFETIME, decide_close, decide_exit, format_crash_report,
    popup_seen_label,
};

fn load_golden() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
        .join("fpm-dialogs")
        .join("dialogs-toasts.json");
    let text = std::fs::read_to_string(path).expect("read dialogs-toasts.json");
    let array: Value = serde_json::from_str(&text).expect("parse dialogs-toasts.json");
    array[0]["expected"].clone()
}

#[test]
fn dialogs_and_toasts_match_oracle() {
    let doc = load_golden();

    assert_eq!(
        UNDO_TOAST_LIFETIME.as_secs_f64(),
        doc["undoToastLifetimeSecs"].as_f64().unwrap()
    );

    for row in doc["closeCases"].as_array().expect("closeCases") {
        let close_to_tray = row["closeToTray"].as_bool().unwrap();
        let toolbar_enabled = row["toolbarEnabled"].as_bool().unwrap();
        let exiting = row["exiting"].as_bool().unwrap();
        assert_eq!(
            decide_close(close_to_tray, toolbar_enabled, exiting).name(),
            row["action"].as_str().unwrap()
        );
    }

    for row in doc["exitCases"].as_array().expect("exitCases") {
        let pref = ExitPreference::parse(row["preference"].as_str().unwrap()).unwrap();
        let toolbar_enabled = row["toolbarEnabled"].as_bool().unwrap();
        let toolbar_only = row["toolbarOnly"].as_bool().unwrap();
        assert_eq!(
            decide_exit(pref, toolbar_enabled, toolbar_only).name(),
            row["action"].as_str().unwrap()
        );
    }

    for row in doc["seenCases"].as_array().expect("seenCases") {
        let count = i32::try_from(row["seenCount"].as_i64().unwrap()).unwrap();
        assert_eq!(popup_seen_label(count), row["label"].as_str().unwrap());
    }

    assert_eq!(format_crash_report("boom", None), "boom");
    assert_eq!(
        format_crash_report("boom", Some(r"C:\logs\crash.txt")),
        "Saved to: C:\\logs\\crash.txt\n\nboom"
    );
}
