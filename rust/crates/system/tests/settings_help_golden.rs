// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the C#-exported Settings, Home tips, Feedback and Privacy golden vectors
//! (`fpm-system/settings-sections.json`, `home-tips.json`, `feedback-compose.json`,
//! `privacy-report.json`) against the pure `fpm-system` logic (card V10-R3-11).

use std::path::Path;

use fpm_golden::load_golden_dir;
use fpm_system::{
    DiagnosticInput, FeedbackDraft, HOME_TIPS, INSTALLED_MODE_REASON, INSTALLED_MODE_TEXT,
    NETWORK_TEXT, NOT_STORED_TEXT, PrivacyReport, SETTINGS_SECTIONS, build_bundle_markdown,
    build_diagnostic_summary, build_issue_body, build_issue_title, build_issue_url,
    describe_locations, format_n0, is_supported_screenshot_extension, next_tip_index,
    screenshot_detail, section_matches, section_reset_status,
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

fn diagnostic(value: &Value) -> DiagnosticInput {
    DiagnosticInput {
        version: text(value, "version"),
        commit: text(value, "commit"),
        channel: text(value, "channel"),
        runtime: text(value, "runtime"),
        windows: text(value, "windows"),
        available: value["available"].as_bool().expect("available"),
        unavailable_reason: text(value, "unavailableReason"),
        cpu_text: text(value, "cpuText"),
        working_set_text: text(value, "workingSetText"),
        private_text: text(value, "privateText"),
        threads_text: text(value, "threadsText"),
        handles_text: text(value, "handlesText"),
        heap_text: text(value, "heapText"),
        uptime_text: text(value, "uptimeText"),
        collections_text: text(value, "collectionsText"),
        sampled_text: text(value, "sampledText"),
    }
}

#[test]
fn settings_sections_golden_is_replayed() {
    let expected = golden("settings-sections");
    let sections = expected["sections"].as_array().expect("sections");
    assert_eq!(sections.len(), SETTINGS_SECTIONS.len());
    for (index, section) in sections.iter().enumerate() {
        assert_eq!(SETTINGS_SECTIONS[index].key, text(section, "key"));
        assert_eq!(SETTINGS_SECTIONS[index].title, text(section, "title"));
        assert_eq!(SETTINGS_SECTIONS[index].keywords, text(section, "keywords"));
    }
    for case in expected["matches"].as_array().expect("matches") {
        let query = text(case, "query");
        let key = text(case, "key");
        let want = case["expected"].as_bool().expect("expected");
        assert_eq!(
            section_matches(&key, &query),
            want,
            "key={key} query={query}"
        );
    }
    assert_eq!(
        section_reset_status("privacy"),
        text(&expected, "resetStatusPrivacy")
    );
}

#[test]
fn home_tips_golden_is_replayed() {
    let expected = golden("home-tips");
    let tips = expected["tips"].as_array().expect("tips");
    assert_eq!(tips.len(), HOME_TIPS.len());
    for (index, tip) in tips.iter().enumerate() {
        assert_eq!(HOME_TIPS[index].title, text(tip, "title"));
        assert_eq!(HOME_TIPS[index].body, text(tip, "body"));
        assert_eq!(HOME_TIPS[index].link_text, text(tip, "linkText"));
        assert_eq!(HOME_TIPS[index].action, text(tip, "action"));
    }
    assert!(expected["showOnHomeByDefault"].as_bool().expect("flag"));
    let last = HOME_TIPS.len() - 1;
    assert_eq!(
        next_tip_index(last) as u64,
        expected["nextAfterLast"].as_u64().expect("next")
    );
}

#[test]
fn feedback_compose_golden_is_replayed() {
    let expected = golden("feedback-compose");
    assert_eq!(
        build_diagnostic_summary(&diagnostic(&expected["availableInput"])),
        text(&expected, "diagnosticAvailable")
    );
    assert_eq!(
        build_diagnostic_summary(&diagnostic(&expected["unavailableInput"])),
        text(&expected, "diagnosticUnavailable")
    );

    let draft = FeedbackDraft {
        problem_type: "Bug or crash".to_owned(),
        summary: "  Scan list is empty  ".to_owned(),
        description: "I pressed Scan and the list stayed empty.".to_owned(),
        include_diagnostics: true,
    };
    let summary = text(&expected, "diagnosticAvailable");
    let created = text(&expected, "createdLocal");
    assert_eq!(
        build_bundle_markdown(&draft, &summary, Some("shot.png"), &created),
        text(&expected, "bundleMarkdown")
    );
    let mut no_diag = draft.clone();
    no_diag.include_diagnostics = false;
    assert_eq!(
        build_bundle_markdown(&no_diag, &summary, None, &created),
        text(&expected, "bundleMarkdownNoDiagnostics")
    );
    assert_eq!(build_issue_title(&draft), text(&expected, "issueTitle"));
    let body = build_issue_body(&draft, &summary, Some("shot.png"));
    assert_eq!(body, text(&expected, "issueBody"));
    let body_no_shot = build_issue_body(&draft, &summary, None);
    assert_eq!(body_no_shot, text(&expected, "issueBodyNoScreenshot"));
    assert_eq!(
        build_issue_url(&build_issue_title(&draft), &body_no_shot),
        text(&expected, "issueUrl")
    );
    let long = FeedbackDraft {
        description: "word ".repeat(1300),
        ..draft.clone()
    };
    assert_eq!(
        build_issue_body(&long, &summary, None),
        text(&expected, "issueBodyLong")
    );

    let details = expected["screenshotDetails"].as_array().expect("details");
    assert_eq!(screenshot_detail(None, None), text_from(&details[0]));
    assert_eq!(
        screenshot_detail(Some("shot.png"), Some(2048)),
        text_from(&details[1])
    );
    assert_eq!(
        screenshot_detail(Some("shot.png"), None),
        text_from(&details[2])
    );

    for case in expected["screenshotExtensions"].as_array().expect("ext") {
        assert_eq!(
            is_supported_screenshot_extension(&text(case, "name")),
            case["supported"].as_bool().expect("supported")
        );
    }
}

fn text_from(value: &Value) -> String {
    value.as_str().expect("string").to_owned()
}

#[test]
fn privacy_report_golden_is_replayed() {
    let expected = golden("privacy-report");
    let max_bytes = 2_i64 * 1024 * 1024 * 1024;
    let locations = describe_locations("C:\\Data", 7, max_bytes);
    let rows = expected["locations"].as_array().expect("locations");
    assert_eq!(rows.len(), locations.len());
    for (index, row) in rows.iter().enumerate() {
        let location = &locations[index];
        assert_eq!(location.key, text(row, "key"));
        assert_eq!(location.label, text(row, "label"));
        assert_eq!(location.path, text(row, "path"));
        assert_eq!(
            location.is_folder,
            row["isFolder"].as_bool().expect("folder")
        );
        assert_eq!(location.retention, text(row, "retention"));
        assert_eq!(location.detail, text(row, "detail"));
    }
    let report = PrivacyReport {
        data_root: text(&expected, "dataRoot"),
        mode_text: INSTALLED_MODE_TEXT.to_owned(),
        mode_reason: INSTALLED_MODE_REASON.to_owned(),
        locations: Vec::new(),
        network_text: NETWORK_TEXT.to_owned(),
        not_stored_text: NOT_STORED_TEXT.to_owned(),
    };
    assert_eq!(report.data_root, text(&expected, "dataRoot"));
    assert_eq!(report.mode_text, text(&expected, "modeText"));
    assert_eq!(report.mode_reason, text(&expected, "modeReason"));
    assert_eq!(report.network_text, text(&expected, "networkText"));
    assert_eq!(report.not_stored_text, text(&expected, "notStoredText"));
    assert_eq!(
        format!("{} location(s) listed.", locations.len()),
        text(&expected, "locationCountText")
    );

    let statuses = expected["statusTexts"].as_array().expect("statuses");
    let logs = locations[2].clone();
    let make = |exists: bool, bytes: i64, files: i64, reason: Option<&str>| {
        fpm_system::DataLocationStatus {
            location: logs.clone(),
            exists,
            bytes,
            files,
            unavailable_reason: reason.map(str::to_owned),
        }
    };
    let cases = [
        ("missing", make(false, 0, 0, None)),
        ("folder", make(true, 2048, 1234, None)),
        (
            "file",
            fpm_system::DataLocationStatus {
                location: locations[1].clone(),
                exists: true,
                bytes: 2048,
                files: 1,
                unavailable_reason: None,
            },
        ),
        ("denied", make(false, 0, 0, Some("Access is denied"))),
    ];
    for (name, status) in &cases {
        let row = statuses
            .iter()
            .find(|row| text(row, "case") == *name)
            .unwrap_or_else(|| panic!("missing status {name}"));
        assert_eq!(status.size_text(), text(row, "size"), "{name}");
        assert_eq!(status.exists_text(), text(row, "exists"), "{name}");
    }
    let n0 = statuses
        .iter()
        .find(|row| text(row, "case") == "n0")
        .expect("n0");
    assert_eq!(format_n0(1_234_567), text(n0, "text"));
}
