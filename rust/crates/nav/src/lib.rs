// SPDX-License-Identifier: GPL-3.0-or-later
//! Navigation for the Rust shell (card V10-R1-07): page keys identical to C# `PageKeys`,
//! the command palette catalog and filter, navigation history, contextual help topics and the
//! global keyboard shortcut catalog and router.
//!
//! The crate is pure logic (no UI toolkit, no `unsafe`) so the shell and the tests share one source
//! of truth.

#![forbid(unsafe_code)]

mod help;
mod history;
mod keys;
mod palette;
mod shortcuts;

pub use help::{HELP_FALLBACK_KEY, HelpTopic, help_topic, known_help_keys};
pub use history::NavigationHistory;
pub use keys::{PAGES, PageDef, PageKeys, normalize_key};
pub use palette::{PaletteAction, PaletteEntry, default_palette, filter_palette, move_selection};
pub use shortcuts::{KeyRoute, KeyboardShortcutSpec, SHORTCUTS, primary_key_for_digit, route_key};
