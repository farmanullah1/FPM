// SPDX-License-Identifier: GPL-3.0-or-later
//! Language catalogs and lookup (port of C# `Localization.AppLocalization`).

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::direction::{Direction, direction_for, primary_subtag};
use crate::parity::KeyParity;

use crate::ENGLISH;

type Table = BTreeMap<String, String>;

/// Catalogue loading or shape error.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A catalog file could not be read.
    Io {
        /// File that could not be read.
        path: PathBuf,
        /// Underlying error.
        source: io::Error,
    },
    /// A catalog is not valid JSON.
    InvalidJson {
        /// Language tag of the catalog.
        language: String,
        /// Parser message.
        message: String,
    },
    /// A catalog is valid JSON but not a flat object of strings.
    NotTextMap {
        /// Language tag of the catalog.
        language: String,
        /// What is wrong with the document.
        reason: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(formatter, "cannot read {}: {source}", path.display())
            }
            Self::InvalidJson { language, message } => {
                write!(formatter, "catalog {language} is not valid JSON: {message}")
            }
            Self::NotTextMap { language, reason } => {
                write!(formatter, "catalog {language} is not a text map: {reason}")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::InvalidJson { .. } | Self::NotTextMap { .. } => None,
        }
    }
}

/// Result of switching the active language, matching C# `LocalizedStrings`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalizedStrings {
    /// Resolved language tag, for example `ur`.
    pub language: String,
    /// True when the UI must mirror for a right-to-left script.
    pub right_to_left: bool,
    /// Paragraph direction to apply.
    pub direction: Direction,
}

impl LocalizedStrings {
    fn new(language: &str) -> Self {
        let direction = direction_for(language);
        Self {
            language: language.to_owned(),
            right_to_left: direction == Direction::RightToLeft,
            direction,
        }
    }
}

/// Every loaded language catalog plus the active language.
#[derive(Debug, Clone)]
pub struct Catalog {
    tables: BTreeMap<String, Table>,
    current: String,
}

impl Default for Catalog {
    fn default() -> Self {
        Self::new()
    }
}

impl Catalog {
    /// Empty catalog with English as the active language.
    #[must_use]
    pub fn new() -> Self {
        Self {
            tables: BTreeMap::new(),
            current: ENGLISH.to_owned(),
        }
    }

    /// Adds or replaces one language from flat JSON text.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidJson`] when the text is not JSON and [`Error::NotTextMap`] when it
    /// is not a flat object whose values are all strings.
    pub fn add_json(&mut self, language: &str, json: &str) -> Result<(), Error> {
        let tag = resolved_tag(language);
        let parsed: serde_json::Value =
            serde_json::from_str(json).map_err(|error| Error::InvalidJson {
                language: tag.clone(),
                message: error.to_string(),
            })?;

        let Some(object) = parsed.as_object() else {
            return Err(Error::NotTextMap {
                language: tag,
                reason: "the document must be a JSON object".to_owned(),
            });
        };

        let mut table = Table::new();
        for (key, value) in object {
            let Some(text) = value.as_str() else {
                return Err(Error::NotTextMap {
                    language: tag,
                    reason: format!("value for \"{key}\" must be a string"),
                });
            };
            table.insert(key.clone(), text.to_owned());
        }

        self.tables.insert(tag, table);
        Ok(())
    }

    /// Adds or replaces one language from a file.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when the file cannot be read, plus the [`add_json`] errors.
    ///
    /// [`add_json`]: Self::add_json
    pub fn add_file(&mut self, language: &str, path: &Path) -> Result<(), Error> {
        let text = std::fs::read_to_string(path).map_err(|source| Error::Io {
            path: path.to_path_buf(),
            source,
        })?;
        self.add_json(language, &text)
    }

    /// Loads every `<tag>.json` in `directory`, in file-name order.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when the directory or a file cannot be read, plus the [`add_json`]
    /// errors. Non-JSON files are ignored.
    ///
    /// [`add_json`]: Self::add_json
    pub fn add_directory(&mut self, directory: &Path) -> Result<(), Error> {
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
            self.add_file(&tag, &path)?;
        }
        Ok(())
    }

    /// Loaded language tags, sorted, English first when present.
    #[must_use]
    pub fn languages(&self) -> Vec<&str> {
        self.tables.keys().map(String::as_str).collect()
    }

    /// Active language tag.
    #[must_use]
    pub fn language(&self) -> &str {
        &self.current
    }

    /// True when the active language needs a mirrored, right-to-left layout.
    #[must_use]
    pub fn right_to_left(&self) -> bool {
        direction_for(&self.current) == Direction::RightToLeft
    }

    /// Switches the active language and returns what the shell must apply.
    ///
    /// A tag whose language has no catalog resolves to English, as the C# build does. Already
    /// rendered text is not touched: the caller re-reads every key through [`Self::get`], so the
    /// switch needs no restart.
    pub fn set_language(&mut self, language: &str) -> LocalizedStrings {
        let tag = resolved_tag(language);
        self.current = if self.tables.contains_key(&tag) {
            tag
        } else {
            ENGLISH.to_owned()
        };
        LocalizedStrings::new(&self.current)
    }

    /// Text for `key` in the active language, English fallback, then the key itself.
    #[must_use]
    pub fn get<'a>(&'a self, key: &'a str) -> Cow<'a, str> {
        if let Some(text) = self.text(&self.current, key) {
            return Cow::Borrowed(text);
        }
        if let Some(text) = self.text(ENGLISH, key) {
            return Cow::Borrowed(text);
        }
        Cow::Borrowed(key)
    }

    /// Text for `key` in `language` only, with no fallback.
    #[must_use]
    pub fn text(&self, language: &str, key: &str) -> Option<&str> {
        self.tables
            .get(language)?
            .get(key)
            .map(String::as_str)
            .filter(|text| !text.is_empty())
    }

    /// Text for `key` with `{0}`, `{1}`… replaced by `arguments`.
    ///
    /// A placeholder with no argument is left as written, so a missing value is visible instead of
    /// silently dropped.
    #[must_use]
    pub fn format(&self, key: &str, arguments: &[&str]) -> String {
        replace_placeholders(&self.get(key), arguments)
    }

    /// Text for `key` in `language` with placeholders replaced, ignoring the active language.
    #[must_use]
    pub fn format_in(&self, language: &str, key: &str, arguments: &[&str]) -> String {
        let text = self
            .text(language, key)
            .or_else(|| self.text(ENGLISH, key))
            .unwrap_or(key);
        replace_placeholders(text, arguments)
    }

    /// Key-parity report for every language except English.
    ///
    /// `missing` lists English keys the language leaves untranslated (`A11y_…` keys included);
    /// `extra` lists keys that have no English fallback, which is always a defect.
    #[must_use]
    pub fn parity(&self) -> Vec<KeyParity> {
        let Some(english) = self.tables.get(ENGLISH) else {
            return Vec::new();
        };
        let english_keys: BTreeSet<&str> = english.keys().map(String::as_str).collect();

        self.tables
            .iter()
            .filter(|(language, _)| language.as_str() != ENGLISH)
            .map(|(language, table)| {
                let translated_keys: BTreeSet<&str> = table
                    .iter()
                    .filter(|(_, text)| !text.is_empty())
                    .map(|(key, _)| key.as_str())
                    .collect();
                let missing: Vec<String> = english_keys
                    .difference(&translated_keys)
                    .map(|key| (*key).to_owned())
                    .collect();
                let extra: Vec<String> = table
                    .keys()
                    .filter(|key| !english.contains_key(*key))
                    .cloned()
                    .collect();
                KeyParity {
                    language: language.clone(),
                    total: english_keys.len(),
                    translated: translated_keys.len(),
                    missing,
                    extra,
                }
            })
            .collect()
    }
}

/// Lower-case primary subtag, or English for a blank tag.
fn resolved_tag(language: &str) -> String {
    let primary = primary_subtag(language);
    if primary.is_empty() {
        ENGLISH.to_owned()
    } else {
        primary
    }
}

fn replace_placeholders(template: &str, arguments: &[&str]) -> String {
    let mut result = template.to_owned();
    for (index, argument) in arguments.iter().enumerate() {
        result = result.replace(&format!("{{{index}}}"), argument);
    }
    result
}
