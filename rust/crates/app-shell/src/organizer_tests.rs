// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests for the Safe Smart Folder Organizer (card V10-R7 docs follow-up).

use super::organizer::*;
use std::fs;
use std::path::{Path, PathBuf};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "fpm_organizer_test_{}_{}",
        name,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn preview_apply_and_undo_round_trip() {
    let root = temp_dir("roundtrip");
    let manifest = root.join("undo.json");
    fs::write(root.join("report.pdf"), "pdf").unwrap();
    fs::write(root.join("photo.png"), "png").unwrap();
    fs::write(root.join(".hidden"), "dot").unwrap();

    let plan = preview_folder(&root).unwrap();
    assert_eq!(plan.moves.len(), 2);
    assert_eq!(plan.skipped, 1);

    let applied = apply_folder_with_manifest(&root, &manifest).unwrap();
    assert_eq!(applied.count, 2);
    assert!(root.join("Documents").join("report.pdf").is_file());
    assert!(root.join("Images").join("photo.png").is_file());
    assert!(root.join(".hidden").is_file());

    let undone = undo_with_manifest(&manifest).unwrap();
    assert_eq!(undone.count, 2);
    assert!(root.join("report.pdf").is_file());
    assert!(root.join("photo.png").is_file());
    assert!(!root.join("Documents").exists());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn refuses_system_and_missing_dirs() {
    assert!(validate_target_dir(Path::new("C:\\Windows\\System32")).is_err());
    assert!(validate_target_dir(Path::new("C:\\nonexistent_fpm_dir_999")).is_err());
}

#[test]
fn handles_name_collision_without_overwrite() {
    let root = temp_dir("collision");
    let manifest = root.join("undo.json");
    fs::create_dir_all(root.join("Documents")).unwrap();
    fs::write(root.join("Documents").join("notes.txt"), "existing").unwrap();
    fs::write(root.join("notes.txt"), "new").unwrap();

    let applied = apply_folder_with_manifest(&root, &manifest).unwrap();
    assert_eq!(applied.count, 1);
    assert_eq!(
        fs::read_to_string(root.join("Documents").join("notes.txt")).unwrap(),
        "existing"
    );
    assert_eq!(
        fs::read_to_string(root.join("Documents").join("notes (1).txt")).unwrap(),
        "new"
    );

    let _ = fs::remove_dir_all(&root);
}
