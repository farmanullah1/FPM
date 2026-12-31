// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure dialog, toast, popup, and app-lifetime policy logic ported from C#
//! (`AppLifetimePolicy.cs`, `ExitDialog.xaml.cs`, `CrashDialogWindow.xaml.cs`,
//! `UndoToastViewModel.cs`, `PopupModels.cs`) for card V10-R6-04.
#![allow(dead_code)]

use std::time::Duration;

/// Lifetime of the undo toast (`UndoToastViewModel.Lifetime`).
pub const UNDO_TOAST_LIFETIME: Duration = Duration::from_secs(6);

/// What the tray Exit command should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitAction {
    /// Exit main app and floating toolbar.
    ExitAll,
    /// Exit main app, keep floating toolbar running.
    ExitKeepToolbar,
    /// Show the three-way exit dialog.
    Prompt,
}

impl ExitAction {
    /// C# enum name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ExitAll => "ExitAll",
            Self::ExitKeepToolbar => "ExitKeepToolbar",
            Self::Prompt => "Prompt",
        }
    }
}

/// The user's remembered answer to the exit question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitPreference {
    /// Prompt every time.
    Ask,
    /// Always exit everything.
    ExitAll,
    /// Always keep the floating toolbar.
    ExitKeepToolbar,
}

impl ExitPreference {
    /// Parses a C# enum name.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "Ask" => Some(Self::Ask),
            "ExitAll" => Some(Self::ExitAll),
            "ExitKeepToolbar" => Some(Self::ExitKeepToolbar),
            _ => None,
        }
    }
}

/// What closing the main window should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseAction {
    /// Hide the main window to the tray.
    HideToTray,
    /// Exit the process.
    Exit,
}

impl CloseAction {
    /// C# enum name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::HideToTray => "HideToTray",
            Self::Exit => "Exit",
        }
    }
}

/// Decides what closing the main window should do (`AppLifetimePolicy.DecideClose`).
#[must_use]
pub const fn decide_close(
    close_to_tray: bool,
    toolbar_enabled: bool,
    exiting: bool,
) -> CloseAction {
    if !exiting && close_to_tray && toolbar_enabled {
        CloseAction::HideToTray
    } else {
        CloseAction::Exit
    }
}

/// Decides what Exit should do (`AppLifetimePolicy.DecideExit`).
#[must_use]
pub const fn decide_exit(
    preference: ExitPreference,
    toolbar_enabled: bool,
    toolbar_only: bool,
) -> ExitAction {
    if !toolbar_enabled && !toolbar_only {
        return ExitAction::ExitAll;
    }
    match preference {
        ExitPreference::ExitAll => ExitAction::ExitAll,
        ExitPreference::ExitKeepToolbar => ExitAction::ExitKeepToolbar,
        ExitPreference::Ask => ExitAction::Prompt,
    }
}

/// Formats the crash dialog body text (`CrashDialogWindow`).
#[must_use]
pub fn format_crash_report(redacted_report: &str, saved_report_path: Option<&str>) -> String {
    match saved_report_path {
        Some(path) if !path.trim().is_empty() => format!("Saved to: {path}\n\n{redacted_report}"),
        _ => redacted_report.to_owned(),
    }
}

/// Local 30-day popup sighting label (`PopupSourceInfo.SeenLabel`).
#[must_use]
pub fn popup_seen_label(seen_count: i32) -> String {
    if seen_count <= 1 {
        "First sighting".to_owned()
    } else {
        format!("Seen {seen_count}× in 30 days")
    }
}
