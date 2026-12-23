// SPDX-License-Identifier: GPL-3.0-or-later
//! Draft side files, review labels, plural forms, coverage and shaping strings (V10-R1-10).

use std::collections::BTreeSet;

use fpm_i18n::{Catalog, ReviewState, SHELL_ENGLISH_JSON, embedded_catalog};
use serde_json::Value;

fn shell_keys() -> BTreeSet<String> {
    let value: Value = serde_json::from_str(SHELL_ENGLISH_JSON).expect("shell en JSON");
    value
        .as_object()
        .expect("shell en object")
        .keys()
        .cloned()
        .collect()
}

#[test]
fn draft_side_files_carry_review_draft_and_do_not_touch_approved_text() {
    let catalog = embedded_catalog();
    for language in ["ur", "hi", "sd"] {
        let info = catalog.language_info(language).expect("wave-1 language");
        let drafts = if language == "ur" { 84 } else { 83 };
        assert_eq!(info.draft, drafts, "{language} draft count");
        assert!(info.needs_review, "{language} must be marked for review");
        assert_eq!(
            catalog.status(language, "Shell_Language"),
            ReviewState::Draft
        );
    }
    let urdu = catalog.language_info("ur").expect("urdu");
    assert_eq!(urdu.approved, 25);
    let english = catalog.language_info("en").expect("english");
    assert!(!english.needs_review);
    assert_eq!(english.draft, 0);
    assert_eq!(english.missing, 0);
}

#[test]
fn every_shell_english_key_has_a_draft_in_every_wave_one_language() {
    let catalog = embedded_catalog();
    let keys = shell_keys();
    assert_eq!(keys.len(), 83);
    for language in ["ur", "hi", "sd"] {
        let strings = catalog.shell_strings(language);
        assert_eq!(strings.len(), keys.len());
        for key in &keys {
            let text = strings.get(key).expect("shell string present");
            let english = catalog.text("en", key).expect("english baseline");
            assert_ne!(text, english, "{language} {key} needs a real draft");
            assert!(
                !text.trim().is_empty(),
                "{language} {key} must not be empty"
            );
        }
    }
}

#[test]
fn approved_urdu_keys_are_not_duplicated_in_the_draft_file() {
    let catalog = embedded_catalog();
    for key in [
        "Home",
        "Settings",
        "Protection",
        "Storage",
        "Apps",
        "Toolbox",
        "Memory",
    ] {
        assert_eq!(catalog.status("ur", key), ReviewState::Approved);
        assert!(catalog.draft_text("ur", key).is_none());
    }
    // V10-R1-11 renamed Debloat to Windows extras, so the old approved Urdu label is now a draft.
    assert_eq!(catalog.status("ur", "Debloat"), ReviewState::Draft);
    assert!(catalog.text("ur", "Debloat").is_none());
    assert!(catalog.draft_text("ur", "Debloat").is_some());
    assert!(catalog.resolved_text("ur", "Debloat").is_some());
}

#[test]
fn draft_loader_rejects_missing_review_tag_or_wrong_language() {
    let mut catalog = Catalog::new();
    let no_tag = r#"{"language":"ur","strings":{"Home":"گھر"}}"#;
    let error = catalog.add_draft_json("ur", no_tag).unwrap_err();
    assert!(error.to_string().contains("review"));

    let wrong = r#"{"review":"draft","language":"hi","strings":{}}"#;
    let error = catalog.add_draft_json("ur", wrong).unwrap_err();
    assert!(error.to_string().contains("declares language"));

    let bad_value = r#"{"review":"draft","language":"ur","strings":{"Home":4}}"#;
    let error = catalog.add_draft_json("ur", bad_value).unwrap_err();
    assert!(error.to_string().contains("must be a string"));
}

#[test]
fn draft_does_not_override_approved_and_language_without_draft_stays_approved() {
    let mut catalog = Catalog::new();
    catalog
        .add_json("en", r#"{"Hello":"Hello","Bye":"Bye"}"#)
        .expect("en");
    catalog.add_json("ur", r#"{"Hello":"ہیلو"}"#).expect("ur");
    catalog
        .add_draft_json(
            "ur",
            r#"{"review":"draft","language":"ur","strings":{"Hello":"DRAFT","Bye":"خدا حافظ"}}"#,
        )
        .expect("draft");
    assert_eq!(catalog.status("ur", "Hello"), ReviewState::Approved);
    assert_eq!(catalog.status("ur", "Bye"), ReviewState::Draft);
    catalog.set_language("ur");
    assert_eq!(catalog.get("Hello"), "ہیلو");
    assert_eq!(catalog.get("Bye"), "خدا حافظ");
}

#[test]
fn plural_forms_choose_one_or_other_in_every_wave_one_language() {
    let mut catalog = embedded_catalog();
    assert_eq!(
        catalog.plural_in("en", "Shell_FeaturesCount", 1),
        "1 feature on"
    );
    assert_eq!(
        catalog.plural_in("en", "Shell_FeaturesCount", 19),
        "19 features on"
    );
    assert_eq!(
        catalog.plural_in("ur", "Shell_FeaturesCount", 1),
        "1 خصوصیت آن"
    );
    assert_eq!(
        catalog.plural_in("ur", "Shell_FeaturesCount", 19),
        "19 خصوصیات آن"
    );
    assert_eq!(
        catalog.plural_in("hi", "Shell_FeaturesCount", 2),
        "2 सुविधाएँ चालू"
    );
    assert_eq!(
        catalog.plural_in("sd", "Shell_FeaturesCount", 2),
        "2 خاصيتون آن"
    );
    catalog.set_language("hi");
    assert_eq!(catalog.plural("Shell_FeaturesCount", 1), "1 सुविधा चालू");
    assert_eq!(catalog.plural("Shell_FeaturesCount", 3), "3 सुविधाएँ चालू");
}

#[test]
fn plural_falls_back_to_base_key_and_leaves_missing_number_visible() {
    let mut catalog = Catalog::new();
    catalog
        .add_json("en", r#"{"Items":"{0} items","One":{"a":1}}"#)
        .expect_err("nested values are rejected");
    catalog
        .add_json("en", r#"{"Items":"{0} items"}"#)
        .expect("en");
    assert_eq!(catalog.plural_in("en", "Items", 1), "1 items");
    catalog
        .add_json("ur", r#"{"Items":"{count} اشیاء"}"#)
        .expect("ur");
    assert_eq!(catalog.plural_in("ur", "Items", 0), "0 اشیاء");
    assert_eq!(catalog.plural_in("ur", "Unknown", 2), "Unknown.other");
}

#[test]
fn language_options_are_in_wave_one_order_with_review_state() {
    let catalog = embedded_catalog();
    let options = catalog.language_options();
    let tags: Vec<&str> = options.iter().map(|info| info.tag.as_str()).collect();
    assert_eq!(tags, vec!["en", "ur", "hi", "sd"]);
    assert_eq!(options[0].english_name, "English");
    assert_eq!(options[1].native_name, "اردو");
    assert_eq!(options[2].native_name, "हिन्दी");
    assert_eq!(options[3].native_name, "سنڌي");
    assert!(options[1].right_to_left);
    assert!(!options[2].right_to_left);
    assert!(options[3].right_to_left);
    assert!(options[1].needs_review);
    assert!(options[2].needs_review);
    assert!(options[3].needs_review);
}

#[test]
fn low_coverage_does_not_remove_a_language_from_the_selector() {
    let catalog = embedded_catalog();
    assert!(catalog.language_info("hi").is_some());
    assert!(catalog.language_info("sd").is_some());
    let mut copy = catalog;
    copy.set_language("sd");
    assert_eq!(copy.language(), "sd");
    assert_eq!(copy.get("Page_settings"), "سيٽنگون");
    // Untranslated strings stay on English fallback instead of blocking selection.
    assert_eq!(copy.get("A11y_Agents_Agents"), "Detected AI agents list");
}

#[test]
fn shaping_strings_match_script_ranges_and_catalog_drafts() {
    let catalog = embedded_catalog();
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/i18n/shaping.json");
    let raw = std::fs::read_to_string(path).expect("shaping.json must exist");
    let value: Value = serde_json::from_str(&raw).expect("shaping.json must be valid");
    let samples = value["samples"].as_array().expect("samples array");
    assert_eq!(samples.len(), 4);
    for sample in samples {
        let language = sample["language"].as_str().expect("language");
        let text = sample["text"].as_str().expect("text");
        assert_ne!(text, "");
        assert!(
            text.chars().any(|ch| match language {
                "hi" => ('\u{0900}'..='\u{097F}').contains(&ch),
                _ => ('\u{0600}'..='\u{06FF}').contains(&ch),
            }),
            "{language} sample needs script characters"
        );
        assert!(
            text.chars().any(|ch| ch.is_ascii_digit()),
            "digits stay Western"
        );
    }
    let keys = value["catalog_keys"]
        .as_array()
        .expect("catalog_keys array");
    for item in keys {
        let language = item["language"].as_str().expect("language");
        let key = item["key"].as_str().expect("key");
        let text = item["text"].as_str().expect("text");
        assert_eq!(
            catalog.resolved_text(language, key),
            Some(text),
            "{language} {key} must match the shaping reference"
        );
    }
}
