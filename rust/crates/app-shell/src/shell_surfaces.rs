// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure shell-surface definitions ported from C# (`JumpListCatalog.cs`, `TrayRouteModels.cs`,
//! `GlobalHotkey.cs`, `NotificationModels.cs`) for card V10-R6-01.
#![allow(dead_code)]

/// Alt modifier flag matching Windows `MOD_ALT`.
pub const MOD_ALT: u32 = 0x0001;
/// Control modifier flag matching Windows `MOD_CONTROL`.
pub const MOD_CONTROL: u32 = 0x0002;
/// Shift modifier flag matching Windows `MOD_SHIFT`.
pub const MOD_SHIFT: u32 = 0x0004;
/// Win modifier flag matching Windows `MOD_WIN`.
pub const MOD_WIN: u32 = 0x0008;

/// One Windows taskbar Jump List task entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JumpListTaskSpec {
    /// Display title.
    pub title: &'static str,
    /// CLI arguments.
    pub arguments: &'static str,
    /// Tooltip description.
    pub description: &'static str,
}

/// Shipped Jump List tasks in exact oracle order.
pub const JUMP_LIST_TASKS: [JumpListTaskSpec; 5] = [
    JumpListTaskSpec {
        title: "Health check",
        arguments: "--health-check --no-splash",
        description: "Run a read-only PC health check",
    },
    JumpListTaskSpec {
        title: "Deep cleanup",
        arguments: "--deep-cleanup --no-splash",
        description: "Open Deep cleanup scan and review",
    },
    JumpListTaskSpec {
        title: "Files",
        arguments: "--files --no-splash",
        description: "Review Downloads, large files, and duplicates",
    },
    JumpListTaskSpec {
        title: "Tips",
        arguments: "--tips --no-splash",
        description: "Read the twelve local tips",
    },
    JumpListTaskSpec {
        title: "Desktop toolbar only",
        arguments: "--toolbar-only",
        description: "Start only the floating desktop toolbar",
    },
];

/// Resolves a startup surface key from process CLI arguments.
#[must_use]
pub fn resolve_startup_surface(args: &[String]) -> Option<&'static str> {
    for arg in args {
        if arg.eq_ignore_ascii_case("--health-check") {
            return Some("health-check");
        }
        if arg.eq_ignore_ascii_case("--deep-cleanup") {
            return Some("deep-cleanup");
        }
        if arg.eq_ignore_ascii_case("--files") {
            return Some("files");
        }
        if arg.eq_ignore_ascii_case("--tips") {
            return Some("tips");
        }
    }
    None
}

/// Resolves the CLI flag for a known surface key.
#[must_use]
pub fn resolve_cli_flag(surface_key: &str) -> Option<&'static str> {
    match surface_key {
        "health-check" => Some("--health-check"),
        "deep-cleanup" => Some("--deep-cleanup"),
        "files" => Some("--files"),
        "tips" => Some("--tips"),
        _ => None,
    }
}

/// Builds a single-instance `SHOW` pipe message.
#[must_use]
pub fn build_show_pipe_message(surface_key: Option<&str>) -> String {
    if let Some(key) = surface_key
        && resolve_cli_flag(key).is_some()
    {
        return format!("SHOW:{key}");
    }
    "SHOW".to_owned()
}

/// Parses a single-instance `SHOW` pipe message.
#[must_use]
pub fn parse_show_pipe_message(message: Option<&str>) -> (bool, Option<&'static str>) {
    let Some(msg) = message else {
        return (false, None);
    };
    if msg == "SHOW" {
        return (true, None);
    }
    if let Some(candidate) = msg.strip_prefix("SHOW:")
        && resolve_cli_flag(candidate).is_some()
    {
        let key = match candidate {
            "health-check" => "health-check",
            "deep-cleanup" => "deep-cleanup",
            "files" => "files",
            "tips" => "tips",
            _ => return (false, None),
        };
        return (true, Some(key));
    }
    (false, None)
}

/// One tray menu page leaf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayPageRoute {
    /// Menu label.
    pub label: &'static str,
    /// Shell page key.
    pub key: &'static str,
    /// Icon key.
    pub icon_key: &'static str,
}

/// All 19 tray page routes in exact oracle order.
pub const TRAY_PAGES: [TrayPageRoute; 19] = [
    TrayPageRoute {
        label: "Home",
        key: "home",
        icon_key: "Home",
    },
    TrayPageRoute {
        label: "Protection",
        key: "protection",
        icon_key: "Protection",
    },
    TrayPageRoute {
        label: "Storage",
        key: "storage",
        icon_key: "Storage",
    },
    TrayPageRoute {
        label: "Apps",
        key: "apps",
        icon_key: "Apps",
    },
    TrayPageRoute {
        label: "Process",
        key: "process",
        icon_key: "ProcessList",
    },
    TrayPageRoute {
        label: "Memory (Process tab)",
        key: "memory",
        icon_key: "Memory",
    },
    TrayPageRoute {
        label: "Startup",
        key: "startup",
        icon_key: "StartupApps",
    },
    TrayPageRoute {
        label: "Files",
        key: "files",
        icon_key: "Storage",
    },
    TrayPageRoute {
        label: "Downloads",
        key: "downloads",
        icon_key: "Storage",
    },
    TrayPageRoute {
        label: "Deep uninstall",
        key: "deep-uninstall",
        icon_key: "DeepUninstall",
    },
    TrayPageRoute {
        label: "App updates",
        key: "app-updates",
        icon_key: "WindowsUpdate",
    },
    TrayPageRoute {
        label: "Troubleshoot",
        key: "troubleshoot",
        icon_key: "Shield",
    },
    TrayPageRoute {
        label: "Restore",
        key: "restore",
        icon_key: "Restore",
    },
    TrayPageRoute {
        label: "Agents",
        key: "agents",
        icon_key: "Agents",
    },
    TrayPageRoute {
        label: "AI Tools",
        key: "toolbox",
        icon_key: "Toolbar",
    },
    TrayPageRoute {
        label: "Debloat",
        key: "debloat",
        icon_key: "Debloat",
    },
    TrayPageRoute {
        label: "Audio Guard",
        key: "audio-guard",
        icon_key: "Protection",
    },
    TrayPageRoute {
        label: "Settings",
        key: "settings",
        icon_key: "Settings",
    },
    TrayPageRoute {
        label: "Feedback",
        key: "feedback",
        icon_key: "Feedback",
    },
];

/// System-wide shortcut chord (`Ctrl+Alt+Shift+H` opens Health check).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeyChord {
    /// Win32 modifier bitmask.
    pub modifiers: u32,
    /// Win32 virtual key code.
    pub virtual_key: u32,
}

/// Shipped Health check global hotkey (`Ctrl+Alt+Shift+H`).
pub const HEALTH_CHECK_HOTKEY: HotkeyChord = HotkeyChord {
    modifiers: MOD_CONTROL | MOD_ALT | MOD_SHIFT,
    virtual_key: 0x48,
};

impl HotkeyChord {
    /// Formats the chord in Windows modifier order (`Ctrl+Alt+Shift+Win+Key`).
    #[must_use]
    pub fn display(self) -> String {
        format_hotkey(self.modifiers, self.virtual_key)
    }
}

/// Formats a Win32 modifier mask + virtual key.
#[must_use]
pub fn format_hotkey(modifiers: u32, virtual_key: u32) -> String {
    let mut parts = Vec::with_capacity(5);
    if (modifiers & MOD_CONTROL) != 0 {
        parts.push("Ctrl".to_owned());
    }
    if (modifiers & MOD_ALT) != 0 {
        parts.push("Alt".to_owned());
    }
    if (modifiers & MOD_SHIFT) != 0 {
        parts.push("Shift".to_owned());
    }
    if (modifiers & MOD_WIN) != 0 {
        parts.push("Win".to_owned());
    }
    parts.push(hotkey_key_name(virtual_key));
    parts.join("+")
}

/// `A-Z` and `0-9` spell themselves; anything else uses `0xXX`.
#[must_use]
pub fn hotkey_key_name(virtual_key: u32) -> String {
    if (0x41..=0x5A).contains(&virtual_key) || (0x30..=0x39).contains(&virtual_key) {
        let ch = char::from_u32(virtual_key).unwrap_or('?');
        ch.to_string()
    } else {
        format!("0x{virtual_key:02X}")
    }
}

/// Notification producer kinds matching `PCManager.Core.Models.NotificationKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationKind {
    /// Boost results.
    Boost,
    /// Health check results.
    HealthCheck,
    /// Deep cleanup results.
    Cleanup,
    /// Low battery / high memory alerts.
    ResourceAlerts,
    /// Audio Guard alerts.
    AudioGuard,
}

impl NotificationKind {
    /// C# enum name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Boost => "Boost",
            Self::HealthCheck => "HealthCheck",
            Self::Cleanup => "Cleanup",
            Self::ResourceAlerts => "ResourceAlerts",
            Self::AudioGuard => "AudioGuard",
        }
    }

    /// Label shown in Settings -> Notifications.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Boost => "Boost results",
            Self::HealthCheck => "Health check results",
            Self::Cleanup => "Cleanup results",
            Self::ResourceAlerts => "Resource alerts",
            Self::AudioGuard => "Audio Guard",
        }
    }

    /// Target `(page_key, surface_key)` for balloon click navigation.
    #[must_use]
    pub const fn balloon_target(self) -> (Option<&'static str>, Option<&'static str>) {
        match self {
            Self::HealthCheck => (None, Some("health-check")),
            Self::Cleanup => (None, Some("deep-cleanup")),
            Self::AudioGuard => (Some("audio-guard"), None),
            Self::Boost | Self::ResourceAlerts => (Some("home"), None),
        }
    }
}

/// Quiet mode trigger reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuietModeTrigger {
    /// Not quiet.
    None,
    /// Quiet hours active.
    QuietHours,
    /// Full-screen app or presentation active.
    FullscreenApp,
}

/// Policy decision with honest reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotificationDecision {
    /// True if the alert may be shown.
    pub should_show: bool,
    /// Human-readable reason.
    pub reason: &'static str,
}

/// Pure notification decision rule matching `NotificationPolicy.Decide`.
#[must_use]
pub const fn decide_notification(
    type_enabled: bool,
    is_quiet: bool,
    trigger: QuietModeTrigger,
) -> NotificationDecision {
    if !type_enabled {
        return NotificationDecision {
            should_show: false,
            reason: "that notification type is turned off",
        };
    }
    if is_quiet {
        let reason = match trigger {
            QuietModeTrigger::FullscreenApp => "a full-screen app or presentation is running",
            QuietModeTrigger::None | QuietModeTrigger::QuietHours => "quiet hours are active",
        };
        return NotificationDecision {
            should_show: false,
            reason,
        };
    }
    NotificationDecision {
        should_show: true,
        reason: "shown",
    }
}
