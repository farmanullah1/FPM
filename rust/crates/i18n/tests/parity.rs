// SPDX-License-Identifier: GPL-3.0-or-later
//! Key-parity report against the English baseline (cards V10-R1-04 and V10-R1-10).

use fpm_i18n::embedded_catalog;

fn report_for<'a>(report: &'a [fpm_i18n::KeyParity], language: &str) -> &'a fpm_i18n::KeyParity {
    report
        .iter()
        .find(|item| item.language == language)
        .expect("language must have a parity row")
}

#[test]
fn parity_report_covers_every_non_english_catalog() {
    let catalog = embedded_catalog();
    let report = catalog.parity();

    assert_eq!(report.len(), 3);
    let urdu = report_for(&report, "ur");
    // `cargo test -p fpm-i18n --test parity -- --nocapture` prints this report.
    eprintln!("{}", catalog.coverage_report());
    assert_eq!(urdu.total, 1353);
    assert_eq!(urdu.translated, 26 + 83);
    assert_eq!(urdu.draft, 83);
    assert_eq!(urdu.missing.len(), 1270 - 26);
    assert!(urdu.extra.is_empty(), "Urdu must not add keys of its own");
    assert_eq!(urdu.percent(), 8);
    assert_eq!(
        urdu.summary(),
        "ur: 109/1353 strings (8%), 83 draft, 0 keys not in English"
    );
    assert_eq!(
        catalog.coverage_report(),
        "Language coverage report (1353 English baseline keys)\n\
         en (English): 1353/1353 strings (100%): 1353 approved, 0 draft, 0 English fallback, reviewed\n\
         ur (Urdu): 109/1353 strings (8%): 26 approved, 83 draft, 1244 English fallback, needs review\n\
         hi (Hindi): 83/1353 strings (6%): 0 approved, 83 draft, 1270 English fallback, needs review\n\
         sd (Sindhi): 83/1353 strings (6%): 0 approved, 83 draft, 1270 English fallback, needs review"
    );
}

#[test]
fn every_translated_urdu_key_exists_in_english() {
    let catalog = embedded_catalog();
    let approved = [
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

    assert_eq!(approved.len(), 26);
    for key in approved {
        assert!(
            catalog.text("en", key).is_some(),
            "{key} needs an English fallback"
        );
        assert!(
            catalog.text("ur", key).is_some(),
            "{key} must stay approved in Urdu"
        );
    }
    let report = catalog.parity();
    let urdu = report_for(&report, "ur");
    assert_eq!(urdu.missing.len(), urdu.total - urdu.translated);
}

#[test]
fn missing_keys_are_sorted_and_start_with_the_accessibility_group() {
    let catalog = embedded_catalog();
    let report = catalog.parity();
    for row in &report {
        let mut sorted = row.missing.clone();
        sorted.sort();
        assert_eq!(sorted, row.missing);
        assert_eq!(
            row.missing.first().map(String::as_str),
            Some("A11y_Agents_Agents")
        );
    }
}
