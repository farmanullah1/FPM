// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the full read-only scan golden vector (`scanner-scan.json`) exported from the C#
//! oracle: ordering, root filtering, tier/running selection, recycle bin, zero-byte rows and
//! result texts.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fpm_cleanup::{ProcessProbe, RecycleBinProbe, Rule, RuleCatalog, Whitelist, scan_at};
use fpm_golden::load_golden_dir;
use serde_json::{Value, json};

const COMPONENT: &str = "fpm-cleanup";

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

struct PrefixWhitelist {
    entries: Vec<String>,
}

impl Whitelist for PrefixWhitelist {
    fn is_whitelisted(&self, full_path: &str) -> bool {
        let candidate = full_path.to_lowercase();
        self.entries.iter().any(|entry| {
            candidate == entry.to_lowercase()
                || candidate.starts_with(&(entry.trim_end_matches('\\').to_lowercase() + "\\"))
        })
    }
}

struct FixedRecycleBin(u64);

impl RecycleBinProbe for FixedRecycleBin {
    fn size(&self) -> u64 {
        self.0
    }
}

struct NamedProcesses(Vec<String>);

impl ProcessProbe for NamedProcesses {
    fn is_running(&self, process_name: &str) -> bool {
        self.0
            .iter()
            .any(|name| name.eq_ignore_ascii_case(process_name))
    }
}

fn write_file(root: &Path, relative: &str, bytes: usize, age_minutes: u64, now: SystemTime) {
    let full = root.join(relative.replace('/', "\\"));
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(&full, vec![0_u8; bytes]).expect("write file");
    let modified = now - Duration::from_secs(age_minutes * 60);
    fs::File::options()
        .write(true)
        .open(&full)
        .expect("open file")
        .set_modified(modified)
        .expect("set mtime");
}

#[test]
fn replays_scanner_scan_golden_vector() {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == COMPONENT && file.behaviour == "scanner-scan")
        .expect("scanner-scan golden file");
    assert_eq!(file.vectors.len(), 1);
    let vector = &file.vectors[0];

    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().to_string_lossy().into_owned();
    let now = UNIX_EPOCH + Duration::from_hours(500_000);

    let resolve_root = |text: &str| text.replace("{ROOT}", &root);
    let detokenize = |text: &str| text.replace(&root, "{ROOT}");

    let mut rules: Vec<Rule> = vector.input["rules"]
        .as_array()
        .expect("rules")
        .iter()
        .map(|value| serde_json::from_value::<Rule>(value.clone()).expect("rule"))
        .collect();
    for rule in &mut rules {
        rule.roots = rule.roots.iter().map(|path| resolve_root(path)).collect();
    }

    for entry in vector.input["files"].as_array().expect("files") {
        let relative = entry["path"].as_str().expect("path");
        let bytes = usize::try_from(entry["bytes"].as_u64().expect("bytes")).expect("size");
        let age_minutes = entry["ageMinutes"].as_u64().expect("ageMinutes");
        write_file(temp.path(), relative, bytes, age_minutes, now);
    }

    let whitelist = PrefixWhitelist {
        entries: vector.input["whitelist"]
            .as_array()
            .expect("whitelist")
            .iter()
            .filter_map(Value::as_str)
            .map(resolve_root)
            .collect(),
    };
    let recycle = FixedRecycleBin(vector.input["recycleBinBytes"].as_u64().unwrap_or(0));
    let processes = NamedProcesses(vector.input["runningProcesses"].as_array().map_or_else(
        Vec::new,
        |values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        },
    ));

    let catalog = RuleCatalog::from_rules(rules, Vec::new());
    let result = scan_at(&catalog, &whitelist, &recycle, &processes, now);

    let items: Vec<Value> = result
        .items
        .iter()
        .map(|item| {
            json!({
                "number": item.number,
                "ruleId": item.rule.id,
                "roots": item.roots.iter().map(|path| detokenize(path)).collect::<Vec<_>>(),
                "bytes": item.bytes,
                "fileCount": item.file_count,
                "folderCount": item.folder_count,
                "isSelected": item.is_selected,
                "isRunning": item.is_running,
                "sizeText": item.size_text(),
                "tierText": item.tier_text(),
                "confidenceText": item.confidence_text(),
                "pathText": detokenize(&item.path_text()),
            })
        })
        .collect();

    let actual = json!({
        "items": items,
        "notes": result.notes,
        "selectedBytes": result.selected_bytes(),
        "selectableCount": result.selectable_count(),
        "totalText": result.total_text(),
    });
    assert_eq!(vector.expected, actual, "scanner-scan {}", vector.name);
}
