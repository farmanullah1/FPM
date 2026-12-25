// SPDX-License-Identifier: GPL-3.0-or-later
//! Guards the complete V10-R2-02 golden-vector inventory so a new `fpm-cleanup` file cannot be
//! skipped silently by the replay suites.

mod common;

use std::collections::BTreeMap;

use common::golden_files;

const EXPECTED_VECTORS: usize = 69;

#[test]
fn every_fpm_cleanup_golden_behaviour_is_replayed() {
    let files = golden_files();
    let mut actual: BTreeMap<&str, usize> = BTreeMap::new();
    for file in &files {
        let previous = actual.insert(file.behaviour.as_str(), file.vectors.len());
        assert!(
            previous.is_none(),
            "duplicate fpm-cleanup behaviour file {}",
            file.behaviour
        );
    }

    let expected = BTreeMap::from([
        ("byte-formatter", 1),
        ("cleanup-groups", 2),
        ("cleanup-health", 2),
        ("cleanup-modes", 1),
        ("cleanup-profiles", 2),
        ("cleanup-text", 3),
        ("deep-cleanup-window", 2),
        ("elevated-targets", 1),
        ("plan-approval", 8),
        ("plan-clarifications", 12),
        ("plan-freshness", 6),
        ("quarantine-history", 4),
        ("report-model", 3),
        ("rule-catalog-browsers-ai", 1),
        ("rule-catalog-dev-probable", 1),
        ("rule-catalog-empty", 1),
        ("safety-guard", 15),
        ("scanner-measure", 3),
        ("scanner-scan", 1),
    ]);

    assert_eq!(actual, expected, "fpm-cleanup golden behaviour inventory");
    let total: usize = actual.values().sum();
    assert_eq!(total, EXPECTED_VECTORS, "fpm-cleanup golden vector total");
}
