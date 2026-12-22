// SPDX-License-Identifier: GPL-3.0-or-later
//! Key-parity report, shell string map and the text coverage report.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::ENGLISH;
use crate::SHELL_ENGLISH_JSON;
use crate::catalog::Catalog;
use crate::parity::KeyParity;

impl Catalog {
    /// Key-parity report for every language except English.
    ///
    /// `translated` counts approved plus draft text. `draft` is the part of it that comes from
    /// the draft side file. `missing` lists English keys with neither approved nor draft text.
    /// `extra` lists keys that have no English fallback, which is always a defect.
    #[must_use]
    pub fn parity(&self) -> Vec<KeyParity> {
        let Some(english) = self.tables.get(ENGLISH) else {
            return Vec::new();
        };
        let english_keys: BTreeSet<&str> = english.keys().map(String::as_str).collect();
        let mut languages: BTreeSet<&str> = self
            .tables
            .keys()
            .chain(self.drafts.keys())
            .map(String::as_str)
            .filter(|language| *language != ENGLISH)
            .collect();
        languages.remove(ENGLISH);

        languages
            .into_iter()
            .map(|language| {
                let table = self.tables.get(language);
                let drafts = self.drafts.get(language);
                let mut translated = BTreeSet::new();
                let mut draft_count = 0_usize;
                for key in english_keys.iter().copied() {
                    let approved = table
                        .and_then(|map| map.get(key))
                        .is_some_and(|text| !text.is_empty());
                    if approved {
                        translated.insert(key);
                    } else if drafts
                        .and_then(|map| map.get(key))
                        .is_some_and(|text| !text.is_empty())
                    {
                        translated.insert(key);
                        draft_count += 1;
                    }
                }
                let missing: Vec<String> = english_keys
                    .difference(&translated)
                    .map(|key| (*key).to_owned())
                    .collect();
                let mut extra: BTreeSet<String> = BTreeSet::new();
                for source in [table, drafts].into_iter().flatten() {
                    for key in source.keys() {
                        if !english.contains_key(key) {
                            extra.insert(key.clone());
                        }
                    }
                }
                KeyParity {
                    language: language.to_owned(),
                    total: english_keys.len(),
                    translated: translated.len(),
                    draft: draft_count,
                    missing,
                    extra: extra.into_iter().collect(),
                }
            })
            .collect()
    }

    /// Resolved shell strings for `language` (page titles, labels and plural forms).
    ///
    /// Every key in the embedded shell English catalog is returned with approved or draft text
    /// for `language`, falling back to English and then to the key itself.
    #[must_use]
    pub fn shell_strings(&self, language: &str) -> BTreeMap<String, String> {
        let mut strings = BTreeMap::new();
        let Ok(Value::Object(english)) = serde_json::from_str::<Value>(SHELL_ENGLISH_JSON) else {
            return strings;
        };
        let tag = crate::direction::primary_subtag(language);
        for key in english.keys() {
            let text = self
                .resolved_text(&tag, key)
                .or_else(|| self.text(ENGLISH, key))
                .unwrap_or(key.as_str());
            strings.insert(key.clone(), text.to_owned());
        }
        strings
    }

    /// Multi-line coverage report for every language, with draft counts and review state.
    #[must_use]
    pub fn coverage_report(&self) -> String {
        let mut lines = vec![format!(
            "Language coverage report ({} English baseline keys)",
            self.tables.get(ENGLISH).map_or(0, BTreeMap::len)
        )];
        for info in self.language_options() {
            lines.push(info.summary());
        }
        lines.join("\n")
    }
}
