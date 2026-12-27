// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `health-score*` golden vectors exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{
    HealthScoreCalculator, HealthScoreInputs, HealthScoreReport, parse_iso_utc_seconds,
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

fn vector(behaviour: &str) -> (Value, Value) {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("{behaviour} golden file"));
    assert_eq!(file.vectors.len(), 1);
    (
        file.vectors[0].input.clone(),
        file.vectors[0].expected.clone(),
    )
}

fn input_from(value: &Value) -> HealthScoreInputs {
    let text = |key: &str| value[key].as_str().map(str::to_owned);
    let i64_of = |key: &str| value[key].as_i64();
    let f64_of = |key: &str| value[key].as_f64();
    HealthScoreInputs {
        now_utc: parse_iso_utc_seconds(text("nowUtc").as_deref().expect("nowUtc")).expect("now"),
        drive_free_bytes: i64_of("driveFreeBytes"),
        drive_total_bytes: i64_of("driveTotalBytes"),
        drive_name: text("driveName").unwrap_or_else(|| "the system drive".to_owned()),
        drive_unavailable_reason: text("driveUnavailableReason"),
        memory_used_percent: f64_of("memoryUsedPercent"),
        memory_unavailable_reason: text("memoryUnavailableReason"),
        quarantine_bytes: i64_of("quarantineBytes"),
        quarantine_file_count: i32::try_from(value["quarantineFileCount"].as_i64().unwrap_or(0))
            .expect("count"),
        quarantine_unavailable_reason: text("quarantineUnavailableReason"),
        last_cleanup_utc: text("lastCleanupUtc").and_then(|text| parse_iso_utc_seconds(&text)),
        cleanup_run_count: i32::try_from(value["cleanupRunCount"].as_i64().unwrap_or(0))
            .expect("count"),
        cleanup_unavailable_reason: text("cleanupUnavailableReason"),
        last_boot_seconds: f64_of("lastBootSeconds"),
        boot_unavailable_reason: text("bootUnavailableReason"),
        temperature_celsius: f64_of("temperatureCelsius"),
        temperature_unavailable_reason: text("temperatureUnavailableReason"),
    }
}

fn report_node(report: &HealthScoreReport) -> Value {
    let factors: Vec<Value> = report
        .factors
        .iter()
        .map(|factor| {
            json!({
                "key": factor.key,
                "label": factor.label,
                "maximumDeduction": factor.maximum_deduction,
                "isAvailable": factor.is_available,
                "deduction": factor.deduction,
                "deductionText": factor.deduction_text(),
                "explanation": factor.explanation,
                "unavailableReason": factor.unavailable_reason
            })
        })
        .collect();
    json!({
        "isScored": report.is_scored,
        "score": report.score,
        "bandWord": report.band_word,
        "scoreText": report.score_text(),
        "summaryText": report.summary_text(),
        "message": report.message,
        "deductionTotal": report.deduction_total(),
        "hasDeductions": report.has_deductions(),
        "availableCount": report.available_count(),
        "factors": factors
    })
}

#[test]
fn health_score_vector_matches_the_oracle() {
    let groups: [(&str, &[&str], bool); 4] = [
        ("health-score", &["healthy", "thresholds"], true),
        (
            "health-score-deductions",
            &["deductions", "rounding"],
            false,
        ),
        (
            "health-score-unavailable",
            &["noSources", "unavailableReasons"],
            false,
        ),
        (
            "health-score-edges",
            &["staleCleanup", "barelyOverMemory"],
            false,
        ),
    ];
    for (behaviour, names, has_bands) in groups {
        let (input, expected) = vector(behaviour);
        let cases = input["cases"].as_array().expect("cases");
        assert_eq!(cases.len(), names.len(), "{behaviour} case count");
        for (name, case_input) in names.iter().zip(cases) {
            let report = HealthScoreCalculator::calculate(&input_from(case_input));
            assert_eq!(
                report_node(&report),
                expected["cases"][*name],
                "{behaviour} case {name}"
            );
        }
        if has_bands {
            let band_scores = input["bandScores"].as_array().expect("bandScores");
            for score in band_scores {
                let value = i32::try_from(score.as_i64().expect("score")).expect("i32");
                assert_eq!(
                    json!(HealthScoreCalculator::band_word(value)),
                    expected["bands"][value.to_string()],
                    "band {value}"
                );
            }
        }
    }
}
