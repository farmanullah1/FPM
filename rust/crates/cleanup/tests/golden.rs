// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the shared `fpm-cleanup` golden vectors exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_cleanup::{SafetyGuard, Whitelist};
use fpm_golden::load_golden_dir;
use serde_json::{Value, json};

const COMPONENT: &str = "fpm-cleanup";
const EXPECTED_VECTORS: usize = 15;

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

    let tokens = EnvironmentTokens::from_environment();
    let mut replayed = 0;

    for file in cleanup_files {
        match file.behaviour.as_str() {
            "safety-guard" => {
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
            }
            other => panic!("unknown {COMPONENT} behaviour {other}"),
        }
    }

    assert_eq!(
        replayed, EXPECTED_VECTORS,
        "expected all C# SafetyGuardTests vectors to be present"
    );
}
