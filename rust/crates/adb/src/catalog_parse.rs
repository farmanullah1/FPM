// SPDX-License-Identifier: GPL-3.0-or-later
//! Catalog JSON and UAD-import parsing (C# `Core/Android/FpmPackageParser.cs`).

use std::collections::{BTreeMap, HashSet};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::catalog::{
    FpmPackageCatalog, FpmPackageEntry, FpmPackageListSource, FpmPackageLoadResult,
    FpmPackageLoadStatus, FpmRemovalTier, MISSING_DESCRIPTION,
};

fn strip_json_extensions(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut without_comments = String::with_capacity(input.len());
    let mut index = 0;
    let mut in_string = false;
    while index < chars.len() {
        let current = chars[index];
        if in_string {
            without_comments.push(current);
            if current == '\\' && index + 1 < chars.len() {
                index += 1;
                without_comments.push(chars[index]);
            } else if current == '"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        if current == '"' {
            in_string = true;
            without_comments.push(current);
            index += 1;
            continue;
        }
        if current == '/' && index + 1 < chars.len() {
            if chars[index + 1] == '/' {
                while index < chars.len() && chars[index] != '\n' {
                    index += 1;
                }
                continue;
            }
            if chars[index + 1] == '*' {
                index += 2;
                while index + 1 < chars.len() && !(chars[index] == '*' && chars[index + 1] == '/') {
                    index += 1;
                }
                index = (index + 2).min(chars.len());
                continue;
            }
        }
        without_comments.push(current);
        index += 1;
    }
    let chars: Vec<char> = without_comments.chars().collect();
    let mut output = String::with_capacity(chars.len());
    let mut in_string = false;
    let mut index = 0;
    while index < chars.len() {
        let current = chars[index];
        if in_string {
            output.push(current);
            if current == '\\' && index + 1 < chars.len() {
                index += 1;
                output.push(chars[index]);
            } else if current == '"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        if current == '"' {
            in_string = true;
            output.push(current);
            index += 1;
            continue;
        }
        if current == ',' {
            let mut next = index + 1;
            while next < chars.len() && chars[next].is_whitespace() {
                next += 1;
            }
            if next < chars.len() && (chars[next] == ']' || chars[next] == '}') {
                index += 1;
                continue;
            }
        }
        output.push(current);
        index += 1;
    }
    output
}

fn get_ci<'a>(object: &'a serde_json::Map<String, Value>, name: &str) -> Option<&'a Value> {
    object
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value)
}

fn optional_string_list(
    object: &serde_json::Map<String, Value>,
    name: &str,
) -> Result<Option<Vec<String>>, String> {
    let Some(value) = get_ci(object, name) else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let Some(array) = value.as_array() else {
        return Err(format!("has a non-array '{name}'."));
    };
    let mut values = Vec::with_capacity(array.len());
    for item in array {
        let Some(text) = item.as_str() else {
            return Err(format!("has a non-string item in '{name}'."));
        };
        values.push(text.to_owned());
    }
    Ok(Some(values))
}

fn parse_tier_name(value: &str) -> Option<FpmRemovalTier> {
    match value.to_ascii_lowercase().as_str() {
        "safe" => Some(FpmRemovalTier::Safe),
        "advanced" => Some(FpmRemovalTier::Advanced),
        "expert" => Some(FpmRemovalTier::Expert),
        "critical" => Some(FpmRemovalTier::Critical),
        "unlisted" => Some(FpmRemovalTier::Unlisted),
        _ => None,
    }
}

fn parse_source_name(value: &str) -> Option<FpmPackageListSource> {
    match value.to_ascii_lowercase().as_str() {
        "builtin" => Some(FpmPackageListSource::BuiltIn),
        "imported" => Some(FpmPackageListSource::Imported),
        "device" => Some(FpmPackageListSource::Device),
        _ => None,
    }
}

/// Parses FPM's catalog object format.
///
/// # Errors
/// Returns the oracle validation message or a JSON parse error.
pub fn try_parse(json: &str) -> Result<FpmPackageCatalog, String> {
    if json.trim().is_empty() {
        return Err("Empty input".to_owned());
    }
    let cleaned = strip_json_extensions(json);
    let value: Value =
        serde_json::from_str(&cleaned).map_err(|error| format!("JSON parse error: {error}"))?;
    let Some(root) = value.as_object() else {
        return Err("JSON parse error: root must be an object".to_owned());
    };
    let Some(packages) = get_ci(root, "packages").and_then(Value::as_array) else {
        return Err("No packages found in JSON".to_owned());
    };
    if packages.is_empty() {
        return Err("No packages found in JSON".to_owned());
    }
    let version = get_ci(root, "version")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if version.trim().is_empty() {
        return Err("Missing version field".to_owned());
    }
    let mut seen = HashSet::new();
    let mut entries = Vec::with_capacity(packages.len());
    for package in packages {
        let Some(object) = package.as_object() else {
            return Err("Package entry is not an object".to_owned());
        };
        let id = get_ci(object, "id").and_then(Value::as_str).unwrap_or("");
        if id.trim().is_empty() {
            return Err("Package entry missing Id".to_owned());
        }
        if !seen.insert(id.to_owned()) {
            return Err(format!("Duplicate package Id: {id}"));
        }
        let tier_text = get_ci(object, "tier").and_then(Value::as_str).unwrap_or("");
        let Some(tier) = parse_tier_name(tier_text) else {
            return Err(format!("Invalid tier '{tier_text}' for package {id}"));
        };
        let source_text = get_ci(object, "source")
            .and_then(Value::as_str)
            .unwrap_or("");
        let Some(source) = parse_source_name(source_text) else {
            return Err(format!("Invalid source '{source_text}' for package {id}"));
        };
        let description = get_ci(object, "description")
            .and_then(Value::as_str)
            .unwrap_or("");
        let description = if description.trim().is_empty() {
            MISSING_DESCRIPTION.to_owned()
        } else {
            description.trim().to_owned()
        };
        entries.push(FpmPackageEntry {
            id: id.to_owned(),
            description,
            tier,
            source,
            dependencies: optional_string_list(object, "dependencies")?.unwrap_or_default(),
            needed_by: optional_string_list(object, "neededBy")?.unwrap_or_default(),
            labels: optional_string_list(object, "labels")?.unwrap_or_default(),
        });
    }
    let sha256 = get_ci(root, "sha256")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    Ok(FpmPackageCatalog {
        packages: entries,
        version: version.to_owned(),
        sha256,
    })
}

fn required_trimmed_string(object: &serde_json::Map<String, Value>, name: &str) -> Option<String> {
    let value = get_ci(object, name)?.as_str()?.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn map_uad_tier(removal: &str) -> Option<FpmRemovalTier> {
    match removal.trim().to_ascii_lowercase().as_str() {
        "recommended" | "safe" => Some(FpmRemovalTier::Safe),
        "advanced" => Some(FpmRemovalTier::Advanced),
        "expert" => Some(FpmRemovalTier::Expert),
        "unsafe" | "critical" => Some(FpmRemovalTier::Critical),
        "unlisted" => Some(FpmRemovalTier::Unlisted),
        _ => None,
    }
}

/// Parses a user-supplied UAD-format package array. Duplicate ids are last-wins.
///
/// # Errors
/// Returns the oracle validation message or a JSON parse error.
pub fn try_parse_uad_list(json: &str) -> Result<FpmPackageCatalog, String> {
    let cleaned = strip_json_extensions(json);
    let value: Value =
        serde_json::from_str(&cleaned).map_err(|error| format!("JSON parse error: {error}"))?;
    let Some(array) = value.as_array() else {
        return Err("The package list must be a JSON array.".to_owned());
    };
    if array.is_empty() {
        return Err("No packages found in JSON".to_owned());
    }
    let mut packages: BTreeMap<String, FpmPackageEntry> = BTreeMap::new();
    for (index, item) in array.iter().enumerate() {
        let row = index + 1;
        let Some(object) = item.as_object() else {
            return Err(format!("Row {row} is not a JSON object."));
        };
        let Some(id) = required_trimmed_string(object, "id") else {
            return Err(format!("Row {row} is missing a string 'id'."));
        };
        let Some(removal) = required_trimmed_string(object, "removal") else {
            return Err(format!("Package {id} is missing a string 'removal'."));
        };
        let Some(tier) = map_uad_tier(&removal) else {
            return Err(format!(
                "Package {id} has an unknown removal tier '{removal}'."
            ));
        };
        let description = match get_ci(object, "description") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) => Some(text.clone()),
            Some(_) => return Err(format!("Package {id} has a non-string 'description'.")),
        };
        let dependencies = optional_string_list(object, "dependencies")
            .map_err(|problem| format!("Package {id} {problem}"))?
            .unwrap_or_default();
        let needed_by = optional_string_list(object, "neededBy")
            .map_err(|problem| format!("Package {id} {problem}"))?
            .unwrap_or_default();
        let labels = optional_string_list(object, "labels")
            .map_err(|problem| format!("Package {id} {problem}"))?
            .unwrap_or_default();
        if let Some(list) = get_ci(object, "list")
            && !list.is_null()
            && !list.is_string()
        {
            return Err(format!("Package {id} has a non-string 'list'."));
        }
        let description = match description {
            Some(text) if !text.trim().is_empty() => text.trim().to_owned(),
            _ => MISSING_DESCRIPTION.to_owned(),
        };
        packages.insert(
            id.clone(),
            FpmPackageEntry {
                id,
                description,
                tier,
                source: FpmPackageListSource::Imported,
                dependencies,
                needed_by,
                labels,
            },
        );
    }
    let digest = Sha256::digest(json.as_bytes());
    let sha256 = crate::hex::encode(&digest);
    Ok(FpmPackageCatalog {
        packages: packages.into_values().collect(),
        version: "uad-imported".to_owned(),
        sha256,
    })
}

/// Parses FPM catalog JSON or a UAD package array.
///
/// # Errors
/// Returns the parser error from the detected format.
pub fn try_parse_any(json: &str) -> Result<FpmPackageCatalog, String> {
    if json.trim().is_empty() {
        return Err("Empty input".to_owned());
    }
    if json.trim_start().starts_with('[') {
        try_parse_uad_list(json)
    } else {
        try_parse(json)
    }
}

pub(crate) fn load_from_json(json: &str) -> FpmPackageLoadResult {
    match try_parse_any(json) {
        Ok(catalog) => FpmPackageLoadResult {
            status: FpmPackageLoadStatus::Ready,
            message: "Package list loaded".to_owned(),
            catalog: Some(catalog),
        },
        Err(error) => FpmPackageLoadResult {
            status: FpmPackageLoadStatus::Invalid,
            message: error,
            catalog: None,
        },
    }
}
