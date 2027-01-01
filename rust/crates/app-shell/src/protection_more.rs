// SPDX-License-Identifier: GPL-3.0-or-later
//! Protection hosts, network, speed-test and action commands (card V10-R3-06).

use fpm_system::{
    DNS_FLUSHING, DefenderStatus, NETWORK_DIAGNOSTICS_UNAVAILABLE, SPEED_TEST_UNAVAILABLE,
    parse_hosts_domains, protection_banner, validate_speed_endpoint,
};

use crate::protection::{ProtectionState, payload, protection_refresh, save_speed_endpoint};
use crate::protection_win;

/// Validates hosts input, then applies or removes the block through the elevated helper.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a lock failure.
pub fn protection_hosts_apply(state: &ProtectionState, request: &str) -> Result<String, String> {
    let request: serde_json::Value =
        serde_json::from_str(request).map_err(|error| format!("Invalid hosts request: {error}"))?;
    let input = request
        .get("input")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let mut session = state.lock()?;
    input.clone_into(&mut session.hosts_input);
    match parse_hosts_domains(input) {
        Ok(domains) => {
            let mut helper_request = crate::helper_bridge::request(
                fpm_helper::protocol::HelperCommand::ManageHostsBlock,
            );
            helper_request.domains = domains;
            let message = match crate::helper_bridge::exchange(&helper_request) {
                Ok(response) if response.success => response.message,
                Ok(response) => response.message,
                Err(error) => crate::helper_bridge::error_text(&error),
            };
            message.clone_into(&mut session.hosts_status);
            message.clone_into(&mut session.status_message);
            session.hosts_state = Some(protection_win::read_hosts());
        }
        Err(error) => {
            session.hosts_status.clone_from(&error);
            session.status_message = error;
        }
    }
    Ok(payload(&mut session))
}

/// Removes the FPM hosts block through the elevated helper.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn protection_hosts_remove(state: &ProtectionState) -> Result<String, String> {
    let mut session = state.lock()?;
    let helper_request =
        crate::helper_bridge::request(fpm_helper::protocol::HelperCommand::ManageHostsBlock);
    let message = match crate::helper_bridge::exchange(&helper_request) {
        Ok(response) => response.message,
        Err(error) => crate::helper_bridge::error_text(&error),
    };
    message.clone_into(&mut session.hosts_status);
    message.clone_into(&mut session.status_message);
    session.hosts_state = Some(protection_win::read_hosts());
    Ok(payload(&mut session))
}

/// Reports network diagnostics as Unavailable (L26: no network probe).
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn protection_network_diagnostics(state: &ProtectionState) -> Result<String, String> {
    let mut session = state.lock()?;
    NETWORK_DIAGNOSTICS_UNAVAILABLE.clone_into(&mut session.network_summary);
    NETWORK_DIAGNOSTICS_UNAVAILABLE.clone_into(&mut session.status_message);
    Ok(payload(&mut session))
}

/// Flushes the DNS resolver cache, a local command.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn protection_flush_dns(state: &ProtectionState) -> Result<String, String> {
    let mut session = state.lock()?;
    DNS_FLUSHING.clone_into(&mut session.status_message);
    session.status_message = protection_win::flush_dns().unwrap_or_else(|error| error);
    Ok(payload(&mut session))
}

/// Validates and saves the speed-test endpoint, then reports the speed test as Unavailable (L26).
///
/// # Errors
///
/// Returns a message for invalid request JSON or a lock failure.
pub fn protection_speed_test(state: &ProtectionState, request: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(request)
        .map_err(|error| format!("Invalid speed test request: {error}"))?;
    let endpoint = request
        .get("endpoint")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let mut session = state.lock()?;
    endpoint.clone_into(&mut session.speed_endpoint);
    match validate_speed_endpoint(endpoint) {
        Ok(valid) => {
            save_speed_endpoint(&valid);
            session.speed_endpoint = valid;
            SPEED_TEST_UNAVAILABLE.clone_into(&mut session.speed_result);
            "Speed test failed.".clone_into(&mut session.status_message);
        }
        Err(error) => {
            session.speed_result.clone_from(&error);
            "Speed test failed.".clone_into(&mut session.status_message);
        }
    }
    Ok(payload(&mut session))
}

/// Runs one of the Protection actions: banner fix, Windows Settings pages, check updates or
/// taskbar repair (`request` is `{action}`).
///
/// # Errors
///
/// Returns a message for invalid request JSON, an unknown action or a lock failure.
pub fn protection_action(state: &ProtectionState, request: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(request)
        .map_err(|error| format!("Invalid protection action: {error}"))?;
    let action = request
        .get("action")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let mut session = state.lock()?;
    match action {
        "fix-banner" => {
            let defender_ok = session.defender.as_ref().is_some_and(DefenderStatus::is_ok);
            let healthy = session.banner.as_ref().is_some_and(|banner| banner.healthy);
            if healthy {
                drop(session);
                return protection_refresh(state);
            }
            let (uri, ok_message) = if defender_ok {
                ("ms-settings:windowsupdate", "Opened Windows Update.")
            } else {
                ("ms-settings:windowsdefender", "Opened Windows Security.")
            };
            session.status_message = match protection_win::open_uri(uri) {
                Ok(()) => ok_message.to_owned(),
                Err(error) => error,
            };
        }
        "popup-settings" => {
            session.status_message = match protection_win::open_uri("ms-settings:notifications") {
                Ok(()) => "Opened notification and pop-up settings.".to_owned(),
                Err(error) => error,
            };
        }
        "browser-settings" => {
            session.browser_name = protection_win::read_browser_name();
            session.status_message = match protection_win::open_uri("ms-settings:defaultapps") {
                Ok(()) => "Opened Default apps. Pick your browser there - Windows blocks changing it from other programs.".to_owned(),
                Err(error) => error,
            };
        }
        "restore-apps" => {
            session.status_message = match protection_win::open_uri("ms-settings:defaultapps") {
                Ok(()) => "Opened Default apps settings.".to_owned(),
                Err(error) => error,
            };
        }
        "taskbar-repair" => {
            "Restarting Explorer...".clone_into(&mut session.status_message);
            session.status_message = match protection_win::restart_explorer() {
                Ok(message) => message,
                Err(error) => error,
            };
        }
        "check-updates" => {
            "Reading Windows Update state...".clone_into(&mut session.status_message);
            let update = protection_win::read_update();
            session.update_detail.clone_from(&update.status_text);
            let _ = protection_win::open_uri("ms-settings:windowsupdate");
            session.status_message = if update.pending_reboot {
                "A restart is required to finish installing updates.".to_owned()
            } else if update.update_service_running {
                "Windows Update service is running. Opened Windows Update settings.".to_owned()
            } else {
                "The Windows Update service is stopped.".to_owned()
            };
            let new_banner = session
                .defender
                .as_ref()
                .map(|defender| protection_banner(defender, &update));
            if let Some(banner) = new_banner {
                session.banner = Some(banner);
            }
            session.update = Some(update);
        }
        other => return Err(format!("Unknown protection action: {other}")),
    }
    Ok(payload(&mut session))
}
