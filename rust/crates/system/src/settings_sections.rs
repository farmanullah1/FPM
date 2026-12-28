// SPDX-License-Identifier: GPL-3.0-or-later
//! Settings section catalog and search, ported from `PCManager.Core.Settings.SettingsSections`.

use serde::{Deserialize, Serialize};

/// One Settings page section: stable key, visible title and search keywords.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsSection {
    /// Stable section key (`general`, `privacy`, ...).
    pub key: &'static str,
    /// Visible section title.
    pub title: &'static str,
    /// Space-separated search keywords as in the C# oracle.
    pub keywords: &'static str,
}

/// All Settings sections in C# order.
pub const SECTIONS: [SettingsSection; 11] = [
    SettingsSection {
        key: "general",
        title: "General",
        keywords: "start with windows startup sign-in run key restore toolbar at sign-in remember last page launch language english urdu splash screen close button tray",
    },
    SettingsSection {
        key: "performance",
        title: "Performance",
        keywords: "smart boost memory threshold automatic trim temporary files temp consent ask safe only never application usage duration usage tracking performance",
    },
    SettingsSection {
        key: "rules",
        title: "Rules",
        keywords: "rules thresholds alerts memory disk startup battery process signature enable disable test now reset why did this fire condition fact",
    },
    SettingsSection {
        key: "appearance",
        title: "Appearance",
        keywords: "theme system light dark sunlit obsidian appearance reduce motion battery temperature fahrenheit celsius units",
    },
    SettingsSection {
        key: "features",
        title: "Features",
        keywords: "windows debloat android debloat opt-in feature text selection toolbar agents preview capture & act downloads videos torrents local api mcp server yt-dlp ffmpeg hardware sensors temperature admin driver d-043",
    },
    SettingsSection {
        key: "desktop-toolbar",
        title: "Desktop toolbar",
        keywords: "desktop toolbar floating toolbar show toolbar virtual desktops follows me follow desktop pill toolbar",
    },
    SettingsSection {
        key: "cleanup",
        title: "Cleanup",
        keywords: "quarantine retention maximum size quarantine instead of delete restore point cleanup defaults cleanup history protected paths whitelist excluded scan delete undo center recovery schedule dry run",
    },
    SettingsSection {
        key: "notifications",
        title: "Notifications",
        keywords: "notifications quiet mode quiet hours full screen presentation focus alerts",
    },
    SettingsSection {
        key: "privacy",
        title: "Privacy & data",
        keywords: "privacy data logs diagnostics settings file export import portable backup clear history growth snapshots working set memory threads handles uptime",
    },
    SettingsSection {
        key: "help",
        title: "Help",
        keywords: "help guided tour take the tour again coach marks pin taskbar readiness check data folder log folder keyboard shortcuts shortcuts links support",
    },
    SettingsSection {
        key: "about",
        title: "About & data",
        keywords: "about version build date commit channel licence license gpl third-party notices project repository releases report an issue links disclaimer",
    },
];

fn contains_all(section: &SettingsSection, query: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let haystack = format!("{} {}", section.title, section.keywords).to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|token| haystack.contains(token))
}

/// True when every whitespace-separated token of `query` is in the section title or keywords.
#[must_use]
pub fn matches(section_key: &str, query: &str) -> bool {
    SECTIONS
        .iter()
        .find(|section| section.key == section_key)
        .is_some_and(|section| contains_all(section, query))
}

/// Finds one section by key.
#[must_use]
pub fn find_section(section_key: &str) -> Option<&'static SettingsSection> {
    SECTIONS.iter().find(|section| section.key == section_key)
}

/// Default values restored by `Reset this section` (C# `SettingsViewModel.V2.ResetSection`).
#[must_use]
pub fn reset_status(section_key: &str) -> String {
    let title = find_section(section_key).map_or("Section", |section| section.title);
    format!("{title} reset to its defaults.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_matches_csharp_search_cases() {
        assert!(matches("general", "start with windows"));
        assert!(matches("performance", "SMART boost"));
        assert!(!matches("performance", "smart quarantine"));
        assert!(matches("privacy", "diagnostics"));
        assert!(matches("help", "readiness check"));
        assert!(matches("about", "third-party notices"));
    }

    #[test]
    fn every_section_title_matches_itself() {
        for section in &SECTIONS {
            assert!(matches(section.key, section.title));
            assert_eq!(find_section(section.key).map(|s| s.key), Some(section.key));
        }
    }
}
