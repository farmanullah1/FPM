// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden-vector replay tests for floating toolbar docking and ring geometry (card V10-R6-02).

use std::path::PathBuf;

use serde_json::Value;

use crate::toolbar_dock::{
    Bounds, DockEdge, WorkArea, expanded_bounds, is_large_arc, resolve_edge, ring_point_at,
    strip_bounds,
};

fn load_golden() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden")
        .join("fpm-toolbar")
        .join("toolbar-dock.json");
    let text = std::fs::read_to_string(path).expect("read toolbar-dock.json");
    let array: Value = serde_json::from_str(&text).expect("parse toolbar-dock.json");
    array[0]["expected"].clone()
}

fn parse_edge(text: &str) -> DockEdge {
    match text {
        "Left" => DockEdge::Left,
        "Top" => DockEdge::Top,
        "Right" => DockEdge::Right,
        "Bottom" => DockEdge::Bottom,
        _ => DockEdge::None,
    }
}

fn assert_bounds_close(actual: Bounds, expected: &Value, label: &str) {
    assert!(
        (actual.left - expected["left"].as_f64().unwrap()).abs() < 1e-9,
        "{label} left"
    );
    assert!(
        (actual.top - expected["top"].as_f64().unwrap()).abs() < 1e-9,
        "{label} top"
    );
    assert!(
        (actual.width - expected["width"].as_f64().unwrap()).abs() < 1e-9,
        "{label} width"
    );
    assert!(
        (actual.height - expected["height"].as_f64().unwrap()).abs() < 1e-9,
        "{label} height"
    );
}

#[test]
fn toolbar_dock_and_ring_match_oracle() {
    let doc = load_golden();
    let wa = &doc["workArea"];
    let work = WorkArea {
        left: wa["left"].as_f64().unwrap(),
        top: wa["top"].as_f64().unwrap(),
        width: wa["width"].as_f64().unwrap(),
        height: wa["height"].as_f64().unwrap(),
    };

    for row in doc["resolveCases"].as_array().expect("resolveCases") {
        let name = row["name"].as_str().unwrap();
        let bounds = Bounds {
            left: row["left"].as_f64().unwrap(),
            top: row["top"].as_f64().unwrap(),
            width: row["width"].as_f64().unwrap(),
            height: row["height"].as_f64().unwrap(),
        };
        assert_eq!(
            resolve_edge(bounds, work).name(),
            row["edge"].as_str().unwrap(),
            "{name}"
        );
    }

    for row in doc["edges"].as_array().expect("edges") {
        let edge_name = row["edge"].as_str().unwrap();
        let edge = parse_edge(edge_name);
        assert_eq!(edge.is_vertical(), row["isVertical"].as_bool().unwrap());
        assert_bounds_close(strip_bounds(edge, work), &row["strip"], edge_name);
        assert_bounds_close(
            expanded_bounds(edge, 320.0, 420.0, work),
            &row["expanded"],
            edge_name,
        );
    }

    for row in doc["ringCases"].as_array().expect("ringCases") {
        let pct = row["percent"].as_f64().unwrap();
        let pt = ring_point_at(pct);
        assert!((pt.x - row["x"].as_f64().unwrap()).abs() < 1e-9, "x@{pct}");
        assert!((pt.y - row["y"].as_f64().unwrap()).abs() < 1e-9, "y@{pct}");
        assert_eq!(
            is_large_arc(pct),
            row["isLargeArc"].as_bool().unwrap(),
            "largeArc@{pct}"
        );
    }
}
