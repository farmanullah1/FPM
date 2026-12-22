// SPDX-License-Identifier: GPL-3.0-or-later
//! Language catalogs and lookup (port of C# `Localization.AppLocalization`).

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::ENGLISH;
use crate::direction::{Direction, direction_for, primary_subtag};

pub(crate) type Table = BTreeMap<String, String>;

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

/// Every loaded language catalog, draft side files and the active language.
#[derive(Debug, Clone)]
pub struct Catalog {
    pub(crate) tables: BTreeMap<String, Table>,
    pub(crate) drafts: BTreeMap<String, Table>,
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
            drafts: BTreeMap::new(),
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
        let table = parse_text_map(&tag, json)?;
        self.tables.insert(tag, table);
        Ok(())
    }

    /// Merges flat JSON text into an existing language table (or creates it).
    ///
    /// Used for the Rust shell's own English strings, which sit beside the C# resources without
    /// replacing them.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::add_json`].
    pub fn add_json_overlay(&mut self, language: &str, json: &str) -> Result<(), Error> {
        let tag = resolved_tag(language);
        let table = parse_text_map(&tag, json)?;
        self.tables.entry(tag).or_default().extend(table);
        Ok(())
    }

    /// Adds or replaces one language from a file.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when the file cannot be read, plus [`Self::add_json`] errors.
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
    /// Returns [`Error::Io`] when the directory or a file cannot be read, plus [`Self::add_json`]
    /// errors. Non-JSON files are ignored.
    pub fn add_directory(&mut self, directory: &Path) -> Result<(), Error> {
        for (tag, path) in json_files(directory)? {
            self.add_file(&tag, &path)?;
        }
        Ok(())
    }

    /// Loaded language tags, sorted.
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

    /// Text for `key` in the active language, then active draft, English, then the key itself.
    #[must_use]
    pub fn get<'a>(&'a self, key: &'a str) -> Cow<'a, str> {
        if let Some(text) = self.resolved_text(&self.current, key) {
            return Cow::Borrowed(text);
        }
        if let Some(text) = self.text(ENGLISH, key) {
            return Cow::Borrowed(text);
        }
        Cow::Borrowed(key)
    }

    /// Approved text for `key` in `language` only, with no fallback.
    #[must_use]
    pub fn text(&self, language: &str, key: &str) -> Option<&str> {
        self.tables
            .get(language)?
            .get(key)
            .map(String::as_str)
            .filter(|text| !text.is_empty())
    }

    /// Approved text, then draft text, for `key` in `language` only (no English fallback).
    #[must_use]
    pub fn resolved_text(&self, language: &str, key: &str) -> Option<&str> {
        self.text(language, key)
            .or_else(|| self.draft_text(language, key))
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
            .resolved_text(language, key)
            .or_else(|| self.text(ENGLISH, key))
            .unwrap_or(key);
        replace_placeholders(text, arguments)
    }

    /// Plural form for `key` with `count`: uses `<key>.one` for 1 and `<key>.other` otherwise.
    ///
    /// Falls back to the base `key` when a plural form is absent. Both `{0}` and `{count}` are
    /// replaced by the number.
    #[must_use]
    pub fn plural(&self, key: &str, count: u64) -> String {
        self.plural_in(&self.current, key, count)
    }

    /// Plural form for `key` in `language`, ignoring the active language.
    #[must_use]
    pub fn plural_in(&self, language: &str, key: &str, count: u64) -> String {
        let plural_key = plural_key(key, count);
        let template = self
            .resolved_text(language, &plural_key)
            .or_else(|| self.text(ENGLISH, &plural_key))
            .or_else(|| self.resolved_text(language, key))
            .or_else(|| self.text(ENGLISH, key))
            .unwrap_or(&plural_key);
        let number = count.to_string();
        template.replace("{0}", &number).replace("{count}", &number)
    }
}

/// Plural key for `key` and `count` (`one` for 1, `other` otherwise).
#[must_use]
pub fn plural_key(key: &str, count: u64) -> String {
    format!("{key}.{}", if count == 1 { "one" } else { "other" })
}

/// Parses a flat JSON text map, validating every value is a string.
fn parse_text_map(language: &str, json: &str) -> Result<Table, Error> {
    let parsed: Value = serde_json::from_str(json).map_err(|error| Error::InvalidJson {
        language: language.to_owned(),
        message: error.to_string(),
    })?;
    let Some(object) = parsed.as_object() else {
        return Err(Error::NotTextMap {
            language: language.to_owned(),
            reason: "the document must be a JSON object".to_owned(),
        });
    };
    let mut table = Table::new();
    for (key, value) in object {
        let Some(text) = value.as_str() else {
            return Err(Error::NotTextMap {
                language: language.to_owned(),
                reason: format!("value for \"{key}\" must be a string"),
            });
        };
        table.insert(key.clone(), text.to_owned());
    }
    Ok(table)
}

/// Sorted `<tag>.json` files in `directory`.
fn json_files(directory: &Path) -> Result<Vec<(String, PathBuf)>, Error> {
    let entries = std::fs::read_dir(directory).map_err(|source| Error::Io {
        path: directory.to_path_buf(),
        source,
    })?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|source| Error::Io {
                path: directory.to_path_buf(),
                source,
            })?
            .path();
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
            && let Some(tag) = path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        {
            files.push((tag, path));
        }
    }
    files.sort();
    Ok(files)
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
