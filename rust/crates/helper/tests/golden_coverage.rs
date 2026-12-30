// SPDX-License-Identifier: GPL-3.0-or-later
//! Guards the complete `fpm-helper` golden-vector inventory so a new behaviour file cannot be
//! skipped silently by the replay suites.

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
fn every_fpm_helper_golden_behaviour_is_replayed() {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let mut actual: BTreeMap<String, usize> = BTreeMap::new();
    for file in files {
        if file.component == "fpm-helper" {
            let previous = actual.insert(file.behaviour, file.vectors.len());
            assert!(previous.is_none(), "duplicate fpm-helper behaviour file");
        }
    }
    let expected = BTreeMap::from([
        ("helper-hosts-backup".to_owned(), 1_usize),
        ("helper-protocol".to_owned(), 1_usize),
    ]);
    assert_eq!(actual, expected, "fpm-helper golden behaviour inventory");
    let total: usize = actual.values().sum();
    assert_eq!(total, 2, "fpm-helper golden vector total");
}
