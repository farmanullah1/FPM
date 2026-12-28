// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(clippy::assigning_clones)]
//! Apps hub payload (card V10-R3-10).

use fpm_system::{HUB_ROWS, HUB_SUBTITLE, hub_apps, running_summary};
use serde_json::{Value, json};

/// Apps hub payload: running-app count and hub rows.
///
/// # Errors
///
/// Returns a message when the state lock or the process snapshot fails.
pub fn apps_hub_state() -> Result<String, String> {
    let processes = fpm_win::process_snapshot().map_err(|error| error.to_string())?;
    let rows: Vec<fpm_system::ProcessInfo> = processes
        .into_iter()
        .map(|entry| {
            fpm_system::ProcessInfo::new(
                entry.process_id,
                entry.name,
                0.0,
                i64::try_from(entry.memory_bytes).unwrap_or(0),
                entry.session_id == 0,
                entry.has_main_window,
            )
        })
        .collect();
    let apps = hub_apps(&rows);
    let hub: Vec<Value> = HUB_ROWS
        .iter()
        .map(|row| {
            json!({
                "id": row.id,
                "title": row.title,
                "description": row.description,
                "target": row.target,
            })
        })
        .collect();
    Ok(json!({
        "subtitle": HUB_SUBTITLE,
        "runningCount": apps.len(),
        "summary": running_summary(apps.len()),
        "rows": hub,
        "storeUri": fpm_system::STORE_URI,
    })
    .to_string())
}
