// SPDX-License-Identifier: GPL-3.0-or-later
//! Key-parity report against the English baseline (card V10-R1-04).

use fpm_i18n::embedded_catalog;

#[test]
fn parity_report_covers_every_non_english_catalog() {
    let catalog = embedded_catalog();
    let report = catalog.parity();

    assert_eq!(report.len(), 1);
    let urdu = &report[0];
    // `cargo test -p fpm-i18n --test parity -- --nocapture` prints this report.
    eprintln!("{}", urdu.summary());
    assert_eq!(urdu.language, "ur");
    assert_eq!(urdu.total, 1270);
    assert_eq!(urdu.translated, 26);
    assert_eq!(urdu.missing.len(), 1270 - 26);
    assert!(urdu.extra.is_empty(), "Urdu must not add keys of its own");
    assert_eq!(urdu.percent(), 2);
    assert_eq!(
        urdu.summary(),
        "ur: 26/1270 strings (2%), 0 keys not in English"
    );
}

#[test]
fn every_translated_urdu_key_exists_in_english() {
    let catalog = embedded_catalog();
    let translated = [
        "Apps",
        "Debloat",
        "Home",
        "Memory",
        "Protection",
        "Rules_Enabled",
        "Rules_Intro",
        "Rules_Reset",
        "Rules_SectionName",
        "Rules_Subtitle",
        "Rules_TestNow",
        "Rules_Threshold",
        "Rules_Title",
        "Settings",
        "Storage",
        "ToastNoStart",
        "ToastStart",
        "Toolbox",
        "Ui_39fc721248",
        "Ui_753a22b2eb",
        "Ui_9f2c4a7b1d",
        "Ui_9f2c4a7b1e",
        "Ui_9f2c4a7b1f",
        "Ui_9f2c4a7b20",
        "Ui_9f2c4a7b21",
        "Ui_bbfa773e5a",
    ];

    assert_eq!(translated.len(), 26);
    for key in translated {
        assert!(
            catalog.text("en", key).is_some(),
            "{key} needs an English fallback"
        );
        assert!(
            catalog.text("ur", key).is_some(),
            "{key} must stay translated"
        );
    }
    assert_eq!(
        catalog.parity()[0].missing.len(),
        catalog.parity()[0].total - translated.len()
    );
}

#[test]
fn missing_keys_are_sorted_and_start_with_the_accessibility_group() {
    let catalog = embedded_catalog();
    let missing = &catalog.parity()[0].missing;

    let mut sorted = missing.clone();
    sorted.sort();
    assert_eq!(&sorted, missing);
    assert_eq!(
        missing.first().map(String::as_str),
        Some("A11y_Agents_Agents")
    );
}
