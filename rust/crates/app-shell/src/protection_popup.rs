// SPDX-License-Identifier: GPL-3.0-or-later
//! Protection popup scan commands (card V10-R3-06): visible window scan, allow list and 30-day
//! sighting history.

use std::collections::{BTreeMap, HashMap};

use fpm_system::{
    POPUP_CLEAR_STATUS, POPUP_CLEAR_SUMMARY, group_popup_sources, history_count,
    popup_revoke_status, popup_scan_summary, popup_toggle_status, record_sightings, sorted_allowed,
};

use crate::protection::{
    ProtectionState, load_allowed, load_history, now_unix, payload, save_allowed, save_history,
};
use crate::protection_win;

/// Scans visible popup windows, records sighting counts and returns sorted app sources.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn protection_popup_scan(state: &ProtectionState) -> Result<String, String> {
    let mut session = state.lock()?;
    let allowed = load_allowed();
    let mut history = load_history();
    match protection_win::popup_windows() {
        Ok(windows) => {
            let mut names: Vec<String> = Vec::new();
            for window in &windows {
                let name = window.process_name.trim();
                if !name.is_empty()
                    && !fpm_system::is_ignored_popup_process(name)
                    && !names
                        .iter()
                        .any(|existing: &String| existing.eq_ignore_ascii_case(name))
                {
                    names.push(name.to_owned());
                }
            }
            let counts = record_sightings(&mut history, &names, now_unix());
            save_history(&history);
            let mut seen: HashMap<String, u32> = HashMap::new();
            for name in &names {
                let count = counts.get(&name.to_ascii_lowercase()).copied().unwrap_or(0);
                seen.insert(
                    name.to_ascii_lowercase(),
                    count.max(history_count(&history, name)),
                );
            }
            let own_pid = std::process::id();
            let sources = group_popup_sources(&windows, own_pid, &allowed, &seen);
            session.allowed = sorted_allowed(&allowed);
            session.popup_summary = popup_scan_summary(sources.len());
            session.has_popup_results = true;
            session.popup_sources = sources;
        }
        Err(error) => {
            session.popup_summary = format!("Popup scan failed: {error}");
            session.has_popup_results = false;
            session.popup_sources.clear();
        }
    }
    Ok(payload(&mut session))
}

/// Allows or revokes an app in the popup allow list (`request` is `{process, allowed}`).
///
/// # Errors
///
/// Returns a message for invalid request JSON, a lock failure or a save failure.
pub fn protection_popup_allow(state: &ProtectionState, request: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(request)
        .map_err(|error| format!("Invalid popup allow request: {error}"))?;
    let process = request
        .get("process")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    if process.trim().is_empty() {
        return Err("Choose an app to allow or revoke.".to_owned());
    }
    let allowed = request
        .get("allowed")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let mut session = state.lock()?;
    let mut names = load_allowed();
    if allowed {
        if !names.iter().any(|name| name.eq_ignore_ascii_case(process)) {
            names.push(process.to_owned());
        }
    } else {
        names.retain(|name| !name.eq_ignore_ascii_case(process));
    }
    let names = sorted_allowed(&names);
    save_allowed(&names)?;
    for source in &mut session.popup_sources {
        if source.process_name.eq_ignore_ascii_case(process) {
            source.is_allowed = allowed;
        }
    }
    session.allowed = names;
    session.status_message = popup_toggle_status(process, allowed);
    if session.has_popup_results {
        session.popup_summary = popup_scan_summary(session.popup_sources.len());
    }
    Ok(payload(&mut session))
}

/// Revokes an app from the popup allow list (`request` is `{process}`).
///
/// # Errors
///
/// Returns a message for invalid request JSON, a lock failure or a save failure.
pub fn protection_popup_revoke(state: &ProtectionState, request: &str) -> Result<String, String> {
    let request: serde_json::Value = serde_json::from_str(request)
        .map_err(|error| format!("Invalid popup revoke request: {error}"))?;
    let process = request
        .get("process")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    if process.trim().is_empty() {
        return Err("Choose an app to revoke.".to_owned());
    }
    let mut names = load_allowed();
    names.retain(|name| !name.eq_ignore_ascii_case(process));
    let names = sorted_allowed(&names);
    save_allowed(&names)?;
    let mut session = state.lock()?;
    for source in &mut session.popup_sources {
        if source.process_name.eq_ignore_ascii_case(process) {
            source.is_allowed = false;
        }
    }
    session.allowed = names;
    session.popup_summary = popup_revoke_status(process);
    Ok(payload(&mut session))
}

/// Clears the local 30-day popup sighting history.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn protection_popup_clear_history(state: &ProtectionState) -> Result<String, String> {
    let mut session = state.lock()?;
    save_history(&BTreeMap::new());
    session.popup_sources.clear();
    session.has_popup_results = false;
    POPUP_CLEAR_SUMMARY.clone_into(&mut session.popup_summary);
    POPUP_CLEAR_STATUS.clone_into(&mut session.status_message);
    Ok(payload(&mut session))
}
