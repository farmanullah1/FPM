// SPDX-License-Identifier: GPL-3.0-or-later
//! Runtime tests for the Storage and Files services/scanners added in card V10-R3-04.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fpm_system::{
    DriveHealthInfo, GrowthAvailability, GrowthWatchService, SnapshotRetention, TREEMAP_INITIAL,
    TRIM_DISABLED, TRIM_ENABLED, TRIM_NOT_AVAILABLE, VolumeSnapshot, find_duplicates,
    parse_iso_utc, scan_downloads, scan_large_files, trim_enabled,
};

fn temp_root(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |value| value.as_nanos());
    let path = std::env::temp_dir().join(format!("fpm-{label}-{nanos}"));
    fs::create_dir_all(&path).expect("create temp root");
    path
}

fn cleanup(path: &Path) {
    let _ = fs::remove_dir_all(path);
}

const GB: i64 = 1_073_741_824;

#[test]
fn growth_service_records_prunes_and_reports() {
    let root = temp_root("growth");
    let t0 = parse_iso_utc("2026-11-29T10:00:00Z").expect("time");
    let drives = [VolumeSnapshot {
        name: r"C:\".to_owned(),
        total_bytes: 100 * GB,
        free_bytes: 40 * GB,
    }];
    let mut service = GrowthWatchService::new(&root);

    let first = service.get_report(true, t0, &drives);
    assert!(first.is_available);
    assert_eq!(first.snapshot_count, 1);
    assert_eq!(first.message, "1 snapshot(s) kept; 1 volume(s) watched.");
    assert_eq!(
        first.volumes[0].availability,
        GrowthAvailability::NoSnapshot
    );

    let within_interval = service.get_report(true, t0 + 3600, &drives);
    assert_eq!(within_interval.snapshot_count, 1);

    let after_interval = service.get_report(true, t0 + 7 * 3600, &drives);
    assert_eq!(after_interval.snapshot_count, 2);
    assert_eq!(
        after_interval.volumes[0].availability,
        GrowthAvailability::NotEnoughData
    );

    service.set_paused(true);
    let paused = service.get_report(true, t0 + 20 * 3600, &drives);
    assert_eq!(paused.snapshot_count, 2);

    service.set_limits(r"C:\", 50.0, 0.0);
    let still_short = service.get_report(false, t0 + 21 * 3600, &drives);
    assert_eq!(
        still_short.volumes[0].availability,
        GrowthAvailability::NotEnoughData
    );

    service.set_paused(false);
    let after_day = service.get_report(true, t0 + 26 * 3600, &drives);
    assert_eq!(after_day.snapshot_count, 3);
    let limited = service.get_report(false, t0 + 27 * 3600, &drives);
    assert_eq!(
        limited.volumes[0].availability,
        GrowthAvailability::BelowThreshold
    );
    assert_eq!(limited.volumes[0].limits.minimum_free_gb, 50.0);

    service.set_retention(SnapshotRetention::Days7, t0 + 30 * 86_400);
    let pruned = service.get_report(false, t0 + 30 * 86_400, &drives);
    assert_eq!(pruned.snapshot_count, 0);

    service.clear_history();
    assert_eq!(service.get_report(false, t0, &drives).snapshot_count, 0);
    assert!(service.history_file_path().ends_with("storage/growth.json"));

    let exported = service.export(t0).expect("export");
    assert!(exported.exists());
    assert!(
        exported
            .to_string_lossy()
            .contains("growth-export-20261129-100000.json")
    );
    cleanup(&root);
}

#[test]
fn growth_service_reports_missing_drives_and_unreadable_history() {
    let root = temp_root("growth-bad");
    let t0 = parse_iso_utc("2026-11-29T10:00:00Z").expect("time");
    let mut service = GrowthWatchService::new(&root);
    let none = service.get_report(false, t0, &[]);
    assert!(none.is_available);
    assert_eq!(
        none.message,
        "No fixed drive reported a size, so there is nothing to watch."
    );
    assert_eq!(none.volumes.len(), 0);

    let storage = root.join("storage");
    fs::create_dir_all(&storage).expect("storage dir");
    fs::write(storage.join("growth.json"), "{ not json").expect("corrupt file");
    let mut broken = GrowthWatchService::new(&root);
    let report = broken.get_report(false, t0, &[]);
    assert!(!report.is_available);
    assert!(
        report
            .message
            .starts_with("Growth watch history could not be read:")
    );
    assert!(broken.export(t0).is_err());
    cleanup(&root);
}

#[test]
fn downloads_and_large_file_scans_read_metadata_only() {
    let root = temp_root("files");
    let downloads = root.join("Downloads");
    fs::create_dir_all(downloads.join("extracted")).expect("extracted dir");
    fs::write(downloads.join("extracted.zip"), vec![0_u8; 2048]).expect("archive");
    fs::write(downloads.join("movie.mp4"), vec![0_u8; 4096]).expect("movie");
    fs::write(downloads.join("notes.txt"), b"hello").expect("notes");

    let items = scan_downloads(&downloads.to_string_lossy()).expect("downloads scan");
    assert_eq!(items.len(), 3);
    let archive = items
        .iter()
        .find(|item| item.name == "extracted.zip")
        .expect("archive row");
    assert!(archive.is_extracted);
    assert!(
        archive
            .detail_text
            .contains("Extracted folder exists (suggestion)")
    );
    let movie = items
        .iter()
        .find(|item| item.name == "movie.mp4")
        .expect("movie row");
    assert!(!movie.is_extracted);
    assert_eq!(movie.category_text(), "Video");

    let large = scan_large_files(&root.to_string_lossy(), 1024, 10);
    assert_eq!(large.len(), 2);
    assert_eq!(large[0].name, "movie.mp4");
    assert_eq!(large[1].name, "extracted.zip");
    assert!(large[0].detail_text.contains(" · modified "));
    cleanup(&root);
}

#[test]
fn duplicate_finder_groups_identical_files_by_content() {
    let root = temp_root("dups");
    let left = root.join("left");
    let right = root.join("right");
    fs::create_dir_all(&left).expect("left");
    fs::create_dir_all(&right).expect("right");
    let payload = vec![7_u8; 1_048_576 + 17];
    fs::write(left.join("copy.bin"), &payload).expect("copy one");
    fs::write(right.join("copy.bin"), &payload).expect("copy two");
    fs::write(left.join("unique.bin"), vec![1_u8; 1_048_576 + 17]).expect("unique");

    let groups = find_duplicates(&root.to_string_lossy(), 1024 * 1024);
    assert_eq!(groups.len(), 1);
    let group = &groups[0];
    assert_eq!(group.paths.len(), 2);
    assert_eq!(group.file_size, 1_048_576 + 17);
    assert_eq!(group.waste_bytes(), 1_048_576 + 17);
    assert!(group.paths.contains(&group.keep_path));
    cleanup(&root);
}

#[test]
fn drive_health_texts_match_the_storage_page() {
    let base = DriveHealthInfo {
        device_id: r"C:\".to_owned(),
        model: "Local Disk (C:)".to_owned(),
        media_type: "Fixed Drive".to_owned(),
        bus_type: "Local".to_owned(),
        health_status: "Healthy".to_owned(),
        trim_enabled: Some(true),
        operational_status: "OK".to_owned(),
        size_bytes: 512 * GB,
    };
    assert_eq!(base.trim_text(), TRIM_ENABLED);
    assert_eq!(base.health_line(), "Health: Healthy · Status: OK");
    assert_eq!(base.hardware_line(), "Fixed Drive · Local");
    let mut disabled = base.clone();
    disabled.trim_enabled = Some(false);
    assert_eq!(disabled.trim_text(), TRIM_DISABLED);
    let mut unknown = base.clone();
    unknown.trim_enabled = None;
    assert_eq!(unknown.trim_text(), TRIM_NOT_AVAILABLE);
    assert_eq!(
        TREEMAP_INITIAL,
        "Choose Treemap to measure the current folders."
    );
    let _ = trim_enabled();
}
