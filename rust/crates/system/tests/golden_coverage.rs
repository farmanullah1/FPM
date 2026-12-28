// SPDX-License-Identifier: GPL-3.0-or-later
//! Guards the `fpm-system` golden-vector inventory so no behaviour file is skipped silently.

use std::collections::BTreeMap;
use std::path::Path;

use fpm_golden::load_golden_dir;

#[test]
fn every_fpm_system_golden_behaviour_is_replayed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    let mut actual: BTreeMap<String, usize> = BTreeMap::new();
    for file in files {
        if file.component == "fpm-system" {
            actual.insert(file.behaviour, file.vectors.len());
        }
    }
    let expected = BTreeMap::from([
        ("app-leftovers".to_owned(), 1_usize),
        ("app-updates".to_owned(), 1_usize),
        ("app-usage".to_owned(), 1_usize),
        ("apps-hub".to_owned(), 1_usize),
        ("appx".to_owned(), 1_usize),
        ("agents-catalog".to_owned(), 1_usize),
        ("agents-models".to_owned(), 1_usize),
        ("agents-report".to_owned(), 1_usize),
        ("agents-sandbox".to_owned(), 1_usize),
        ("boost-consent".to_owned(), 1_usize),
        ("boost-runs".to_owned(), 1_usize),
        ("boost-texts".to_owned(), 1_usize),
        ("boost-visual".to_owned(), 1_usize),
        ("boot-time".to_owned(), 2_usize),
        ("feedback-compose".to_owned(), 1_usize),
        ("capture-tools".to_owned(), 1_usize),
        ("home-tips".to_owned(), 1_usize),
        ("notifications".to_owned(), 1_usize),
        ("text-cleaner".to_owned(), 1_usize),
        ("unit-colors".to_owned(), 1_usize),
        ("toolbox-catalog".to_owned(), 1_usize),
        ("toolbox-layout".to_owned(), 1_usize),
        ("toolbox-shortcuts".to_owned(), 1_usize),
        ("privacy-report".to_owned(), 1_usize),
        ("settings-sections".to_owned(), 1_usize),
        ("deep-uninstall".to_owned(), 1_usize),
        ("files-ordering".to_owned(), 1_usize),
        ("files-rules".to_owned(), 1_usize),
        ("growth-watch".to_owned(), 1_usize),
        ("growth-watch-forecasts".to_owned(), 1_usize),
        ("growth-watch-texts".to_owned(), 1_usize),
        ("health-cards".to_owned(), 1_usize),
        ("health-cards-stopped".to_owned(), 1_usize),
        ("health-check".to_owned(), 1_usize),
        ("health-markdown".to_owned(), 1_usize),
        ("health-score".to_owned(), 1_usize),
        ("health-score-deductions".to_owned(), 1_usize),
        ("health-score-edges".to_owned(), 1_usize),
        ("health-score-unavailable".to_owned(), 1_usize),
        ("health-verdicts".to_owned(), 1_usize),
        ("memory".to_owned(), 3_usize),
        ("process".to_owned(), 2_usize),
        ("protection".to_owned(), 1_usize),
        ("protection-popups".to_owned(), 1_usize),
        ("restore-troubleshoot".to_owned(), 1_usize),
        ("startup".to_owned(), 2_usize),
        ("storage-map".to_owned(), 1_usize),
        ("storage-map-texts".to_owned(), 1_usize),
    ]);
    assert_eq!(actual, expected, "fpm-system golden behaviour inventory");
}
