// SPDX-License-Identifier: GPL-3.0-or-later
//! Toolbox helpers ported from `AiToolFilter`, `AiToolModels` and
//! `AiToolWindowViewModel.Configure` (card V10-R3-12).

pub use crate::toolbox_catalog::{LaunchKind, TOOLBOX_TOOLS, ToolCategory, ToolboxTool};

/// Category chips shown above the grid (C# `CategoryFilters`).
pub const CATEGORY_FILTERS: [&str; 6] = ["All", "Capture", "Text", "Convert", "System", "Web"];

/// Finds a tool by id (ordinal, like the C# `Tools.FirstOrDefault(item => item.Id == toolId)`).
#[must_use]
pub fn find_tool(id: &str) -> Option<&'static ToolboxTool> {
    TOOLBOX_TOOLS.iter().find(|tool| tool.id == id)
}

/// Filters the grid by category and hidden ids, both case-insensitive; blank category means All.
#[must_use]
pub fn filter_tools(category: Option<&str>, hidden_ids: &[String]) -> Vec<&'static ToolboxTool> {
    let selected = match category {
        Some(text) if !text.trim().is_empty() => text.trim(),
        _ => "All",
    };
    TOOLBOX_TOOLS
        .iter()
        .filter(|tool| {
            !hidden_ids
                .iter()
                .any(|hidden| hidden.eq_ignore_ascii_case(tool.id))
        })
        .filter(|tool| {
            selected.eq_ignore_ascii_case("All")
                || selected.eq_ignore_ascii_case(tool.category.as_str())
        })
        .collect()
}

/// Default Capture & Act shortcut (C# `AiShortcut.Default`).
pub const DEFAULT_SHORTCUT: &str = "Ctrl+Alt+Shift+Y";

/// Reserved chords refused by `AiShortcut.TryValidate` (case-insensitive).
const RESERVED_SHORTCUTS: [&str; 4] = [
    "Ctrl+Shift+A",
    "Ctrl+Alt+Shift+H",
    "Ctrl+Shift+Escape",
    "Alt+F4",
];

/// Why a recorded shortcut was refused, or `Ok(())` when it can be saved.
///
/// # Errors
///
/// Returns the exact C# validation message for the first failed rule.
pub fn validate_shortcut(shortcut: &str) -> Result<(), String> {
    let normalized = shortcut.trim();
    if normalized.is_empty() {
        return Err("Record at least one modifier and a key.".to_owned());
    }
    if RESERVED_SHORTCUTS
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(normalized))
    {
        return Err(format!(
            "{normalized} is reserved by Windows or FPM. Choose another shortcut."
        ));
    }
    let parts: Vec<&str> = normalized
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < 2 {
        return Err(
            "The shortcut needs a modifier (Ctrl, Alt, Shift or Win) and a key.".to_owned(),
        );
    }
    let is_modifier = |part: &str| {
        ["ctrl", "alt", "shift", "win"]
            .iter()
            .any(|name| name.eq_ignore_ascii_case(part))
    };
    if !parts[..parts.len() - 1]
        .iter()
        .any(|part| is_modifier(part))
    {
        return Err(
            "Include at least one modifier so the shortcut does not steal normal typing."
                .to_owned(),
        );
    }
    if is_modifier(parts[parts.len() - 1]) {
        return Err("Finish the shortcut with a non-modifier key.".to_owned());
    }
    Ok(())
}

/// Status after recording a valid chord (C# `RecordShortcut`).
#[must_use]
pub fn recorded_shortcut_status(candidate: &str) -> String {
    format!(
        "{candidate} recorded. It is a preference; Windows registration follows in the later hotkey card."
    )
}

/// Status after Clear shortcut (C# `ClearShortcut`).
pub const SHORTCUT_CLEARED_STATUS: &str =
    "Shortcut cleared. Capture & Act still works from its tile and the Home strip.";

/// Status when the saved shortcut is the default and valid (C# `ToolboxViewModel` constructor).
pub const DEFAULT_SHORTCUT_STATUS: &str = "Default shortcut. It is recorded here; Windows registration is part of the later global-hotkey card.";

/// Title-bar status before a tool is run (C# `StatusMessage` initial value).
pub const PICK_TOOL_STATUS: &str = "Pick a tool to run it.";

/// The hidden-tools restore status text (C# `RestoreHiddenTools`).
pub const RESTORED_TOOLS_STATUS: &str = "All hidden tools restored.";

/// Title, tab index and capture purpose chosen by C# `AiToolWindowViewModel.Configure`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolConfigure {
    /// C# `pub` member.
    pub title: &'static str,
    /// C# `pub` member.
    pub tab: u8,
    /// C# `pub` member.
    pub color_purpose: bool,
}

/// Maps a tool id to the local window title, tab and capture purpose.
#[must_use]
pub fn configure_tool(tool_id: &str) -> ToolConfigure {
    let (title, tab) = match tool_id {
        "circle-to-act" => ("Capture & Act", 5),
        "ocr" => ("OCR text & table", 5),
        "color-picker" => ("Color picker", 6),
        "file-hash" => ("File hash checker", 0),
        "image-resize" => ("Image resize & convert", 1),
        "unit-converter" => ("Unit converter", 2),
        "text-cleaner" => ("Text cleaner", 3),
        "focus-timer" => ("Focus timer", 4),
        _ => ("AI tool", 0),
    };
    ToolConfigure {
        title,
        tab,
        color_purpose: tab == 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_unique_ids_and_all_categories() {
        assert_eq!(TOOLBOX_TOOLS.len(), 25);
        for (index, tool) in TOOLBOX_TOOLS.iter().enumerate() {
            assert!(
                TOOLBOX_TOOLS[..index]
                    .iter()
                    .all(|other| other.id != tool.id)
            );
        }
        assert_eq!(filter_tools(Some("All"), &[]).len(), 25);
        assert_eq!(filter_tools(Some("Capture"), &[]).len(), 5);
    }

    #[test]
    fn shortcut_validation_matches_csharp_texts() {
        assert!(validate_shortcut(DEFAULT_SHORTCUT).is_ok());
        assert_eq!(
            validate_shortcut("").unwrap_err(),
            "Record at least one modifier and a key."
        );
        assert_eq!(
            validate_shortcut("ctrl+shift+a").unwrap_err(),
            "ctrl+shift+a is reserved by Windows or FPM. Choose another shortcut."
        );
    }

    #[test]
    fn configure_maps_color_picker_to_color_purpose() {
        let picker = configure_tool("color-picker");
        assert_eq!(picker.tab, 6);
        assert!(picker.color_purpose);
        assert!(!configure_tool("text-cleaner").color_purpose);
    }
}
