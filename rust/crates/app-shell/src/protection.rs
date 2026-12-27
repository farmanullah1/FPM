// SPDX-License-Identifier: GPL-3.0-or-later
//! Protection page shell state and commands (card V10-R3-06): status banner, Defender quick
//! scan, Windows Update, pop-up scan/allow list, hosts block state, DNS flush, speed endpoint and
//! the Windows Settings actions. Hosts apply/remove is validated and reports that the elevated
//! helper is not built yet; network diagnostics and the speed test report Unavailable under L26.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use fpm_system::{
    DefenderStatus, HostsFileState, NETWORK_DIAGNOSTICS_UNAVAILABLE, POPUP_INITIAL_SUMMARY,
    ProtectionBanner, QUICK_SCAN_CANCELLING, QUICK_SCAN_STARTING, UpdateStatus, checked_status,
    hosts_state_detail, protection_banner, push_quick_scan_history, quick_scan_elapsed,
    quick_scan_history_line, sorted_allowed,
};

use crate::protection_win;

#[derive(Default)]
pub(crate) struct Session {
    pub(crate) loaded: bool,
    pub(crate) banner: Option<ProtectionBanner>,
    pub(crate) defender: Option<DefenderStatus>,
    pub(crate) update: Option<UpdateStatus>,
    pub(crate) defender_detail: String,
    pub(crate) update_detail: String,
    pub(crate) browser_name: String,
    pub(crate) status_message: String,
    pub(crate) quick_status: String,
    pub(crate) quick_running: bool,
    pub(crate) quick_started: Option<Instant>,
    pub(crate) quick_elapsed: String,
    pub(crate) quick_history: Vec<String>,
    pub(crate) popup_summary: String,
    pub(crate) popup_sources: Vec<fpm_system::PopupSourceInfo>,
    pub(crate) allowed: Vec<String>,
    pub(crate) has_popup_results: bool,
    pub(crate) hosts_state: Option<HostsFileState>,
    pub(crate) hosts_input: String,
    pub(crate) hosts_status: String,
    pub(crate) network_summary: String,
    pub(crate) speed_endpoint: String,
    pub(crate) speed_result: String,
}

/// Shell state shared by the Protection commands.
#[derive(Default)]
pub struct ProtectionState {
    inner: Mutex<Session>,
}

impl ProtectionState {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The protection state is unavailable. Restart the app.".to_owned())
    }
}

pub(crate) fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_secs()).ok())
        .unwrap_or(0)
}

pub(crate) fn local_hour_minute() -> String {
    #[cfg(windows)]
    {
        fpm_win::local_timestamp(SystemTime::now())
            .ok()
            .and_then(|stamp| fpm_system::local_minute_of_timestamp(&stamp))
            .and_then(|minute| minute.split_once(' ').map(|(_, time)| time.to_owned()))
            .unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        String::new()
    }
}

fn allow_path() -> PathBuf {
    crate::shell::data_dir().join("popup-allow.json")
}

fn history_path() -> PathBuf {
    crate::shell::data_dir().join("popup-history.json")
}

pub(crate) fn load_allowed() -> Vec<String> {
    std::fs::read_to_string(allow_path())
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .map_or_else(Vec::new, |names| sorted_allowed(&names))
}

pub(crate) fn save_allowed(names: &[String]) -> Result<(), String> {
    let path = allow_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string(&sorted_allowed(names)).map_err(|error| error.to_string())?;
    std::fs::write(path, text).map_err(|error| error.to_string())
}

pub(crate) fn load_history() -> BTreeMap<String, Vec<i64>> {
    std::fs::read_to_string(history_path())
        .ok()
        .and_then(|text| serde_json::from_str::<BTreeMap<String, Vec<i64>>>(&text).ok())
        .unwrap_or_default()
}

pub(crate) fn save_history(history: &BTreeMap<String, Vec<i64>>) {
    let path = history_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string(history) {
        let _ = std::fs::write(path, text);
    }
}

pub(crate) fn load_speed_endpoint() -> String {
    crate::shell::settings_store()
        .load()
        .settings
        .speed_test_endpoint
}

pub(crate) fn save_speed_endpoint(endpoint: &str) {
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    endpoint.clone_into(&mut settings.speed_test_endpoint);
    let _ = store.save(&settings);
}

pub(crate) fn payload(session: &mut Session) -> String {
    if session.speed_endpoint.is_empty() {
        session.speed_endpoint = load_speed_endpoint();
    }
    if session.quick_status.is_empty() {
        "No quick scan has been requested.".clone_into(&mut session.quick_status);
    }
    if session.speed_result.is_empty() {
        "Not run yet. The test downloads from the endpoint above."
            .clone_into(&mut session.speed_result);
    }
    if session.defender_detail.is_empty() {
        "Checking...".clone_into(&mut session.defender_detail);
    }
    if session.update_detail.is_empty() {
        "Checking...".clone_into(&mut session.update_detail);
    }
    let elapsed = session
        .quick_started
        .map_or(0, |started| started.elapsed().as_secs());
    if session.quick_running {
        session.quick_elapsed = quick_scan_elapsed(elapsed);
    }
    let banner = session.banner.as_ref();
    let speed_unavailable = session.speed_result.contains("Unavailable");
    serde_json::json!({
        "loaded": session.loaded,
        "banner": banner.map(|banner| serde_json::json!({
            "healthy": banner.healthy,
            "title": banner.title,
            "detail": banner.detail,
            "actionText": banner.action_text,
        })),
        "defenderDetail": session.defender_detail,
        "updateDetail": session.update_detail,
        "browserName": if session.browser_name.trim().is_empty() {
            "Not detected".to_owned()
        } else {
            session.browser_name.clone()
        },
        "statusMessage": session.status_message,
        "quickScan": {
            "running": session.quick_running,
            "status": session.quick_status,
            "elapsed": session.quick_elapsed,
            "history": session.quick_history,
            "startLabel": "Start quick scan",
            "cancelLabel": "Cancel scan",
        },
        "popups": {
            "summary": session.popup_summary,
            "hasResults": session.has_popup_results,
            "sources": session.popup_sources.iter().map(|source| serde_json::json!({
                "processName": source.process_name,
                "windowTitle": source.window_title,
                "processId": source.process_id,
                "windowCount": source.window_count,
                "isAllowed": source.is_allowed,
                "seenCount": source.seen_count,
                "seenLabel": source.seen_label(),
                "allowLabel": source.allow_button_label(),
            })).collect::<Vec<_>>(),
            "allowed": session.allowed,
            "hasAllowed": !session.allowed.is_empty(),
        },
        "hosts": {
            "path": protection_win::hosts_path(),
            "input": session.hosts_input,
            "status": if session.hosts_status.is_empty() {
                session.hosts_state.as_ref().map_or_else(
                    || "The hosts block service is not available.".to_owned(),
                    |state| hosts_state_detail(state.clone()),
                )
            } else {
                session.hosts_status.clone()
            },
        },
        "network": {
            "summary": session.network_summary,
            "diagnosticsUnavailable": NETWORK_DIAGNOSTICS_UNAVAILABLE,
        },
        "speed": {
            "endpoint": session.speed_endpoint,
            "result": session.speed_result,
            "unavailable": speed_unavailable || session.speed_result.is_empty(),
        },
        "actions": {
            "taskbarUnavailable": false,
            "speedUnavailable": true,
        }
    })
    .to_string()
}

/// Returns the Protection page payload without reading live Windows state.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn protection_state(state: &ProtectionState) -> Result<String, String> {
    let mut session = state.lock()?;
    if session.hosts_state.is_none() {
        session.hosts_state = Some(protection_win::read_hosts());
    }
    if session.popup_summary.is_empty() {
        POPUP_INITIAL_SUMMARY.clone_into(&mut session.popup_summary);
    }
    if session.allowed.is_empty() {
        session.allowed = load_allowed();
    }
    if session.status_message.is_empty() {
        "Not checked yet.".clone_into(&mut session.status_message);
    }
    if session.network_summary.is_empty() {
        NETWORK_DIAGNOSTICS_UNAVAILABLE.clone_into(&mut session.network_summary);
    }
    Ok(payload(&mut session))
}

/// Reads Defender, Windows Update, hosts and default browser state and updates the banner.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn protection_refresh(state: &ProtectionState) -> Result<String, String> {
    let defender = protection_win::read_defender();
    let update = protection_win::read_update();
    let hosts = protection_win::read_hosts();
    let browser = protection_win::read_browser_name();
    let banner = protection_banner(&defender, &update);
    let mut session = state.lock()?;
    session.loaded = true;
    session.defender_detail = defender.detail();
    session.update_detail.clone_from(&update.status_text);
    session.browser_name = if browser.trim().is_empty() {
        "Not detected".to_owned()
    } else {
        browser
    };
    session.banner = Some(banner);
    session.defender = Some(defender);
    session.update = Some(update);
    session.hosts_state = Some(hosts);
    session.hosts_status.clear();
    session.status_message = checked_status(&local_hour_minute());
    session.allowed = load_allowed();
    if session.popup_summary.is_empty() {
        POPUP_INITIAL_SUMMARY.clone_into(&mut session.popup_summary);
    }
    Ok(payload(&mut session))
}

fn quick_scan_start(session: &mut Session) {
    session.quick_running = true;
    QUICK_SCAN_STARTING.clone_into(&mut session.quick_status);
    session.quick_elapsed = quick_scan_elapsed(0);
    session.status_message = session.quick_status.clone();
    session.quick_started = Some(Instant::now());
    let message = protection_win::start_quick_scan();
    session.quick_status.clone_from(&message);
    session.status_message.clone_from(&message);
    push_quick_scan_history(
        &mut session.quick_history,
        quick_scan_history_line(&local_hour_minute(), &message),
    );
    session.quick_elapsed = quick_scan_elapsed(
        session
            .quick_started
            .map_or(0, |started| started.elapsed().as_secs()),
    );
    session.quick_running = false;
}

fn quick_scan_cancel(session: &mut Session) {
    QUICK_SCAN_CANCELLING.clone_into(&mut session.quick_status);
    match protection_win::cancel_quick_scan() {
        Ok(message) => {
            session.quick_status.clone_from(&message);
            session.status_message.clone_from(&message);
            push_quick_scan_history(
                &mut session.quick_history,
                quick_scan_history_line(&local_hour_minute(), &message),
            );
        }
        Err(error) => {
            session.quick_status.clone_from(&error);
            session.status_message.clone_from(&error);
            push_quick_scan_history(
                &mut session.quick_history,
                quick_scan_history_line(&local_hour_minute(), &error),
            );
        }
    }
    session.quick_running = false;
}

/// Starts or cancels the Defender quick scan (`request` is `{action: "start"|"cancel"}`).
///
/// # Errors
///
/// Returns a message for invalid request JSON or a lock failure.
pub fn protection_quick_scan(state: &ProtectionState, request: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(request)
        .map_err(|error| format!("Invalid quick scan request: {error}"))?;
    let action = request
        .get("action")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let mut session = state.lock()?;
    match action {
        "start" => quick_scan_start(&mut session),
        "cancel" => quick_scan_cancel(&mut session),
        other => return Err(format!("Unknown quick scan action: {other}")),
    }
    Ok(payload(&mut session))
}
