// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays the C#-exported text cleaner and unit/color golden vectors (card V10-R3-12).

use std::path::Path;

use fpm_golden::load_golden_dir;
use fpm_system::{
    COLOR_COPIED_STATUS, COLOR_PICK_STATUS, TextCase, UNIT_CATEGORIES, UNIT_INPUT_ERROR,
    clean_text, clean_text_status, color_hex, color_hsl, color_rgb, convert_unit,
    format_unit_value, unit_status,
};
use serde_json::Value;

fn golden(behaviour: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("contracts")
        .join("golden");
    let files = load_golden_dir(root).expect("golden load");
    let file = files
        .into_iter()
        .find(|file| file.component == "fpm-system" && file.behaviour == behaviour)
        .unwrap_or_else(|| panic!("missing golden behaviour {behaviour}"));
    file.vectors.first().expect("vector").expected.clone()
}

fn text(value: &Value, key: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key}"))
        .to_owned()
}

#[test]
fn text_cleaner_golden_is_replayed() {
    let expected = golden("text-cleaner");
    for case in expected["textCases"].as_array().expect("text") {
        let input = text(case, "input");
        let output = clean_text(
            &input,
            case["removeLineBreaks"].as_bool().expect("remove"),
            case["collapseSpaces"].as_bool().expect("collapse"),
            TextCase::parse(&text(case, "case")),
        );
        assert_eq!(output, text(case, "output"), "input={input:?}");
        assert_eq!(
            clean_text_status(input.chars().count(), output.chars().count()),
            text(case, "status")
        );
    }
    assert_eq!(UNIT_INPUT_ERROR, text(&expected, "unitInputError"));
    assert_eq!(COLOR_PICK_STATUS, text(&expected, "colorPickStatus"));
    assert_eq!(COLOR_COPIED_STATUS, text(&expected, "colorCopiedStatus"));
}

#[test]
fn unit_colors_golden_is_replayed() {
    let expected = golden("unit-colors");
    let categories = expected["unitCategories"].as_array().expect("categories");
    assert_eq!(categories.len(), UNIT_CATEGORIES.len());
    for (index, row) in categories.iter().enumerate() {
        let actual = &UNIT_CATEGORIES[index];
        assert_eq!(actual.id, text(row, "id"));
        assert_eq!(actual.label, text(row, "label"));
        let units = row["units"].as_array().expect("units");
        assert_eq!(units.len(), actual.units.len());
        for (unit_index, unit_row) in units.iter().enumerate() {
            let unit = &actual.units[unit_index];
            assert_eq!(unit.id, text(unit_row, "id"));
            assert_eq!(unit.label, text(unit_row, "label"));
            let to_base = unit_row["toBase"].as_f64().expect("toBase");
            assert!((unit.to_base - to_base).abs() < 1e-12, "{}", unit.id);
        }
    }
    for case in expected["conversions"].as_array().expect("conversions") {
        let category = text(case, "category");
        let from = text(case, "from");
        let to = text(case, "to");
        let value = case["value"].as_f64().expect("value");
        let ok = case["ok"].as_bool().expect("ok");
        match convert_unit(&category, &from, &to, value) {
            Ok(result) => {
                assert!(ok, "{category} {from}->{to}");
                assert_eq!(format_unit_value(result), text(case, "result"));
                let cat = UNIT_CATEGORIES
                    .iter()
                    .find(|item| item.id == category)
                    .expect("category");
                let from_label = cat.units.iter().find(|u| u.id == from).expect("from").label;
                let to_label = cat.units.iter().find(|u| u.id == to).expect("to").label;
                assert_eq!(
                    unit_status(value, from_label, result, to_label),
                    text(case, "status")
                );
            }
            Err(error) => {
                assert!(!ok, "{category} {from}->{to}");
                assert_eq!(error, text(case, "error"));
            }
        }
    }
    for case in expected["colors"].as_array().expect("colors") {
        let r = u8::try_from(case["r"].as_u64().expect("r")).expect("r");
        let g = u8::try_from(case["g"].as_u64().expect("g")).expect("g");
        let b = u8::try_from(case["b"].as_u64().expect("b")).expect("b");
        assert_eq!(color_hex(r, g, b), text(case, "hex"));
        assert_eq!(color_rgb(r, g, b), text(case, "rgb"));
        assert_eq!(color_hsl(r, g, b), text(case, "hsl"));
    }
}
