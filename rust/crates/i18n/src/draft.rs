// SPDX-License-Identifier: GPL-3.0-or-later
//! Draft translation side files (`review: "draft"`), lookup status and language coverage.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use crate::ENGLISH;
use crate::catalog::{Catalog, Error, Table};
use crate::direction::primary_subtag;
use crate::language::{LanguageInfo, ReviewState, WAVE_ONE, metadata};

impl Catalog {
    /// Adds or replaces the draft side file for one language.
    ///
    /// The document must be an object with `"review": "draft"`, a matching `"language"` tag and
    /// a flat `"strings"` object of key → text. Drafts never overwrite approved text in
    /// [`Self::text`]; they are used only where the approved catalog has no non-empty value.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidJson`] for bad JSON and [`Error::NotTextMap`] when the document is
    /// not a valid draft side file.
    pub fn add_draft_json(&mut self, language: &str, json: &str) -> Result<(), Error> {
        let tag = if primary_subtag(language).is_empty() {
            ENGLISH.to_owned()
        } else {
            primary_subtag(language)
        };
        let parsed: Value = serde_json::from_str(json).map_err(|error| Error::InvalidJson {
            language: format!("{tag} (draft)"),
            message: error.to_string(),
        })?;
        let Some(object) = parsed.as_object() else {
            return Err(Error::NotTextMap {
                language: format!("{tag} (draft)"),
                reason: "the draft document must be a JSON object".to_owned(),
            });
        };
        if object.get("review").and_then(Value::as_str) != Some("draft") {
            return Err(Error::NotTextMap {
                language: format!("{tag} (draft)"),
                reason: "draft file must have \"review\": \"draft\"".to_owned(),
            });
        }
        let declared = object
            .get("language")
            .and_then(Value::as_str)
            .map_or_default(primary_subtag);
        if declared != tag {
            return Err(Error::NotTextMap {
                language: format!("{tag} (draft)"),
                reason: format!("draft file declares language \"{declared}\", expected \"{tag}\""),
            });
        }
        let Some(strings) = object.get("strings").and_then(Value::as_object) else {
            return Err(Error::NotTextMap {
                language: format!("{tag} (draft)"),
                reason: "draft file must have a \"strings\" object".to_owned(),
            });
        };
        let mut table = Table::new();
        for (key, value) in strings {
            let Some(text) = value.as_str() else {
                return Err(Error::NotTextMap {
                    language: format!("{tag} (draft)"),
                    reason: format!("draft value for \"{key}\" must be a string"),
                });
            };
            table.insert(key.clone(), text.to_owned());
        }
        self.drafts.insert(tag, table);
        Ok(())
    }

    /// Adds or replaces the draft side file for one language from a file.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when the file cannot be read, plus [`Self::add_draft_json`] errors.
    pub fn add_draft_file(&mut self, language: &str, path: &Path) -> Result<(), Error> {
        let text = std::fs::read_to_string(path).map_err(|source| Error::Io {
            path: path.to_path_buf(),
            source,
        })?;
        self.add_draft_json(language, &text)
    }

    /// Loads every `<tag>.json` draft side file in `directory`, in file-name order.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when the directory or a file cannot be read, plus
    /// [`Self::add_draft_file`] errors. Non-JSON files are ignored.
    pub fn add_drafts_directory(&mut self, directory: &Path) -> Result<(), Error> {
        let entries = std::fs::read_dir(directory).map_err(|source| Error::Io {
            path: directory.to_path_buf(),
            source,
        })?;
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|source| Error::Io {
                path: directory.to_path_buf(),
                source,
            })?;
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "json")
            {
                paths.push(path);
            }
        }
        paths.sort();
        for path in paths {
            let Some(tag) = path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
            else {
                continue;
            };
            self.add_draft_file(&tag, &path)?;
        }
        Ok(())
    }

    /// Draft text for `key` in `language` only, ignoring approved text and fallbacks.
    #[must_use]
    pub fn draft_text(&self, language: &str, key: &str) -> Option<&str> {
        self.drafts
            .get(language)?
            .get(key)
            .map(String::as_str)
            .filter(|text| !text.is_empty())
    }

    /// Review state of `key` in `language`: approved, draft, or missing.
    #[must_use]
    pub fn status(&self, language: &str, key: &str) -> ReviewState {
        if self.text(language, key).is_some() {
            ReviewState::Approved
        } else if self.draft_text(language, key).is_some() {
            ReviewState::Draft
        } else {
            ReviewState::Missing
        }
    }

    /// Coverage for one loaded language, or `None` when the tag is unknown.
    #[must_use]
    pub fn language_info(&self, language: &str) -> Option<LanguageInfo> {
        let tag = primary_subtag(language);
        if !self.tables.contains_key(&tag) && !self.drafts.contains_key(&tag) {
            return None;
        }
        let english = self.tables.get(ENGLISH)?;
        let total = english.keys().count();
        let table = self.tables.get(&tag);
        let draft_table = self.drafts.get(&tag);
        let mut approved = 0_usize;
        let mut draft = 0_usize;
        for key in english.keys() {
            let is_approved = table
                .and_then(|map| map.get(key))
                .is_some_and(|text| !text.is_empty());
            if is_approved {
                approved += 1;
            } else if draft_table
                .and_then(|map| map.get(key))
                .is_some_and(|text| !text.is_empty())
            {
                draft += 1;
            }
        }
        if tag == ENGLISH {
            return Some(LanguageInfo::new(&tag, total, approved, 0));
        }
        Some(LanguageInfo::new(&tag, total, approved, draft))
    }

    /// Coverage details for every loaded language in wave-1 order, then any extra tags sorted.
    #[must_use]
    pub fn language_options(&self) -> Vec<LanguageInfo> {
        let mut tags: Vec<String> = WAVE_ONE
            .iter()
            .map(|meta| meta.tag.to_owned())
            .filter(|tag| self.tables.contains_key(tag) || self.drafts.contains_key(tag))
            .collect();
        let known: BTreeSet<&str> = WAVE_ONE.iter().map(|meta| meta.tag).collect();
        let mut extra: Vec<String> = self
            .tables
            .keys()
            .chain(self.drafts.keys())
            .filter(|tag| !known.contains(tag.as_str()))
            .cloned()
            .collect();
        extra.sort();
        extra.dedup();
        tags.extend(extra);
        tags.iter()
            .filter_map(|tag| self.language_info(tag))
            .collect()
    }

    /// English name for a tag, falling back to the tag itself.
    #[must_use]
    pub fn english_name(language: &str) -> String {
        let tag = primary_subtag(language);
        metadata(&tag).map_or(tag, |meta| meta.english_name.to_owned())
    }
}
