// SPDX-License-Identifier: GPL-3.0-or-later
//! Page keys and rail items, ported from C# `PCManager.ViewModels.PageKeys` and the
//! `MainViewModel` navigation lists.

/// Page keys identical to C# `PageKeys` (`app/src/ViewModels/NavigationItem.cs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PageKeys;

impl PageKeys {
    /// `home`
    pub const HOME: &'static str = "home";
    /// `protection`
    pub const PROTECTION: &'static str = "protection";
    /// `storage`
    pub const STORAGE: &'static str = "storage";
    /// `apps`
    pub const APPS: &'static str = "apps";
    /// `toolbox`
    pub const TOOLBOX: &'static str = "toolbox";
    /// `settings`
    pub const SETTINGS: &'static str = "settings";
    /// `memory` (old route; resolves to the Process page's Memory tab)
    pub const MEMORY: &'static str = "memory";
    /// `process`
    pub const PROCESS: &'static str = "process";
    /// `startup`
    pub const STARTUP: &'static str = "startup";
    /// `files`
    pub const FILES: &'static str = "files";
    /// `downloads`
    pub const DOWNLOADS: &'static str = "downloads";
    /// `debloat` (off and hidden until enabled in Settings → Features)
    pub const DEBLOAT: &'static str = "debloat";
    /// `deep-uninstall`
    pub const DEEP_UNINSTALL: &'static str = "deep-uninstall";
    /// `app-updates`
    pub const APP_UPDATES: &'static str = "app-updates";
    /// `troubleshoot`
    pub const TROUBLESHOOT: &'static str = "troubleshoot";
    /// `restore`
    pub const RESTORE: &'static str = "restore";
    /// `agents`
    pub const AGENTS: &'static str = "agents";
    /// `feedback`
    pub const FEEDBACK: &'static str = "feedback";
    /// `audio-guard` (off and hidden until enabled in Settings → Features)
    pub const AUDIO_GUARD: &'static str = "audio-guard";
    /// `capture` (Rust shell Capture & Act page; C# opens it as a separate tool window)
    pub const CAPTURE: &'static str = "capture";
}

/// One navigation rail item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageDef {
    /// Page key (see [`PageKeys`]).
    pub key: &'static str,
    /// Rail title, as in C#.
    pub title: &'static str,
    /// Rail subtitle, as in C#.
    pub subtitle: &'static str,
    /// Pinned under the rail separator (Settings, Feedback).
    pub pinned: bool,
    /// Visible without enabling a feature in Settings → Features.
    pub default_visible: bool,
}

/// Rail items in C# `MainViewModel` order: `Pages`, then the pinned `SettingsItems`.
pub const PAGES: &[PageDef] = &[
    PageDef {
        key: PageKeys::HOME,
        title: "Home",
        subtitle: "Boost and health",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::PROCESS,
        title: "Process",
        subtitle: "Apps, background and memory",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::PROTECTION,
        title: "Protection",
        subtitle: "Security and updates",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::TROUBLESHOOT,
        title: "Troubleshoot",
        subtitle: "Diagnose and repair",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::STORAGE,
        title: "Storage",
        subtitle: "Cleanup and disks",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::APPS,
        title: "Apps",
        subtitle: "Processes and startup",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::DEBLOAT,
        title: "Windows extras",
        subtitle: "Windows tweaks and apps",
        pinned: false,
        default_visible: false,
    },
    PageDef {
        key: PageKeys::DEEP_UNINSTALL,
        title: "Deep uninstall",
        subtitle: "Uninstall and review leftovers",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::STARTUP,
        title: "Startup",
        subtitle: "Apps that start with Windows",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::FILES,
        title: "Files",
        subtitle: "Downloads, large files and duplicates",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::DOWNLOADS,
        title: "Downloads",
        subtitle: "Queue and finished files",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::APP_UPDATES,
        title: "App updates",
        subtitle: "winget upgrade check",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::RESTORE,
        title: "Restore",
        subtitle: "Defaults, undo and recovery",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::AGENTS,
        title: "Agents",
        subtitle: "Sandbox, agents and footprint",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::TOOLBOX,
        title: "Toolbox",
        subtitle: "Everyday utilities",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::CAPTURE,
        title: "Capture & Act",
        subtitle: "Capture, clean, convert and measure",
        pinned: false,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::AUDIO_GUARD,
        title: "Audio Guard",
        subtitle: "Earphone guard, battery and rules",
        pinned: false,
        default_visible: false,
    },
    PageDef {
        key: PageKeys::SETTINGS,
        title: "Settings",
        subtitle: "Preferences and about",
        pinned: true,
        default_visible: true,
    },
    PageDef {
        key: PageKeys::FEEDBACK,
        title: "Feedback",
        subtitle: "Report a problem",
        pinned: true,
        default_visible: true,
    },
];

/// Resolves legacy routes: `memory` lands on the Process page (C# L11 behaviour).
#[must_use]
pub fn normalize_key(key: &str) -> &str {
    if key == PageKeys::MEMORY {
        PageKeys::PROCESS
    } else {
        key
    }
}
