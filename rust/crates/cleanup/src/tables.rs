// SPDX-License-Identifier: GPL-3.0-or-later
//! Embedded hard deny tables for the safety guard (card V10-R2-01).
//!
//! The table lives in `data/cleanup/safety.json` and uses the same environment tokens as the
//! shared golden vectors. Every entry is resolved and canonicalised once when the guard is
//! built, so no rule or caller can widen it at runtime.

use std::collections::HashSet;

use serde::Deserialize;

use crate::Error;
use crate::roots::SystemRoots;
use crate::windows_path::canonicalize;

/// Embedded safety data shipped with the binary.
pub(crate) const SAFETY_JSON: &str = include_str!("../../../../data/cleanup/safety.json");

/// Schema version the loader understands.
pub(crate) const SAFETY_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SafetyDocument {
    schema_version: u32,
    denied_subtrees: Vec<String>,
    denied_exact_paths: Vec<String>,
    named_allowed_targets: Vec<String>,
    denied_segment_names: Vec<String>,
    denied_name_fragments: Vec<String>,
}

/// Resolved, canonical hard deny tables used by every guard call.
#[derive(Debug, Clone)]
pub(crate) struct SafetyTables {
    /// Whole trees that may never be a cleanup target (named targets below are exceptions).
    pub(crate) denied_subtrees: Vec<String>,
    /// Container folders that may never themselves be a cleanup target.
    pub(crate) denied_exact_paths: Vec<String>,
    /// Exact subtrees inside protected trees that the cleanup catalog may target.
    pub(crate) named_allowed_targets: Vec<String>,
    /// Folder or file names that always mean private state, never a cache.
    pub(crate) denied_segment_names: HashSet<String>,
    /// Lowercase name fragments that indicate credentials or application databases.
    pub(crate) denied_name_fragments: Vec<String>,
}

impl SafetyTables {
    /// Parses the embedded table and resolves every environment token.
    pub(crate) fn from_roots(roots: &SystemRoots) -> Result<Self, Error> {
        let document: SafetyDocument =
            serde_json::from_str(SAFETY_JSON).map_err(|source| Error::InvalidJson { source })?;
        if document.schema_version != SAFETY_SCHEMA_VERSION {
            return Err(invalid(format!(
                "unsupported schemaVersion {} (expected {SAFETY_SCHEMA_VERSION})",
                document.schema_version
            )));
        }

        let denied_subtrees = resolve_paths(roots, &document.denied_subtrees, "deniedSubtrees")?;
        if denied_subtrees.is_empty() {
            return Err(invalid("deniedSubtrees must not be empty"));
        }
        let denied_exact_paths =
            resolve_paths(roots, &document.denied_exact_paths, "deniedExactPaths")?;
        if denied_exact_paths.is_empty() {
            return Err(invalid("deniedExactPaths must not be empty"));
        }
        let named_allowed_targets = resolve_paths(
            roots,
            &document.named_allowed_targets,
            "namedAllowedTargets",
        )?;
        if named_allowed_targets.is_empty() {
            return Err(invalid("namedAllowedTargets must not be empty"));
        }

        let denied_segment_names =
            validate_names(&document.denied_segment_names, "deniedSegmentNames")?;
        let denied_name_fragments = validate_fragments(&document.denied_name_fragments)?;

        Ok(Self {
            denied_subtrees,
            denied_exact_paths,
            named_allowed_targets,
            denied_segment_names,
            denied_name_fragments,
        })
    }

    /// True when a canonical path has a segment whose lowercase name is denied or contains a
    /// denied credential/database fragment. Matches C# `SafetyGuard.HasDeniedName`.
    pub(crate) fn has_denied_name(&self, full_path: &str) -> bool {
        full_path
            .split(['\\', '/'])
            .filter(|segment| !segment.is_empty())
            .any(|segment| {
                let value = segment.trim().to_lowercase();
                self.denied_segment_names.contains(&value)
                    || self
                        .denied_name_fragments
                        .iter()
                        .any(|fragment| value.contains(fragment.as_str()))
            })
    }
}

fn resolve_paths(
    roots: &SystemRoots,
    templates: &[String],
    field: &str,
) -> Result<Vec<String>, Error> {
    if templates.is_empty() {
        return Err(invalid(format!("{field} must not be empty")));
    }
    let mut resolved = Vec::with_capacity(templates.len());
    for template in templates {
        if template.trim().is_empty() {
            return Err(invalid(format!("{field} contains an empty path")));
        }
        let replaced = roots.resolve(template);
        let canonical = canonicalize(&replaced).map_err(|_| {
            invalid(format!(
                "{field} entry '{template}' is not a valid local absolute path"
            ))
        })?;
        resolved.push(canonical);
    }
    Ok(resolved)
}

fn validate_names(entries: &[String], field: &str) -> Result<HashSet<String>, Error> {
    if entries.is_empty() {
        return Err(invalid(format!("{field} must not be empty")));
    }
    let mut names = HashSet::with_capacity(entries.len());
    for entry in entries {
        if entry.is_empty() || entry.trim() != entry || entry != &entry.to_lowercase() {
            return Err(invalid(format!(
                "{field} entry '{entry}' must be trimmed lowercase text"
            )));
        }
        if !names.insert(entry.clone()) {
            return Err(invalid(format!("{field} has duplicate entry '{entry}'")));
        }
    }
    Ok(names)
}

fn validate_fragments(entries: &[String]) -> Result<Vec<String>, Error> {
    if entries.is_empty() {
        return Err(invalid("deniedNameFragments must not be empty"));
    }
    let mut fragments = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.is_empty() || entry.trim() != entry || entry != &entry.to_lowercase() {
            return Err(invalid(format!(
                "deniedNameFragments entry '{entry}' must be trimmed lowercase text"
            )));
        }
        if fragments.contains(entry) {
            return Err(invalid(format!(
                "deniedNameFragments has duplicate entry '{entry}'"
            )));
        }
        fragments.push(entry.clone());
    }
    Ok(fragments)
}

fn invalid(reason: impl Into<String>) -> Error {
    Error::InvalidSafetyData {
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_path_tables_match_csharp_oracle_lists() {
        let roots = SystemRoots::fixture();
        let tables = SafetyTables::from_roots(&roots).expect("embedded table loads");

        assert_eq!(
            tables.denied_subtrees,
            [
                r"C:\Windows",
                r"C:\Program Files",
                r"C:\Program Files (x86)",
                r"C:\Users\tester\AppData\Local\Programs",
                r"C:\Users\tester\AppData\Local\Packages",
                r"C:\Users\tester\AppData\Local\FPM",
                r"C:\Users\tester\AppData\Local\FarmanullahPCManager",
                r"C:\Users\tester\AppData\Local\Microsoft",
                r"C:\Users\tester\AppData\Roaming\Microsoft",
                r"C:\ProgramData\Microsoft",
                r"C:\Users\tester\Desktop",
                r"C:\Users\tester\Documents",
                r"C:\Users\tester\Downloads",
                r"C:\Users\tester\Pictures",
                r"C:\Users\tester\Videos",
                r"C:\Users\tester\Music",
                r"C:\Users\tester\.ssh",
                r"C:\Users\tester\.aws",
                r"C:\$Recycle.Bin",
                r"C:\System Volume Information",
            ]
        );
        assert_eq!(
            tables.denied_exact_paths,
            [
                r"C:\",
                r"C:\Windows",
                r"C:\Program Files",
                r"C:\Program Files (x86)",
                r"C:\Users\tester",
                r"C:\Users\tester\AppData\Local",
                r"C:\Users\tester\AppData\Roaming",
                r"C:\ProgramData",
            ]
        );
        assert_eq!(
            tables.named_allowed_targets,
            [
                r"C:\Windows\Temp",
                r"C:\Windows\Logs",
                r"C:\Windows\SoftwareDistribution\Download",
                r"C:\Windows\Installer\$PatchCache$",
                r"C:\Windows\Prefetch",
                r"C:\Users\tester\AppData\Local\Microsoft\Windows\WER",
                r"C:\ProgramData\Microsoft\Windows\WER",
                r"C:\Users\tester\AppData\Local\Microsoft\Edge\User Data",
            ]
        );
    }

    #[test]
    fn embedded_name_tables_match_csharp_oracle_lists() {
        let roots = SystemRoots::fixture();
        let tables = SafetyTables::from_roots(&roots).expect("embedded table loads");

        let mut names: Vec<&str> = tables
            .denied_segment_names
            .iter()
            .map(String::as_str)
            .collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                ".aws",
                ".git",
                ".gitconfig",
                ".ssh",
                "blob_storage",
                "bookmarks",
                "cookies",
                "extensions",
                "globalstorage",
                "history",
                "indexeddb",
                "local state",
                "local storage",
                "login data",
                "mcp",
                "models",
                "node_modules",
                "partitions",
                "preferences",
                "session storage",
                "web data",
                "workspacestorage",
            ]
        );
        assert_eq!(
            tables.denied_name_fragments,
            [
                "token",
                "credential",
                "secret",
                "apikey",
                "api_key",
                "password",
                ".env",
                ".sqlite",
                ".db",
                ".vscdb",
                "auth",
            ]
        );
    }
}
