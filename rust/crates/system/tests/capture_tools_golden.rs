// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the C#-exported notification centre and capture-tool golden vectors (card V10-R3-12).

use std::path::Path;

use fpm_golden::load_golden_dir;
use fpm_system::{
    FOCUS_COMPLETE, FOCUS_COMPLETE_QUIET, FOCUS_READY, FOCUS_RUNNING, FocusTimer, HASH_CHOOSE_FILE,
    HASH_READY, NOTIFICATION_TYPES, NotificationEntry, NotificationKind, add_entry,
    automation_name, balloon_target, clear_entries, hash_status, kind_label, mark_all_read,
    normalize_hash, unread_count, validate_resize,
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
fn notification_golden_is_replayed() {
    let expected = golden("notifications");
    let catalog = expected["catalog"].as_array().expect("catalog");
    assert_eq!(catalog.len(), NOTIFICATION_TYPES.len());
    for (index, row) in catalog.iter().enumerate() {
        let actual = &NOTIFICATION_TYPES[index];
        assert_eq!(
            u64::from(actual.kind.number()),
            row["kind"].as_u64().expect("kind")
        );
        assert_eq!(actual.label, text(row, "label"));
        assert_eq!(actual.description, text(row, "description"));
    }
    for row in expected["routes"].as_array().expect("routes") {
        let kind = NotificationKind::from_number(
            u8::try_from(row["kind"].as_u64().expect("kind")).expect("kind"),
        )
        .expect("kind");
        let target = balloon_target(kind);
        assert_eq!(
            target.page_key.map(str::to_owned),
            row["pageKey"].as_str().map(str::to_owned)
        );
        assert_eq!(
            target.surface_key.map(str::to_owned),
            row["surfaceKey"].as_str().map(str::to_owned)
        );
    }
    let mut entries: Vec<NotificationEntry> = Vec::new();
    add_entry(
        &mut entries,
        "a".to_owned(),
        NotificationKind::Boost,
        "Boost",
        "First",
        "t",
    );
    add_entry(
        &mut entries,
        "b".to_owned(),
        NotificationKind::Cleanup,
        "Cleanup finished",
        "128 MB released.",
        "t",
    );
    assert_eq!(
        unread_count(&entries) as u64,
        expected["unreadAfterTwo"].as_u64().expect("unread")
    );
    assert_eq!(
        automation_name(&entries[0]),
        text(&expected, "topAutomation")
    );
    assert_eq!(kind_label(entries[0].kind), text(&expected, "topLabel"));
    assert_eq!(
        entries[0].title == "Cleanup finished",
        expected["newestFirst"].as_bool().expect("newest")
    );
    assert!(mark_all_read(&mut entries));
    assert_eq!(
        unread_count(&entries) as u64,
        expected["unreadAfterRead"].as_u64().expect("unread")
    );
    assert!(expected["markAllChanges"].as_bool().expect("changes"));
    for index in 0..55 {
        add_entry(
            &mut entries,
            format!("h-{index}"),
            NotificationKind::HealthCheck,
            &format!("Health {index}"),
            &format!("Message {index}"),
            "t",
        );
    }
    assert_eq!(
        entries.len() as u64,
        expected["cappedCount"].as_u64().expect("count")
    );
    assert_eq!(entries[0].title, text(&expected, "cappedTop"));
    assert_eq!(
        entries[entries.len() - 1].title,
        text(&expected, "cappedOldest")
    );
    assert!(clear_entries(&mut entries));
    assert_eq!(
        entries.len() as u64,
        expected["clearedCount"].as_u64().expect("cleared")
    );
}

#[test]
fn capture_tools_golden_is_replayed() {
    let expected = golden("capture-tools");
    let results = expected["hashResults"].as_array().expect("hash");
    let sha256 = text(&results[0], "sha256");
    let sha1 = text(&results[0], "sha1");
    let md5 = text(&results[0], "md5");
    assert_eq!(
        hash_status(&normalize_hash(""), &sha256, &sha1, &md5),
        text(&results[0], "message")
    );
    let lower_sha256 = format!("0x{}", sha256.to_lowercase());
    assert_eq!(
        hash_status(&normalize_hash(&lower_sha256), &sha256, &sha1, &md5),
        text(&results[1], "message")
    );
    let prefix = &sha1[..8];
    assert_eq!(
        hash_status(&normalize_hash(prefix), &sha256, &sha1, &md5),
        text(&results[2], "message")
    );
    assert_eq!(
        hash_status(&normalize_hash("deadbeef"), &sha256, &sha1, &md5),
        text(&results[3], "message")
    );
    assert_eq!(HASH_CHOOSE_FILE, text(&results[4], "message"));
    assert_eq!(HASH_READY, text(&expected, "hashReady"));
    assert_eq!(FOCUS_READY, text(&expected, "focusReady"));
    assert_eq!(FOCUS_RUNNING, text(&expected, "focusRunning"));
    assert_eq!(FOCUS_COMPLETE, text(&expected, "focusComplete"));
    assert_eq!(FOCUS_COMPLETE_QUIET, text(&expected, "focusCompleteQuiet"));

    let mut timer = FocusTimer::default();
    let focus_rows = expected["focus"].as_array().expect("focus");
    for row in focus_rows {
        match text(row, "case").as_str() {
            "initial" => {}
            "start_25" => timer.start(25),
            "paused" | "resumed" => timer.toggle_pause(),
            "reset" => timer.reset(),
            "start_90" => timer.start(90),
            "start_0" => timer.start(0),
            "start_999" => timer.start(999),
            other => panic!("unknown focus case {other}"),
        }
        assert_eq!(
            timer.is_running(),
            row["running"].as_bool().expect("running")
        );
        assert_eq!(
            timer.is_complete(),
            row["complete"].as_bool().expect("complete")
        );
        let remaining_text = timer.remaining_text();
        assert_eq!(remaining_text.len(), 5);
        assert!(row["remainingSeconds"].as_i64().expect("remaining") >= 0);
    }

    let resize_cases = expected["resizeValidation"].as_array().expect("resize");
    let check = |name: &str, result: Result<(), String>| {
        let row = resize_cases
            .iter()
            .find(|row| text(row, "case") == name)
            .unwrap_or_else(|| panic!("missing resize case {name}"));
        assert!(!row["success"].as_bool().expect("success"), "{name}");
        assert_eq!(result.unwrap_err(), text(row, "message"), "{name}");
    };
    check(
        "missing_input",
        validate_resize(false, "none.png", "r.png", false, 100, 90),
    );
    check(
        "bad_extension",
        validate_resize(true, "in.png", "r.webp", false, 100, 90),
    );
    check(
        "same_path",
        validate_resize(true, "in.png", "in.png", false, 100, 90),
    );
    check(
        "output_exists",
        validate_resize(true, "in.png", "out.png", true, 100, 90),
    );
    check(
        "max_side_low",
        validate_resize(true, "in.png", "r1.png", false, 15, 90),
    );
    check(
        "quality_low",
        validate_resize(true, "in.png", "r2.png", false, 100, 9),
    );
}
