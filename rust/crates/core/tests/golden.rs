// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the shared `fpm-core` golden vectors exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_core::{
    AppInfo, AuthorInfo, HostsDomainValidator, HostsFileContent, RedactionContext, redact_text,
};
use fpm_golden::load_golden_dir;
use serde_json::{Value, json};

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn empty_context() -> RedactionContext {
    RedactionContext::new("", "", "", "")
}

fn text_input<'a>(input: &'a Value, key: &str) -> &'a str {
    input
        .get(key)
        .and_then(Value::as_str)
        .expect("string input field")
}

fn check_hosts(vector_name: &str, expected: &Value, actual: &Value) {
    assert_eq!(expected, actual, "vector {vector_name}");
}

fn replay_hosts(vector_name: &str, input: &Value, expected: &Value, operation: &str) {
    let content = text_input(input, "content");
    let actual = match operation {
        "applyBlock" => {
            let domains: Vec<&str> = input
                .get("domains")
                .and_then(Value::as_array)
                .expect("domains array")
                .iter()
                .map(|value| value.as_str().expect("domain string"))
                .collect();
            let applied = HostsFileContent::apply_block(content, &domains);
            json!({
                "content": applied,
                "blockedDomains": HostsFileContent::count_blocked_domains(&applied),
                "hasBlock": HostsFileContent::has_block(&applied),
            })
        }
        "removeBlock" => {
            let removed = HostsFileContent::remove_block(content);
            if expected.get("idempotent").is_some() {
                let second = HostsFileContent::remove_block(&removed);
                json!({
                    "content": removed,
                    "secondContent": second,
                    "idempotent": removed == second,
                })
            } else {
                json!({
                    "content": removed,
                    "blockedDomains": HostsFileContent::count_blocked_domains(&removed),
                    "hasBlock": HostsFileContent::has_block(&removed),
                })
            }
        }
        "countBlockedDomains" => {
            json!({ "count": HostsFileContent::count_blocked_domains(content) })
        }
        "hasBlock" => json!({ "result": HostsFileContent::has_block(content) }),
        other => panic!("unknown hosts operation {other} in vector {vector_name}"),
    };
    check_hosts(vector_name, expected, &actual);
}

fn replay_identity(vector_name: &str, input: &Value, expected: &Value) {
    let operation = text_input(input, "operation");
    let actual = match operation {
        "authorInfo" => json!({
            "name": AuthorInfo::NAME,
            "title": AuthorInfo::TITLE,
            "portfolio": AuthorInfo::PORTFOLIO,
            "linkedin": AuthorInfo::LINKEDIN,
            "github": AuthorInfo::GITHUB,
            "repository": AuthorInfo::REPOSITORY,
            "email": AuthorInfo::EMAIL,
        }),
        "appInfo" => json!({
            "productName": AppInfo::PRODUCT_NAME,
            "productSubtitle": AppInfo::PRODUCT_SUBTITLE,
            "appUserModelId": AppInfo::APP_USER_MODEL_ID,
            "singleInstanceMutexName": AppInfo::SINGLE_INSTANCE_MUTEX_NAME,
            "dataFolderName": AppInfo::DATA_FOLDER_NAME,
            "runValueName": AppInfo::RUN_VALUE_NAME,
            "runKeyPath": AppInfo::RUN_KEY_PATH,
            "registryRootKey": AppInfo::REGISTRY_ROOT_KEY,
            "legacyDataFolderName": AppInfo::LEGACY_DATA_FOLDER_NAME,
            "legacySingleInstanceMutexName": AppInfo::LEGACY_SINGLE_INSTANCE_MUTEX_NAME,
        }),
        "protectedProcess" => json!({
            "result": AppInfo::is_protected_process_name(Some(text_input(input, "name"))),
        }),
        other => panic!("unknown identity operation {other} in vector {vector_name}"),
    };
    assert_eq!(expected, &actual, "vector {vector_name}");
}

#[test]
fn fpm_core_golden_vectors_match_csharp_oracle() {
    let files = load_golden_dir(golden_root()).expect("golden vectors load");
    let core_files: Vec<_> = files
        .iter()
        .filter(|file| file.component == "fpm-core")
        .collect();
    let behaviours: Vec<&str> = core_files
        .iter()
        .map(|file| file.behaviour.as_str())
        .collect();
    for required in [
        "hosts-file-content",
        "identity",
        "redaction",
        "domain-validator",
    ] {
        assert!(
            behaviours.contains(&required),
            "missing fpm-core behaviour {required}"
        );
    }

    for file in core_files {
        for vector in &file.vectors {
            match file.behaviour.as_str() {
                "hosts-file-content" => {
                    replay_hosts(
                        &vector.name,
                        &vector.input,
                        &vector.expected,
                        text_input(&vector.input, "operation"),
                    );
                }
                "identity" => replay_identity(&vector.name, &vector.input, &vector.expected),
                "redaction" => {
                    let value = text_input(&vector.input, "value");
                    let actual = json!({ "redacted": redact_text(value, &empty_context()) });
                    assert_eq!(&vector.expected, &actual, "vector {}", vector.name);
                }
                "domain-validator" => {
                    let domain = text_input(&vector.input, "domain");
                    let actual = json!({ "valid": HostsDomainValidator::is_valid(Some(domain)) });
                    assert_eq!(&vector.expected, &actual, "vector {}", vector.name);
                }
                other => panic!("unknown fpm-core behaviour {other}"),
            }
        }
    }
}
