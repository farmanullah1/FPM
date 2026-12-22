// SPDX-License-Identifier: GPL-3.0-or-later
//! Card V10-R1-02: direct unit tests for `fpm-rules`.
//!
//! The shared golden vectors are replayed in `tests/golden.rs`; these tests cover the same
//! behaviour with hand-written fixtures so a failure points at the crate, not the loader.

use std::collections::HashMap;

use fpm_rules::catalog;
use fpm_rules::engine::RuleEngine;
use fpm_rules::fact::FactValue;
use fpm_rules::loader::parse_rule_file;
use fpm_rules::model::RuleScope;
use fpm_rules::outcome::RuleEvaluationStatus;

const MEMORY_RULE: &str = r#"{"schemaVersion":1,"rules":[{"id":"memory.high-sustained","scope":"memory","severity":"warning","enabled":true,"forSeconds":0,"cooldownSeconds":60,"when":{"all":[{"fact":"ram.used.pct","op":">=","value":85,"hysteresis":5}]},"explain":"Memory high.","suggestedAction":"open-page"}]}"#;

const ANY_RULE: &str = r#"{"schemaVersion":1,"rules":[{"id":"toolbar.unplugged-low","scope":"toolbar","severity":"info","enabled":true,"when":{"any":[{"fact":"battery.pct","op":"<=","value":20},{"fact":"battery.charging","op":"==","value":false}]},"explain":"Battery low.","suggestedAction":"none"}]}"#;

const DISABLED_RULE: &str = r#"{"schemaVersion":1,"rules":[{"id":"storage.off","scope":"storage","severity":"warning","enabled":false,"when":{"all":[{"fact":"disk.system.free.pct","op":"<=","value":10}]},"explain":"Disk full.","suggestedAction":"review-plan"}]}"#;

fn facts(pairs: &[(&str, FactValue)]) -> HashMap<String, FactValue> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), value.clone()))
        .collect()
}

fn t0() -> f64 {
    1_796_979_600.0 // 2026-12-11T09:00:00Z
}

fn engine_for(json: &str) -> RuleEngine {
    RuleEngine::new(parse_rule_file(json).unwrap().rules)
}

fn ram(percent: f64) -> HashMap<String, FactValue> {
    facts(&[("ram.used.pct", FactValue::from_number(percent))])
}

#[test]
fn engine_memory_fires_immediately() {
    let mut engine = engine_for(MEMORY_RULE);
    let outcome = engine.evaluate(&ram(90.0), t0());
    assert_eq!(outcome.len(), 1);
    assert_eq!(outcome[0].status, RuleEvaluationStatus::Fired);
}

#[test]
fn engine_memory_cooldown_then_fires_again() {
    let mut engine = engine_for(MEMORY_RULE);
    let first = engine.evaluate(&ram(95.0), t0());
    assert_eq!(first[0].status, RuleEvaluationStatus::Fired);
    let second = engine.evaluate(&ram(95.0), t0() + 10.0);
    assert_eq!(second[0].status, RuleEvaluationStatus::Cooldown);
    let third = engine.evaluate(&ram(95.0), t0() + 100.0);
    assert_eq!(third[0].status, RuleEvaluationStatus::Fired);
}

#[test]
fn engine_hysteresis_fired_below_threshold_after_previous_fire() {
    let mut engine = engine_for(MEMORY_RULE);
    assert_eq!(
        engine.evaluate(&ram(86.0), t0())[0].status,
        RuleEvaluationStatus::Fired
    );
    // After cooldown, 82% is below threshold 85 but above release point 80: still fires.
    assert_eq!(
        engine.evaluate(&ram(82.0), t0() + 100.0)[0].status,
        RuleEvaluationStatus::Fired
    );
}

#[test]
fn engine_hysteresis_not_matched_below_release_point() {
    let mut engine = engine_for(MEMORY_RULE);
    assert_eq!(
        engine.evaluate(&ram(86.0), t0())[0].status,
        RuleEvaluationStatus::Fired
    );
    // After cooldown, 79% is below release point 80: not matched.
    assert_eq!(
        engine.evaluate(&ram(79.0), t0() + 100.0)[0].status,
        RuleEvaluationStatus::NotMatched
    );
}

#[test]
fn engine_any_rule_fired_on_one_condition() {
    let mut engine = engine_for(ANY_RULE);
    let outcome = engine.evaluate(
        &facts(&[
            ("battery.pct", FactValue::from_number(35.0)),
            ("battery.charging", FactValue::from_flag(false)),
        ]),
        t0(),
    );
    assert_eq!(outcome[0].status, RuleEvaluationStatus::Fired);
}

#[test]
fn engine_any_rule_not_matched_when_all_false() {
    let mut engine = engine_for(ANY_RULE);
    let outcome = engine.evaluate(
        &facts(&[
            ("battery.pct", FactValue::from_number(80.0)),
            ("battery.charging", FactValue::from_flag(true)),
        ]),
        t0() + 1.0,
    );
    assert_eq!(outcome[0].status, RuleEvaluationStatus::NotMatched);
}

#[test]
fn engine_any_rule_unavailable_when_fact_missing() {
    let mut engine = engine_for(ANY_RULE);
    let outcome = engine.evaluate(
        &facts(&[("battery.pct", FactValue::from_number(80.0))]),
        t0() + 2.0,
    );
    assert_eq!(outcome[0].status, RuleEvaluationStatus::Unavailable);
}

#[test]
fn engine_disabled_rule_never_fires() {
    let mut engine = engine_for(DISABLED_RULE);
    let outcome = engine.evaluate(
        &facts(&[("disk.system.free.pct", FactValue::from_number(2.0))]),
        t0(),
    );
    assert_eq!(outcome[0].status, RuleEvaluationStatus::Disabled);
    assert!(!outcome[0].fired());
}

#[test]
fn loader_unknown_fact_rejected() {
    let json = MEMORY_RULE.replace("ram.used.pct", "ram.made.up");
    let error = parse_rule_file(&json).unwrap_err();
    assert!(error.to_string().contains("no FPM code produces"));
}

#[test]
fn loader_ordering_text_fact_rejected() {
    let json = MEMORY_RULE.replace(
        r#""fact":"ram.used.pct","op":">=","value":85"#,
        r#""fact":"battery.charging","op":">","value":true"#,
    );
    let error = parse_rule_file(&json).unwrap_err();
    assert!(error.to_string().contains("ordering only works on numbers"));
}

#[test]
fn loader_unknown_property_rejected() {
    let json = MEMORY_RULE.replace(
        r#""cooldownSeconds":60,"#,
        r#""cooldownSeconds":60,"automaticallyDelete":true,"#,
    );
    let error = parse_rule_file(&json).unwrap_err();
    assert!(error.to_string().contains("unknown property"));
}

#[test]
fn catalog_contains_ram_used_pct() {
    assert!(catalog::contains("ram.used.pct"));
    assert!(!catalog::contains("ram.made.up"));
}

#[test]
fn catalog_scope_memory() {
    assert_eq!(RuleScope::Memory.as_str(), "memory");
}
