// SPDX-License-Identifier: GPL-3.0-or-later
//! App updates page logic, ported from C# `AppUpdateModels`, `WingetOutputParser`,
//! `WingetArguments`, `WingetAppUpdateService` and `AppUpdatesViewModel` (card V10-R3-10).

/// One package winget reports as upgradable. Read-only until the user confirms an update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppUpdateInfo {
    /// Package display name.
    pub name: String,
    /// Exact winget package id.
    pub id: String,
    /// Installed version text.
    pub installed_version: String,
    /// Available version text.
    pub available_version: String,
    /// Package source, usually `winget`.
    pub source: String,
}

/// Result of asking winget for upgradable packages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppUpdateScanResult {
    /// False when winget is missing, failed or its output could not be parsed.
    pub is_available: bool,
    /// Summary or reason message.
    pub message: String,
    /// Upgradable packages, empty when unavailable.
    pub updates: Vec<AppUpdateInfo>,
}

impl AppUpdateScanResult {
    /// Available result with the oracle summary text.
    #[must_use]
    pub fn available(updates: Vec<AppUpdateInfo>) -> Self {
        let message = if updates.is_empty() {
            "No upgradable packages were reported by winget.".to_owned()
        } else {
            format!(
                "{} upgradable package(s) reported by winget.",
                updates.len()
            )
        };
        Self {
            is_available: true,
            message,
            updates,
        }
    }

    /// Unavailable result that always carries a reason.
    #[must_use]
    pub fn unavailable(message: &str) -> Self {
        Self {
            is_available: false,
            message: message.to_owned(),
            updates: Vec::new(),
        }
    }
}

/// Typed winget arguments for the read-only upgrade list.
pub const LIST_UPGRADES: [&str; 3] = ["upgrade", "--include-unknown", "--disable-interactivity"];

/// Typed winget arguments that update exactly one package id.
#[must_use]
pub fn upgrade_args(package_id: &str) -> Vec<String> {
    vec![
        "upgrade".to_owned(),
        "--id".to_owned(),
        package_id.to_owned(),
        "--exact".to_owned(),
        "--disable-interactivity".to_owned(),
    ]
}

/// Slice by UTF-16-style character positions, mirroring C# `Substring`.
fn slice(chars: &[char], start: usize, length: usize) -> String {
    if start >= chars.len() {
        return String::new();
    }
    let count = length.min(chars.len() - start);
    chars[start..start + count].iter().collect()
}

fn index_of(chars: &[char], needle: &str) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    if needle.is_empty() || needle.len() > chars.len() {
        return None;
    }
    (0..=chars.len() - needle.len()).find(|&start| chars[start..start + needle.len()] == needle[..])
}

fn is_footer(text: &str) -> bool {
    let first = text.split_whitespace().next().unwrap_or("");
    let numeric = !first.is_empty()
        && first
            .strip_prefix('-')
            .unwrap_or(first)
            .chars()
            .all(|c| c.is_ascii_digit());
    numeric && text.to_lowercase().contains("upgrade")
}

/// Parses the table printed by `winget upgrade`. Column positions come from the header line.
/// Returns `None` when the output is not a reliable upgrade table.
#[must_use]
pub fn parse_upgrade_output(output: Option<&str>) -> Option<Vec<AppUpdateInfo>> {
    let output = output.filter(|text| !text.trim().is_empty())?;
    let normalized = output.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();

    let header_index = lines.iter().position(|line| {
        line.contains("Name")
            && line.contains("Id")
            && line.contains("Version")
            && line.contains("Available")
    })?;
    let header: Vec<char> = lines[header_index].chars().collect();
    let id_index = index_of(&header, "Id")?;
    let version_index = index_of(&header, "Version")?;
    let available_index = index_of(&header, "Available")?;
    if id_index == 0 || version_index <= id_index || available_index <= version_index {
        return None;
    }
    let source_index = index_of(&header, "Source");

    let mut updates = Vec::new();
    let mut saw_row = false;
    for line in &lines[header_index + 1..] {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if saw_row {
                break;
            }
            continue;
        }
        if !saw_row && trimmed.chars().all(|c| c == '-' || c == ' ') {
            continue;
        }
        let lower = trimmed.to_lowercase();
        if lower.starts_with("no installed package")
            || lower.starts_with("no applicable upgrade")
            || is_footer(trimmed)
        {
            break;
        }
        let chars: Vec<char> = line.chars().collect();
        let name = slice(&chars, 0, id_index).trim().to_owned();
        let id = slice(&chars, id_index, version_index - id_index)
            .trim()
            .to_owned();
        let installed = slice(&chars, version_index, available_index - version_index)
            .trim()
            .to_owned();
        let available_length = source_index
            .filter(|&source| source > available_index)
            .map_or(usize::MAX, |source| source - available_index);
        let available = slice(&chars, available_index, available_length)
            .trim()
            .to_owned();
        let source = match source_index {
            Some(source) if source > available_index => {
                slice(&chars, source, usize::MAX).trim().to_owned()
            }
            _ => String::new(),
        };
        if name.is_empty() || id.is_empty() || available.is_empty() {
            return None;
        }
        updates.push(AppUpdateInfo {
            name,
            id,
            installed_version: installed,
            available_version: available,
            source,
        });
        saw_row = true;
    }
    Some(updates)
}

/// Initial summary shown before the first scan.
pub const INITIAL_SUMMARY: &str =
    "Check winget for available app updates. Nothing is updated automatically.";
/// Summary while winget is queried.
pub const ASKING_SUMMARY: &str = "Asking winget for upgradable packages…";
/// Summary when the list could not be read.
pub const UNAVAILABLE_SUMMARY: &str = "Update availability could not be read.";
/// Reason when winget is not installed.
pub const WINGET_NOT_FOUND: &str = "Unavailable — winget not found.";
/// Reason when the output could not be parsed.
pub const UNPARSED_REASON: &str = "Unavailable — winget output could not be parsed.";
/// Reason when the scan threw.
pub const QUERY_FAILED_REASON: &str = "Unavailable — winget could not be queried.";
/// Title of the update confirmation.
pub const CONFIRM_TITLE: &str = "Update selected apps";

/// Reason when winget could not list updates.
#[must_use]
pub fn list_failed_reason(message: &str) -> String {
    format!("Unavailable — winget could not list updates: {message}")
}

/// Selection line under the list.
#[must_use]
pub fn selection_summary(selected: usize) -> String {
    if selected == 0 {
        "Nothing selected".to_owned()
    } else {
        format!("{selected} app(s) selected")
    }
}

/// Body of the confirmation dialog before any winget upgrade runs.
#[must_use]
pub fn confirm_body(count: usize) -> String {
    format!(
        "Run winget for {count} selected app(s)?\n\nEach package is updated individually with \
         its exact winget ID. No other packages are touched, and this page will not update \
         anything automatically."
    )
}

/// Status while one package is updated.
#[must_use]
pub fn updating_status(name: &str) -> String {
    format!("Updating {name} with winget…")
}

/// Final status after the selected packages ran.
#[must_use]
pub fn finished_status(succeeded: usize, failures: &[String]) -> String {
    if failures.is_empty() {
        format!("winget finished {succeeded} selected update(s).")
    } else {
        format!(
            "winget updated {succeeded} app(s); {} failed. {}",
            failures.len(),
            failures.join(" · ")
        )
    }
}

/// Message when one package upgraded.
#[must_use]
pub fn updated_message(name: &str) -> String {
    format!("winget finished updating {name}.")
}

/// Message when one package could not be updated.
#[must_use]
pub fn update_failed_message(name: &str, message: &str) -> String {
    format!("winget could not update {name}: {message}")
}

/// Failure text when the row has no package id.
pub const NO_PACKAGE_ID: &str = "The selected package has no winget ID.";
