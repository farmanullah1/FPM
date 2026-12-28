// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(clippy::assigning_clones)]
//! Leftover scan, selection and registry backup commands (card V10-R3-10).

use serde_json::{Value, json};

use crate::apps::payload;
use crate::apps_data;
use crate::apps_scan;
use crate::apps_state::{AppsState, Leftovers, now_seconds, parse_request};

pub(crate) fn leftovers_json(leftovers: &Leftovers) -> Value {
    let items: Vec<Value> = leftovers
        .result
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            json!({
                "name": item.name,
                "targetPath": item.target_path,
                "kindText": item.kind_text(),
                "formattedSize": item.formatted_size,
                "isSafeToRemove": item.is_safe_to_remove,
                "safetyReason": item.safety_reason,
                "isSelected": leftovers.selected.get(index).copied().unwrap_or(false),
            })
        })
        .collect();
    let summary = if leftovers.result.found_any {
        fpm_system::found_summary(
            &leftovers.result.app_name,
            leftovers.result.items.len(),
            leftovers.result.total_bytes,
            leftovers.result.reg_key_count,
        )
    } else {
        fpm_system::none_summary(&leftovers.result.app_name)
    };
    json!({
        "target": leftovers.target,
        "summary": summary,
        "hasItems": leftovers.result.found_any,
        "items": items,
    })
}

/// Scans leftovers for an app name (`request` is JSON `{name, publisher?}`). Read-only.
///
/// # Errors
///
/// Returns a message for invalid JSON or when the state lock fails.
pub fn leftovers_scan(state: &AppsState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned();
    let publisher = value
        .get("publisher")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let mut session = state.lock()?;
    if name.is_empty() {
        session.status = fpm_system::EMPTY_NAME.to_owned();
        return payload(&session);
    }
    let result = apps_scan::scan_leftovers(&name, publisher.as_deref());
    let selected = result.items.iter().map(|item| item.is_selected).collect();
    session.leftovers = Some(Leftovers {
        target: name,
        result,
        selected,
    });
    session.status = String::new();
    payload(&session)
}

/// Toggles one leftover row selection (`request` is JSON `{index}`).
///
/// # Errors
///
/// Returns a message for invalid JSON or when the state lock fails.
pub fn leftovers_toggle(state: &AppsState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let index = value
        .get("index")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok());
    let mut session = state.lock()?;
    if let Some(index) = index
        && let Some(leftovers) = session.leftovers.as_mut()
        && let Some(item) = leftovers.result.items.get(index)
    {
        let safe = item.is_safe_to_remove;
        if let Some(slot) = leftovers.selected.get_mut(index) {
            *slot = !*slot && safe;
        }
    }
    payload(&session)
}

/// Writes a `.reg` backup of the leftover registry keys with typed `reg.exe` arguments.
///
/// # Errors
///
/// Returns a message when the backup fails or the state lock fails.
pub fn leftovers_export(state: &AppsState) -> Result<String, String> {
    let mut session = state.lock()?;
    let keys: Vec<String> = session
        .leftovers
        .as_ref()
        .map_or_else(Vec::new, |leftovers| {
            leftovers
                .result
                .items
                .iter()
                .filter(|item| item.kind == fpm_system::AppLeftoverKind::RegistryKey)
                .map(|item| item.target_path.clone())
                .collect()
        });
    if keys.is_empty() {
        session.status = fpm_system::NO_REGISTRY_REMNANTS.to_owned();
        return payload(&session);
    }
    let directory = crate::shell::data_dir().join("Backups");
    let stamp = format!("reg_leftovers_{}", now_seconds());
    match apps_data::export_reg_backup(&keys, &stamp, &directory) {
        Ok(message) | Err(message) => session.status = message,
    }
    payload(&session)
}
