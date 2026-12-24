// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the shared `fpm-cleanup` golden vectors exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use fpm_cleanup::{CatalogRoots, FsProbe, RuleCatalog, SafetyGuard, Whitelist, measure_at};
use fpm_golden::{VectorFile, load_golden_dir};
use serde_json::{Value, json};

const COMPONENT: &str = "fpm-cleanup";
const EXPECTED_SAFETY_VECTORS: usize = 15;
const EXPECTED_CATALOG_VECTORS: usize = 3;
const EXPECTED_SCANNER_VECTORS: usize = 3;

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn text_input<'a>(input: &'a Value, key: &str) -> &'a str {
    input
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("string input field {key}"))
}

fn array_input(input: &Value, key: &str) -> Vec<String> {
    input
        .get(key)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("array input field {key}"))
        .iter()
        .map(|value| {
            value
                .as_str()
                .unwrap_or_else(|| panic!("string entry in {key}"))
                .to_owned()
        })
        .collect()
}

struct EnvironmentTokens {
    values: Vec<(&'static str, String)>,
}

impl EnvironmentTokens {
    fn from_environment() -> Self {
        let required = |name: &str| {
            std::env::var(name).unwrap_or_else(|_| panic!("environment variable {name} is set"))
        };
        let windows = std::env::var("SystemRoot")
            .or_else(|_| std::env::var("WINDIR"))
            .expect("SystemRoot or WINDIR is set");
        let system_drive = if windows.len() >= 2
            && windows.as_bytes()[0].is_ascii_alphabetic()
            && windows.as_bytes()[1] == b':'
        {
            format!("{}\\", &windows[..2])
        } else {
            format!(
                "{}\\",
                std::env::var("SystemDrive")
                    .expect("SystemDrive is set")
                    .trim_end_matches(['\\', '/'])
            )
        };
        Self {
            values: vec![
                ("{USER_PROFILE}", required("USERPROFILE")),
                ("{LOCAL_APPDATA}", required("LOCALAPPDATA")),
                ("{ROAMING_APPDATA}", required("APPDATA")),
                ("{PROGRAM_DATA}", required("ProgramData")),
                ("{WINDOWS}", windows),
                ("{PROGRAM_FILES_X86}", required("ProgramFiles(x86)")),
                ("{PROGRAM_FILES}", required("ProgramFiles")),
                ("{SYSTEM_DRIVE}", system_drive),
            ],
        }
    }

    fn resolve(&self, template: &str) -> String {
        let mut value = template.to_owned();
        for (token, replacement) in &self.values {
            value = value.replace(token, replacement);
        }
        value
    }
}

/// Mirrors the exporter's `TestWhitelist` from `SafetyGuardGoldenVectorExporterTests`.
struct TestWhitelist {
    entries: Vec<String>,
}

impl Whitelist for TestWhitelist {
    fn is_whitelisted(&self, full_path: &str) -> bool {
        let candidate = full_path.to_lowercase();
        self.entries.iter().any(|entry| {
            let trimmed = entry.trim_end_matches('\\');
            let prefix = format!("{trimmed}\\").to_lowercase();
            candidate.starts_with(&prefix)
        })
    }
}

fn replay_safety(file: &VectorFile, tokens: &EnvironmentTokens) -> usize {
    let mut replayed = 0;
    for vector in &file.vectors {
        let path = tokens.resolve(text_input(&vector.input, "path"));
        let allowed_roots: Vec<String> = array_input(&vector.input, "allowedRoots")
            .iter()
            .map(|template| tokens.resolve(template))
            .collect();
        let whitelist = TestWhitelist {
            entries: array_input(&vector.input, "whitelist")
                .iter()
                .map(|template| tokens.resolve(template))
                .collect(),
        };
        let guard = SafetyGuard::new(whitelist).expect("safety guard loads");
        let verdict = match text_input(&vector.input, "operation") {
            "evaluate" => guard.evaluate(&path, &allowed_roots),
            "evaluateRoot" => guard.evaluate_root(&path, &allowed_roots),
            other => panic!("unknown safety operation {other} in {}", vector.name),
        };
        let actual = json!({
            "allowed": verdict.is_allowed(),
            "reason": verdict.reason(),
        });
        assert_eq!(&vector.expected, &actual, "vector {}", vector.name);
        replayed += 1;
    }
    replayed
}

/// Real-disk probe backed by a temp directory that mirrors the synthetic folder tree.
struct TempProbe;

impl FsProbe for TempProbe {
    fn directory_exists(&self, path: &str) -> bool {
        Path::new(path).is_dir()
    }

    fn file_exists(&self, path: &str) -> bool {
        Path::new(path).is_file()
    }

    fn directories(&self, parent: &str) -> Vec<String> {
        let Ok(read) = std::fs::read_dir(parent) else {
            return Vec::new();
        };
        let mut children: Vec<String> = read
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| entry.path().to_string_lossy().into_owned())
            .collect();
        children.sort_by_key(|path| path.to_lowercase());
        children
    }
}

fn temp_catalog_roots(base: &Path) -> CatalogRoots {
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

/// Reverses the token expansion so Rust output compares with the token-form vectors.
fn detokenize(roots: &CatalogRoots, text: &str) -> String {
    let mut value = text.to_owned();
    for (resolved, token) in [
        (roots.temp_path.as_str(), "{TEMP}"),
        (roots.local_app_data.as_str(), "{LOCAL_APPDATA}"),
        (roots.roaming_app_data.as_str(), "{ROAMING_APPDATA}"),
        (roots.user_profile.as_str(), "{USER_PROFILE}"),
        (roots.program_data.as_str(), "{PROGRAM_DATA}"),
        (roots.windows.as_str(), "{WINDOWS}"),
    ] {
        value = value.replace(resolved, token);
    }
    value
}

fn replay_catalog(file: &VectorFile) -> usize {
    let mut replayed = 0;
    for vector in &file.vectors {
        let temp = tempfile::tempdir().expect("temp dir");
        let roots = temp_catalog_roots(temp.path());
        for directory in array_input(&vector.input, "directories") {
            let real = roots.resolve(&directory);
            std::fs::create_dir_all(&real).unwrap_or_else(|_| panic!("create {real}"));
        }
        for file_path in array_input(&vector.input, "files") {
            let real = roots.resolve(&file_path);
            if let Some(parent) = Path::new(&real).parent() {
                std::fs::create_dir_all(parent).expect("create parent");
            }
            std::fs::write(&real, b"marker").expect("write marker");
        }
        let debug = vector
            .input
            .get("debugAttached")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let catalog = RuleCatalog::build(&roots, &TempProbe, debug).expect("catalog builds");

        let mut actual_rules = serde_json::to_value(catalog.rules()).expect("rules serialize");
        for rule in actual_rules.as_array_mut().expect("rules array").iter_mut() {
            let object = rule.as_object_mut().expect("rule object");
            if let Some(evidence) = object.get("evidence").and_then(Value::as_str) {
                object.insert(
                    "evidence".to_owned(),
                    Value::String(detokenize(&roots, evidence)),
                );
            }
            if let Some(roots_value) = object.get("roots").and_then(Value::as_array) {
                let mapped: Vec<Value> = roots_value
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|root| Value::String(detokenize(&roots, root)))
                    .collect();
                object.insert("roots".to_owned(), Value::Array(mapped));
            }
        }
        let actual_notes: Vec<String> = catalog
            .notes()
            .iter()
            .map(|note| detokenize(&roots, note))
            .collect();
        let expected_rules = vector.expected.get("rules").cloned().unwrap_or(Value::Null);
        assert_eq!(
            &expected_rules, &actual_rules,
            "rule-catalog vector {}",
            vector.name
        );
        assert_eq!(
            vector.expected.get("notes"),
            Some(&json!(actual_notes)),
            "rule-catalog notes {}",
            vector.name
        );
        replayed += 1;
    }
    replayed
}

fn replay_scanner(file: &VectorFile) -> usize {
    let mut replayed = 0;
    for vector in &file.vectors {
        let temp = tempfile::tempdir().expect("temp dir");
        let root = temp.path().to_string_lossy().into_owned();
        let now = SystemTime::now();
        let files = vector
            .input
            .get("files")
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("files array in {}", vector.name));
        for entry in files {
            let relative = text_input(entry, "path").replace('/', "\\");
            let bytes = entry
                .get("bytes")
                .and_then(Value::as_u64)
                .expect("bytes field");
            let age_minutes = entry
                .get("ageMinutes")
                .and_then(Value::as_u64)
                .expect("ageMinutes field");
            let full = format!("{root}\\{relative}");
            if let Some(parent) = Path::new(&full).parent() {
                std::fs::create_dir_all(parent).expect("create parent");
            }
            std::fs::write(&full, vec![0_u8; usize::try_from(bytes).expect("size")])
                .expect("write file");
            let modified = now - Duration::from_secs(age_minutes * 60);
            let handle = std::fs::File::options()
                .write(true)
                .open(&full)
                .expect("open file");
            handle.set_modified(modified).expect("set modified time");
        }
        let minimum_age = vector
            .input
            .get("minimumAgeMinutes")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .expect("minimumAgeMinutes field");
        let extensions = array_input(&vector.input, "extensions");
        let measured = measure_at(&[root], minimum_age, &extensions, now);
        let actual = json!({
            "bytes": measured.bytes,
            "fileCount": measured.file_count,
            "folderCount": measured.folder_count,
            "hasOldest": measured.oldest.is_some(),
            "hasNewest": measured.newest.is_some(),
        });
        assert_eq!(
            &vector.expected, &actual,
            "scanner-measure vector {}",
            vector.name
        );
        replayed += 1;
    }
    replayed
}

#[test]
fn fpm_cleanup_golden_vectors_match_csharp_oracle() {
    let files = load_golden_dir(golden_root()).expect("golden vectors load");
    let cleanup_files: Vec<_> = files
        .iter()
        .filter(|file| file.component == COMPONENT)
        .collect();
    assert!(
        cleanup_files
            .iter()
            .any(|file| file.behaviour == "safety-guard"),
        "missing fpm-cleanup safety-guard behaviour"
    );
    assert!(
        cleanup_files
            .iter()
            .any(|file| file.behaviour == "scanner-measure"),
        "missing fpm-cleanup scanner-measure behaviour"
    );
    assert!(
        cleanup_files
            .iter()
            .filter(|file| file.behaviour.starts_with("rule-catalog"))
            .count()
            >= 1,
        "missing fpm-cleanup rule-catalog behaviour"
    );

    let tokens = EnvironmentTokens::from_environment();
    let mut safety = 0;
    let mut catalog = 0;
    let mut scanner = 0;

    for file in cleanup_files {
        match file.behaviour.as_str() {
            "safety-guard" => safety += replay_safety(file, &tokens),
            behaviour if behaviour.starts_with("rule-catalog") => catalog += replay_catalog(file),
            "scanner-measure" => scanner += replay_scanner(file),
            // Other fpm-cleanup behaviour files (formatter, profiles, groups, health, text,
            // elevated targets, full scan) belong to their own modules and replay tests.
            _ => {}
        }
    }

    assert_eq!(
        safety, EXPECTED_SAFETY_VECTORS,
        "expected all C# SafetyGuardTests vectors to be present"
    );
    assert_eq!(
        catalog, EXPECTED_CATALOG_VECTORS,
        "expected all cleanup catalog vectors to be present"
    );
    assert_eq!(
        scanner, EXPECTED_SCANNER_VECTORS,
        "expected all cleanup scanner vectors to be present"
    );
}
