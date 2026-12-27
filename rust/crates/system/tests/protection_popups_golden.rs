// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `protection-popups` golden vector exported from the C# oracle (L31, L36).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{
    POPUP_CLEAR_STATUS, POPUP_CLEAR_SUMMARY, PopupWindow, QUICK_SCAN_CANCELLED,
    QUICK_SCAN_CANCELLING, QUICK_SCAN_STARTED, QUICK_SCAN_STARTING, group_popup_sources,
    popup_revoke_status, popup_scan_summary, popup_toggle_status, push_quick_scan_history,
    record_sightings, seen_label, sorted_allowed,
};
use serde_json::{Value, json};

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn vector(behaviour: &str) -> (Value, Value) {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("{behaviour} golden file"));
    assert_eq!(file.vectors.len(), 1);
    (
        file.vectors[0].input.clone(),
        file.vectors[0].expected.clone(),
    )
}

#[test]
#[allow(clippy::too_many_lines)]
fn protection_popups_vector_matches_the_oracle() {
    let (input, expected) = vector("protection-popups");
    let quick = &expected["quickScan"];
    let popups = &expected["popups"];

    let start_message = input["startMessage"].as_str().expect("startMessage");
    let cancel_message = input["cancelMessage"].as_str().expect("cancelMessage");
    assert_eq!(quick["startStatus"], start_message);
    assert_eq!(quick["startMessageStatus"], start_message);
    assert_eq!(quick["historyAfterStart"], 1);
    assert_eq!(quick["historyCapped"], 5);
    assert_eq!(quick["cancelStatus"], cancel_message);
    assert_eq!(quick["runningAfterCancel"], false);
    assert_eq!(quick["historyAfterCancel"], 5);
    let start_calls =
        usize::try_from(quick["startCalls"].as_u64().expect("startCalls")).expect("usize");
    let cancel_calls =
        usize::try_from(quick["cancelCalls"].as_u64().expect("cancelCalls")).expect("usize");
    assert_eq!(start_calls, 7);
    assert_eq!(cancel_calls, 1);
    assert_eq!(
        QUICK_SCAN_STARTING,
        "Initiating Windows Defender Quick Scan..."
    );
    assert_eq!(
        QUICK_SCAN_CANCELLING,
        "Requesting Windows Defender scan cancellation..."
    );
    assert_eq!(QUICK_SCAN_STARTED, start_message);
    assert_eq!(QUICK_SCAN_CANCELLED, cancel_message);

    let mut history = Vec::new();
    push_quick_scan_history(&mut history, "12:00 · first".into());
    assert_eq!(history.len(), 1);
    for index in 0..6 {
        push_quick_scan_history(&mut history, format!("12:0{index} · scan"));
    }
    assert_eq!(history.len(), 5);

    let allowed = vec!["acrobat".to_owned()];
    assert_eq!(sorted_allowed(&allowed), vec!["acrobat".to_owned()]);
    let seen_counts = input["seenCounts"].as_array().expect("seenCounts");
    assert_eq!(
        seen_label(1),
        popups["scanned"][0]["seenLabel"].as_str().expect("label0")
    );
    assert_eq!(
        seen_label(2),
        popups["scanned"][1]["seenLabel"].as_str().expect("label1")
    );
    assert_eq!(seen_counts.len(), 2);

    let windows = vec![
        PopupWindow {
            process_id: 42,
            process_name: "notepad".into(),
            title: "Untitled - Notepad".into(),
        },
        PopupWindow {
            process_id: 42,
            process_name: "notepad".into(),
            title: "second window".into(),
        },
        PopupWindow {
            process_id: 43,
            process_name: "chrome".into(),
            title: "Example - Chrome".into(),
        },
        PopupWindow {
            process_id: 44,
            process_name: "explorer".into(),
            title: "ignored".into(),
        },
        PopupWindow {
            process_id: 45,
            process_name: "ShellExperienceHost".into(),
            title: "ignored".into(),
        },
        PopupWindow {
            process_id: 46,
            process_name: "FPM".into(),
            title: "ignored".into(),
        },
        PopupWindow {
            process_id: 47,
            process_name: "FPM.Helper".into(),
            title: "ignored".into(),
        },
        PopupWindow {
            process_id: 99,
            process_name: "self".into(),
            title: "own window".into(),
        },
    ];
    let mut seen_map = HashMap::new();
    seen_map.insert("notepad".to_owned(), 1_u32);
    seen_map.insert("chrome".to_owned(), 2_u32);
    let mut sources = group_popup_sources(&windows, 99, &allowed, &seen_map);
    let scanned: Vec<Value> = sources
        .iter()
        .map(|source| {
            json!({
                "processName": source.process_name,
                "windowTitle": source.window_title,
                "processId": source.process_id,
                "windowCount": source.window_count,
                "isAllowed": source.is_allowed,
                "seenCount": source.seen_count,
                "seenLabel": source.seen_label(),
            })
        })
        .collect();
    assert_eq!(Value::Array(scanned), popups["scanned"]);

    assert_eq!(
        popups["initialSummary"],
        "Scan to list apps that currently own visible windows."
    );
    assert_eq!(popups["initialAllowed"], json!(["acrobat"]));
    assert_eq!(
        popup_scan_summary(sources.len()),
        popups["scanSummary"].as_str().expect("scanSummary")
    );
    assert_eq!(popups["hasResults"], true);
    assert_eq!(popups["allowSummary"], popups["scanSummary"]);

    let notepad_index = sources
        .iter()
        .position(|source| source.process_name == "notepad")
        .expect("notepad");
    sources[notepad_index].is_allowed = true;
    assert_eq!(popups["notepadAllowed"], true);
    let mut after_allow = allowed.clone();
    after_allow.push(sources[notepad_index].process_name.clone());
    assert_eq!(
        Value::Array(
            sorted_allowed(&after_allow)
                .into_iter()
                .map(Value::String)
                .collect()
        ),
        popups["allowedAfterAllow"]
    );
    assert_eq!(
        popup_toggle_status("notepad", true),
        "notepad will be ignored on the next scan."
    );
    assert_eq!(
        popup_toggle_status("notepad", false),
        "notepad is no longer allowed and will be listed again."
    );

    assert_eq!(
        popup_revoke_status("acrobat"),
        popups["revokeSummary"].as_str().expect("revokeSummary")
    );
    assert_eq!(popups["allowedAfterRevoke"], json!(["notepad"]));
    assert_eq!(popups["hasAllowed"], true);

    assert_eq!(
        POPUP_CLEAR_SUMMARY,
        popups["clearSummary"].as_str().expect("clearSummary")
    );
    assert_eq!(
        POPUP_CLEAR_STATUS,
        popups["clearStatus"].as_str().expect("clearStatus")
    );
    assert_eq!(popups["hasAfterClear"], false);
    assert_eq!(popups["sourceCountAfterClear"], 0);

    let mut stored = BTreeMap::from([("oldapp".to_owned(), vec![1_i64])]);
    let now = 1_800_000_000_i64;
    let counts = record_sightings(&mut stored, &["notepad".to_owned()], now);
    assert_eq!(counts.get("notepad"), Some(&1));
    assert!(!stored.contains_key("oldapp"));
    let counts_again = record_sightings(&mut stored, &["notepad".to_owned()], now + 60);
    assert_eq!(counts_again.get("notepad"), Some(&2));
}
