// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared golden parsing helpers for the health result tests.

use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{
    HealthCheckOutcome, HealthCheckReport, HealthCheckStageResult, HealthScoreCalculator,
    HealthScoreReport, HealthStage,
};
use serde_json::Value;

/// Finds the single expected object for `behaviour` under `contracts/golden/fpm-system`.
pub fn expected(behaviour: &str) -> Value {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let file = load_golden_dir(root)
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("{behaviour} golden file"));
    assert_eq!(file.vectors.len(), 1);
    file.vectors[0].expected.clone()
}

/// Parses a C# stage name.
pub fn parse_stage(name: &str) -> HealthStage {
    match name {
        "PcInformation" => HealthStage::PcInformation,
        "Network" => HealthStage::Network,
        "Space" => HealthStage::Space,
        "Apps" => HealthStage::Apps,
        "UsageTraces" => HealthStage::UsageTraces,
        "Defaults" => HealthStage::Defaults,
        "Startup" => HealthStage::Startup,
        other => panic!("unknown stage {other}"),
    }
}

/// Parses a C# outcome name.
pub fn parse_outcome(name: &str) -> HealthCheckOutcome {
    match name {
        "Pending" => HealthCheckOutcome::Pending,
        "Running" => HealthCheckOutcome::Running,
        "Done" => HealthCheckOutcome::Done,
        "Unavailable" => HealthCheckOutcome::Unavailable,
        "Cancelled" => HealthCheckOutcome::Cancelled,
        "NotRun" => HealthCheckOutcome::NotRun,
        other => panic!("unknown outcome {other}"),
    }
}

/// Parses a report input node.
pub fn parse_report(value: &Value) -> HealthCheckReport {
    let stages = value["stages"]
        .as_array()
        .expect("stages")
        .iter()
        .map(|stage| {
            let parsed = parse_stage(stage["stage"].as_str().expect("stage"));
            HealthCheckStageResult {
                stage: parsed,
                title: parsed.title().to_owned(),
                outcome: parse_outcome(stage["outcome"].as_str().expect("outcome")),
                detail: stage["detail"].as_str().expect("detail").to_owned(),
                bytes: stage["bytes"].as_i64(),
                items: stage["items"]
                    .as_i64()
                    .map(|items| i32::try_from(items).expect("items")),
            }
        })
        .collect();
    HealthCheckReport {
        stages,
        completed: value["completed"].as_bool().expect("completed"),
        cancelled: value["cancelled"].as_bool().expect("cancelled"),
    }
}

/// Finds a report by its `name` in a golden input report list.
pub fn named_report(reports: &Value, name: &str) -> HealthCheckReport {
    let entry = reports
        .as_array()
        .expect("reports")
        .iter()
        .find(|entry| entry["name"] == name)
        .unwrap_or_else(|| panic!("report {name}"));
    parse_report(entry)
}

/// Builds the score stub the exporter passes for `Some(score)`.
pub fn score(score: Option<i32>) -> Option<HealthScoreReport> {
    score.map(|value| HealthScoreReport {
        is_scored: true,
        score: value,
        band_word: HealthScoreCalculator::band_word(value).to_owned(),
        factors: Vec::new(),
        message: format!("{value}/100."),
    })
}
