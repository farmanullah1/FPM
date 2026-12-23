// SPDX-License-Identifier: GPL-3.0-or-later
//! Command palette entries and filter, ported from C# `MainViewModel.FilterPalette` and the
//! navigation part of `BuildCommandPalette`.
//!
//! Only commands the shell can really run are listed. Feature actions (boost, scans, exports)
//! are added when their page exists, so the palette never offers a command that does nothing.

use serde::Serialize;

use crate::keys::PageKeys;

/// What executing a palette entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum PaletteAction {
    /// Navigate to a page key.
    Navigate(&'static str),
    /// Open the keyboard shortcuts sheet.
    Shortcuts,
}

/// One searchable palette entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaletteEntry {
    /// Shown title.
    pub title: &'static str,
    /// Category (`Navigation`, `Action`, …).
    pub category: &'static str,
    /// Shortcut shown beside the entry (may be empty).
    pub shortcut: &'static str,
    /// Action run on Enter or click.
    pub action: PaletteAction,
}

/// Builds the palette entries in C# order for the given feature-gate state.
#[must_use]
pub fn default_palette(debloat_enabled: bool, audio_guard_enabled: bool) -> Vec<PaletteEntry> {
    let mut entries = vec![
        nav("Navigate to Home", "Ctrl+1", PageKeys::HOME),
        nav("Navigate to Process", "Ctrl+2", PageKeys::PROCESS),
        nav("Navigate to Memory", "", PageKeys::MEMORY),
        nav("Navigate to Protection", "Ctrl+3", PageKeys::PROTECTION),
        nav("Navigate to Troubleshoot", "", PageKeys::TROUBLESHOOT),
        nav("Navigate to Storage", "Ctrl+4", PageKeys::STORAGE),
        nav("Navigate to Apps", "Ctrl+5", PageKeys::APPS),
        nav("Navigate to Deep uninstall", "", PageKeys::DEEP_UNINSTALL),
        nav("Navigate to Startup", "", PageKeys::STARTUP),
        nav("Navigate to Files", "", PageKeys::FILES),
        nav("Navigate to Downloads", "", PageKeys::DOWNLOADS),
        nav("Navigate to App updates", "", PageKeys::APP_UPDATES),
        nav("Navigate to Restore", "", PageKeys::RESTORE),
        nav("Navigate to Agents", "", PageKeys::AGENTS),
        nav("Navigate to Toolbox", "Ctrl+6", PageKeys::TOOLBOX),
    ];
    if debloat_enabled {
        entries.push(nav(
            "Navigate to Windows extras",
            "Ctrl+7",
            PageKeys::DEBLOAT,
        ));
    }
    if audio_guard_enabled {
        entries.push(nav("Navigate to Audio Guard", "", PageKeys::AUDIO_GUARD));
    }
    entries.push(nav("Navigate to Settings", "Ctrl+,", PageKeys::SETTINGS));
    entries.push(nav("Navigate to Feedback", "", PageKeys::FEEDBACK));
    entries.push(PaletteEntry {
        title: "Keyboard shortcuts",
        category: "Action",
        shortcut: "Ctrl+/",
        action: PaletteAction::Shortcuts,
    });
    entries
}

fn nav(title: &'static str, shortcut: &'static str, key: &'static str) -> PaletteEntry {
    PaletteEntry {
        title,
        category: "Navigation",
        shortcut,
        action: PaletteAction::Navigate(key),
    }
}

/// Filters entries by `query` using the C# rules: case-insensitive and stable; a title prefix
/// ranks before a title substring, which ranks before a category prefix, then a category
/// substring. A blank query returns the full catalog order.
#[must_use]
pub fn filter_palette(entries: &[PaletteEntry], query: &str) -> Vec<PaletteEntry> {
    let text = query.trim();
    if text.is_empty() {
        return entries.to_vec();
    }
    let needle = text.to_lowercase();
    let mut ranked: Vec<(u8, usize, PaletteEntry)> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| rank(entry, &needle).map(|rank| (rank, index, entry.clone())))
        .collect();
    ranked.sort_by_key(|(rank, index, _)| (*rank, *index));
    ranked.into_iter().map(|(_, _, entry)| entry).collect()
}

fn rank(entry: &PaletteEntry, needle: &str) -> Option<u8> {
    let title = entry.title.to_lowercase();
    let category = entry.category.to_lowercase();
    if title.starts_with(needle) {
        Some(0)
    } else if title.contains(needle) {
        Some(1)
    } else if category.starts_with(needle) {
        Some(2)
    } else if category.contains(needle) {
        Some(3)
    } else {
        None
    }
}

/// Moves the palette selection by `delta` and clamps it to `0..count`, matching
/// `MainWindow.MoveSelection`. Returns `None` when there are no rows.
#[must_use]
pub fn move_selection(current: Option<usize>, delta: isize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let base = current.map_or_else(
        || {
            if delta > 0 {
                0
            } else {
                count.saturating_sub(1)
            }
        },
        |index| {
            let moved = if delta < 0 {
                index.saturating_sub(delta.unsigned_abs())
            } else {
                index.saturating_add(delta.unsigned_abs())
            };
            moved.min(count - 1)
        },
    );
    Some(base)
}
