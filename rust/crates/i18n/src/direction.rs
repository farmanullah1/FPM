// SPDX-License-Identifier: GPL-3.0-or-later
//! Writing direction per language (port of the C# Urdu flag, widened to the plan's languages).

/// Paragraph direction the UI must use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Left-to-right.
    LeftToRight,
    /// Right-to-left, with mirrored layout.
    RightToLeft,
}

/// Primary subtags that use a right-to-left script.
///
/// Urdu, Sindhi (Perso-Arabic), Arabic, Persian, Pashto, Uyghur and Hebrew.
const RIGHT_TO_LEFT_LANGUAGES: &[&str] = &["ar", "fa", "he", "ps", "sd", "skr", "ug", "ur", "yi"];

/// Script subtags that always mean right-to-left, for example Punjabi-Shahmukhi (`pa-Arab`).
const RIGHT_TO_LEFT_SCRIPTS: &[&str] = &["Arab", "Hebr", "Thaa", "Nkoo"];

/// True when `language` is a right-to-left language.
///
/// Accepts a full tag such as `ur-PK` or `pa-Arab`: the primary subtag or the script decides.
#[must_use]
pub fn is_right_to_left(language: &str) -> bool {
    direction_for(language) == Direction::RightToLeft
}

/// Writing direction for `language`; left-to-right for everything not listed.
#[must_use]
pub fn direction_for(language: &str) -> Direction {
    let primary = primary_subtag(language);
    if RIGHT_TO_LEFT_LANGUAGES.contains(&primary.as_str()) || has_right_to_left_script(language) {
        Direction::RightToLeft
    } else {
        Direction::LeftToRight
    }
}

/// Lower-case primary subtag of a BCP-47 tag, for example `ur-PK` → `ur`.
#[must_use]
pub fn primary_subtag(language: &str) -> String {
    let trimmed = language.trim().replace('_', "-");
    trimmed
        .split('-')
        .next()
        .unwrap_or(trimmed.as_str())
        .to_ascii_lowercase()
}

fn has_right_to_left_script(language: &str) -> bool {
    let normalized = language.trim().replace('_', "-");
    normalized
        .split('-')
        .skip(1)
        .any(|subtag| RIGHT_TO_LEFT_SCRIPTS.contains(&subtag))
}
