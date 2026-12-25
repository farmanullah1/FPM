// SPDX-License-Identifier: GPL-3.0-or-later
//! Startup page pure logic ported from C# `StartupPageViewModel`, `StartupAppViewModel` and
//! `StartupManager` (card V10-R3-02). Reading and toggling are separate; this module holds the
//! texts, filters and baseline rules that the page and golden vectors share.

/// A program that starts with Windows, matching C# `StartupApp`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupApp {
    /// Opaque identity, e.g. `run:HKCU:Software\...\Run:OneDrive`.
    pub id: String,
    /// Display name (value name or shortcut stem).
    pub name: String,
    /// Launch command line as stored by Windows.
    pub command: String,
    /// True when Windows will start it.
    pub is_enabled: bool,
    /// Where the entry is registered.
    pub source: StartupSource,
    /// True for tasks under `\Microsoft\` that must not be toggled.
    pub is_system: bool,
    /// Publisher text; this build claims no publisher extraction.
    pub publisher: String,
    /// Signature status; unverified until measured.
    pub signature_status: String,
    /// Startup impact; Windows does not expose it through this source.
    pub impact_text: String,
    /// Registry scope (`HKCU`, `HKLM`, `TASK`), folder scope or task scope.
    pub scope: String,
    /// Registry key path, folder path or task folder.
    pub location: String,
    /// Registry value name, shortcut file name or task name.
    pub entry_name: String,
}

impl StartupApp {
    /// Creates an entry with the oracle default metadata texts.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        name: String,
        command: String,
        is_enabled: bool,
        source: StartupSource,
        scope: String,
        location: String,
        entry_name: String,
    ) -> Self {
        Self {
            id,
            name,
            command,
            is_enabled,
            source,
            is_system: false,
            publisher: "Unavailable".to_owned(),
            signature_status: "Unverified".to_owned(),
            impact_text: "Impact not measured".to_owned(),
            scope,
            location,
            entry_name,
        }
    }
}

/// Where a startup entry is registered, matching C# `StartupSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupSource {
    /// `HKCU\...\Run` or `RunOnce`.
    RegistryCurrentUser,
    /// `HKLM\...\Run` or `WOW6432Node\Run`.
    RegistryLocalMachine,
    /// A scheduled task.
    TaskScheduler,
    /// A shortcut in a Startup folder.
    StartupFolder,
}

/// The page filter options, in oracle order.
pub const FILTERS: [&str; 4] = ["All", "Enabled", "Disabled", "New"];

/// Header text before the first refresh, matching `StartupPageViewModel.HeaderText`.
pub const INITIAL_HEADER: &str = "Reading startup apps…";

/// Source label for the page note about deferred writes.
pub const READ_ONLY_NOTE: &str = "Reading only: turning startup entries on or off is not available in the Rust build yet. This page never changes a Windows startup entry.";

/// Source label shown right of the row, matching `StartupAppViewModel.SourceText`.
#[must_use]
pub fn source_text(source: StartupSource) -> &'static str {
    match source {
        StartupSource::RegistryCurrentUser => "User registry (Run)",
        StartupSource::RegistryLocalMachine => "System registry (Run)",
        StartupSource::TaskScheduler => "Task Scheduler",
        StartupSource::StartupFolder => "Startup folder",
    }
}

/// `Publisher: ...` row line.
#[must_use]
pub fn publisher_text(app: &StartupApp) -> String {
    format!("Publisher: {}", app.publisher)
}

/// `Signature: ...` row line.
#[must_use]
pub fn signature_text(app: &StartupApp) -> String {
    format!("Signature: {}", app.signature_status)
}

/// `Startup impact: ...` row line.
#[must_use]
pub fn impact_text(app: &StartupApp) -> String {
    format!("Startup impact: {}", app.impact_text)
}

/// True when the row may be toggled (not a built-in system task).
#[must_use]
pub fn can_toggle(app: &StartupApp) -> bool {
    !app.is_system
}

/// Applies the page filter against the baseline ids.
///
/// `New` with no baseline returns no rows, matching `StartupPageViewModel.FilterApps`.
#[must_use]
pub fn filter_apps(
    apps: &[StartupApp],
    filter: Option<&str>,
    baseline: Option<&[String]>,
) -> Vec<StartupApp> {
    match filter {
        Some("Enabled") => apps.iter().filter(|app| app.is_enabled).cloned().collect(),
        Some("Disabled") => apps.iter().filter(|app| !app.is_enabled).cloned().collect(),
        Some("New") => match baseline {
            Some(ids) => apps
                .iter()
                .filter(|app| !ids.contains(&app.id))
                .cloned()
                .collect(),
            None => Vec::new(),
        },
        _ => apps.to_vec(),
    }
}

/// Distinct ids in first-seen order, matching `_all.Select(...).Distinct(StringComparer.Ordinal)`.
#[must_use]
pub fn baseline_ids(apps: &[StartupApp]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for app in apps {
        if !ids.contains(&app.id) {
            ids.push(app.id.clone());
        }
    }
    ids
}

/// Page header line built by `StartupPageViewModel.UpdateHeader`.
#[must_use]
pub fn header_text(enabled_count: usize, last_boot_text: &str) -> String {
    format!("{enabled_count} apps start with Windows · {last_boot_text}")
}

/// Status text after a successful toggle, matching `StartupManager` result text.
#[must_use]
pub fn toggle_message(name: &str, enabled: bool) -> String {
    let verb = if enabled { "start" } else { "not start" };
    format!("{name} will {verb} with Windows.")
}

/// Inline undo label, matching `UndoText`.
#[must_use]
pub fn undo_text(name: &str) -> String {
    format!("Undo: {name}")
}

/// Status text after a successful undo.
#[must_use]
pub fn undo_done_status(name: &str) -> String {
    format!("Undid the change to {name}.")
}

/// Status text after setting a new baseline.
#[must_use]
pub const fn baseline_status() -> &'static str {
    "New baseline set. Entries added after this point are marked New."
}

/// Error status when the startup list cannot be read.
#[must_use]
pub fn refresh_error(message: &str) -> String {
    format!("Could not read startup apps: {message}")
}

/// Interprets the first byte of a `StartupApproved` blob: byte 0 even (or no blob) means enabled,
/// odd means disabled, matching `StartupManager.IsRegistryEntryEnabled`.
#[must_use]
pub fn approved_enabled(first_byte: Option<u8>) -> bool {
    first_byte.is_none_or(|byte| byte & 1 == 0)
}

/// Parses a Startup-folder file name into `(display name, is_enabled)`.
///
/// Non-shortcut files return `None`, matching `StartupManager.AddStartupFolderEntries`: only `.lnk`
/// and `.lnk.disabled` files are entries; the display name drops `.lnk.disabled` first, then
/// `.lnk`, case-insensitively.
#[must_use]
pub fn folder_entry_name(file_name: &str) -> Option<(String, bool)> {
    let disabled = ends_with_ignore_ascii_case(file_name, ".disabled");
    let shortcut = ends_with_ignore_ascii_case(file_name, ".lnk")
        || ends_with_ignore_ascii_case(file_name, ".lnk.disabled");
    if !shortcut {
        return None;
    }
    let mut name = file_name.to_owned();
    for suffix in [".lnk.disabled", ".lnk"] {
        if ends_with_ignore_ascii_case(&name, suffix) {
            let keep = name.len() - suffix.len();
            name.truncate(keep);
        }
    }
    Some((name, !disabled))
}

fn ends_with_ignore_ascii_case(text: &str, suffix: &str) -> bool {
    text.len() >= suffix.len()
        && text.as_bytes()[text.len() - suffix.len()..].eq_ignore_ascii_case(suffix.as_bytes())
}
