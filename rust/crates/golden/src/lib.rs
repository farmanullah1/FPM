// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden-vector loader and format gate for the Rust port (card V10-R0-02).
//!
//! Golden vectors in `contracts/golden/<component>/<behaviour>.json` are exported from the C#
//! tests (the oracle, L31) and shared by both builds (L36). This crate reads and validates those
//! files against the format documented in `contracts/golden/README.md`. Component parity tests
//! will replay the vectors against the Rust implementations as each crate is ported.

use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

/// Format version required on every vector.
pub const SCHEMA_VERSION: u32 = 1;

/// Maximum number of lines in a golden vector file (files must stay under 400 lines).
pub const MAX_FILE_LINES: usize = 399;

/// One behaviour vector: input and the exact output produced by the C# oracle.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vector {
    /// Format version; must equal [`SCHEMA_VERSION`].
    pub schema: u32,
    /// Unique lower-case kebab-case name inside its behaviour file.
    pub name: String,
    /// Input object for the behaviour; its shape belongs to the component.
    pub input: Value,
    /// Expected output object produced by the C# oracle.
    pub expected: Value,
    /// C# test class and method that proves the behaviour.
    pub source: String,
}

/// All vectors from one behaviour file.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorFile {
    /// Component directory name (target Rust crate, for example `fpm-core`).
    pub component: String,
    /// Behaviour group name (file stem, for example `hosts-file-content`).
    pub behaviour: String,
    /// Vectors in the order they appear in the file.
    pub vectors: Vec<Vector>,
}

/// Error returned while loading or validating golden vector files.
#[derive(Debug)]
pub enum GoldenError {
    /// The directory or file could not be read.
    Io {
        /// Path that could not be read.
        path: PathBuf,
        /// Underlying I/O error.
        source: io::Error,
    },
    /// A file violates the documented golden vector format.
    Invalid {
        /// Path of the invalid file.
        path: PathBuf,
        /// What is wrong with the file.
        reason: String,
    },
}

impl fmt::Display for GoldenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(formatter, "cannot read {}: {source}", path.display())
            }
            Self::Invalid { path, reason } => {
                write!(
                    formatter,
                    "invalid golden vectors in {}: {reason}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for GoldenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Invalid { .. } => None,
        }
    }
}

/// Loads every `<component>/*.json` behaviour file under `root`, sorted by path.
///
/// Non-JSON files (for example the README) are ignored.
///
/// # Errors
///
/// Returns [`GoldenError::Io`] when a directory or file cannot be read, and
/// [`GoldenError::Invalid`] when a file breaks the documented format: wrong JSON shape, unknown
/// fields, an unsupported schema, non-object input/expected, an invalid or duplicate name, a
/// missing source, CRLF/BOM or extra line ending, or 400 lines or more.
pub fn load_golden_dir(root: impl AsRef<Path>) -> Result<Vec<VectorFile>, GoldenError> {
    let root = root.as_ref();
    let mut components = read_dir_paths(root)?;
    let mut files = Vec::new();

    for component_dir in components.drain(..) {
        if !component_dir.is_dir() {
            continue;
        }
        let component = file_name(&component_dir)?;
        let mut json_paths: Vec<PathBuf> = read_dir_paths(&component_dir)?
            .into_iter()
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .collect();
        json_paths.sort_by(|left, right| left.file_name().cmp(&right.file_name()));

        for path in json_paths {
            let behaviour = path
                .file_stem()
                .ok_or_else(|| GoldenError::Invalid {
                    path: path.clone(),
                    reason: "file has no behaviour name".to_owned(),
                })?
                .to_string_lossy()
                .into_owned();
            files.push(load_golden_file(&component, &behaviour, &path)?);
        }
    }

    Ok(files)
}

/// Loads one golden behaviour file and validates every vector in it.
///
/// # Errors
///
/// Returns [`GoldenError::Io`] when the file cannot be read, and [`GoldenError::Invalid`] when it
/// breaks the documented format (see [`load_golden_dir`]).
pub fn load_golden_file(
    component: &str,
    behaviour: &str,
    path: &Path,
) -> Result<VectorFile, GoldenError> {
    let text = fs::read_to_string(path).map_err(|source| GoldenError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse_golden_text(component, behaviour, path, &text)
}

fn parse_golden_text(
    component: &str,
    behaviour: &str,
    path: &Path,
    text: &str,
) -> Result<VectorFile, GoldenError> {
    let invalid = |reason: &str| GoldenError::Invalid {
        path: path.to_path_buf(),
        reason: reason.to_owned(),
    };

    if text.starts_with('\u{feff}') {
        return Err(invalid("file must not start with a UTF-8 BOM"));
    }
    if text.contains('\r') {
        return Err(invalid("file must use LF newlines, not CRLF"));
    }
    if !text.ends_with('\n') || text.ends_with("\n\n") {
        return Err(invalid("file must end with exactly one newline"));
    }
    let line_count = text.lines().count();
    if line_count > MAX_FILE_LINES {
        return Err(invalid("file has 400 or more lines"));
    }

    let vectors: Vec<Vector> = serde_json::from_str(text)
        .map_err(|error| invalid(&format!("invalid vector JSON: {error}")))?;
    if vectors.is_empty() {
        return Err(invalid("file must hold at least one vector"));
    }

    let mut names = HashSet::new();
    for vector in &vectors {
        if vector.schema != SCHEMA_VERSION {
            return Err(invalid(&format!(
                "vector '{}' has schema {}, expected {SCHEMA_VERSION}",
                vector.name, vector.schema
            )));
        }
        if !is_kebab_name(&vector.name) {
            return Err(invalid(&format!(
                "vector name '{}' is not lower-case kebab-case",
                vector.name
            )));
        }
        if !names.insert(vector.name.as_str()) {
            return Err(invalid(&format!("duplicate vector name '{}'", vector.name)));
        }
        if !vector.input.is_object() {
            return Err(invalid(&format!(
                "vector '{}' input must be a JSON object",
                vector.name
            )));
        }
        if !vector.expected.is_object() {
            return Err(invalid(&format!(
                "vector '{}' expected must be a JSON object",
                vector.name
            )));
        }
        if vector.source.trim().is_empty() {
            return Err(invalid(&format!(
                "vector '{}' has an empty source",
                vector.name
            )));
        }
    }

    Ok(VectorFile {
        component: component.to_owned(),
        behaviour: behaviour.to_owned(),
        vectors,
    })
}

fn read_dir_paths(directory: &Path) -> Result<Vec<PathBuf>, GoldenError> {
    let entries = fs::read_dir(directory).map_err(|source| GoldenError::Io {
        path: directory.to_path_buf(),
        source,
    })?;
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| GoldenError::Io {
            path: directory.to_path_buf(),
            source,
        })?;
        paths.push(entry.path());
    }
    paths.sort();
    Ok(paths)
}

fn file_name(path: &Path) -> Result<String, GoldenError> {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| GoldenError::Invalid {
            path: path.to_path_buf(),
            reason: "directory has no component name".to_owned(),
        })
}

fn is_kebab_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}
