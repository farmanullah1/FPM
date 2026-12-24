// SPDX-License-Identifier: GPL-3.0-or-later
//! Edge-case tests for the read-only scanner: age cut-off, extension matching, zero-byte rows,
//! Recycle Bin insertion, running-process gating, root de-duplication and numbering.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fpm_cleanup::{
    Action, Confidence, NoWhitelist, ProcessProbe, RecycleBinProbe, Rule, RuleCatalog,
    ScanCandidate, Tier, measure_at, scan_at,
};

struct FixedRecycleBin(u64);

impl RecycleBinProbe for FixedRecycleBin {
    fn size(&self) -> u64 {
        self.0
    }
}

struct RunningMsEdge;

impl ProcessProbe for RunningMsEdge {
    fn is_running(&self, process_name: &str) -> bool {
        process_name.eq_ignore_ascii_case("msedge")
    }
}

fn base_time() -> SystemTime {
    UNIX_EPOCH + Duration::from_hours(500_000)
}

fn write_file(path: &Path, bytes: usize, modified: SystemTime) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, vec![0_u8; bytes]).expect("write file");
    fs::File::options()
        .write(true)
        .open(path)
        .expect("open file")
        .set_modified(modified)
        .expect("set mtime");
}

fn rule(id: &str, tier: Tier, roots: Vec<String>) -> Rule {
    Rule {
        id: id.to_owned(),
        category: "Windows cleanup".to_owned(),
        application: "Test".to_owned(),
        name: id.to_owned(),
        description: "Test rule".to_owned(),
        safety_note: "Test note".to_owned(),
        rebuild_impact: "Test impact".to_owned(),
        tier,
        confidence: Confidence::Verified,
        evidence: String::new(),
        action: Action::DeleteContents,
        roots,
        extensions: Vec::new(),
        minimum_age_minutes: 0,
        requires_elevation: false,
        requires_app_closed: false,
        process_name: None,
    }
}

fn recycle_rule(tier: Tier) -> Rule {
    let mut rule = rule("windows.recycle-bin", tier, Vec::new());
    rule.action = Action::EmptyRecycleBin;
    rule
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[test]
fn measure_honours_age_cutoff_extensions_and_recursion() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join("root");
    let base = base_time();
    let cutoff = base - Duration::from_hours(1);

    write_file(&root.join("old.log"), 100, base - Duration::from_mins(90));
    write_file(&root.join("boundary.LOG"), 50, cutoff);
    write_file(&root.join("old.txt"), 200, base - Duration::from_hours(2));
    write_file(&root.join("noext"), 30, base - Duration::from_hours(2));
    write_file(
        &root.join("nested").join("deep").join("old.log"),
        25,
        base - Duration::from_hours(3),
    );
    fs::create_dir_all(root.join("empty")).expect("empty folder");

    let filtered = measure_at(&[text(&root)], 60, &[".log".to_owned()], base);
    assert_eq!(filtered.bytes, 175);
    assert_eq!(filtered.file_count, 3);
    assert_eq!(filtered.folder_count, 2, "nested and empty are top-level");
    assert_eq!(filtered.oldest, Some(base - Duration::from_hours(3)));
    assert_eq!(filtered.newest, Some(cutoff));

    let unfiltered = measure_at(&[text(&root)], 60, &[], base);
    assert_eq!(unfiltered.bytes, 405);
    assert_eq!(unfiltered.file_count, 5);
    assert_eq!(unfiltered.newest, Some(cutoff));

    let empty = measure_at(&[text(&temp.path().join("missing"))], 0, &[], base);
    assert_eq!(empty.bytes, 0);
    assert_eq!(empty.file_count, 0);
    assert_eq!(empty.folder_count, 0);
    assert_eq!(empty.oldest, None);
    assert_eq!(empty.newest, None);
}

fn scan_fixture(base: SystemTime) -> (tempfile::TempDir, RuleCatalog) {
    let temp = tempfile::tempdir().expect("temp dir");
    let old = base - Duration::from_hours(24);
    let temp_dir = temp.path().join("temp");
    write_file(&temp_dir.join("old.bin"), 100, old);
    let zero_dir = temp.path().join("zero");
    write_file(&zero_dir.join("empty.bin"), 0, old);
    let browser_dir = temp.path().join("browser");
    write_file(&browser_dir.join("cache.bin"), 200, old);
    let closed_dir = temp.path().join("closed");
    write_file(&closed_dir.join("data.bin"), 50, old);

    let mut running = rule("browser.running", Tier::Safe, vec![text(&browser_dir)]);
    running.requires_app_closed = true;
    running.process_name = Some("msedge".to_owned());

    let mut blank_process = rule("dev.closed", Tier::Safe, vec![text(&closed_dir)]);
    blank_process.requires_app_closed = true;
    blank_process.process_name = Some("   ".to_owned());

    let mut not_gated = rule("dev.not-gated", Tier::Safe, vec![text(&closed_dir)]);
    not_gated.requires_app_closed = false;
    not_gated.process_name = Some("msedge".to_owned());

    let mut duplicate_roots = rule(
        "dev.duplicate-roots",
        Tier::Caution,
        vec![text(&temp_dir), text(&temp_dir)],
    );
    duplicate_roots.requires_elevation = true;

    let rules = vec![
        rule("windows.temp", Tier::Safe, vec![text(&temp_dir)]),
        recycle_rule(Tier::OptIn),
        rule("dev.zero", Tier::Safe, vec![text(&zero_dir)]),
        running,
        blank_process,
        not_gated,
        rule(
            "dev.missing",
            Tier::Safe,
            vec![text(&temp.path().join("missing"))],
        ),
        duplicate_roots,
    ];
    let catalog = RuleCatalog::from_rules(rules, vec!["discovery note".to_owned()]);
    (temp, catalog)
}

#[test]
fn scan_orders_rows_inserts_recycle_bin_and_filters_selection() {
    let base = base_time();
    let (_temp, catalog) = scan_fixture(base);
    let result = scan_at(
        &catalog,
        &NoWhitelist,
        &FixedRecycleBin(4096),
        &RunningMsEdge,
        base,
    );
    let ids: Vec<&str> = result
        .items
        .iter()
        .map(|item| item.rule.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "windows.temp",
            "windows.recycle-bin",
            "dev.zero",
            "browser.running",
            "dev.closed",
            "dev.not-gated",
            "dev.duplicate-roots",
        ]
    );
    let numbers: Vec<usize> = result.items.iter().map(|item| item.number).collect();
    assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7]);

    let recycle = &result.items[1];
    assert_eq!(recycle.bytes, 4096);
    assert_eq!(recycle.roots.len(), 0);
    assert!(recycle.is_selected, "Recycle Bin row is always ticked");
    assert!(!recycle.is_running);
    assert_eq!(recycle.rule.tier, Tier::OptIn);

    let zero = &result.items[2];
    assert_eq!((zero.bytes, zero.file_count), (0, 1));
    assert!(zero.is_selected);

    let running_row = &result.items[3];
    assert!(running_row.is_running);
    assert!(!running_row.is_selected);

    let blank_row = &result.items[4];
    assert!(!blank_row.is_running, "blank process names are not running");
    assert!(blank_row.is_selected);

    let not_gated = &result.items[5];
    assert!(!not_gated.is_running);
    assert!(not_gated.is_selected);

    let duplicate = &result.items[6];
    assert_eq!(duplicate.roots.len(), 1, "duplicate roots collapse");
    assert_eq!(duplicate.bytes, 100);
    assert!(!duplicate.is_selected);

    assert_eq!(result.notes, ["discovery note"]);
    assert_eq!(result.selected_bytes(), 4_296);
    assert_eq!(result.selectable_count(), 6);

    let no_recycle = scan_at(
        &catalog,
        &NoWhitelist,
        &FixedRecycleBin(0),
        &RunningMsEdge,
        base,
    );
    assert_eq!(no_recycle.items.len(), 6);
    assert_eq!(no_recycle.items[0].number, 1);
    assert_eq!(no_recycle.items[5].number, 6);
}

#[test]
fn scan_without_a_recycle_rule_fails_closed() {
    let catalog = RuleCatalog::from_rules(Vec::new(), Vec::new());
    let result = scan_at(
        &catalog,
        &NoWhitelist,
        &FixedRecycleBin(4096),
        &RunningMsEdge,
        UNIX_EPOCH,
    );
    assert_eq!(result.items.len(), 0);
    assert_eq!(result.notes.len(), 0);
}

#[test]
fn scan_selects_only_safe_rows_and_sets_display_fields() {
    let temp = tempfile::tempdir().expect("temp dir");
    let base = base_time();
    let folder = temp.path().join("folder");
    write_file(&folder.join("old.bin"), 12, base - Duration::from_hours(1));
    let catalog = RuleCatalog::from_rules(
        vec![rule("windows.temp", Tier::Safe, vec![text(&folder)])],
        Vec::new(),
    );
    let result = scan_at(
        &catalog,
        &NoWhitelist,
        &FixedRecycleBin(0),
        &RunningMsEdge,
        base,
    );

    assert_eq!(result.items.len(), 1);
    let item: &ScanCandidate = &result.items[0];
    assert_eq!(item.title(), "windows.temp");
    assert_eq!(item.confidence_text(), "Verified");
    assert_eq!(item.size_text(), "12 B");
    assert_eq!(item.path_text(), text(&folder));
    assert_eq!(item.folder_count, 0);
}
