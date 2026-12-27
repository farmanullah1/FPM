// SPDX-License-Identifier: GPL-3.0-or-later
//! Troubleshoot pure logic, ported from `TroubleshootCatalog` and
//! `TroubleshootCommandValidator`.

use serde::{Deserialize, Serialize};

/// Status text when the user cancels a Troubleshoot preview.
pub const TROUBLESHOOT_CANCELLED: &str = "Fix cancelled. Nothing was run.";
/// Initial preview suggestion before a fix is selected.
pub const TROUBLESHOOT_PREVIEW_HINT: &str = "Choose a category, then review one fix.";
/// Prefix while a fix is running.
pub const TROUBLESHOOT_RUNNING_PREFIX: &str = "Running ";
/// Prefix when elevation is declined or helper is missing.
pub const TROUBLESHOOT_SKIPPED_ELEVATION: &str = "SKIPPED_ELEVATION";
/// Prefix for a verified result.
pub const TROUBLESHOOT_VERIFIED_PREFIX: &str = "Verified · ";
/// Prefix for a failed result.
pub const TROUBLESHOOT_FAILED_PREFIX: &str = "Failed · ";

/// Closed Troubleshoot category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TroubleshootCategory {
    /// Network and DNS.
    Internet,
    /// Windows Update.
    WindowsUpdate,
    /// Explorer/taskbar.
    Taskbar,
    /// SFC/DISM.
    SystemFiles,
    /// Windows audio.
    Audio,
    /// Bluetooth.
    Bluetooth,
    /// Printer.
    Printer,
    /// Disk.
    Disk,
    /// FPM maintenance.
    Fpm,
}

impl TroubleshootCategory {
    /// C# oracle category label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Internet => "Internet",
            Self::WindowsUpdate => "Windows Update",
            Self::Taskbar => "Taskbar",
            Self::SystemFiles => "System files",
            Self::Audio => "Audio",
            Self::Bluetooth => "Bluetooth",
            Self::Printer => "Printer",
            Self::Disk => "Disk",
            Self::Fpm => "FPM",
        }
    }

    /// Parse a UI category label.
    #[must_use]
    pub fn parse_label(value: &str) -> Option<Self> {
        [
            Self::Internet,
            Self::WindowsUpdate,
            Self::Taskbar,
            Self::SystemFiles,
            Self::Audio,
            Self::Bluetooth,
            Self::Printer,
            Self::Disk,
            Self::Fpm,
        ]
        .into_iter()
        .find(|category| category.label().eq_ignore_ascii_case(value))
    }
}

/// One typed Troubleshoot fix.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TroubleshootFix {
    /// Stable fix id.
    pub id: String,
    /// Category.
    pub category: TroubleshootCategory,
    /// Title.
    pub title: String,
    /// Explanation.
    pub explanation: String,
    /// Exact preview.
    pub preview: String,
    /// True when elevation is required.
    pub requires_elevation: bool,
}

/// Closed fixed Troubleshoot catalog, matching C# `TroubleshootCatalog.All`.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn catalog() -> Vec<TroubleshootFix> {
    [
        (
            "network-diagnose",
            TroubleshootCategory::Internet,
            "Diagnose network",
            "Tests the active adapter, gateway, DNS and public internet endpoints.",
            "Run read-only network diagnostics. No network settings are changed.",
            false,
        ),
        (
            "network-flush-dns",
            TroubleshootCategory::Internet,
            "Flush DNS",
            "Clears the local DNS resolver cache.",
            "Run ipconfig /flushdns through the existing network diagnostic service.",
            false,
        ),
        (
            "update-restart-services",
            TroubleshootCategory::WindowsUpdate,
            "Restart Windows Update services",
            "Restarts wuauserv and bits only.",
            "Restart the two allow-listed Windows Update services through the elevated helper.",
            true,
        ),
        (
            "taskbar-restart-explorer",
            TroubleshootCategory::Taskbar,
            "Restart Explorer",
            "Restarts the Windows shell to rebuild the taskbar and Start experience.",
            "Run the existing taskbar repair that restarts explorer.exe.",
            false,
        ),
        (
            "sfc-verify",
            TroubleshootCategory::SystemFiles,
            "Check system files",
            "Runs SFC verify-only to report missing or changed protected files.",
            "Run sfc.exe /verifyonly through the elevated helper.",
            true,
        ),
        (
            "sfc-repair",
            TroubleshootCategory::SystemFiles,
            "Repair system files",
            "Runs SFC scan now to repair protected system files.",
            "Run sfc.exe /scannow through the elevated helper.",
            true,
        ),
        (
            "dism-scan",
            TroubleshootCategory::SystemFiles,
            "Scan component store",
            "Checks the Windows component store for corruption.",
            "Run dism.exe /Online /Cleanup-Image /ScanHealth.",
            true,
        ),
        (
            "dism-restore",
            TroubleshootCategory::SystemFiles,
            "Restore component store",
            "Runs DISM RestoreHealth. This can take a long time.",
            "Run dism.exe /Online /Cleanup-Image /RestoreHealth.",
            true,
        ),
        (
            "audio-restart",
            TroubleshootCategory::Audio,
            "Restart audio service",
            "Restarts audiosrv only.",
            "Restart the allow-listed audiosrv service.",
            true,
        ),
        (
            "bluetooth-restart",
            TroubleshootCategory::Bluetooth,
            "Restart Bluetooth service",
            "Restarts bthserv only.",
            "Restart the allow-listed bthserv service.",
            true,
        ),
        (
            "printer-restart",
            TroubleshootCategory::Printer,
            "Restart print spooler",
            "Restarts Spooler only.",
            "Restart the allow-listed spooler service.",
            true,
        ),
        (
            "disk-chkdsk",
            TroubleshootCategory::Disk,
            "Scan system drive",
            "Runs the online read-only CHKDSK scan mode.",
            "Run chkdsk.exe C:\\ /scan. No /f or /r fix is included.",
            true,
        ),
        (
            "fpm-readiness",
            TroubleshootCategory::Fpm,
            "Check FPM readiness",
            "Checks helper, logs, rule packs and storage thresholds.",
            "Run the read-only maintenance readiness check.",
            false,
        ),
    ]
    .into_iter()
    .map(
        |(id, category, title, explanation, preview, elevation)| TroubleshootFix {
            id: id.to_owned(),
            category,
            title: title.to_owned(),
            explanation: explanation.to_owned(),
            preview: preview.to_owned(),
            requires_elevation: elevation,
        },
    )
    .collect()
}

/// Find a fix by id.
#[must_use]
pub fn find_fix(id: &str) -> Option<TroubleshootFix> {
    catalog()
        .into_iter()
        .find(|fix| fix.id.eq_ignore_ascii_case(id))
}

/// Filter fixes for a category.
#[must_use]
pub fn fixes_for(category: TroubleshootCategory) -> Vec<TroubleshootFix> {
    catalog()
        .into_iter()
        .filter(|fix| fix.category == category)
        .collect()
}

/// Validate a typed service name.
#[must_use]
pub fn validate_service(service: &str) -> Option<String> {
    ["audiosrv", "bthserv", "spooler", "wuauserv", "bits"]
        .into_iter()
        .find(|allowed| allowed.eq_ignore_ascii_case(service))
        .map(str::to_lowercase)
}

/// Validate a typed SFC/DISM action or CHKDSK volume.
#[must_use]
pub fn validate_typed_action(command: &str, action: &str, volume: &str) -> bool {
    match command {
        "RunSfc" => matches!(action, "VerifyOnly" | "ScanNow"),
        "RunDism" => matches!(action, "ScanHealth" | "RestoreHealth"),
        "ChkdskScan" => validate_volume(volume).is_some(),
        "RestartService" => validate_service(action).is_some(),
        _ => false,
    }
}

/// Normalized result of `TroubleshootCommandValidator.TryValidate`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidatedCommand {
    /// True when the command and request are allowed.
    pub ok: bool,
    /// Normalized SFC/DISM action.
    pub action: String,
    /// Normalized allow-listed service name.
    pub service: String,
    /// Normalized single-volume path.
    pub volume: String,
}

/// Validate a helper command request like `TroubleshootCommandValidator.TryValidate`.
#[must_use]
pub fn validate_command(
    command: &str,
    action: &str,
    service: &str,
    volume: &str,
) -> ValidatedCommand {
    let mut result = ValidatedCommand::default();
    match command {
        "RunSfc" => {
            if action.eq_ignore_ascii_case("VerifyOnly") {
                result.action = "VerifyOnly".into();
                result.ok = true;
            } else if action.eq_ignore_ascii_case("ScanNow") {
                result.action = "ScanNow".into();
                result.ok = true;
            }
        }
        "RunDism" => {
            if action.eq_ignore_ascii_case("ScanHealth") {
                result.action = "ScanHealth".into();
                result.ok = true;
            } else if action.eq_ignore_ascii_case("RestoreHealth") {
                result.action = "RestoreHealth".into();
                result.ok = true;
            }
        }
        "RestartService" => {
            if let Some(normalized) = validate_service(service) {
                result.service = normalized;
                result.ok = true;
            }
        }
        "ChkdskScan" => {
            if let Some(normalized) = validate_volume(volume) {
                result.volume = normalized;
                result.ok = true;
            }
        }
        _ => {}
    }
    result
}

/// Normalize a single-volume path such as `C:` or `C:\`.
#[must_use]
pub fn validate_volume(volume: &str) -> Option<String> {
    let trimmed = volume.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Some(format!("{}:", bytes[0].to_ascii_uppercase() as char));
    }
    if bytes.len() == 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
        return Some(format!("{}:\\", bytes[0].to_ascii_uppercase() as char));
    }
    None
}
