// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(clippy::assigning_clones)]
//! App updates page commands (card V10-R3-10).

use fpm_system::{UPDATES_CONFIRM_TITLE, UPDATES_INITIAL_SUMMARY};
use serde_json::{Value, json};

use crate::apps_data;
use crate::apps_state::{AppsState, Session, parse_request};

fn updates_payload(session: &Session) -> String {
    let rows = session.updates.as_ref().map(|result| {
        result
            .updates
            .iter()
            .map(|update| {
                json!({
                    "name": update.name,
                    "id": update.id,
                    "installedVersion": update.installed_version,
                    "availableVersion": update.available_version,
                    "source": update.source,
                    "isSelected": session.update_selected.iter().any(|id| id == &update.id),
                })
            })
            .collect::<Vec<_>>()
    });
    let selected = session
        .update_selected
        .iter()
        .filter(|id| {
            session
                .updates
                .as_ref()
                .is_some_and(|result| result.updates.iter().any(|update| &update.id == *id))
        })
        .count();
    let unavailable = session
        .updates
        .as_ref()
        .is_some_and(|result| !result.is_available);
    let summary = match &session.updates {
        None => UPDATES_INITIAL_SUMMARY.to_owned(),
        Some(result) if result.is_available => result.message.clone(),
        Some(_) => fpm_system::UNAVAILABLE_SUMMARY.to_owned(),
    };
    let unavailable_message = session.updates.as_ref().map_or_else(String::new, |result| {
        if result.is_available {
            String::new()
        } else {
            result.message.clone()
        }
    });
    let pending = session.update_submitted.then(|| {
        json!({
            "kind": "update",
            "title": UPDATES_CONFIRM_TITLE,
            "body": fpm_system::updates_confirm_body(selected),
        })
    });
    json!({
        "summary": summary,
        "isUnavailable": unavailable,
        "unavailableMessage": unavailable_message,
        "rows": rows,
        "selectedCount": selected,
        "selectionSummary": fpm_system::updates_selection_summary(selected),
        "pending": pending,
        "statusMessage": session.status,
    })
    .to_string()
}

/// Returns the App updates payload, scanning once on first use.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn updates_state(state: &AppsState) -> Result<String, String> {
    let needs_scan = state.lock()?.updates.is_none();
    if needs_scan {
        return updates_scan(state);
    }
    let session = state.lock()?;
    Ok(updates_payload(&session))
}

/// Asks winget for upgradable packages (read-only).
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn updates_scan(state: &AppsState) -> Result<String, String> {
    let result = apps_data::read_winget_updates();
    let mut session = state.lock()?;
    session.update_submitted = false;
    session.update_selected.clear();
    session.updates = Some(result);
    session.status = String::new();
    Ok(updates_payload(&session))
}

/// Toggles one package selection (`request` is JSON `{id, selected}`).
///
/// # Errors
///
/// Returns a message for invalid JSON or when the state lock fails.
pub fn updates_toggle(state: &AppsState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let id = value.get("id").and_then(Value::as_str).unwrap_or("");
    let selected = value
        .get("selected")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut session = state.lock()?;
    let known = session
        .updates
        .as_ref()
        .is_some_and(|result| result.updates.iter().any(|update| update.id == id));
    session.update_selected.retain(|existing| existing != id);
    if selected && known {
        session.update_selected.push(id.to_owned());
    }
    Ok(updates_payload(&session))
}

/// Shows the confirmation bar before any winget upgrade runs.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn updates_request(state: &AppsState) -> Result<String, String> {
    let mut session = state.lock()?;
    let selected = session.update_selected.len();
    if selected == 0 {
        return Ok(updates_payload(&session));
    }
    session.update_submitted = true;
    Ok(updates_payload(&session))
}

/// Runs winget for each confirmed package with its exact id, then rescans.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn updates_confirm(state: &AppsState) -> Result<String, String> {
    let selected: Vec<fpm_system::AppUpdateInfo> = {
        let mut session = state.lock()?;
        if !session.update_submitted {
            return Ok(updates_payload(&session));
        }
        session.update_submitted = false;
        let ids = session.update_selected.clone();
        session.updates.as_ref().map_or_else(Vec::new, |result| {
            result
                .updates
                .iter()
                .filter(|update| ids.iter().any(|id| id == &update.id))
                .cloned()
                .collect()
        })
    };
    let mut succeeded = 0_usize;
    let mut failures: Vec<String> = Vec::new();
    for update in &selected {
        {
            let mut session = state.lock()?;
            session.status = fpm_system::updating_status(&update.name);
        }
        match apps_data::upgrade_package(update) {
            Ok(_) => succeeded += 1,
            Err(message) => failures.push(format!("{}: {message}", update.name)),
        }
    }
    let result = apps_data::read_winget_updates();
    let mut session = state.lock()?;
    session.status = fpm_system::finished_status(succeeded, &failures);
    session.update_selected.clear();
    session.updates = Some(result);
    Ok(updates_payload(&session))
}

/// Clears any pending update confirmation.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn updates_cancel(state: &AppsState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.update_submitted = false;
    Ok(updates_payload(&session))
}
