// SPDX-License-Identifier: GPL-3.0-or-later
//! Language metadata, review state and coverage details shared by the shell and reports.

use crate::direction::{Direction, direction_for};

/// Static metadata for one shipped language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageMeta {
    /// Primary language tag, for example `ur`.
    pub tag: &'static str,
    /// English name shown in probes and logs.
    pub english_name: &'static str,
    /// Endonym shown on the language button.
    pub native_name: &'static str,
}

/// The wave-1 languages in display order: English, Urdu, Hindi, Sindhi.
pub const WAVE_ONE: &[LanguageMeta] = &[
    LanguageMeta {
        tag: "en",
        english_name: "English",
        native_name: "English",
    },
    LanguageMeta {
        tag: "ur",
        english_name: "Urdu",
        native_name: "اردو",
    },
    LanguageMeta {
        tag: "hi",
        english_name: "Hindi",
        native_name: "हिन्दी",
    },
    LanguageMeta {
        tag: "sd",
        english_name: "Sindhi",
        native_name: "سنڌي",
    },
];

/// Metadata for a tag, or `None` when the tag is not in wave 1.
#[must_use]
pub fn metadata(tag: &str) -> Option<LanguageMeta> {
    WAVE_ONE.iter().copied().find(|meta| meta.tag == tag)
}

/// Whether one looked-up string is approved, a draft, or absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewState {
    /// Imported from the C# resources or reviewed by a native speaker.
    Approved,
    /// Draft translation from the side file (`review: "draft"`), not yet approved.
    Draft,
    /// Missing in this language; the UI falls back to English.
    Missing,
}

impl ReviewState {
    /// Lower-case token used in shell state and probes.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::Draft => "draft",
            Self::Missing => "missing",
        }
    }
}

/// Coverage of one language against the combined English baseline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageInfo {
    /// Primary language tag.
    pub tag: String,
    /// English language name.
    pub english_name: String,
    /// Native language name.
    pub native_name: String,
    /// Writing direction.
    pub direction: Direction,
    /// True for right-to-left languages.
    pub right_to_left: bool,
    /// Number of English baseline keys.
    pub total: usize,
    /// Keys with approved translated text.
    pub approved: usize,
    /// Keys that exist only as draft translations.
    pub draft: usize,
    /// Keys with neither approved nor draft text (English fallback shows).
    pub missing: usize,
    /// Percentage covered by approved plus draft text, rounded down.
    pub percent: usize,
    /// Percentage covered by approved text only, rounded down.
    pub approved_percent: usize,
    /// True while any text in the language is unapproved (draft present or not complete).
    pub needs_review: bool,
}

impl LanguageInfo {
    /// Builds the coverage summary for one tag from counts.
    #[must_use]
    pub fn new(tag: &str, total: usize, approved: usize, draft: usize) -> Self {
        let meta = metadata(tag);
        let direction = direction_for(tag);
        let translated = approved + draft;
        let percent = translated
            .min(total)
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(0);
        let approved_percent = approved
            .min(total)
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(0);
        let missing = total.saturating_sub(translated);
        let needs_review = tag != "en" && (draft > 0 || approved < total);
        Self {
            tag: tag.to_owned(),
            english_name: meta.map_or_else(|| tag.to_owned(), |m| m.english_name.to_owned()),
            native_name: meta.map_or_else(|| tag.to_owned(), |m| m.native_name.to_owned()),
            direction,
            right_to_left: direction == Direction::RightToLeft,
            total,
            approved,
            draft,
            missing,
            percent,
            approved_percent,
            needs_review,
        }
    }

    /// One line for the coverage report.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "{} ({}): {}/{} strings ({}%): {} approved, {} draft, {} English fallback{}",
            self.tag,
            self.english_name,
            self.approved + self.draft,
            self.total,
            self.percent,
            self.approved,
            self.draft,
            self.missing,
            if self.needs_review {
                ", needs review"
            } else {
                ", reviewed"
            }
        )
    }
}
