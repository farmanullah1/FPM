// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `growth-watch` golden vectors exported from the C# oracle (card V10-R3-04).

use std::path::{Path, PathBuf};

use fpm_golden::{VectorFile, load_golden_dir};
use fpm_system::{
    BASELINE_FLOOR_BYTES, GrowthAvailability, GrowthWatchStateDoc, MINIMUM_SAMPLES,
    MINIMUM_SPAN_DAYS, SECONDS_PER_DAY, UNUSUAL_GROWTH_FLOOR_BYTES, VolumeLimits, VolumePoint,
    VolumeSnapshot, analyze, confidence_for, format_one_decimal, parse_iso_utc,
};
use serde_json::Value;

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn vector_file(behaviour: &str) -> VectorFile {
    let files = load_golden_dir(golden_root()).expect("golden load");
    files
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden file {behaviour}"))
}

fn iso_seconds(value: &Value, key: &str) -> i64 {
    parse_iso_utc(value[key].as_str().expect(key)).expect("iso timestamp")
}

fn strings(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .expect(key)
        .iter()
        .map(|item| item.as_str().expect("alert").to_owned())
        .collect()
}

#[test]
#[allow(clippy::too_many_lines)]
fn growth_watch_golden_matches_oracle() {
    for behaviour in ["growth-watch", "growth-watch-forecasts"] {
        replay_cases(&vector_file(behaviour));
    }
}

fn replay_cases(file: &VectorFile) {
    let vector = &file.vectors[0];
    let input = &vector.input;
    let expected = &vector.expected;

    for case in input["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let current = VolumeSnapshot {
            name: case["current"]["name"].as_str().expect("volume").to_owned(),
            total_bytes: case["current"]["totalBytes"].as_i64().expect("total"),
            free_bytes: case["current"]["freeBytes"].as_i64().expect("free"),
        };
        let points: Vec<VolumePoint> = case["points"]
            .as_array()
            .expect("points")
            .iter()
            .map(|point| VolumePoint {
                captured_utc: iso_seconds(point, "capturedUtc"),
                free_bytes: point["freeBytes"].as_i64().expect("freeBytes"),
            })
            .collect();
        let limits = VolumeLimits {
            minimum_free_gb: case["limits"]["minimumFreeGb"].as_f64().expect("min"),
            budget_used_gb: case["limits"]["budgetUsedGb"].as_f64().expect("budget"),
        };
        let row = analyze(&current, &points, &limits, iso_seconds(case, "nowUtc"));
        let want = &expected["cases"][name];

        assert_eq!(
            format!("{:?}", row.availability),
            want["availability"].as_str().expect("availability"),
            "{name} availability"
        );
        assert_eq!(
            format!("{:?}", row.confidence),
            want["confidence"].as_str().expect("confidence"),
            "{name} confidence"
        );
        assert_eq!(
            row.sample_count,
            usize::try_from(want["sampleCount"].as_u64().expect("samples")).expect("usize"),
            "{name} sample count"
        );
        assert_eq!(
            row.low_space_date.as_deref(),
            want["lowSpaceDate"].as_str(),
            "{name} low space date"
        );
        assert_eq!(
            row.message,
            want["message"].as_str().expect("message"),
            "{name} message"
        );
        assert_eq!(
            row.change_text(),
            want["changeText"].as_str().expect("change"),
            "{name} change"
        );
        assert_eq!(
            row.confidence_text(),
            want["confidenceText"].as_str().expect("confidence text"),
            "{name} confidence text"
        );
        assert_eq!(
            row.free_text(),
            want["freeText"].as_str().expect("free"),
            "{name} free"
        );
        assert_eq!(
            row.used_text(),
            want["usedText"].as_str().expect("used"),
            "{name} used"
        );
        assert_eq!(row.alerts, strings(want, "alerts"), "{name} alerts");
        assert_eq!(
            row.has_alerts(),
            want["hasAlerts"].as_bool().expect("has alerts"),
            "{name} has alerts"
        );
    }

    if let Some(confidence_cases) = input.get("confidenceCases").and_then(Value::as_array) {
        for case in confidence_cases {
            let name = case["name"].as_str().expect("name");
            let samples =
                usize::try_from(case["samples"].as_u64().expect("samples")).expect("usize");
            let span = case["spanDays"].as_f64().expect("span");
            let r2 = case["r2"].as_f64().expect("r2");
            assert_eq!(
                format!("{:?}", confidence_for(samples, span, r2)),
                expected["confidence"][name].as_str().expect("confidence"),
                "{name} confidence"
            );
        }
    }

    let _ = GrowthAvailability::Forecast;
    let _ = GrowthWatchStateDoc::default();
    let _ = SECONDS_PER_DAY;
}

#[test]
fn growth_watch_texts_golden_matches_oracle() {
    let file = vector_file("growth-watch-texts");
    let expected = &file.vectors[0].expected;
    assert_eq!(
        i64::try_from(MINIMUM_SAMPLES).expect("samples"),
        expected["minimumSamples"].as_i64().expect("samples")
    );
    assert_eq!(
        (MINIMUM_SPAN_DAYS - expected["minimumSpanDays"].as_f64().expect("span")).abs(),
        0.0
    );
    assert_eq!(
        UNUSUAL_GROWTH_FLOOR_BYTES,
        expected["unusualGrowthFloorBytes"].as_f64().expect("floor")
    );
    assert_eq!(
        BASELINE_FLOOR_BYTES,
        expected["baselineFloorBytes"].as_f64().expect("baseline")
    );
    assert_eq!(
        format_one_decimal(10.0),
        expected["format10"].as_str().expect("10")
    );
    assert_eq!(
        format_one_decimal(10.5),
        expected["format105"].as_str().expect("10.5")
    );
    assert_eq!(
        format_one_decimal(0.95),
        expected["format095"].as_str().expect("0.95")
    );
    assert_eq!(
        fpm_core::format_bytes(0),
        expected["format01"].as_str().expect("0")
    );
    assert_eq!(
        fpm_core::format_bytes(1024),
        expected["format1024"].as_str().expect("1024")
    );
    assert_eq!(
        fpm_core::format_bytes(1536 * 1024),
        expected["format1500"].as_str().expect("1500")
    );
}
