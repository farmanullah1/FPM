// SPDX-License-Identifier: GPL-3.0-or-later
//! Guards the complete `fpm-adb` golden-vector inventory (V10-R4-07).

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
fn every_fpm_adb_golden_behaviour_is_replayed() {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let mut actual = BTreeMap::new();
    for file in files {
        if file.component == "fpm-adb" {
            let previous = actual.insert(file.behaviour, file.vectors.len());
            assert!(previous.is_none(), "duplicate fpm-adb behaviour file");
        }
    }
    let expected = BTreeMap::from([
        ("adb-catalog".to_owned(), 1_usize),
        ("adb-commands".to_owned(), 1),
        ("adb-core".to_owned(), 1),
        ("adb-packages".to_owned(), 1),
    ]);
    assert_eq!(actual, expected, "fpm-adb golden behaviour inventory");
    let total: usize = actual.values().sum();
    assert_eq!(total, 4, "fpm-adb golden vector total");
}
