// SPDX-License-Identifier: GPL-3.0-or-later
//! Catalog loading, English fallback, placeholders and the live language switch.

use fpm_i18n::{Catalog, Direction, ReviewState, embedded_catalog, is_right_to_left};

#[test]
fn embedded_catalog_holds_wave_one_languages() {
    let catalog = embedded_catalog();
    assert_eq!(catalog.languages(), vec!["en", "hi", "sd", "ur"]);
    assert_eq!(catalog.language(), "en");
    assert!(!catalog.right_to_left());
}

#[test]
fn english_serves_navigation_keys() {
    let catalog = embedded_catalog();
    assert_eq!(catalog.get("Home"), "Home");
    assert_eq!(catalog.get("Settings"), "Settings");
    assert_eq!(catalog.get("Page_home"), "Home");
}

#[test]
fn urdu_values_match_the_csharp_resources() {
    let catalog = embedded_catalog();
    assert_eq!(catalog.text("ur", "Home"), Some("ہوم"));
    assert_eq!(catalog.text("ur", "Settings"), Some("ترتیبات"));
    assert_eq!(catalog.status("ur", "Home"), ReviewState::Approved);
}

#[test]
fn missing_urdu_key_falls_back_to_english() {
    let catalog = embedded_catalog();
    // Present in English only; no draft exists for this C# accessibility key.
    assert_eq!(catalog.get("A11y_Agents_Agents"), "Detected AI agents list");
    assert_eq!(
        catalog.status("ur", "A11y_Agents_Agents"),
        ReviewState::Missing
    );
}

#[test]
fn urdu_draft_supplies_shell_text_until_english_review() {
    let mut catalog = embedded_catalog();
    assert_eq!(catalog.status("ur", "Page_process"), ReviewState::Draft);
    assert_eq!(catalog.text("ur", "Page_process"), None);
    catalog.set_language("ur");
    assert_eq!(catalog.get("Page_process"), "پروسیس");
    // Approved C# text is never replaced by a draft.
    assert_eq!(catalog.get("Home"), "ہوم");
}

#[test]
fn unknown_key_returns_the_key() {
    let catalog = embedded_catalog();
    assert_eq!(catalog.get("No.Such.Key"), "No.Such.Key");
    assert_eq!(catalog.get(""), "");
}

#[test]
fn live_switch_changes_every_lookup_without_a_restart() {
    let mut catalog = embedded_catalog();

    assert_eq!(catalog.get("Home"), "Home");

    let urdu = catalog.set_language("ur");
    assert_eq!(urdu.language, "ur");
    assert!(urdu.right_to_left);
    assert_eq!(urdu.direction, Direction::RightToLeft);
    assert_eq!(catalog.get("Home"), "ہوم");
    assert_eq!(catalog.get("Settings"), "ترتیبات");
    assert_eq!(catalog.get("Page_storage"), "اسٹوریج");
    assert_eq!(catalog.get("A11y_Agents_Agents"), "Detected AI agents list");

    let hindi = catalog.set_language("hi");
    assert_eq!(hindi.language, "hi");
    assert!(!hindi.right_to_left);
    assert_eq!(catalog.get("Page_home"), "होम");
    assert_eq!(catalog.get("Home"), "Home");

    let sindhi = catalog.set_language("sd");
    assert_eq!(sindhi.language, "sd");
    assert!(sindhi.right_to_left);
    assert_eq!(catalog.get("Page_home"), "هوم");

    let english = catalog.set_language("en");
    assert_eq!(english.language, "en");
    assert!(!english.right_to_left);
    assert_eq!(english.direction, Direction::LeftToRight);
    assert_eq!(catalog.get("Home"), "Home");
}

#[test]
fn full_urdu_tag_resolves_to_urdu() {
    let mut catalog = embedded_catalog();
    let applied = catalog.set_language("ur-PK");
    assert_eq!(applied.language, "ur");
    assert!(applied.right_to_left);
    assert_eq!(catalog.get("Home"), "ہوم");
}

#[test]
fn language_without_a_catalog_falls_back_to_english() {
    let mut catalog = embedded_catalog();
    let applied = catalog.set_language("fr");
    assert_eq!(applied.language, "en");
    assert!(!applied.right_to_left);
    assert_eq!(catalog.get("Home"), "Home");
}

#[test]
fn placeholders_are_replaced() {
    let mut catalog = embedded_catalog();
    catalog.set_language("ur");
    assert_eq!(
        catalog.format("ToastStart", &["OneDrive"]),
        "OneDrive ونڈوز کے ساتھ شروع ہوگا۔"
    );
    assert_eq!(
        catalog.format("ToastNoStart", &["OneDrive"]),
        "OneDrive ونڈوز کے ساتھ شروع نہیں ہوگا۔"
    );
    // The English baseline uses the same placeholder.
    assert_eq!(
        catalog.format_in("en", "ToastStart", &["OneDrive"]),
        "OneDrive will start with Windows."
    );
}

#[test]
fn missing_placeholder_argument_stays_visible() {
    let catalog = embedded_catalog();
    assert_eq!(
        catalog.format("ToastStart", &[]),
        "{0} will start with Windows."
    );
}

#[test]
fn direction_covers_the_plan_languages() {
    assert!(is_right_to_left("ur"));
    assert!(is_right_to_left("ur-PK"));
    assert!(is_right_to_left("sd"));
    assert!(is_right_to_left("ar"));
    assert!(is_right_to_left("fa"));
    assert!(is_right_to_left("ps"));
    assert!(is_right_to_left("pa-Arab"));
    assert!(is_right_to_left("sd-Arab"));
    assert!(!is_right_to_left("hi"));
    assert!(!is_right_to_left("en"));
    assert!(!is_right_to_left("en-US"));
}

#[test]
fn catalog_rejects_a_non_text_map() {
    let mut catalog = Catalog::new();
    let error = catalog.add_json("xx", r#"["a"]"#).unwrap_err();
    assert!(error.to_string().contains("not a text map"));

    let error = catalog.add_json("xx", r#"{"Key": 3}"#).unwrap_err();
    assert!(error.to_string().contains("must be a string"));

    let error = catalog.add_json("xx", "not json").unwrap_err();
    assert!(error.to_string().contains("not valid JSON"));
}

#[test]
fn catalog_loads_a_directory_of_catalogs() {
    let mut catalog = Catalog::new();
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/i18n");
    catalog
        .add_directory(&directory)
        .expect("data/i18n must load");
    assert_eq!(catalog.languages(), vec!["en", "hi", "sd", "ur"]);
    catalog.set_language("ur");
    assert_eq!(catalog.get("Home"), "ہوم");
}

#[test]
fn drafts_and_shell_catalogs_load_from_disk() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/i18n");
    let mut catalog = Catalog::new();
    catalog.add_directory(&root).expect("data/i18n must load");
    catalog
        .add_json_overlay(
            "en",
            &std::fs::read_to_string(root.join("shell/en.json")).expect("shell en"),
        )
        .expect("shell overlay");
    catalog
        .add_drafts_directory(&root.join("drafts"))
        .expect("drafts must load");
    assert_eq!(catalog.status("hi", "Shell_Language"), ReviewState::Draft);
    catalog.set_language("hi");
    assert_eq!(catalog.get("Shell_Language"), "भाषा");
}
