// SPDX-License-Identifier: GPL-3.0-or-later
//! Lexical canonicalisation for `SafetyGuard` paths.
//!
//! The C# oracle calls `Path.GetFullPath`; this module resolves relative paths against the
//! current directory, strips extended prefixes, rejects alternate data streams, UNC paths and
//! short (8.3) names, folds trailing dots/spaces and finally runs the shared
//! [`fpm_core::normalize_path`] helper. Failing closed here keeps path tricks from slipping past
//! the deny table.

use std::env;
use std::path::Path;

use fpm_core::normalize_path;

/// A path that cannot safely be compared with the deny table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathProblem {
    /// The text is not a valid local absolute path (for example, an ADS colon or wildcard).
    Invalid,
    /// The path is a UNC/network path, which cleanup never touches.
    Network,
    /// The path uses an 8.3 short-name alias that cannot be resolved safely.
    ShortName,
}

/// Returns a canonical absolute path string used for every safety comparison.
pub(crate) fn canonicalize(input: &str) -> Result<String, PathProblem> {
    if input.is_empty() {
        return Err(PathProblem::Invalid);
    }
    if input
        .chars()
        .any(|character| character == '\0' || character.is_control())
    {
        return Err(PathProblem::Invalid);
    }

    let unified = input.replace('/', "\\");
    let (prefix, rest) = split_absolute(&unified)?;
    if rest.contains(':') {
        return Err(PathProblem::Invalid);
    }
    if rest
        .chars()
        .any(|character| matches!(character, '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return Err(PathProblem::Invalid);
    }

    let mut components: Vec<&str> = Vec::new();
    for segment in rest.split('\\') {
        match segment {
            "" | "." => {}
            ".." => {
                components.pop();
            }
            other => {
                let trimmed = other.trim_end_matches(['.', ' ']);
                if trimmed.is_empty() {
                    return Err(PathProblem::Invalid);
                }
                if looks_like_short_name(trimmed) {
                    return Err(PathProblem::ShortName);
                }
                components.push(trimmed);
            }
        }
    }

    let joined = if components.is_empty() {
        prefix
    } else {
        format!("{prefix}{}", components.join("\\"))
    };
    let normalised = normalize_path(Path::new(&joined));
    normalised
        .to_str()
        .map(ToOwned::to_owned)
        .ok_or(PathProblem::Invalid)
}

fn split_absolute(path: &str) -> Result<(String, String), PathProblem> {
    if starts_with_ascii_case(path, "\\\\?\\UNC\\") {
        return Err(PathProblem::Network);
    }
    if let Some(rest) = strip_prefix_ascii_case(path, "\\\\?\\") {
        if starts_with_ascii_case(rest, "UNC\\") {
            return Err(PathProblem::Network);
        }
        return split_drive(rest);
    }
    if path.starts_with("\\\\") {
        return Err(PathProblem::Network);
    }
    if let Some(result) = drive_absolute(path) {
        return Ok(result);
    }
    if let Some(rest) = path.strip_prefix('\\') {
        let current = current_directory()?;
        let (prefix, _) = drive_absolute(&current).ok_or(PathProblem::Invalid)?;
        return Ok((prefix, rest.to_owned()));
    }

    let current = current_directory()?;
    if current.starts_with("\\\\") {
        return Err(PathProblem::Network);
    }
    let combined = format!("{}\\{}", current.trim_end_matches('\\'), path);
    split_absolute(&combined)
}

fn split_drive(rest: &str) -> Result<(String, String), PathProblem> {
    if let Some(result) = drive_absolute(rest) {
        return Ok(result);
    }
    // Extended paths must use a drive prefix (for example `\\?\C:\folder`).
    Err(PathProblem::Invalid)
}

fn drive_absolute(path: &str) -> Option<(String, String)> {
    let bytes = path.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
        return Some((format!("{}\\", &path[..2]), path[3..].to_owned()));
    }
    None
}

fn current_directory() -> Result<String, PathProblem> {
    let directory = env::current_dir().map_err(|_| PathProblem::Invalid)?;
    let text = directory.to_str().ok_or(PathProblem::Invalid)?;
    Ok(text.replace('/', "\\"))
}

fn looks_like_short_name(segment: &str) -> bool {
    segment
        .as_bytes()
        .windows(2)
        .any(|pair| pair[0] == b'~' && pair[1].is_ascii_digit())
}

fn starts_with_ascii_case(value: &str, prefix: &str) -> bool {
    strip_prefix_ascii_case(value, prefix).is_some()
}

fn strip_prefix_ascii_case<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    if value.len() >= prefix.len()
        && value.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
    {
        Some(&value[prefix.len()..])
    } else {
        None
    }
}
