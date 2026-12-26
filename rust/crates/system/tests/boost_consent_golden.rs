// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `boost-consent` golden vector exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{
    BoostPhase, BoostPolicy, BoostTrigger, SETTLE_DELAY_SECONDS, TempConsentChoice,
    TempConsentPolicy,
};
use serde_json::Value;

const COMPONENT: &str = "fpm-system";
const BEHAVIOUR: &str = "boost-consent";

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("string field {key}"))
}

fn choice(name: &str) -> TempConsentChoice {
    TempConsentChoice::from_name(name).expect("choice")
}

#[test]
fn boost_consent_vector_matches_the_oracle() {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("boost-consent golden file");
    assert_eq!(file.vectors.len(), 1);
    let vector = &file.vectors[0];
    let input = &vector.input;
    let expected = &vector.expected;

    let choices: Vec<&str> = input["choices"]
        .as_array()
        .expect("choices")
        .iter()
        .map(|item| item.as_str().expect("choice"))
        .collect();
    let labels = &expected["labels"];
    for item in &choices {
        let value = choice(item);
        assert_eq!(TempConsentPolicy::label(value), text(labels, item));
        assert_eq!(
            TempConsentPolicy::should_ask(value),
            expected["shouldAsk"][*item].as_bool().expect("should ask")
        );
        assert_eq!(
            TempConsentPolicy::allows_temp(value),
            expected["allowsTemp"][*item]
                .as_bool()
                .expect("allows temp")
        );
    }

    let plans = input["plan"].as_array().expect("plan");
    let expected_plans = expected["plans"].as_array().expect("plans");
    assert_eq!(plans.len(), expected_plans.len());
    for (plan, want) in plans.iter().zip(expected_plans) {
        let selected = choice(text(plan, "choice"));
        let bytes = plan["reclaimableBytes"].as_i64().expect("bytes");
        let decision = TempConsentPolicy::plan(selected, bytes);
        assert_eq!(decision.ask, want["ask"].as_bool().expect("ask"));
        assert_eq!(
            decision.allow_temp,
            want["allowTemp"].as_bool().expect("allow")
        );
        assert_eq!(text(want, "choice"), selected.as_str());
        assert_eq!(want["reclaimableBytes"].as_i64().expect("bytes"), bytes);
    }

    let remembers = input["remember"].as_array().expect("remember");
    let expected_remembers = expected["remembers"].as_array().expect("remembers");
    assert_eq!(remembers.len(), expected_remembers.len());
    for (remember, want) in remembers.iter().zip(expected_remembers) {
        let result = TempConsentPolicy::remember(
            choice(text(remember, "current")),
            remember["allowed"].as_bool().expect("allowed"),
            remember["remember"].as_bool().expect("remember"),
        );
        assert_eq!(result.as_str(), want.as_str().expect("remembered"));
    }

    let allows = &expected["allowsTempCleanup"];
    assert_eq!(
        BoostPolicy::allows_temp_cleanup(BoostTrigger::Manual, true),
        allows["manualAllowed"].as_bool().expect("manual allowed")
    );
    assert_eq!(
        BoostPolicy::allows_temp_cleanup(BoostTrigger::Manual, false),
        allows["manualDenied"].as_bool().expect("manual denied")
    );
    assert_eq!(
        BoostPolicy::allows_temp_cleanup(BoostTrigger::Automatic, true),
        allows["automaticAllowed"].as_bool().expect("automatic")
    );

    for (name, phase) in [
        ("idle", BoostPhase::Idle),
        ("measuring", BoostPhase::Measuring),
        ("working", BoostPhase::Working),
        ("completed", BoostPhase::Completed),
        ("failed", BoostPhase::Failed),
    ] {
        assert_eq!(
            BoostPolicy::is_busy(phase),
            expected["isBusy"][name].as_bool().expect("busy")
        );
    }
    assert_eq!(
        i64::try_from(SETTLE_DELAY_SECONDS).expect("seconds"),
        expected["settleDelaySeconds"].as_i64().expect("settle")
    );
}
