// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden-vector replay and unit tests for the sidecar supervisor and handshake (card V10-R5-02).

use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;

use crate::downloads_supervisor::{
    HEALTHY_UPTIME_SECS, INITIAL_DELAY_SECS, MAXIMUM_ATTEMPTS, MAXIMUM_DELAY_SECS,
    SidecarRestartPolicy, is_async_event, run_handshake,
};

fn load_golden() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
        .join("fpm-dl-ui")
        .join("sidecar-supervisor.json");
    let text = std::fs::read_to_string(path).expect("read sidecar-supervisor.json");
    let array: Value = serde_json::from_str(&text).expect("parse sidecar-supervisor.json");
    array[0]["expected"].clone()
}

#[test]
#[allow(clippy::cast_precision_loss)]
fn sidecar_restart_policy_matches_oracle() {
    let doc = load_golden();
    let policy_doc = &doc["policy"];

    assert_eq!(
        INITIAL_DELAY_SECS as f64,
        policy_doc["initialDelaySecs"].as_f64().unwrap()
    );
    assert_eq!(
        MAXIMUM_DELAY_SECS as f64,
        policy_doc["maximumDelaySecs"].as_f64().unwrap()
    );
    assert_eq!(
        HEALTHY_UPTIME_SECS as f64,
        policy_doc["healthyUptimeSecs"].as_f64().unwrap()
    );
    assert_eq!(
        i64::from(MAXIMUM_ATTEMPTS),
        policy_doc["maximumAttempts"].as_i64().unwrap()
    );

    for row in policy_doc["delays"].as_array().expect("delays") {
        let attempt = i32::try_from(row["attempt"].as_i64().unwrap()).unwrap();
        let expected_secs = row["seconds"].as_f64().unwrap();
        assert!(
            (SidecarRestartPolicy::delay_for(attempt).as_secs_f64() - expected_secs).abs() < 1e-9
        );
    }

    let mut policy = SidecarRestartPolicy::new();
    for expected in policy_doc["nextDelays"].as_array().expect("nextDelays") {
        let actual = policy.next_delay().map(|d| d.as_secs_f64());
        assert_eq!(actual, expected.as_f64());
    }
    assert!(!policy.can_restart());
    policy.reset();
    assert!(policy.can_restart());
    assert_eq!(policy.attempts(), 0);

    for row in policy_doc["healthyCases"].as_array().expect("healthyCases") {
        let secs = row["seconds"].as_f64().unwrap();
        let expected = row["healthy"].as_bool().unwrap();
        assert_eq!(
            SidecarRestartPolicy::is_healthy(Duration::from_secs_f64(secs)),
            expected
        );
    }
}

#[test]
fn sidecar_handshake_matches_oracle() {
    let doc = load_golden();
    for row in doc["handshakes"].as_array().expect("handshakes") {
        let name = row["name"].as_str().unwrap();
        let token = row["token"].as_str().unwrap();
        let expected_protocol = i32::try_from(row["expectedProtocol"].as_i64().unwrap()).unwrap();
        let input = row["input"].as_str().unwrap();
        let lines: Vec<&str> = input.lines().collect();
        let mut outgoing = Vec::new();
        let result = run_handshake(token, expected_protocol, &lines, &mut outgoing);
        assert_eq!(
            result.state.name(),
            row["state"].as_str().unwrap(),
            "{name}"
        );
        assert_eq!(result.message, row["message"].as_str().unwrap(), "{name}");
        assert_eq!(
            result.succeeded(),
            row["succeeded"].as_bool().unwrap(),
            "{name}"
        );
        let expected_sent = row["sent"].as_str().unwrap().trim();
        if expected_sent.is_empty() {
            assert!(outgoing.is_empty(), "{name}");
        } else {
            assert_eq!(outgoing.len(), 1, "{name}");
            let actual_json: Value = serde_json::from_str(&outgoing[0]).unwrap();
            let expected_json: Value = serde_json::from_str(expected_sent).unwrap();
            assert_eq!(actual_json, expected_json, "{name}");
        }
    }
    assert!(is_async_event("progress"));
    assert!(!is_async_event("unknown"));
}
