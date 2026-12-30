// SPDX-License-Identifier: GPL-3.0-or-later
//! Named tweak presets, matching `DebloatPresetCatalog`.

use crate::model::{DebloatCatalog, DebloatTweak};

/// One named selection rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebloatPreset {
    /// Preset id.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Rule description.
    pub description: &'static str,
}

/// Preset id that keeps the user's current selection.
pub const CUSTOM_ID: &str = "custom";

/// Every preset in C# declaration order.
#[must_use]
pub const fn all() -> [DebloatPreset; 5] {
    [
        DebloatPreset {
            id: "recommended",
            name: "Recommended safe",
            description: "Every tweak rated Low risk.",
        },
        DebloatPreset {
            id: "privacy",
            name: "Privacy focus",
            description: "Privacy, AI and search suggestions, excluding High risk.",
        },
        DebloatPreset {
            id: "performance",
            name: "Performance",
            description: "System, multi-tasking and gaming tweaks, excluding High risk.",
        },
        DebloatPreset {
            id: "minimal",
            name: "Minimal (reference defaults)",
            description: "Only the Low-risk appearance and Start menu tweaks.",
        },
        DebloatPreset {
            id: CUSTOM_ID,
            name: "Custom",
            description: "Your own selection.",
        },
    ]
}

/// Returns tweak ids selected by `preset_id`.
#[must_use]
pub fn select(catalog: &DebloatCatalog, preset_id: &str) -> Vec<String> {
    match preset_id {
        "recommended" => catalog
            .tweaks
            .iter()
            .filter(|tweak| tweak.risk == "Low")
            .map(|tweak| tweak.id.clone())
            .collect(),
        "privacy" => catalog
            .tweaks
            .iter()
            .filter(|tweak| tweak.risk != "High" && is_privacy(tweak))
            .map(|tweak| tweak.id.clone())
            .collect(),
        "performance" => catalog
            .tweaks
            .iter()
            .filter(|tweak| tweak.risk != "High" && is_performance(tweak))
            .map(|tweak| tweak.id.clone())
            .collect(),
        "minimal" => catalog
            .tweaks
            .iter()
            .filter(|tweak| {
                tweak.risk == "Low"
                    && (tweak.category == "Appearance" || tweak.category == "Start Menu & Search")
            })
            .map(|tweak| tweak.id.clone())
            .collect(),
        _ => Vec::new(),
    }
}

/// True when the tweak belongs to the privacy preset categories.
#[must_use]
pub fn is_privacy(tweak: &DebloatTweak) -> bool {
    matches!(
        tweak.category.as_str(),
        "Privacy & Suggested Content" | "AI" | "Start Menu & Search"
    )
}

/// True when the tweak belongs to the performance preset categories.
#[must_use]
pub fn is_performance(tweak: &DebloatTweak) -> bool {
    matches!(
        tweak.category.as_str(),
        "System" | "Multi-tasking" | "Gaming"
    )
}
