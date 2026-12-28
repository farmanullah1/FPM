// SPDX-License-Identifier: GPL-3.0-or-later
//! Notification centre logic ported from `NotificationModels`, `NotificationCenterModels` and
//! `NotificationCenterService` (card V10-R3-12). History keeps the newest 50 entries.

/// Notification group (C# `NotificationKind` numeric values match).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationKind {
    /// C# `Boost` member.
    Boost = 0,
    /// C# `HealthCheck` member.
    HealthCheck = 1,
    /// C# `Cleanup` member.
    Cleanup = 2,
    /// C# `ResourceAlerts` member.
    ResourceAlerts = 3,
    /// C# `AudioGuard` member.
    AudioGuard = 4,
}

impl NotificationKind {
    #[must_use]
    /// From Number helper ported from the C# oracle.
    pub fn from_number(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Boost),
            1 => Some(Self::HealthCheck),
            2 => Some(Self::Cleanup),
            3 => Some(Self::ResourceAlerts),
            4 => Some(Self::AudioGuard),
            _ => None,
        }
    }

    #[must_use]
    /// Number helper ported from the C# oracle.
    pub const fn number(self) -> u8 {
        self as u8
    }
}

/// One user-facing notification type (C# `NotificationTypeDefinition`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotificationTypeDefinition {
    /// C# `pub` member.
    pub kind: NotificationKind,
    /// C# `pub` member.
    pub label: &'static str,
    /// C# `pub` member.
    pub description: &'static str,
}

/// The five types FPM can raise, with the exact C# labels and descriptions.
pub const NOTIFICATION_TYPES: [NotificationTypeDefinition; 5] = [
    NotificationTypeDefinition {
        kind: NotificationKind::Boost,
        label: "Boost results",
        description: "A tray alert after Boost trims memory. Manual Home and toolbar results stay in the page.",
    },
    NotificationTypeDefinition {
        kind: NotificationKind::HealthCheck,
        label: "Health check results",
        description: "A tray alert when a completed check has a result to read. Cancelled checks stay silent.",
    },
    NotificationTypeDefinition {
        kind: NotificationKind::Cleanup,
        label: "Cleanup results",
        description: "A tray alert after a confirmed Deep cleanup finishes, with the measured result.",
    },
    NotificationTypeDefinition {
        kind: NotificationKind::ResourceAlerts,
        label: "Resource alerts",
        description: "A tray alert when the battery drops to 20% while unplugged, or memory reaches 90%. At most one of each every 30 minutes.",
    },
    NotificationTypeDefinition {
        kind: NotificationKind::AudioGuard,
        label: "Audio Guard",
        description: "A tray alert when Audio Guard mutes or restores sound or another audio guard is running. Off in Audio Guard settings until enabled there.",
    },
];

/// Label for a kind (C# `NotificationCatalog.Get(kind).Label`).
#[must_use]
pub fn kind_label(kind: NotificationKind) -> &'static str {
    NOTIFICATION_TYPES
        .iter()
        .find(|definition| definition.kind == kind)
        .map_or("", |definition| definition.label)
}

/// One entry in the notification centre (C# `NotificationEntry`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationEntry {
    /// C# `pub` member.
    pub id: String,
    /// C# `pub` member.
    pub kind: NotificationKind,
    /// C# `pub` member.
    pub title: String,
    /// C# `pub` member.
    pub message: String,
    /// C# `pub` member.
    pub created_utc: String,
    /// C# `pub` member.
    pub is_read: bool,
}

/// Maximum kept entries (C# `MaxEntries`).
pub const MAX_ENTRIES: usize = 50;

/// Screen-reader name for an entry (C# `NotificationEntry.AutomationName`).
#[must_use]
pub fn automation_name(entry: &NotificationEntry) -> String {
    format!(
        "{}: {}. {}",
        kind_label(entry.kind),
        entry.title,
        entry.message
    )
}

/// Adds a new unread entry at the top and trims the history to 50 entries.
pub fn add_entry(
    entries: &mut Vec<NotificationEntry>,
    id: String,
    kind: NotificationKind,
    title: &str,
    message: &str,
    created_utc: &str,
) {
    entries.insert(
        0,
        NotificationEntry {
            id,
            kind,
            title: title.to_owned(),
            message: message.to_owned(),
            created_utc: created_utc.to_owned(),
            is_read: false,
        },
    );
    if entries.len() > MAX_ENTRIES {
        entries.truncate(MAX_ENTRIES);
    }
}

/// Count of unread entries.
#[must_use]
pub fn unread_count(entries: &[NotificationEntry]) -> usize {
    entries.iter().filter(|entry| !entry.is_read).count()
}

/// Marks every entry read; returns true when something changed.
pub fn mark_all_read(entries: &mut [NotificationEntry]) -> bool {
    let mut changed = false;
    for entry in entries.iter_mut().filter(|entry| !entry.is_read) {
        entry.is_read = true;
        changed = true;
    }
    changed
}

/// Clears the history; returns true when something was removed.
pub fn clear_entries(entries: &mut Vec<NotificationEntry>) -> bool {
    if entries.is_empty() {
        return false;
    }
    entries.clear();
    true
}

/// Where a notification click goes (C# `NotificationBalloonRoute.Resolve`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BalloonTarget {
    /// C# `pub` member.
    pub page_key: Option<&'static str>,
    /// C# `pub` member.
    pub surface_key: Option<&'static str>,
}

/// Maps a kind to its page or feature-window surface.
#[must_use]
pub const fn balloon_target(kind: NotificationKind) -> BalloonTarget {
    match kind {
        NotificationKind::HealthCheck => BalloonTarget {
            page_key: None,
            surface_key: Some("health-check"),
        },
        NotificationKind::Cleanup => BalloonTarget {
            page_key: None,
            surface_key: Some("deep-cleanup"),
        },
        NotificationKind::AudioGuard => BalloonTarget {
            page_key: Some("audio-guard"),
            surface_key: None,
        },
        NotificationKind::Boost | NotificationKind::ResourceAlerts => BalloonTarget {
            page_key: Some("home"),
            surface_key: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_caps_at_fifty_and_marks_read() {
        let mut entries = Vec::new();
        for index in 0..55 {
            add_entry(
                &mut entries,
                format!("id-{index}"),
                NotificationKind::Cleanup,
                "title",
                "message",
                "2026-12-28T10:00:00Z",
            );
        }
        assert_eq!(entries.len(), 50);
        assert_eq!(unread_count(&entries), 50);
        assert!(mark_all_read(&mut entries));
        assert_eq!(unread_count(&entries), 0);
        assert!(!mark_all_read(&mut entries));
        assert!(clear_entries(&mut entries));
        assert!(!clear_entries(&mut entries));
    }

    #[test]
    fn automation_name_and_targets_match_csharp() {
        let entry = NotificationEntry {
            id: "1".to_owned(),
            kind: NotificationKind::HealthCheck,
            title: "Check finished".to_owned(),
            message: "Good shape.".to_owned(),
            created_utc: String::new(),
            is_read: false,
        };
        assert_eq!(
            automation_name(&entry),
            "Health check results: Check finished. Good shape."
        );
        assert_eq!(
            balloon_target(NotificationKind::Cleanup).surface_key,
            Some("deep-cleanup")
        );
        assert_eq!(
            balloon_target(NotificationKind::Boost).page_key,
            Some("home")
        );
    }
}
