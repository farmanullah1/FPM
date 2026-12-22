// SPDX-License-Identifier: GPL-3.0-or-later
//! A planted panic writes one redacted report file (card V10-R1-05, done-when).
//!
//! This file is its own test binary because the panic hook is process-global.

use std::path::Path;

use fpm_diag::{install_panic_hook, report_folder};

fn reports(folder: &Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(folder)
        .expect("report folder must exist")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("crash-"))
        })
        .collect();
    files.sort();
    files
}

#[test]
fn planted_panic_writes_a_redacted_report() {
    let folder = tempfile::TempDir::new().unwrap();
    install_panic_hook(folder.path());
    assert_eq!(report_folder().as_deref(), Some(folder.path()));

    let result = std::panic::catch_unwind(|| {
        panic!("planted failure while reading C:\\Users\\farman\\Documents\\plan.txt");
    });
    assert!(result.is_err(), "the panic must still propagate");

    let files = reports(folder.path());
    assert_eq!(files.len(), 1, "one report per panic, found {files:?}");

    let text = std::fs::read_to_string(&files[0]).unwrap();
    assert!(text.contains("Source: panic"));
    assert!(text.contains("planted failure"));
    assert!(text.contains("Location:"));
    assert!(text.contains("%USERPROFILE%"));
    assert!(!text.contains("farman"), "user name leaked:\n{text}");

    // A second panic must add a second file, not overwrite the first.
    let _ = std::panic::catch_unwind(|| panic!("second planted failure"));
    assert_eq!(reports(folder.path()).len(), 2);
}
