// SPDX-License-Identifier: GPL-3.0-or-later
//! Direct tests for the V10-R2-02 catalog and scanner against a temp directory (L35-safe:
//! temp files only, no network, no real user folders).

use std::fs;
use std::time::{Duration, SystemTime};

use fpm_cleanup::{
    CatalogRoots, Confidence, NoProcessProbe, NoRecycleBin, NoWhitelist, ProcessFs, ProcessProbe,
    RuleCatalog, Tier, scan,
};

fn temp_roots(base: &std::path::Path) -> CatalogRoots {
    let text = |name: &str| base.join(name).to_string_lossy().into_owned();
    CatalogRoots {
        local_app_data: text("Local"),
        roaming_app_data: text("Roaming"),
        user_profile: text("User"),
        program_data: text("ProgramData"),
        windows: text("Windows"),
        temp_path: format!("{}\\", text("Temp")),
    }
}

fn write_old_file(path: &std::path::Path, bytes: usize, age_days: u64) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, vec![0_u8; bytes]).expect("write file");
    let modified = SystemTime::now() - Duration::from_secs(age_days * 86_400);
    fs::File::options()
        .write(true)
        .open(path)
        .expect("open file")
        .set_modified(modified)
        .expect("set mtime");
}

#[test]
fn catalog_discovers_rules_from_temp_environment() {
    let temp = tempfile::tempdir().expect("temp dir");
    let roots = temp_roots(temp.path());
    let local = temp.path().join("Local");
    fs::create_dir_all(local.join("npm-cache").join("_cacache")).expect("npm dirs");
    fs::create_dir_all(
        local
            .join("Microsoft")
            .join("Edge")
            .join("User Data")
            .join("Default")
            .join("Cache"),
    )
    .expect("edge dirs");
    fs::create_dir_all(temp.path().join("Roaming").join("Omnirush")).expect("omnirush dir");

    let catalog = RuleCatalog::build(&roots, &ProcessFs, false).expect("catalog builds");
    let ids: Vec<&str> = catalog
        .rules()
        .iter()
        .map(|rule| rule.id.as_str())
        .collect();
    assert!(ids.contains(&"browser.edge"));
    assert!(ids.contains(&"dev.npm"));
    assert!(!ids.contains(&"browser.firefox"));
    assert_eq!(ids.len(), 13);
    let npm = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "dev.npm")
        .expect("npm rule");
    assert_eq!(npm.confidence, Confidence::Verified);
    assert_eq!(npm.tier, Tier::Safe);
    assert_eq!(npm.roots.len(), 1);
    assert!(npm.roots[0].ends_with("npm-cache"));
    let edge = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "browser.edge")
        .expect("edge rule");
    assert_eq!(edge.process_name.as_deref(), Some("msedge"));
    assert_eq!(edge.evidence, "1 profile(s), 1 cache folder(s)");
    assert_eq!(catalog.notes().len(), 1);
    assert!(catalog.notes()[0].starts_with("Omnirush:"));

    let debug = RuleCatalog::build(&roots, &ProcessFs, true).expect("catalog builds");
    assert_eq!(debug.notes().len(), 2);
}

struct RunningEdge;

impl ProcessProbe for RunningEdge {
    fn is_running(&self, process_name: &str) -> bool {
        process_name.eq_ignore_ascii_case("msedge")
    }
}

#[test]
fn scan_measures_only_old_files_and_selects_safe_rows() {
    let temp = tempfile::tempdir().expect("temp dir");
    let roots = temp_roots(temp.path());
    write_old_file(&temp.path().join("Temp").join("old.bin"), 100, 2);
    write_old_file(&temp.path().join("Temp").join("fresh.bin"), 50, 0);
    write_old_file(
        &temp
            .path()
            .join("Local")
            .join("npm-cache")
            .join("_cacache")
            .join("pkg.bin"),
        300,
        1,
    );
    write_old_file(
        &temp
            .path()
            .join("Local")
            .join("Yarn")
            .join("Cache")
            .join("pkg.bin"),
        40,
        1,
    );
    let edge_cache = temp
        .path()
        .join("Local")
        .join("Microsoft")
        .join("Edge")
        .join("User Data")
        .join("Default")
        .join("Cache");
    write_old_file(&edge_cache.join("http.bin"), 200, 1);

    let catalog = RuleCatalog::build(&roots, &ProcessFs, false).expect("catalog builds");
    let result = scan(&catalog, &NoWhitelist, &NoRecycleBin, &NoProcessProbe);

    let ids: Vec<&str> = result
        .items
        .iter()
        .map(|item| item.rule.id.as_str())
        .collect();
    assert_eq!(
        ids,
        ["windows.user-temp", "browser.edge", "dev.npm", "dev.yarn"]
    );
    let numbers: Vec<usize> = result.items.iter().map(|item| item.number).collect();
    assert_eq!(numbers, [1, 2, 3, 4]);

    let user_temp = &result.items[0];
    assert_eq!(user_temp.bytes, 100);
    assert_eq!(user_temp.file_count, 1);
    assert!(user_temp.is_selected);
    assert_eq!(user_temp.title(), "Your temporary files");
    assert_eq!(user_temp.confidence_text(), "Verified");

    let edge = &result.items[1];
    assert_eq!(edge.bytes, 200);
    assert!(!edge.is_running);
    assert!(edge.is_selected);

    let yarn = &result.items[3];
    assert_eq!(yarn.rule.tier, Tier::Caution);
    assert!(!yarn.is_selected);
    assert_eq!(yarn.bytes, 40);

    let running = scan(&catalog, &NoWhitelist, &NoRecycleBin, &RunningEdge);
    let edge_running = running
        .items
        .iter()
        .find(|item| item.rule.id == "browser.edge")
        .expect("edge row");
    assert!(edge_running.is_running);
    assert!(!edge_running.is_selected);
}

struct WhitelistedRoot(String);

impl fpm_cleanup::Whitelist for WhitelistedRoot {
    fn is_whitelisted(&self, full_path: &str) -> bool {
        full_path.to_lowercase().starts_with(&self.0.to_lowercase())
    }
}

#[test]
fn production_environment_builds_a_catalog() {
    let catalog = RuleCatalog::from_environment().expect("process environment catalog");
    assert!(catalog.rules().len() >= 11);
    assert!(
        catalog
            .rules()
            .iter()
            .any(|rule| rule.id == "windows.user-temp")
    );
    assert!(
        catalog
            .rules()
            .iter()
            .any(|rule| rule.action == fpm_cleanup::Action::EmptyRecycleBin)
    );
}

#[test]
fn whitelisted_roots_are_left_out_of_the_scan() {
    let temp = tempfile::tempdir().expect("temp dir");
    let roots = temp_roots(temp.path());
    let temp_root = temp.path().join("Temp");
    write_old_file(&temp_root.join("old.bin"), 100, 2);

    let catalog = RuleCatalog::build(&roots, &ProcessFs, false).expect("catalog builds");
    let whitelist = WhitelistedRoot(
        temp_root
            .to_string_lossy()
            .trim_end_matches('\\')
            .to_owned()
            + "\\",
    );
    let result = scan(&catalog, &whitelist, &NoRecycleBin, &NoProcessProbe);
    assert_eq!(result.items.len(), 0);
}

#[test]
fn missing_environment_roots_fail_closed() {
    let roots = CatalogRoots {
        local_app_data: String::new(),
        roaming_app_data: String::new(),
        user_profile: String::new(),
        program_data: String::new(),
        windows: String::new(),
        temp_path: String::new(),
    };
    let catalog = RuleCatalog::build(&roots, &ProcessFs, false).expect("catalog builds");
    let static_rule = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "windows.user-temp")
        .expect("static rule");
    assert_eq!(static_rule.roots.len(), 1);
}
