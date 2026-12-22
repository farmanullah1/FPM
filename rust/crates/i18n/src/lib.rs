// SPDX-License-Identifier: GPL-3.0-or-later
//! Language catalogs for the Rust port (card V10-R1-04).
//!
//! One catalog per locale lives in `data/i18n/<tag>.json`, a flat key → text map made by
//! `tools/resx-to-json.py` from `Strings.resx` / `Strings.<tag>.resx`. Nothing here translates:
//! values are copied exactly from the C# resources. A missing or empty key falls back to English,
//! and then to the key itself, which is what C# `AppLocalization.Get` does.

#![forbid(unsafe_code)]

mod catalog;
mod direction;
mod parity;

pub use catalog::{Catalog, Error, LocalizedStrings};
pub use direction::{Direction, direction_for, is_right_to_left};
pub use parity::KeyParity;

/// The English baseline catalog shipped with the app.
pub const ENGLISH_JSON: &str = include_str!("../../../../data/i18n/en.json");

/// The Urdu catalog shipped with the app.
pub const URDU_JSON: &str = include_str!("../../../../data/i18n/ur.json");

/// English language tag used as the fallback.
pub const ENGLISH: &str = "en";

/// Builds a catalog from the two catalogs embedded in the binary.
///
/// # Panics
///
/// Panics when a shipped catalog is not a flat JSON object of strings. The files are repository
/// assets generated from the C# resources, so this is a build defect, not runtime input.
#[must_use]
pub fn embedded_catalog() -> Catalog {
    let mut catalog = Catalog::new();
    catalog
        .add_json(ENGLISH, ENGLISH_JSON)
        .expect("the shipped English catalog must be valid");
    catalog
        .add_json("ur", URDU_JSON)
        .expect("the shipped Urdu catalog must be valid");
    catalog
}
