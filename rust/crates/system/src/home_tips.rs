// SPDX-License-Identifier: GPL-3.0-or-later
//! Home tips catalog, ported from `PCManager.Core.Models.HomeTips` (HM-01).

use serde::{Deserialize, Serialize};

/// One local tip shown on Home: title, body and a link that stays inside FPM.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeTip {
    /// Tip title.
    pub title: &'static str,
    /// One or two sentences of plain text.
    pub body: &'static str,
    /// Link label shown under the body.
    pub link_text: &'static str,
    /// Action key: a page key, or `tips` to cycle the tips card.
    pub action: &'static str,
}

/// The twelve tips in C# order.
pub const HOME_TIPS: [HomeTip; 12] = [
    HomeTip {
        title: "Switch between open windows",
        body: "Win + Tab shows every open window and virtual desktop; Win + Ctrl + Left/Right moves between desktops.",
        link_text: "More tips ›",
        action: "tips",
    },
    HomeTip {
        title: "Scan once, clean once",
        body: "One-Click Cleanup reviews every supported category before anything is removed, and the report keeps the bytes it measured.",
        link_text: "Open Deep cleanup ›",
        action: "storage",
    },
    HomeTip {
        title: "Trim what starts with Windows",
        body: "Every startup entry stays reversible: turning one off is logged, and Undo puts it back.",
        link_text: "Open Startup ›",
        action: "startup",
    },
    HomeTip {
        title: "Check before you trust a number",
        body: "Health check runs seven read-only stages and says Unavailable with a reason when Windows will not answer.",
        link_text: "Run Health check ›",
        action: "home",
    },
    HomeTip {
        title: "Keep an eye on the drive",
        body: "Storage shows the used and free split per drive, and Disk analysis explains what filled it.",
        link_text: "Open Storage ›",
        action: "storage",
    },
    HomeTip {
        title: "Find the big files first",
        body: "Files sorts large files by size, finds duplicates by full SHA-256, and never deletes the last copy of anything.",
        link_text: "Open Files ›",
        action: "files",
    },
    HomeTip {
        title: "Watch memory from the desktop",
        body: "The desktop toolbar shows a live memory ring and upload/download rates without leaving your work.",
        link_text: "Set up the toolbar ›",
        action: "toolbox",
    },
    HomeTip {
        title: "Learn the shortcuts",
        body: "Ctrl+K opens the command palette, Ctrl+/ lists every shortcut, and F1 explains the page you are on.",
        link_text: "Open the shortcut map ›",
        action: "shortcuts",
    },
    HomeTip {
        title: "Debloat stays off until you say so",
        body: "Windows and Android debloat are hidden by default; enable them in Settings → Features when you want them.",
        link_text: "Read more tips ›",
        action: "tips",
    },
    HomeTip {
        title: "Nothing leaves this PC",
        body: "FPM has no telemetry and no account. Settings, logs and cleanup evidence stay under %LOCALAPPDATA%\\FPM.",
        link_text: "More tips ›",
        action: "tips",
    },
    HomeTip {
        title: "Quarantine before delete",
        body: "When quarantine is on, removed files go to a restorable store first, so a wrong pick is not permanent.",
        link_text: "Open Deep cleanup ›",
        action: "storage",
    },
    HomeTip {
        title: "Portable when you need it",
        body: "A portable.flag beside FPM.exe (or --portable) keeps every write under .\\Data and leaves the registry alone.",
        link_text: "More tips ›",
        action: "tips",
    },
];

/// Cycles to the next tip index, wrapping at the end.
#[must_use]
pub fn next_index(current: usize) -> usize {
    (current + 1) % HOME_TIPS.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_twelve_unique_tips() {
        assert_eq!(HOME_TIPS.len(), 12);
        for (index, tip) in HOME_TIPS.iter().enumerate() {
            assert!(!tip.title.is_empty() && !tip.body.is_empty() && !tip.link_text.is_empty());
            assert!(!tip.title.contains("http"));
            assert!(
                HOME_TIPS
                    .iter()
                    .enumerate()
                    .all(|(other_index, other)| other_index == index || other.title != tip.title)
            );
        }
    }

    #[test]
    fn next_index_wraps() {
        assert_eq!(next_index(0), 1);
        assert_eq!(next_index(11), 0);
    }
}
