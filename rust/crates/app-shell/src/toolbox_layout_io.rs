// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads and writes `toolbox.layout.json` in the C# shape (card V10-R3-12):
//! `{"Version":1,"Entries":[{"Id":"metric_ram","Title":"RAM","Icon3DKey":"Memory",
//! "Enabled":true,"Kind":0,"Status":"..."}]}` with numeric `Kind`.

use std::path::Path;

use fpm_system::{DEFAULT_LAYOUT, LayoutEntry, LayoutKind, default_layout, filter_import};
use serde_json::{Value, json};

fn kind_number(kind: LayoutKind) -> u8 {
    match kind {
        LayoutKind::Metric => 0,
        LayoutKind::Action => 1,
        LayoutKind::Tool => 2,
    }
}

fn kind_from_value(value: &Value) -> Option<LayoutKind> {
    match value {
        Value::Number(number) => match number.as_u64() {
            Some(0) => Some(LayoutKind::Metric),
            Some(1) => Some(LayoutKind::Action),
            Some(2) => Some(LayoutKind::Tool),
            _ => None,
        },
        Value::String(text) => LayoutKind::parse(text),
        _ => None,
    }
}

pub(crate) fn layout_file(data_dir: &Path) -> std::path::PathBuf {
    data_dir.join("toolbox.layout.json")
}

pub(crate) fn export_file(data_dir: &Path) -> std::path::PathBuf {
    data_dir.join("toolbox.layout.export.json")
}

/// Parses the C# layout file shape. Returns `None` when the version, ids or kinds are not a
/// complete valid layout.
pub(crate) fn parse_layout(text: &str) -> Option<Vec<LayoutEntry>> {
    let value: Value = serde_json::from_str(text).ok()?;
    if value.get("Version").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    let entries = value.get("Entries").and_then(Value::as_array)?;
    let mut pairs: Vec<(String, bool)> = Vec::new();
    for entry in entries {
        let id = entry.get("Id").and_then(Value::as_str)?;
        let enabled = entry.get("Enabled").and_then(Value::as_bool)?;
        let kind = entry.get("Kind").and_then(kind_from_value).or_else(|| {
            DEFAULT_LAYOUT
                .iter()
                .find(|item| item.id.eq_ignore_ascii_case(id))
                .map(|item| item.kind)
        });
        kind?;
        pairs.push((id.to_owned(), enabled));
    }
    filter_import(&pairs)
}

/// Reads the layout from the data folder, falling back to the defaults.
pub(crate) fn load_layout(data_dir: &Path) -> Vec<LayoutEntry> {
    std::fs::read_to_string(layout_file(data_dir))
        .ok()
        .and_then(|text| parse_layout(&text))
        .unwrap_or_else(default_layout)
}

/// Serializes a layout in the C# file shape.
pub(crate) fn layout_json(layout: &[LayoutEntry]) -> String {
    let entries: Vec<Value> = layout
        .iter()
        .map(|entry| {
            json!({
                "Id": entry.id,
                "Title": entry.title,
                "Icon3DKey": entry.icon,
                "Enabled": entry.enabled,
                "Kind": kind_number(entry.kind),
                "Status": entry.status
            })
        })
        .collect();
    serde_json::to_string_pretty(&json!({ "Version": 1, "Entries": entries }))
        .unwrap_or_else(|_| "{\"Version\":1,\"Entries\":[]}".to_owned())
}

/// Writes the layout atomically (`*.tmp` then rename), like C# `Save`.
pub(crate) fn save_layout(data_dir: &Path, layout: &[LayoutEntry]) -> Result<(), String> {
    std::fs::create_dir_all(data_dir).map_err(|error| error.to_string())?;
    let path = layout_file(data_dir);
    let temp = data_dir.join("toolbox.layout.json.tmp");
    std::fs::write(&temp, layout_json(layout)).map_err(|error| error.to_string())?;
    std::fs::rename(&temp, &path).map_err(|error| error.to_string())
}

/// Writes the export copy used by Export and Import layout.
pub(crate) fn write_export(
    data_dir: &Path,
    layout: &[LayoutEntry],
) -> Result<std::path::PathBuf, String> {
    std::fs::create_dir_all(data_dir).map_err(|error| error.to_string())?;
    let path = export_file(data_dir);
    std::fs::write(&path, layout_json(layout)).map_err(|error| error.to_string())?;
    Ok(path)
}

pub(crate) fn string_list(settings: &fpm_settings::AppSettings, key: &str) -> Vec<String> {
    settings
        .extra
        .get(key)
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
}

pub(crate) fn set_string_list(
    settings: &mut fpm_settings::AppSettings,
    key: &str,
    items: &[String],
) {
    settings.extra.insert(key.to_owned(), json!(items));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_round_trips_through_csharp_shape() {
        let mut layout = default_layout();
        layout[0].enabled = false;
        let text = layout_json(&layout);
        assert!(text.contains("\"Kind\": 0"));
        let parsed = parse_layout(&text).expect("layout");
        assert_eq!(parsed.len(), 9);
        assert!(!parsed[0].enabled);
        assert_eq!(parsed[0].title, "RAM");
        assert!(parse_layout("{\"Version\":2,\"Entries\":[]}").is_none());
    }
}
