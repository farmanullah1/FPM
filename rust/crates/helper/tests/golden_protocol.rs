// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays `fpm-helper/helper-protocol.json` exported from the C# oracle (card V10-R4-04).

use std::path::{Path, PathBuf};

use fpm_golden::{VectorFile, load_golden_dir};
use fpm_helper::protocol::{
    HelperCommand, HelperRequest, HelperResponse, RegistryValueState, TroubleshootRequest,
    command_names, parse_request, request_to_wire, response_to_wire,
};
use serde_json::{Value, json};

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn vector_expected() -> Value {
    let files = load_golden_dir(golden_root()).expect("golden load");
    let file: VectorFile = files
        .into_iter()
        .find(|file| file.component == "fpm-helper" && file.behaviour == "helper-protocol")
        .expect("missing helper-protocol golden file");
    file.vectors[0].expected.clone()
}

fn normalized_request(request: &HelperRequest) -> Value {
    json!({
        "command": request.command.name(),
        "ruleId": request.rule_id,
        "requestId": request.request_id,
        "domains": request.domains,
        "tweakId": request.tweak_id,
        "targetUser": request.target_user,
        "troubleshoot": {
            "action": request.troubleshoot.action,
            "serviceName": request.troubleshoot.service_name,
            "volume": request.troubleshoot.volume,
        },
    })
}

#[test]
fn helper_protocol_parse_cases_match_oracle() {
    let expected = vector_expected();
    let expected_commands: Vec<String> = expected["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .map(|value| value.as_str().expect("command").to_owned())
        .collect();
    assert_eq!(command_names(), expected_commands);

    for case in expected["parseCases"].as_array().expect("parseCases") {
        let name = case["name"].as_str().expect("name");
        let input = case["input"].as_str().expect("input");
        let expected_parsed = case["expected"]["parsed"].as_bool().expect("parsed");
        if let Ok(request) = parse_request(input) {
            assert!(expected_parsed, "{name}: expected parse failure");
            assert_eq!(
                normalized_request(&request),
                case["expected"]["request"],
                "{name}: normalized request"
            );
            if name == "debloat-restore-request" {
                assert_eq!(request.restore.len(), 1);
                let restored = &request.restore[0];
                assert_eq!(restored.hive, "HKCU");
                assert_eq!(restored.path, r"Software\Test");
                assert_eq!(restored.name, "Value");
                assert!(restored.existed);
                assert_eq!(restored.value_type, "DWord");
                assert_eq!(restored.value, Some(json!(1)));
            }
            if name == "integer-command" {
                assert_eq!(request.command, HelperCommand::RunDism);
            }
        } else {
            assert!(!expected_parsed, "{name}: expected successful parse");
            assert_eq!(
                case["expected"]["request"],
                json!({}),
                "{name}: empty request"
            );
        }
    }
}

#[test]
fn helper_protocol_request_serializations_match_oracle() {
    let expected = vector_expected();
    for case in expected["requestSerializations"]
        .as_array()
        .expect("requestSerializations")
    {
        let name = case["name"].as_str().expect("name");
        let request = match name {
            "clean-rule-request" => HelperRequest {
                command: HelperCommand::CleanRule,
                rule_id: "windows.system-temp".to_owned(),
                request_id: "req-1".to_owned(),
                ..HelperRequest::default()
            },
            "hosts-block-request" => HelperRequest {
                command: HelperCommand::ManageHostsBlock,
                request_id: "req-2".to_owned(),
                domains: vec!["example.com".to_owned(), "ads.example.net".to_owned()],
                ..HelperRequest::default()
            },
            "troubleshoot-request" => HelperRequest {
                command: HelperCommand::ChkdskScan,
                request_id: "req-3".to_owned(),
                troubleshoot: TroubleshootRequest {
                    volume: r"C:\".to_owned(),
                    ..TroubleshootRequest::default()
                },
                ..HelperRequest::default()
            },
            other => panic!("unexpected request serialization case {other}"),
        };
        let wire = request_to_wire(&request).expect("request wire");
        let parsed: Value = serde_json::from_str(&wire).expect("request json");
        assert_eq!(parsed, case["expected"], "{name}: request serialization");
    }
}

#[test]
fn helper_protocol_responses_match_oracle() {
    let expected = vector_expected();
    for case in expected["responses"].as_array().expect("responses") {
        let name = case["name"].as_str().expect("name");
        let response = match name {
            "success-response" => HelperResponse {
                success: true,
                bytes_freed: 2048,
                files_deleted: 12,
                files_skipped: 3,
                message: "2.0 KB removed from 12 file(s); 3 skipped.".to_owned(),
                request_id: "req-1".to_owned(),
                ..HelperResponse::default()
            },
            "failure-response" => HelperResponse {
                success: false,
                message: "Unsupported helper command.".to_owned(),
                request_id: "req-2".to_owned(),
                ..HelperResponse::default()
            },
            "debloat-response" => HelperResponse {
                success: true,
                detected: Some(true),
                message: "Already applied.".to_owned(),
                request_id: "req-3".to_owned(),
                values: vec![RegistryValueState {
                    hive: "HKCU".to_owned(),
                    path: r"Software\Test".to_owned(),
                    name: "Value".to_owned(),
                    existed: true,
                    value_type: "DWord".to_owned(),
                    value: Some(json!(1)),
                }],
                ..HelperResponse::default()
            },
            other => panic!("unexpected response case {other}"),
        };
        let wire = response_to_wire(&response).expect("response wire");
        let parsed: Value = serde_json::from_str(&wire).expect("response json");
        assert_eq!(parsed, case["expected"], "{name}: response serialization");
    }
}
