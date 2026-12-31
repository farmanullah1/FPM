// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden-vector replay tests for the coach-mark tour catalog and state rules (V10-R6-05).

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::Value;

use crate::onboarding_tour::{TOUR_STEPS, TourState, tour_move};

fn load_golden() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
        .join("fpm-onboarding")
        .join("onboarding-tour.json");
    let text = std::fs::read_to_string(path).expect("read onboarding-tour.json");
    let array: Value = serde_json::from_str(&text).expect("parse onboarding-tour.json");
    array[0]["expected"].clone()
}

#[test]
fn onboarding_tour_matches_oracle() {
    let doc = load_golden();

    let expected_steps = doc["steps"].as_array().expect("steps");
    assert_eq!(TOUR_STEPS.len(), expected_steps.len());
    for (actual, expected) in TOUR_STEPS.iter().zip(expected_steps.iter()) {
        assert_eq!(actual.id, expected["id"].as_str().unwrap());
        assert_eq!(actual.title, expected["title"].as_str().unwrap());
        assert_eq!(actual.body, expected["body"].as_str().unwrap());
        assert_eq!(actual.page_key, expected["pageKey"].as_str().unwrap());
        assert_eq!(actual.anchor_key, expected["anchorKey"].as_str().unwrap());
    }

    let unavailable: BTreeSet<&str> = doc["unavailableAnchors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();

    for row in doc["moveCases"].as_array().expect("moveCases") {
        let name = row["name"].as_str().unwrap();
        let from = isize::try_from(row["from"].as_i64().unwrap()).unwrap();
        let dir = isize::try_from(row["direction"].as_i64().unwrap()).unwrap();
        let expected = row["result"].as_i64().unwrap();
        let actual = tour_move(&TOUR_STEPS, from, dir, &unavailable)
            .map_or(-1_i64, |idx| i64::try_from(idx).unwrap());
        assert_eq!(actual, expected, "{name}");
    }

    let vm_doc = &doc["vmStates"];
    let mut state = TourState::new();
    state.start();
    assert_eq!(
        state.progress_text(),
        vm_doc["startProgress"].as_str().unwrap()
    );
    assert_eq!(
        state.next_label(),
        vm_doc["startNextLabel"].as_str().unwrap()
    );
    assert_eq!(state.is_first(), vm_doc["startIsFirst"].as_bool().unwrap());
    assert_eq!(state.is_last(), vm_doc["startIsLast"].as_bool().unwrap());

    state.go_to(TOUR_STEPS.len() - 1);
    assert_eq!(
        state.progress_text(),
        vm_doc["lastProgress"].as_str().unwrap()
    );
    assert_eq!(
        state.next_label(),
        vm_doc["lastNextLabel"].as_str().unwrap()
    );
    assert_eq!(state.is_last(), vm_doc["lastIsLast"].as_bool().unwrap());

    state.go_next();
    assert_eq!(
        !state.is_open(),
        vm_doc["closedAfterFinish"].as_bool().unwrap()
    );
}
