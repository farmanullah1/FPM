// SPDX-License-Identifier: GPL-3.0-or-later
//! Strict validation of `data/cleanup/rules.json` (card V10-R2-02).
//!
//! Mirrors the constraints of `data/cleanup/rules.schema.json` and the cross-field rules the
//! C# catalog relies on, so a bad row fails at load time instead of widening a cleanup target.

use std::collections::HashSet;

use crate::catalog::{Discovery, RulesDocument};

const INVALID_PATH_CHARS: &[char] = &['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// Returns the first validation problem, or `Ok(())` when the document is usable.
pub(crate) fn validate_document(document: &RulesDocument) -> Result<(), String> {
    if document.schema_version != super::catalog::RULES_SCHEMA_VERSION {
        return Err(format!(
            "unsupported schemaVersion {} (expected {})",
            document.schema_version,
            super::catalog::RULES_SCHEMA_VERSION
        ));
    }
    validate_unique_folders(&document.ai_junk_folders, "aiJunkFolders")?;
    validate_unique_paths(&document.chromium_cache_folders, "chromiumCacheFolders")?;
    validate_unique_folders(&document.chromium_profile_folders, "chromiumProfileFolders")?;
    validate_unique_folders(
        &document.chromium_profile_prefixes,
        "chromiumProfilePrefixes",
    )?;
    validate_folder_name(
        &document.firefox_profile_cache_folder,
        "firefoxProfileCacheFolder",
    )?;
    validate_unique_folders(&document.ai_profile_markers, "aiProfileMarkers")?;
    validate_unique_templates(&document.omnirush_roots, "omnirushRoots")?;
    if document.omnirush_note.trim().is_empty() {
        return Err("omnirushNote must not be empty".to_owned());
    }
    if document.debug_note.trim().is_empty() {
        return Err("debugNote must not be empty".to_owned());
    }
    if document.rules.is_empty() {
        return Err("rules must not be empty".to_owned());
    }

    let mut ids = HashSet::new();
    for rule in &document.rules {
        if !ids.insert(rule.id.clone()) {
            return Err(format!("duplicate rule id '{}'", rule.id));
        }
        validate_rule(rule)?;
    }
    Ok(())
}

fn validate_rule(rule: &crate::catalog::RuleTemplate) -> Result<(), String> {
    let id = &rule.id;
    if !valid_id(id) {
        return Err(format!(
            "rule id '{id}' must be lowercase words separated by dots"
        ));
    }
    for (field, value) in [
        ("category", &rule.category),
        ("application", &rule.application),
        ("name", &rule.name),
        ("description", &rule.description),
        ("safetyNote", &rule.safety_note),
        ("rebuildImpact", &rule.rebuild_impact),
    ] {
        if value.trim().is_empty() {
            return Err(format!("rule '{id}' has an empty {field}"));
        }
    }
    for extension in &rule.extensions {
        if !valid_extension(extension) {
            return Err(format!("rule '{id}' has invalid extension '{extension}'"));
        }
    }
    if rule.minimum_age_minutes > 525_600 {
        return Err(format!("rule '{id}' minimumAgeMinutes exceeds 525600"));
    }
    if let Some(process) = &rule.process_name
        && (process.is_empty()
            || !process
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')))
    {
        return Err(format!("rule '{id}' has invalid processName '{process}'"));
    }
    if !rule.evidence.is_empty() {
        validate_template(&rule.evidence)
            .map_err(|reason| format!("rule '{id}' evidence: {reason}"))?;
    }
    for root in &rule.roots {
        validate_template(root).map_err(|reason| format!("rule '{id}' root: {reason}"))?;
    }
    validate_discovery(rule).map_err(|reason| format!("rule '{id}': {reason}"))?;
    Ok(())
}

fn validate_discovery(rule: &crate::catalog::RuleTemplate) -> Result<(), String> {
    match rule.discovery {
        Discovery::Static => {
            if rule.confidence.is_none() {
                return Err("static rule needs confidence".to_owned());
            }
            if rule.roots.is_empty() {
                return Err("static rule needs at least one root".to_owned());
            }
        }
        Discovery::RecycleBin => {
            if rule.confidence.is_none() {
                return Err("recycleBin rule needs confidence".to_owned());
            }
            if rule.action != crate::catalog::Action::EmptyRecycleBin
                || !rule.roots.is_empty()
                || !rule.extensions.is_empty()
                || rule.minimum_age_minutes != 0
            {
                return Err(
                    "recycleBin rule must empty the bin with no roots, extensions or age"
                        .to_owned(),
                );
            }
        }
        Discovery::ChromiumProfiles | Discovery::FirefoxProfiles | Discovery::AiAppCaches => {
            if rule.action != crate::catalog::Action::DeleteContents {
                return Err("discovered rule must use DeleteContents".to_owned());
            }
            if rule.confidence.is_some() {
                return Err("discovered rule confidence is derived at runtime".to_owned());
            }
            if rule.roots.is_empty() {
                return Err("discovered rule needs at least one root template".to_owned());
            }
        }
        Discovery::ExistingRoots => {
            if rule.action != crate::catalog::Action::DeleteContents {
                return Err("existingRoots rule must use DeleteContents".to_owned());
            }
            if rule.confidence.is_some() {
                return Err("existingRoots confidence is derived at runtime".to_owned());
            }
            if rule.marker.is_none() {
                return Err("existingRoots rule needs a marker".to_owned());
            }
        }
    }
    if rule.discovery != Discovery::ExistingRoots && rule.marker.is_some() {
        return Err("marker is only valid for existingRoots rules".to_owned());
    }
    if let Some(marker) = &rule.marker {
        validate_folder_name(marker, "marker")?;
    }
    Ok(())
}

fn validate_unique_folders(values: &[String], field: &str) -> Result<(), String> {
    if values.is_empty() {
        return Err(format!("{field} must not be empty"));
    }
    let mut seen = HashSet::new();
    for value in values {
        validate_folder_name(value, field)?;
        if !seen.insert(value.clone()) {
            return Err(format!("{field} has duplicate entry '{value}'"));
        }
    }
    Ok(())
}

fn validate_unique_paths(values: &[String], field: &str) -> Result<(), String> {
    if values.is_empty() {
        return Err(format!("{field} must not be empty"));
    }
    let mut seen = HashSet::new();
    for value in values {
        if value
            .chars()
            .any(|c| INVALID_PATH_CHARS.contains(&c) && c != '\\')
        {
            return Err(format!("{field} entry '{value}' has an invalid character"));
        }
        for segment in value.split('\\') {
            validate_folder_name(segment, field)?;
        }
        if !seen.insert(value.clone()) {
            return Err(format!("{field} has duplicate entry '{value}'"));
        }
    }
    Ok(())
}

fn validate_unique_templates(values: &[String], field: &str) -> Result<(), String> {
    if values.is_empty() {
        return Err(format!("{field} must not be empty"));
    }
    let mut seen = HashSet::new();
    for value in values {
        validate_template(value).map_err(|reason| format!("{field} entry '{value}': {reason}"))?;
        if !seen.insert(value.clone()) {
            return Err(format!("{field} has duplicate entry '{value}'"));
        }
    }
    Ok(())
}

fn validate_folder_name(value: &str, field: &str) -> Result<(), String> {
    if value.is_empty() || value.chars().any(|c| INVALID_PATH_CHARS.contains(&c)) {
        return Err(format!("{field} entry '{value}' is not a folder name"));
    }
    if value == "." || value == ".." {
        return Err(format!("{field} entry '{value}' is not allowed"));
    }
    Ok(())
}

/// Validates a path template: a supported token root followed by plain folder segments.
fn validate_template(value: &str) -> Result<(), String> {
    const TOKENS: [&str; 6] = [
        "{USER_PROFILE}",
        "{LOCAL_APPDATA}",
        "{ROAMING_APPDATA}",
        "{PROGRAM_DATA}",
        "{WINDOWS}",
        "{TEMP}",
    ];
    let Some(token) = TOKENS.iter().find(|token| value.starts_with(**token)) else {
        return Err("must start with a supported {TOKEN}".to_owned());
    };
    let rest = &value[token.len()..];
    if rest.is_empty() {
        return Ok(());
    }
    if *token == "{TEMP}" {
        // `{TEMP}` already includes the trailing separator, so `{TEMP}NuGetScratch` is the
        // only accepted continuation.
        if rest != "NuGetScratch" {
            return Err(
                "the {TEMP} token only accepts NuGetScratch without a separator".to_owned(),
            );
        }
        return Ok(());
    }
    let Some(segments) = rest.strip_prefix('\\') else {
        return Err("must use a backslash after the {TOKEN}".to_owned());
    };
    if segments.is_empty() {
        return Err("must not end with a backslash".to_owned());
    }
    for segment in segments.split('\\') {
        validate_folder_name(segment, "path template")?;
    }
    Ok(())
}

fn valid_id(id: &str) -> bool {
    let mut parts = id.split('.');
    let first_ok = parts.next().is_some_and(valid_id_part);
    let rest: Vec<&str> = parts.collect();
    first_ok
        && !rest.is_empty()
        && rest.iter().all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
}

fn valid_id_part(part: &str) -> bool {
    !part.is_empty()
        && part
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn valid_extension(extension: &str) -> bool {
    extension.strip_prefix('.').is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests;
