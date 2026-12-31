// SPDX-License-Identifier: GPL-3.0-or-later
//! Guards the complete `fpm-debloat-win` golden-vector inventory (V10-R4-05).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

#[test]
fn every_fpm_debloat_win_golden_behaviour_is_replayed() {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let mut actual: BTreeMap<String, usize> = BTreeMap::new();
    for file in files {
        if file.component == "fpm-debloat-win" {
            let previous = actual.insert(file.behaviour, file.vectors.len());
            assert!(
                previous.is_none(),
                "duplicate fpm-debloat-win behaviour file"
            );
        }
    }
    let expected = BTreeMap::from([
        ("debloat-catalog".to_owned(), 1_usize),
        ("debloat-cli".to_owned(), 1),
        ("debloat-cli-output".to_owned(), 1),
        ("debloat-engine-already-applied".to_owned(), 1),
        ("debloat-engine-apply-success-undo".to_owned(), 1),
        ("debloat-engine-detect-cancelled".to_owned(), 1),
        ("debloat-engine-detect-failed".to_owned(), 1),
        ("debloat-engine-mid-run-failure-rollback".to_owned(), 1),
        ("debloat-engine-nothing-runnable".to_owned(), 1),
        ("debloat-engine-restore-created".to_owned(), 1),
        ("debloat-engine-restore-skipped-failed".to_owned(), 1),
        ("debloat-engine-restore-skipped-off".to_owned(), 1),
        ("debloat-journal".to_owned(), 1),
        ("debloat-page".to_owned(), 1),
        ("debloat-planner-embedded".to_owned(), 1),
        ("debloat-planner-synthetic".to_owned(), 1),
        ("debloat-presets".to_owned(), 1),
        ("debloat-restore-guard".to_owned(), 1),
        ("debloat-targets".to_owned(), 1),
        ("debloat-view".to_owned(), 1),
    ]);
    assert_eq!(
        actual, expected,
        "fpm-debloat-win golden behaviour inventory"
    );
    let total: usize = actual.values().sum();
    assert_eq!(total, 20, "fpm-debloat-win golden vector total");
}
