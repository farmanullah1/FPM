// SPDX-License-Identifier: GPL-3.0-or-later
//! Card V10-R3-06: Protection page pure logic ported from `ProtectionViewModel`,
//! `HostsBlockService`, `DefenderStatusService`, `WindowsUpdateStatusService`,
//! `NetworkSpeedTestService` and `DefaultBrowserService`.
//!
//! The C# build is the oracle (L31); behaviour is checked by `protection.json` and
//! `protection-popups.json` in `contracts/golden/fpm-system/`.

use serde::{Deserialize, Serialize};

/// Defender signature/status snapshot shown by the Protection page.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefenderStatus {
    /// Real-time protection is on.
    pub real_time_enabled: bool,
    /// Antivirus protection is on.
    pub antivirus_enabled: bool,
    /// Definition/signature version or state label.
    pub signature_version: String,
    /// Oracle status sentence.
    pub status_text: String,
}

impl DefenderStatus {
    /// Build a status from the Defender provider fields.
    #[must_use]
    pub fn from_provider(antivirus: bool, realtime: bool, signature_version: &str) -> Self {
        Self {
            real_time_enabled: realtime,
            antivirus_enabled: antivirus,
            signature_version: signature_version.to_owned(),
            status_text: describe_defender(antivirus, realtime).to_owned(),
        }
    }

    /// Build a status from a `SecurityCenter2` `AntiVirusProduct` row (fallback probe).
    #[must_use]
    pub fn from_security_center(name: &str, product_state: u32) -> Self {
        let definition_state = product_state & 0xFF;
        let scanner_state = (product_state >> 8) & 0xFF;
        let realtime = scanner_state == 0x10 || scanner_state == 0x11;
        let signature = if definition_state == 0 {
            "Up to date"
        } else {
            "Outdated"
        };
        let status_text = if realtime {
            format!("{name} is protecting this PC.")
        } else {
            format!("{name} is installed but protection is turned off.")
        };
        Self {
            real_time_enabled: realtime,
            antivirus_enabled: realtime,
            signature_version: signature.to_owned(),
            status_text,
        }
    }

    /// Status when neither Defender nor `SecurityCenter2` could be read.
    #[must_use]
    pub fn unavailable() -> Self {
        Self {
            status_text: DEFENDER_UNAVAILABLE.into(),
            ..Self::default()
        }
    }

    /// True when real-time protection and antivirus protection are on.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.real_time_enabled && self.antivirus_enabled
    }

    /// Text shown in the Defender detail line: status plus definitions when present.
    #[must_use]
    pub fn detail(&self) -> String {
        if self.signature_version.trim().is_empty() {
            self.status_text.clone()
        } else {
            format!(
                "{}\r\nDefinitions: {}",
                self.status_text, self.signature_version
            )
        }
    }
}

pub use crate::protection_actions::{
    DNS_FLUSH_OK, DNS_FLUSHING, HOSTS_APPLY_UNAVAILABLE, HostsFileState, MAX_HOSTS_DOMAINS,
    NETWORK_DIAGNOSTICS_UNAVAILABLE, QUICK_SCAN_CANCELLED, QUICK_SCAN_CANCELLING,
    QUICK_SCAN_DISPATCHED, QUICK_SCAN_HISTORY_LIMIT, QUICK_SCAN_STARTED, QUICK_SCAN_STARTING,
    SPEED_TEST_UNAVAILABLE, dns_flush_failed, extract_command_executable, friendly_browser_name,
    hosts_state_detail, parse_hosts_domains, push_quick_scan_history, quick_scan_elapsed,
    quick_scan_error, quick_scan_history_line, validate_speed_endpoint,
};

/// Text when Defender status is not available.
pub const DEFENDER_UNAVAILABLE: &str =
    "Defender status is not available. Another antivirus may be managing protection.";

/// Defender provider status text (`DefenderStatusService.Describe`).
#[must_use]
pub fn describe_defender(antivirus: bool, realtime: bool) -> &'static str {
    if !antivirus {
        "Antivirus protection is turned off."
    } else if !realtime {
        "Real-time protection is turned off."
    } else {
        "Real-time protection is on and definitions are current."
    }
}

/// Windows Update status snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateStatus {
    /// The `wuauserv` service is running.
    pub update_service_running: bool,
    /// A restart is pending for updates.
    pub pending_reboot: bool,
    /// Oracle status sentence.
    pub status_text: String,
}

impl UpdateStatus {
    /// Build update status and choose the oracle status text.
    #[must_use]
    pub fn new(update_service_running: bool, pending_reboot: bool) -> Self {
        Self {
            update_service_running,
            pending_reboot,
            status_text: update_status_text(update_service_running, pending_reboot).to_owned(),
        }
    }

    /// True when no update action is needed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.update_service_running && !self.pending_reboot
    }
}

/// Text shown for Windows Update state.
#[must_use]
pub fn update_status_text(service_running: bool, pending_reboot: bool) -> &'static str {
    if pending_reboot {
        "A restart is required to finish installing updates."
    } else if service_running {
        "Windows Update is running normally."
    } else {
        "The Windows Update service (wuauserv) is stopped."
    }
}

/// Hero banner state (`ProtectionViewModel.RefreshAsync`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectionBanner {
    /// Both Defender and Windows Update are healthy.
    pub healthy: bool,
    /// Banner title.
    pub title: String,
    /// Banner detail line.
    pub detail: String,
    /// Banner action button label.
    pub action_text: String,
    /// The banner action should open Defender settings.
    pub fix_defender: bool,
}

/// Compute the hero banner from the Defender and update states.
#[must_use]
pub fn protection_banner(defender: &DefenderStatus, update: &UpdateStatus) -> ProtectionBanner {
    let defender_ok = defender.is_ok();
    let update_ok = update.is_ok();
    let healthy = defender_ok && update_ok;
    let defender_part = if defender_ok {
        "Defender real-time protection on"
    } else {
        "Defender real-time protection off"
    };
    let update_part = if update_ok {
        "Windows Update healthy"
    } else if update.pending_reboot {
        "Windows Update restart pending"
    } else {
        "Windows Update service stopped"
    };
    ProtectionBanner {
        healthy,
        title: if healthy {
            "Your PC is protected".into()
        } else {
            "1 item needs attention".into()
        },
        detail: format!("{defender_part} · {update_part}"),
        action_text: if defender_ok {
            "Fix Windows Update".into()
        } else {
            "Fix real-time protection".into()
        },
        fix_defender: !defender_ok,
    }
}

/// Status message after a refresh.
#[must_use]
pub fn checked_status(hour_minute: &str) -> String {
    format!("Checked at {hour_minute}.")
}
