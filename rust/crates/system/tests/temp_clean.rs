// SPDX-License-Identifier: GPL-3.0-or-later
//! Safe-tier temp cleaner tests (card V10-R3-03): only files older than 48 hours count, and the
//! measuring pass never deletes anything.

use std::fs::{self, File};
use std::time::{Duration, SystemTime};

use fpm_system::{clean_temp_roots, measure_temp_roots};

fn scratch_root(name: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!(
        "fpm-temp-clean-{name}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos())
    ));
    fs::create_dir_all(&root).expect("scratch folder");
    root
}

fn write_dated(path: &std::path::Path, bytes: &[u8], modified: SystemTime) {
    let file = File::create(path).expect("create file");
    std::io::Write::write_all(&mut &file, bytes).expect("write file");
    file.set_modified(modified).expect("set modified time");
}

#[test]
fn measure_counts_old_files_and_changes_nothing() {
    let root = scratch_root("measure");
    let now = SystemTime::now();
    let old = now - Duration::from_hours(72);
    write_dated(&root.join("old.bin"), &[1, 2, 3, 4, 5], old);
    write_dated(&root.join("fresh.bin"), &[1, 2, 3, 4, 5, 6, 7], now);
    let measured = measure_temp_roots(std::slice::from_ref(&root), now);
    assert_eq!(measured, 5);
    assert!(root.join("old.bin").exists());
    assert!(root.join("fresh.bin").exists());
    fs::remove_dir_all(&root).ok();
}

#[test]
fn clean_removes_only_files_older_than_48_hours() {
    let root = scratch_root("clean");
    let now = SystemTime::now();
    let old = now - Duration::from_hours(49);
    write_dated(&root.join("old.bin"), &[9; 10], old);
    write_dated(&root.join("fresh.bin"), &[8; 4], now);
    let removed = clean_temp_roots(std::slice::from_ref(&root), now);
    assert_eq!(removed, 10);
    assert!(!root.join("old.bin").exists());
    assert!(root.join("fresh.bin").exists());
    fs::remove_dir_all(&root).ok();
}
