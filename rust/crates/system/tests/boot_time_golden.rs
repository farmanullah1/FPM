// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `boot-time` golden vectors exported from the C# oracle (L31, L36).

use std::path::PathBuf;

use fpm_golden::{VectorFile, load_golden_dir};
use fpm_system::{BootPerformanceSample, BootTimeAvailability, SOURCE_TEXT, build_report};
use serde_json::Value;

const COMPONENT: &str = "fpm-system";
const BEHAVIOUR: &str = "boot-time";
const EXPECTED_VECTORS: usize = 2;

fn golden_file() -> VectorFile {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("boot-time golden file");
    assert_eq!(file.vectors.len(), EXPECTED_VECTORS);
    file
}

fn vector<'a>(file: &'a VectorFile, name: &str) -> &'a fpm_golden::Vector {
    file.vectors
        .iter()
        .find(|vector| vector.name == name)
        .unwrap_or_else(|| panic!("missing vector {name}"))
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("string field {key}"))
}

fn bool_field(value: &Value, key: &str) -> bool {
    value
        .get(key)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| panic!("bool field {key}"))
}

fn sample_from(value: &Value) -> BootPerformanceSample {
    BootPerformanceSample {
        timestamp: text(value, "timestamp").to_owned(),
        boot_milliseconds: value["bootMilliseconds"].as_i64().expect("milliseconds"),
    }
}

#[test]
fn boot_time_analysis_vector_matches_the_oracle() {
    let file = golden_file();
    let vector = vector(&file, "boot-time-analysis");
    let input = &vector.input;
    let expected = &vector.expected;
    let samples: Vec<BootPerformanceSample> = input["samples"]
        .as_array()
        .expect("samples")
        .iter()
        .map(sample_from)
        .collect();
    let maximum = usize::try_from(input["maximum"].as_u64().expect("maximum")).expect("usize");
    let ordered = build_report(Some(&samples), maximum, None);
    assert_eq!(
        format!("{:?}", ordered.availability),
        text(expected, "orderedAvailability")
    );
    assert_eq!(
        u64::try_from(ordered.samples.len()).expect("len"),
        expected["orderedCount"].as_u64().expect("count")
    );
    let last_seconds = ordered.last_seconds().expect("last seconds");
    let expected_last = expected["orderedLastSeconds"].as_f64().expect("last");
    assert!((last_seconds - expected_last).abs() < 0.001);
    let rows = expected["orderedSampleTexts"].as_array().expect("rows");
    assert_eq!(rows.len(), ordered.samples.len());
    for (sample, row) in ordered.samples.iter().zip(rows) {
        assert_eq!(sample.timestamp_text(), text(row, "timestampText"));
        assert_eq!(sample.seconds_text(), text(row, "secondsText"));
    }
    assert_eq!(ordered.message, text(expected, "orderedMessage"));

    let empty = build_report(Some(&[]), 5, None);
    assert_eq!(
        format!("{:?}", empty.availability),
        text(expected, "emptyAvailability")
    );
    assert_eq!(empty.message, text(expected, "emptyMessage"));
    assert_eq!(empty.last_boot_text(), text(expected, "emptyLastBootText"));
    assert_eq!(empty.average_text(), text(expected, "emptyAverageText"));
    assert_eq!(empty.trend_text(), text(expected, "emptyTrendText"));

    let unavailable = build_report(None, 5, Some(text(input, "error")));
    assert_eq!(
        format!("{:?}", unavailable.availability),
        text(expected, "unavailableAvailability")
    );
    assert_eq!(unavailable.message, text(expected, "unavailableMessage"));

    let trends = input["trendCasesMilliseconds"]
        .as_array()
        .expect("trend cases");
    let keys = [
        "slowerTrendText",
        "fasterTrendText",
        "matchedTrendText",
        "singleTrendText",
    ];
    for (case, key) in trends.iter().zip(keys) {
        let trend_samples: Vec<BootPerformanceSample> = case
            .as_array()
            .expect("case")
            .iter()
            .enumerate()
            .map(|(index, value)| BootPerformanceSample {
                timestamp: format!("2026-11-{:02} 08:00", 29 - index),
                boot_milliseconds: value.as_i64().expect("milliseconds"),
            })
            .collect();
        let report = build_report(Some(&trend_samples), 5, None);
        assert_eq!(report.trend_text(), text(expected, key), "trend {key}");
    }
}

#[test]
fn boot_time_texts_vector_matches_the_oracle() {
    let file = golden_file();
    let vector = vector(&file, "boot-time-texts");
    let input = &vector.input;
    let expected = &vector.expected;
    let samples: Vec<BootPerformanceSample> = input["samples"]
        .as_array()
        .expect("samples")
        .iter()
        .map(sample_from)
        .collect();
    let measured = build_report(Some(&samples), 5, None);
    assert_eq!(
        BootTimeAvailability::Measured.text(),
        text(expected, "availabilityMeasured")
    );
    assert_eq!(measured.message, text(expected, "statusMeasured"));
    assert_eq!(
        measured.last_boot_text(),
        text(expected, "lastBootMeasured")
    );
    assert_eq!(measured.average_text(), text(expected, "averageMeasured"));
    assert_eq!(measured.trend_text(), text(expected, "trendMeasured"));
    assert_eq!(SOURCE_TEXT, text(expected, "sourceText"));
    assert_eq!(
        measured.has_samples(),
        bool_field(expected, "hasSamplesMeasured")
    );
    let rows = expected["samples"].as_array().expect("rows");
    assert_eq!(rows.len(), measured.samples.len());
    for (sample, row) in measured.samples.iter().zip(rows) {
        assert_eq!(sample.timestamp_text(), text(row, "timestampText"));
        assert_eq!(sample.seconds_text(), text(row, "secondsText"));
    }

    let no_events = build_report(Some(&[]), 5, None);
    assert_eq!(
        no_events.availability.text(),
        text(expected, "availabilityNoEvents")
    );
    assert_eq!(no_events.message, text(expected, "statusNoEvents"));
    assert_eq!(
        no_events.last_boot_text(),
        text(expected, "lastBootNoEvents")
    );
    assert_eq!(no_events.average_text(), text(expected, "averageNoEvents"));
    assert_eq!(no_events.trend_text(), text(expected, "trendNoEvents"));

    let failure = format!(
        "Boot time could not be read: {}",
        text(input, "failureMessage")
    );
    let unavailable = build_report(None, 5, Some(&failure));
    assert_eq!(
        unavailable.availability.text(),
        text(expected, "availabilityUnavailable")
    );
    assert_eq!(unavailable.message, text(expected, "statusUnavailable"));
    assert_eq!(
        unavailable.has_samples(),
        bool_field(expected, "hasSamplesUnavailable")
    );
}
