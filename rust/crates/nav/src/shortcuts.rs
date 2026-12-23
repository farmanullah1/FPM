// SPDX-License-Identifier: GPL-3.0-or-later
//! Global keyboard shortcut catalog and router, ported from C#
//! `PCManager.Core.Navigation.KeyboardShortcutsCatalog` and `MainWindow.Window_PreviewKeyDown`.

use serde::Serialize;

use crate::keys::PageKeys;

/// One row of the keyboard shortcuts sheet, identical to the C# catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct KeyboardShortcutSpec {
    /// Key combination text, for example `Ctrl + K`.
    pub keys: &'static str,
    /// What the shortcut does.
    pub description: &'static str,
}

/// All global shortcuts, in C# order (V8-21c5).
pub const SHORTCUTS: &[KeyboardShortcutSpec] = &[
    KeyboardShortcutSpec {
        keys: "Ctrl + K",
        description: "Open the command palette",
    },
    KeyboardShortcutSpec {
        keys: "Ctrl + /",
        description: "Show keyboard shortcuts",
    },
    KeyboardShortcutSpec {
        keys: "Ctrl + 1..7",
        description: "Switch between primary pages (Windows extras when enabled)",
    },
    KeyboardShortcutSpec {
        keys: "Ctrl + ,",
        description: "Open Settings",
    },
    KeyboardShortcutSpec {
        keys: "Alt + Left / Right",
        description: "Navigate back or forward",
    },
    KeyboardShortcutSpec {
        keys: "F1",
        description: "Open contextual help for the current page",
    },
    KeyboardShortcutSpec {
        keys: "F5",
        description: "Refresh the current page",
    },
    KeyboardShortcutSpec {
        keys: "Esc",
        description: "Close the active overlay, help sheet, notification centre, or undo toast",
    },
];

/// What a key press asks the shell to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyRoute {
    /// Ctrl+K: open or close the command palette.
    TogglePalette,
    /// Ctrl+/: show the keyboard shortcuts sheet.
    ShowShortcuts,
    /// Ctrl+1..7: navigate to a primary page key.
    SelectPage(&'static str),
    /// Ctrl+,: open Settings.
    Settings,
    /// Alt+Left: go back.
    Back,
    /// Alt+Right: go forward.
    Forward,
    /// F1: open help for the current page.
    Help,
    /// F5: refresh the current page.
    Refresh,
    /// Esc: close the active overlay.
    Escape,
}

/// Primary page for Ctrl+1…Ctrl+7, identical to C# `Window_PreviewKeyDown`
/// (Ctrl+2 resolves through the `memory` alias to the Process page).
#[must_use]
pub fn primary_key_for_digit(digit: char) -> Option<&'static str> {
    match digit {
        '1' => Some(PageKeys::HOME),
        '2' => Some(PageKeys::MEMORY),
        '3' => Some(PageKeys::PROTECTION),
        '4' => Some(PageKeys::STORAGE),
        '5' => Some(PageKeys::APPS),
        '6' => Some(PageKeys::TOOLBOX),
        '7' => Some(PageKeys::DEBLOAT),
        _ => None,
    }
}

/// Maps a DOM-style key event to a shell route, or `None` when the key is not a global shortcut.
/// `key` uses the browser `KeyboardEvent.key` spelling (`k`, `/`, `,`, `1`…`7`, `F1`, `F5`,
/// `Escape`, `ArrowLeft`, `ArrowRight`).
#[must_use]
pub fn route_key(ctrl: bool, alt: bool, key: &str) -> Option<KeyRoute> {
    if ctrl {
        let lower = key.to_ascii_lowercase();
        if lower == "k" {
            return Some(KeyRoute::TogglePalette);
        }
        if key == "/" {
            return Some(KeyRoute::ShowShortcuts);
        }
        if key == "," {
            return Some(KeyRoute::Settings);
        }
        if let Some(digit) = key.chars().next().filter(|_| key.chars().count() == 1)
            && let Some(page) = primary_key_for_digit(digit)
        {
            return Some(KeyRoute::SelectPage(page));
        }
    }
    if alt {
        return match key {
            "ArrowLeft" => Some(KeyRoute::Back),
            "ArrowRight" => Some(KeyRoute::Forward),
            _ => None,
        };
    }
    match key {
        "F1" => Some(KeyRoute::Help),
        "F5" => Some(KeyRoute::Refresh),
        "Escape" => Some(KeyRoute::Escape),
        _ => None,
    }
}
