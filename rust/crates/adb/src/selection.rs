// SPDX-License-Identifier: GPL-3.0-or-later
//! Selection import/export parsing (C# `Services/Android/AndroidBackupService.cs`).

use std::collections::{BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

use crate::catalog::FpmPackageCatalog;
use crate::command::is_valid_package_id;

/// Result of importing a selection file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AndroidSelectionImportResult {
    /// Known ids.
    pub package_ids: Vec<String>,
    /// Ids not in the catalog.
    pub unknown_ids: Vec<String>,
    /// Summary message.
    pub message: String,
}

fn unique_ids<'a>(values: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .filter(|value| !value.trim().is_empty())
        .filter_map(|value| {
            let trimmed = value.trim();
            seen.insert(trimmed.to_owned()).then(|| trimmed.to_owned())
        })
        .collect()
}

/// Filters, deduplicates and ordinal-sorts package ids for export.
#[must_use]
pub fn normalize_selection(package_ids: &[String]) -> Vec<String> {
    let ids: BTreeSet<String> = package_ids
        .iter()
        .filter(|id| is_valid_package_id(id))
        .cloned()
        .collect();
    ids.into_iter().collect()
}

/// Renders selection file text in upstream line or JSON `{ "packages": [...] }` format.
#[must_use]
pub fn selection_export_text(package_ids: &[String], upstream_text_format: bool) -> String {
    let ids = normalize_selection(package_ids);
    if upstream_text_format {
        if ids.is_empty() {
            String::new()
        } else {
            let mut text = ids.join("\r\n");
            text.push_str("\r\n");
            text
        }
    } else {
        let mut text = serde_json::to_string_pretty(&serde_json::json!({ "packages": ids }))
            .unwrap_or_default();
        text.push('\n');
        text
    }
}

/// Parses selection text and classifies ids as known (in catalog or valid) and unknown.
#[must_use]
pub fn parse_selection(
    text: &str,
    json_format: bool,
    catalog: &FpmPackageCatalog,
) -> AndroidSelectionImportResult {
    let ids: Vec<String> = if json_format {
        let value: serde_json::Value =
            serde_json::from_str(text).unwrap_or(serde_json::Value::Null);
        let root = value.as_object();
        let array = match root {
            Some(object) => object
                .get("packages")
                .or_else(|| object.get("Packages"))
                .map_or(&value, |packages| packages),
            None => &value,
        };
        let mut values = Vec::new();
        if let Some(items) = array.as_array() {
            for item in items {
                if let Some(text) = item.as_str() {
                    values.push(text.to_owned());
                } else if let Some(object) = item.as_object()
                    && let Some(id) = object
                        .get("id")
                        .or_else(|| object.get("Id"))
                        .and_then(serde_json::Value::as_str)
                {
                    values.push(id.to_owned());
                }
            }
        }
        unique_ids(values.iter().map(String::as_str))
    } else {
        unique_ids(text.split(['\r', '\n']))
    };
    let mut known = Vec::new();
    let mut unknown = Vec::new();
    for id in ids {
        let in_catalog = catalog.find(&id).is_some();
        if in_catalog || is_valid_package_id(&id) {
            known.push(id.clone());
        }
        if !in_catalog {
            unknown.push(id);
        }
    }
    let message = if unknown.is_empty() {
        format!("{} package id(s) imported.", known.len())
    } else {
        format!(
            "{} package id(s) imported; {} unknown id(s) ignored.",
            known.len(),
            unknown.len()
        )
    };
    AndroidSelectionImportResult {
        package_ids: known,
        unknown_ids: unknown,
        message,
    }
}
