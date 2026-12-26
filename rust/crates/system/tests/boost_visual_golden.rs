// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the `boost-visual` golden vector exported from the C# oracle (L31, L36).

use std::path::{Path, PathBuf};

use fpm_golden::load_golden_dir;
use fpm_system::{BoostPhase, visual_for};
use fpm_ui::MotionLevel;
use serde_json::Value;

const COMPONENT: &str = "fpm-system";
const BEHAVIOUR: &str = "boost-visual";

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
}

fn motion(name: &str) -> MotionLevel {
    match name {
        "Full" => MotionLevel::Full,
        "Reduced" => MotionLevel::Reduced,
        "None" => MotionLevel::None,
        other => panic!("unknown motion {other}"),
    }
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("string field {key}"))
}

#[test]
fn boost_visual_vector_matches_the_oracle() {
    let file = load_golden_dir(golden_root())
        .expect("golden load")
        .into_iter()
        .find(|file| file.component == COMPONENT && file.behaviour == BEHAVIOUR)
        .expect("boost-visual golden file");
    assert_eq!(file.vectors.len(), 1);
    let vector = &file.vectors[0];
    let cases = vector.input["cases"].as_array().expect("cases");
    let expected = &vector.expected;
    assert_eq!(cases.len(), 11);
    for case in cases {
        let name = text(case, "name");
        let phase = BoostPhase::from_name(text(case, "phase")).expect("phase");
        let progress = case
            .get("progress")
            .and_then(Value::as_f64)
            .unwrap_or(f64::NAN);
        let visual = visual_for(
            phase,
            progress,
            motion(text(case, "motion")),
            case["cancelled"].as_bool().expect("cancelled"),
        );
        let want = expected
            .get(name)
            .unwrap_or_else(|| panic!("expected visual {name}"));
        assert_eq!(visual.fill.as_str(), text(want, "fill"), "{name} fill");
        assert_eq!(
            visual.show_rocket,
            want["showRocket"].as_bool().expect("rocket"),
            "{name}"
        );
        assert_eq!(
            visual.rocket_leaving,
            want["rocketLeaving"].as_bool().expect("leaving"),
            "{name}"
        );
        assert_eq!(
            visual.show_check,
            want["showCheck"].as_bool().expect("check"),
            "{name}"
        );
        assert_eq!(
            visual.shake,
            want["shake"].as_bool().expect("shake"),
            "{name}"
        );
        assert_eq!(
            visual.show_cancel,
            want["showCancel"].as_bool().expect("cancel"),
            "{name}"
        );
        assert_eq!(visual.label, text(want, "label"), "{name} label");
        assert_eq!(
            visual.compact_label,
            text(want, "compactLabel"),
            "{name} compact"
        );
        assert_eq!(
            visual.is_busy(),
            want["isBusy"].as_bool().expect("busy"),
            "{name} busy"
        );
        let expected_progress = want["progress"].as_f64().expect("progress");
        assert!(
            (visual.progress - expected_progress).abs() < 1e-12,
            "{name} progress {} != {expected_progress}",
            visual.progress
        );
    }
}
