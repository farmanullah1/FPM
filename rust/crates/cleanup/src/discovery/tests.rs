// SPDX-License-Identifier: GPL-3.0-or-later
//! Branch tests for rule discovery, evidence text and discovery notes.

use std::collections::HashSet;

use crate::catalog::{Action, Confidence, RuleCatalog, Tier};
use crate::environment::{CatalogRoots, FsProbe};

struct MemProbe {
    directories: Vec<String>,
    directory_keys: HashSet<String>,
    file_keys: HashSet<String>,
}

impl MemProbe {
    fn new(directories: &[&str], files: &[&str]) -> Self {
        let directories: Vec<String> = directories
            .iter()
            .map(|value| (*value).to_owned())
            .collect();
        Self {
            directory_keys: directories
                .iter()
                .map(|value| value.to_lowercase())
                .collect(),
            directories,
            file_keys: files.iter().map(|value| value.to_lowercase()).collect(),
        }
    }
}

impl FsProbe for MemProbe {
    fn directory_exists(&self, path: &str) -> bool {
        self.directory_keys.contains(&path.to_lowercase())
    }

    fn file_exists(&self, path: &str) -> bool {
        self.file_keys.contains(&path.to_lowercase())
    }

    fn directories(&self, parent: &str) -> Vec<String> {
        let prefix = format!("{}\\", parent.trim_end_matches('\\')).to_lowercase();
        let mut children: Vec<String> = self
            .directories
            .iter()
            .filter(|directory| {
                let lower = directory.to_lowercase();
                lower.starts_with(&prefix) && !lower[prefix.len()..].contains('\\')
            })
            .cloned()
            .collect();
        children.sort_by_key(|path| path.to_lowercase());
        children
    }
}

fn roots() -> CatalogRoots {
    CatalogRoots {
        local_app_data: "C:\\Local".to_owned(),
        roaming_app_data: "C:\\Roaming".to_owned(),
        user_profile: "C:\\User".to_owned(),
        program_data: "C:\\ProgramData".to_owned(),
        windows: "C:\\Windows".to_owned(),
        temp_path: "C:\\Temp\\".to_owned(),
    }
}

#[test]
fn static_rules_appear_with_an_empty_probe() {
    let probe = MemProbe::new(&[], &[]);
    let catalog = RuleCatalog::build(&roots(), &probe, false).expect("catalog");
    let ids: Vec<&str> = catalog
        .rules()
        .iter()
        .map(|rule| rule.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "windows.user-temp",
            "windows.system-temp",
            "windows.update-cache",
            "windows.logs",
            "windows.wer",
            "windows.gpu-cache",
            "windows.prefetch",
            "windows.patchcache",
            "windows.recycle-bin",
            "downloads.partial-files",
            "downloads.old-installers",
        ]
    );
    assert_eq!(catalog.notes().len(), 0);

    let temp = &catalog.rules()[0];
    assert_eq!(temp.roots, ["C:\\Temp\\"]);
    assert_eq!(temp.tier, Tier::Safe);
    assert_eq!(temp.confidence, Confidence::Verified);
    assert_eq!(temp.evidence, "");

    let recycle = &catalog.rules()[8];
    assert_eq!(recycle.action, Action::EmptyRecycleBin);
    assert_eq!(recycle.roots.len(), 0);

    let partial = &catalog.rules()[9];
    assert_eq!(partial.roots, ["C:\\User\\Downloads\\FPM"]);
    assert_eq!(partial.extensions, [".part", ".mdm"]);
    assert_eq!(partial.minimum_age_minutes, 2880);
    assert_eq!(partial.tier, Tier::Safe);
}

#[test]
fn chromium_profiles_find_cache_folders_in_sorted_profile_order() {
    let probe = MemProbe::new(
        &[
            "C:\\Local\\Microsoft\\Edge\\User Data",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Default",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Default\\Cache",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Default\\Code Cache",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Default\\Service Worker",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Default\\Service Worker\\CacheStorage",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Guest Profile",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Guest Profile\\GrShaderCache",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Profile 1",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Profile 1\\GPUCache",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Other",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Other\\Cache",
        ],
        &[],
    );
    let catalog = RuleCatalog::build(&roots(), &probe, false).expect("catalog");
    let edge = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "browser.edge")
        .expect("edge rule");
    assert_eq!(edge.evidence, "3 profile(s), 5 cache folder(s)");
    assert_eq!(edge.confidence, Confidence::Verified);
    assert_eq!(edge.process_name.as_deref(), Some("msedge"));
    assert_eq!(
        edge.roots,
        [
            "C:\\Local\\Microsoft\\Edge\\User Data\\Default\\Cache",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Default\\Code Cache",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Default\\Service Worker\\CacheStorage",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Guest Profile\\GrShaderCache",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Profile 1\\GPUCache",
        ]
    );

    let no_cache = MemProbe::new(
        &[
            "C:\\Local\\Microsoft\\Edge\\User Data",
            "C:\\Local\\Microsoft\\Edge\\User Data\\Default",
        ],
        &[],
    );
    let catalog = RuleCatalog::build(&roots(), &no_cache, false).expect("catalog");
    assert!(catalog.rules().iter().all(|rule| rule.id != "browser.edge"));
}

#[test]
fn firefox_requires_a_cache2_folder_per_profile() {
    let probe = MemProbe::new(
        &[
            "C:\\Local\\Mozilla\\Firefox\\Profiles",
            "C:\\Local\\Mozilla\\Firefox\\Profiles\\abcd.default",
            "C:\\Local\\Mozilla\\Firefox\\Profiles\\abcd.default\\cache2",
            "C:\\Local\\Mozilla\\Firefox\\Profiles\\nope",
        ],
        &[],
    );
    let catalog = RuleCatalog::build(&roots(), &probe, false).expect("catalog");
    let firefox = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "browser.firefox")
        .expect("firefox rule");
    assert_eq!(
        firefox.roots,
        ["C:\\Local\\Mozilla\\Firefox\\Profiles\\abcd.default\\cache2"]
    );
    assert_eq!(firefox.evidence, "1 profile cache folder(s)");
    assert_eq!(firefox.process_name.as_deref(), Some("firefox"));

    let empty = MemProbe::new(
        &[
            "C:\\Local\\Mozilla\\Firefox\\Profiles",
            "C:\\Local\\Mozilla\\Firefox\\Profiles\\abcd.default",
        ],
        &[],
    );
    let catalog = RuleCatalog::build(&roots(), &empty, false).expect("catalog");
    assert!(
        catalog
            .rules()
            .iter()
            .all(|rule| rule.id != "browser.firefox")
    );
}

#[test]
fn existing_roots_use_markers_for_confidence_and_resolve_temp_scratch() {
    let marked = MemProbe::new(
        &[
            "C:\\Local\\npm-cache",
            "C:\\Roaming\\npm-cache",
            "C:\\Roaming\\npm-cache\\_cacache",
        ],
        &[],
    );
    let catalog = RuleCatalog::build(&roots(), &marked, false).expect("catalog");
    let npm = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "dev.npm")
        .expect("npm rule");
    assert_eq!(npm.confidence, Confidence::Verified);
    assert_eq!(npm.evidence, "C:\\Local\\npm-cache");
    assert_eq!(
        npm.roots,
        ["C:\\Local\\npm-cache", "C:\\Roaming\\npm-cache"]
    );

    let unmarked = MemProbe::new(&["C:\\Local\\npm-cache", "C:\\Roaming\\npm-cache"], &[]);
    let catalog = RuleCatalog::build(&roots(), &unmarked, false).expect("catalog");
    let npm = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "dev.npm")
        .expect("npm rule");
    assert_eq!(npm.confidence, Confidence::Probable);
    assert_eq!(npm.evidence, "C:\\Local\\npm-cache");

    let scratch = MemProbe::new(&["C:\\Temp\\NuGetScratch"], &[]);
    let catalog = RuleCatalog::build(&roots(), &scratch, false).expect("catalog");
    let nuget = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "dev.nuget")
        .expect("nuget rule");
    assert_eq!(nuget.roots, ["C:\\Temp\\NuGetScratch"]);
    assert_eq!(nuget.confidence, Confidence::Probable);
    assert!(catalog.rules().iter().all(|rule| rule.id != "dev.pip"));
}

#[test]
fn ai_apps_require_junk_folders_and_a_profile_marker_promotes_confidence() {
    let dirs = [
        "C:\\Roaming\\Cursor",
        "C:\\Roaming\\Cursor\\Cache",
        "C:\\Roaming\\Cursor\\GPUCache",
        "C:\\User\\.cursor",
    ];
    let verified_probe = MemProbe::new(&dirs, &["C:\\Roaming\\Cursor\\Preferences"]);
    let catalog = RuleCatalog::build(&roots(), &verified_probe, false).expect("catalog");
    let cursor = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "ai.cursor")
        .expect("cursor rule");
    assert_eq!(cursor.confidence, Confidence::Verified);
    assert_eq!(cursor.evidence, "profile marker in C:\\Roaming\\Cursor");
    assert_eq!(
        cursor.roots,
        [
            "C:\\Roaming\\Cursor\\Cache",
            "C:\\Roaming\\Cursor\\GPUCache"
        ]
    );

    let probable_probe = MemProbe::new(&dirs, &[]);
    let catalog = RuleCatalog::build(&roots(), &probable_probe, false).expect("catalog");
    let cursor = catalog
        .rules()
        .iter()
        .find(|rule| rule.id == "ai.cursor")
        .expect("cursor rule");
    assert_eq!(cursor.confidence, Confidence::Probable);
    assert_eq!(
        cursor.evidence,
        "known application data folder C:\\Roaming\\Cursor"
    );

    let no_junk = MemProbe::new(
        &["C:\\Roaming\\Cursor"],
        &["C:\\Roaming\\Cursor\\Preferences"],
    );
    let catalog = RuleCatalog::build(&roots(), &no_junk, false).expect("catalog");
    assert!(catalog.rules().iter().all(|rule| rule.id != "ai.cursor"));
}

#[test]
fn omni_rush_note_depends_on_existing_folders_and_known_caches() {
    let existing = MemProbe::new(&["C:\\Roaming\\Omnirush"], &[]);
    let catalog = RuleCatalog::build(&roots(), &existing, false).expect("catalog");
    assert_eq!(catalog.notes().len(), 1);
    assert!(catalog.notes()[0].starts_with("Omnirush:"));

    let debug = RuleCatalog::build(&roots(), &existing, true).expect("catalog");
    assert_eq!(debug.notes().len(), 2);
    assert!(debug.notes()[1].starts_with("Debug build:"));

    let with_cache = MemProbe::new(
        &["C:\\Roaming\\Omnirush", "C:\\Roaming\\Omnirush\\Cache"],
        &[],
    );
    let catalog = RuleCatalog::build(&roots(), &with_cache, false).expect("catalog");
    assert_eq!(catalog.notes().len(), 0);
}
