// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `health-verdicts`, `health-markdown`, `health-cards` and `health-cards-stopped`
//! golden vectors exported from the C# oracle (L31, L36).

mod health_common;

use fpm_system::{HealthResultCard, HealthVerdict, build_health_cards, build_health_markdown};
use health_common::{expected, named_report, score};
use serde_json::{Value, json};

fn verdict_node(verdict: &HealthVerdict) -> Value {
    json!({
        "level": verdict.level.name(),
        "title": verdict.title,
        "subtitle": verdict.subtitle,
        "badgeWord": verdict.badge_word,
        "showsAttentionBadge": verdict.shows_attention_badge()
    })
}

fn card_node(card: &HealthResultCard) -> Value {
    json!({
        "stage": card.stage.name(),
        "title": card.title,
        "subtitle": card.subtitle,
        "iconKey": card.icon_key,
        "isProblem": card.is_problem,
        "isUnavailable": card.is_unavailable,
        "isHealthy": card.is_healthy,
        "bytes": card.bytes
    })
}

#[test]
fn health_verdicts_vector_matches_the_oracle() {
    let file_expected = expected("health-verdicts");
    let file_input = vector_input("health-verdicts");
    let reports = &file_input["reports"];
    let cases = file_input["verdicts"].as_array().expect("verdict cases");
    let expected_verdicts = file_expected["verdicts"].as_object().expect("verdicts");
    assert_eq!(cases.len(), expected_verdicts.len());
    for case in cases {
        let name = case["name"].as_str().expect("name");
        let report = named_report(reports, case["report"].as_str().expect("report"));
        let score_value = case["score"]
            .as_i64()
            .map(|v| i32::try_from(v).expect("score"));
        let score_report = score(score_value);
        let problems =
            usize::try_from(case["problemCards"].as_u64().expect("problemCards")).expect("usize");
        let verdict = HealthVerdict::for_report(&report, score_report.as_ref(), problems);
        assert_eq!(
            &verdict_node(&verdict),
            &expected_verdicts[name],
            "verdict {name}"
        );
    }
}

#[test]
fn health_markdown_vector_matches_the_oracle() {
    let file_expected = expected("health-markdown");
    let file_input = vector_input("health-markdown");
    let reports = &file_input["reports"];
    let cases = file_input["markdowns"].as_array().expect("markdown cases");
    let expected_markdowns = file_expected["markdowns"].as_object().expect("markdowns");
    assert_eq!(cases.len(), expected_markdowns.len());
    for case in cases {
        let name = case["name"].as_str().expect("name");
        let report = named_report(reports, case["report"].as_str().expect("report"));
        let score_value = case["score"]
            .as_i64()
            .map(|v| i32::try_from(v).expect("score"));
        let score_report = score(score_value);
        let cards = build_health_cards(&report);
        let problems = cards.iter().filter(|card| card.is_problem).count();
        let verdict = HealthVerdict::for_report(&report, score_report.as_ref(), problems);
        let checked_at = case["checkedAt"]
            .as_str()
            .expect("checkedAt")
            .replace('T', " ");
        let checked_at: String = checked_at.chars().take(16).collect();
        let markdown = build_health_markdown(&report, score_report.as_ref(), &verdict, &checked_at);
        assert_eq!(
            &json!(markdown),
            &expected_markdowns[name],
            "markdown {name}"
        );
    }
}

#[test]
fn health_cards_vectors_match_the_oracle() {
    for behaviour in ["health-cards", "health-cards-stopped"] {
        let file_expected = expected(behaviour);
        let file_input = vector_input(behaviour);
        let reports = &file_input["reports"];
        let expected_cards = file_expected["cards"].as_object().expect("cards");
        let entries = reports.as_array().expect("reports");
        assert_eq!(entries.len(), expected_cards.len());
        for entry in entries {
            let name = entry["name"].as_str().expect("name");
            let report = named_report(reports, name);
            let cards: Vec<Value> = build_health_cards(&report).iter().map(card_node).collect();
            assert_eq!(&json!(cards), &expected_cards[name], "{behaviour} {name}");
        }
    }
}

fn vector_input(behaviour: &str) -> Value {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let file = fpm_golden::load_golden_dir(root)
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .expect("golden file");
    file.vectors[0].input.clone()
}
