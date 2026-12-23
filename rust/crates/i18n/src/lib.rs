// SPDX-License-Identifier: GPL-3.0-or-later
//! Language catalogs for the Rust port (cards V10-R1-04 and V10-R1-10).
//!
//! The C# resource catalogs live in `data/i18n/<tag>.json` as flat key → text maps made by
//! `tools/resx-to-json.py`. The Rust shell's own strings live in `data/i18n/shell/en.json`.
//! Draft translations live in side files `data/i18n/drafts/<tag>.json` with
//! `"review": "draft"`; they never replace approved text and are reported as drafts until a
//! native speaker approves them. A missing key falls back to English and then to the key itself.

#![forbid(unsafe_code)]

mod catalog;
mod direction;
mod draft;
mod language;
mod parity;
mod report;

pub use catalog::{Catalog, Error, LocalizedStrings, plural_key};
pub use direction::{Direction, direction_for, is_right_to_left};
pub use language::{LanguageInfo, LanguageMeta, ReviewState, WAVE_ONE, metadata};
pub use parity::KeyParity;

/// The English baseline catalog shipped with the app.
pub const ENGLISH_JSON: &str = include_str!("../../../../data/i18n/en.json");

/// The Urdu catalog shipped with the app (25 approved C# strings).
pub const URDU_JSON: &str = include_str!("../../../../data/i18n/ur.json");

/// The Hindi catalog shipped with the app (approved strings; empty until review).
pub const HINDI_JSON: &str = include_str!("../../../../data/i18n/hi.json");

/// The Sindhi catalog shipped with the app (approved strings; empty until review).
pub const SINDHI_JSON: &str = include_str!("../../../../data/i18n/sd.json");

/// The Rust shell's English baseline: page titles, labels and plural forms.
pub const SHELL_ENGLISH_JSON: &str = include_str!("../../../../data/i18n/shell/en.json");

/// Draft side file for Urdu (`"review": "draft"`).
pub const URDU_DRAFT_JSON: &str = include_str!("../../../../data/i18n/drafts/ur.json");

/// Draft side file for Hindi (`"review": "draft"`).
pub const HINDI_DRAFT_JSON: &str = include_str!("../../../../data/i18n/drafts/hi.json");

/// Draft side file for Sindhi (`"review": "draft"`).
pub const SINDHI_DRAFT_JSON: &str = include_str!("../../../../data/i18n/drafts/sd.json");

/// English language tag used as the fallback.
pub const ENGLISH: &str = "en";

/// Builds a catalog from every catalog and draft side file embedded in the binary.
///
/// # Panics
///
/// Panics when a shipped catalog is not a flat JSON object of strings or a draft side file is
/// malformed. The files are repository assets, so this is a build defect, not runtime input.
#[must_use]
pub fn embedded_catalog() -> Catalog {
    let mut catalog = Catalog::new();
    for (tag, json) in [
        (ENGLISH, ENGLISH_JSON),
        ("ur", URDU_JSON),
        ("hi", HINDI_JSON),
        ("sd", SINDHI_JSON),
    ] {
        catalog
            .add_json(tag, json)
            .expect("the shipped catalog must be valid");
    }
    catalog
        .add_json_overlay(ENGLISH, SHELL_ENGLISH_JSON)
        .expect("the shipped shell catalog must be valid");
    for (tag, json) in [
        ("ur", URDU_DRAFT_JSON),
        ("hi", HINDI_DRAFT_JSON),
        ("sd", SINDHI_DRAFT_JSON),
    ] {
        catalog
            .add_draft_json(tag, json)
            .expect("the shipped draft side file must be valid");
    }
    catalog
}
