// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `boost-texts` golden vector exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{
    BOOST_BUTTON_TOOLTIP, BUSY_LABEL, CANCELLED_LABEL, CARD_TITLE, CONSENT_ALLOW_LABEL,
    CONSENT_CANCEL_LABEL, CONSENT_REMEMBER_LABEL, CONSENT_SKIP_LABEL, CONSENT_TITLE,
    ERROR_COMPACT_LABEL, ERROR_LABEL, IDLE_LABEL, INITIAL_BOOST_STATUS, INITIAL_RESULT_TEXT,
    MEMORY_USAGE_LABEL, RESULT_LABEL, SMART_OFF, SMART_TOGGLE_LABEL, SMART_TOGGLE_TOOLTIP,
    STATUS_AUTOMATIC_COMPLETE, STATUS_CANCELLED, STATUS_COMPLETE, STATUS_FAILED, TEMP_FILES_LABEL,
    smart_on_text,
};
use serde_json::Value;

const COMPONENT: &str = "fpm-system";
const BEHAVIOUR: &str = "boost-texts";

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("string field {key}"))
}

#[test]
fn boost_texts_vector_matches_the_oracle() {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("boost-texts golden file");
    assert_eq!(file.vectors.len(), 1);
    let expected = &file.vectors[0].expected;
    assert_eq!(IDLE_LABEL, text(expected, "idleLabel"));
    assert_eq!(BUSY_LABEL, text(expected, "busyLabel"));
    assert_eq!(RESULT_LABEL, text(expected, "resultLabel"));
    assert_eq!(ERROR_LABEL, text(expected, "errorLabel"));
    assert_eq!(CANCELLED_LABEL, text(expected, "cancelledLabel"));
    assert_eq!(ERROR_COMPACT_LABEL, text(expected, "errorCompactLabel"));
    assert_eq!(INITIAL_BOOST_STATUS, text(expected, "initialBoostStatus"));
    assert_eq!(INITIAL_RESULT_TEXT, text(expected, "initialResultText"));
    assert_eq!(smart_on_text(75), text(expected, "smartOn"));
    assert_eq!(SMART_OFF, text(expected, "smartOff"));
    assert_eq!(STATUS_CANCELLED, text(expected, "statusCancelled"));
    assert_eq!(STATUS_FAILED, text(expected, "statusFailed"));
    assert_eq!(STATUS_COMPLETE, text(expected, "statusComplete"));
    assert_eq!(
        STATUS_AUTOMATIC_COMPLETE,
        text(expected, "statusAutomaticComplete")
    );
    assert_eq!(
        CONSENT_REMEMBER_LABEL,
        text(expected, "consentRememberLabel")
    );
    assert_eq!(CONSENT_TITLE, text(expected, "consentTitle"));
    assert_eq!(CONSENT_ALLOW_LABEL, text(expected, "consentAllowLabel"));
    assert_eq!(CONSENT_SKIP_LABEL, text(expected, "consentSkipLabel"));
    assert_eq!(CONSENT_CANCEL_LABEL, text(expected, "consentCancelLabel"));
    assert_eq!(SMART_TOGGLE_LABEL, text(expected, "smartToggleLabel"));
    assert_eq!(SMART_TOGGLE_TOOLTIP, text(expected, "smartToggleTooltip"));
    assert_eq!(BOOST_BUTTON_TOOLTIP, text(expected, "boostButtonTooltip"));
    assert_eq!(CARD_TITLE, text(expected, "cardTitle"));
    assert_eq!(MEMORY_USAGE_LABEL, text(expected, "memoryUsageLabel"));
    assert_eq!(TEMP_FILES_LABEL, text(expected, "tempFilesLabel"));
}
