// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `health-check` golden vector exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use fpm_golden::load_golden_dir;
use fpm_system::{
    CHECK_TEXTS, HealthCheckOutcome, HealthCheckProbe, HealthCheckReport, HealthCheckRing,
    HealthCheckRunner, HealthCheckStageResult, HealthStage, ProbeResult, StageWords, stage_words,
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

fn vector(behaviour: &str) -> Value {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("{behaviour} golden file"));
    assert_eq!(file.vectors.len(), 1);
    file.vectors[0].expected.clone()
}

fn words_json(words: &StageWords) -> Value {
    json!({
        "statusWord": words.status_word,
        "outcomeWord": words.outcome_word,
        "isPending": words.is_pending,
        "isRunning": words.is_running,
        "isDone": words.is_done,
        "isUnavailable": words.is_unavailable,
        "isStopped": words.is_stopped,
        "isAnswered": words.is_answered
    })
}

fn report_node(report: &HealthCheckReport) -> Value {
    json!({
        "isIncomplete": report.is_incomplete(),
        "answeredCount": report.answered_count(),
        "summaryText": report.summary_text(),
        "completed": report.completed,
        "cancelled": report.cancelled
    })
}

fn stage_node(stage: &HealthCheckStageResult) -> Value {
    json!({
        "stage": stage.stage.name(),
        "title": stage.title,
        "outcome": stage.outcome.name(),
        "detail": stage.detail
    })
}

fn runner_node(report: &HealthCheckReport, progress: Option<Vec<String>>) -> Value {
    let mut node = json!({
        "completed": report.completed,
        "cancelled": report.cancelled,
        "isIncomplete": report.is_incomplete(),
        "answeredCount": report.answered_count(),
        "summaryText": report.summary_text(),
        "stages": report.stages.iter().map(stage_node).collect::<Vec<_>>()
    });
    if let Some(progress) = progress {
        node["progress"] = json!(progress);
    }
    node
}

fn done_probe(stage: HealthStage) -> HealthCheckProbe {
    HealthCheckProbe::new(stage, move |_| {
        ProbeResult::Answered(HealthCheckStageResult::new(
            stage,
            HealthCheckOutcome::Done,
            "Measured.",
        ))
    })
}

fn isolated_failure() -> (HealthCheckReport, Vec<String>) {
    let probes = vec![
        done_probe(HealthStage::Startup),
        HealthCheckProbe::new(HealthStage::PcInformation, |_| {
            ProbeResult::Failed("boom".to_owned())
        }),
        done_probe(HealthStage::Space),
    ];
    let mut runner = HealthCheckRunner::new(probes).expect("runner");
    let mut progress = Vec::new();
    let report = runner.run(&AtomicBool::new(false), &mut |row| {
        progress.push(format!(
            "{}:{}:{}",
            row.stage.name(),
            row.outcome.name(),
            row.detail
        ));
    });
    (report, progress)
}

fn cancelled_midway() -> HealthCheckReport {
    let probes = vec![
        HealthCheckProbe::new(HealthStage::PcInformation, |flag| {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
            ProbeResult::Cancelled
        }),
        done_probe(HealthStage::Network),
        done_probe(HealthStage::Space),
    ];
    let mut runner = HealthCheckRunner::new(probes).expect("runner");
    let flag = AtomicBool::new(false);
    runner.run(&flag, &mut |_| {})
}

fn cancelled_report() -> HealthCheckReport {
    let stages = HealthStage::ORDERED
        .iter()
        .enumerate()
        .map(|(index, stage)| {
            if index == 2 {
                HealthCheckStageResult::new(
                    *stage,
                    HealthCheckOutcome::Cancelled,
                    "Stopped — the check was cancelled.",
                )
            } else {
                HealthCheckStageResult::new(
                    *stage,
                    HealthCheckOutcome::NotRun,
                    "Not checked — the check was cancelled.",
                )
            }
        })
        .collect();
    HealthCheckReport {
        stages,
        completed: false,
        cancelled: true,
    }
}

fn completed_report(unavailable_defaults: bool) -> HealthCheckReport {
    let stages = HealthStage::ORDERED
        .iter()
        .map(|stage| {
            let outcome = if unavailable_defaults && *stage == HealthStage::Defaults {
                HealthCheckOutcome::Unavailable
            } else {
                HealthCheckOutcome::Done
            };
            HealthCheckStageResult::new(*stage, outcome, "Measured.")
        })
        .collect();
    HealthCheckReport {
        stages,
        completed: true,
        cancelled: false,
    }
}

fn stopped_report() -> HealthCheckReport {
    let stages = HealthStage::ORDERED
        .iter()
        .map(|stage| {
            HealthCheckStageResult::new(*stage, HealthCheckOutcome::Pending, "Not checked yet.")
        })
        .collect();
    HealthCheckReport {
        stages,
        completed: false,
        cancelled: false,
    }
}

#[test]
#[allow(clippy::cast_possible_truncation)]
fn health_check_vector_matches_the_oracle() {
    let expected = vector("health-check");
    assert_eq!(CHECK_TEXTS.len(), HealthStage::ORDERED.len());

    let ordered: Vec<Value> = HealthStage::ORDERED
        .iter()
        .map(|stage| json!(stage.name()))
        .collect();
    assert_eq!(json!(ordered), expected["ordered"]);

    let mut titles = serde_json::Map::new();
    let mut short_titles = serde_json::Map::new();
    let mut order_of = serde_json::Map::new();
    for stage in HealthStage::ORDERED {
        titles.insert(stage.name().to_owned(), json!(stage.title()));
        short_titles.insert(stage.name().to_owned(), json!(stage.short_title()));
        order_of.insert(stage.name().to_owned(), json!(stage.order_of()));
    }
    assert_eq!(Value::Object(titles), expected["titles"]);
    assert_eq!(Value::Object(short_titles), expected["shortTitles"]);
    assert_eq!(Value::Object(order_of), expected["orderOf"]);

    let mut stage_words_map = serde_json::Map::new();
    let mut result_words_map = serde_json::Map::new();
    for outcome in HealthCheckOutcome::ALL {
        stage_words_map.insert(outcome.name().to_owned(), words_json(&stage_words(outcome)));
        result_words_map.insert(
            outcome.name().to_owned(),
            json!(outcome.result_outcome_word()),
        );
    }
    assert_eq!(Value::Object(stage_words_map), expected["stageWords"]);
    assert_eq!(
        Value::Object(result_words_map),
        expected["resultOutcomeWords"]
    );

    let reports = json!({
        "completedAll": report_node(&completed_report(false)),
        "completedUnavailable": report_node(&completed_report(true)),
        "cancelledPartial": report_node(&cancelled_report()),
        "stoppedPartial": report_node(&stopped_report())
    });
    assert_eq!(reports, expected["reports"]);

    let (isolated, progress) = isolated_failure();
    assert_eq!(
        runner_node(&isolated, Some(progress)),
        expected["runner"]["isolatedFailure"]
    );
    assert_eq!(
        runner_node(&cancelled_midway(), None),
        expected["runner"]["cancelledMidway"]
    );

    let ring = &expected["ring"];
    assert_eq!(
        ring["canvasWidth"],
        json!(HealthCheckRing::CANVAS_WIDTH as i64)
    );
    assert_eq!(
        ring["canvasHeight"],
        json!(HealthCheckRing::CANVAS_HEIGHT as i64)
    );
    assert_eq!(ring["centreX"], json!(HealthCheckRing::CENTRE_X as i64));
    assert_eq!(ring["centreY"], json!(HealthCheckRing::CENTRE_Y as i64));
    let chips = ring["chips"].as_array().expect("chips");
    assert_eq!(chips.len(), 7);
    for (index, chip) in chips.iter().enumerate() {
        let stage = HealthStage::ORDERED[index];
        assert_eq!(chip["stage"], json!(stage.name()));
        assert_eq!(chip["shortTitle"], json!(stage.short_title()));
        let left = chip["left"].as_f64().expect("left");
        let top = chip["top"].as_f64().expect("top");
        assert!(
            (left - HealthCheckRing::chip_left(index)).abs() < 1e-9,
            "left {index}"
        );
        assert!(
            (top - HealthCheckRing::chip_top(index)).abs() < 1e-9,
            "top {index}"
        );
    }
}
