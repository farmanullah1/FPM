// SPDX-License-Identifier: GPL-3.0-or-later
//! `fpm-debloat-preset.json` read/write matching `DebloatPresetFile`.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::model::DebloatCatalog;

/// Current preset document version.
pub const CURRENT_VERSION: i64 = 1;
/// On-disk preset file name.
pub const FILE_NAME: &str = "fpm-debloat-preset.json";
const MAX_IDS: usize = 500;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct PresetDocument {
    version: i64,
    tweaks: Option<Vec<String>>,
    apps: Option<Vec<String>>,
}

impl Default for PresetDocument {
    fn default() -> Self {
        Self {
            version: CURRENT_VERSION,
            tweaks: Some(Vec::new()),
            apps: Some(Vec::new()),
        }
    }
}

/// Validated import result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DebloatPresetImport {
    /// Known tweak ids in file order.
    pub tweak_ids: Vec<String>,
    /// Known app ids in file order.
    pub app_ids: Vec<String>,
    /// Unknown id warnings.
    pub warnings: Vec<String>,
}

impl DebloatPresetImport {
    /// True when the file had unknown ids.
    #[must_use]
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }
}

/// Serializes tweak and app ids to the indented version 1 document.
#[must_use]
pub fn serialize(tweak_ids: &[String], app_ids: &[String]) -> String {
    let mut tweaks = unique_sorted(tweak_ids);
    tweaks.sort();
    let mut apps = unique_sorted(app_ids);
    apps.sort();
    let document = PresetDocument {
        version: CURRENT_VERSION,
        tweaks: Some(tweaks),
        apps: Some(apps),
    };
    serde_json::to_string_pretty(&document).unwrap_or_default()
}

fn unique_sorted(ids: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    ids.iter()
        .filter(|id| seen.insert((*id).clone()))
        .cloned()
        .collect()
}

/// Parses and validates a preset file against the catalog.
///
/// # Errors
///
/// Returns the same documented invalid-data messages as the C# oracle.
pub fn parse(json: &str, catalog: &DebloatCatalog) -> Result<DebloatPresetImport, String> {
    let trimmed = json.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Err("The preset file is empty.".to_owned());
    }

    let mut document: PresetDocument = serde_json::from_str(json)
        .map_err(|error| format!("The preset file is not valid JSON: {error}"))?;
    let tweaks = document.tweaks.take().unwrap_or_default();
    let apps = document.apps.take().unwrap_or_default();

    if document.version != CURRENT_VERSION {
        return Err(format!(
            "Unsupported preset version {}; this build reads version {CURRENT_VERSION}.",
            document.version
        ));
    }
    if tweaks.len() > MAX_IDS || apps.len() > MAX_IDS {
        return Err(format!(
            "A preset may contain at most {MAX_IDS} tweak ids and app ids."
        ));
    }

    let known_tweaks: HashSet<&str> = catalog.tweaks.iter().map(|t| t.id.as_str()).collect();
    let known_apps: HashSet<&str> = catalog.apps.iter().map(|a| a.id.as_str()).collect();
    let mut warnings = Vec::new();
    let mut selected_tweaks = Vec::new();
    let mut selected_apps = Vec::new();

    for id in tweaks.iter().filter(|id| !id.trim().is_empty()) {
        if known_tweaks.contains(id.as_str()) {
            selected_tweaks.push(id.clone());
        } else {
            warnings.push(format!("Unknown tweak id '{id}' was ignored."));
        }
    }
    for id in apps.iter().filter(|id| !id.trim().is_empty()) {
        if known_apps.contains(id.as_str()) {
            selected_apps.push(id.clone());
        } else {
            warnings.push(format!("Unknown app id '{id}' was ignored."));
        }
    }

    Ok(DebloatPresetImport {
        tweak_ids: unique_sorted(&selected_tweaks),
        app_ids: unique_sorted(&selected_apps),
        warnings,
    })
}
