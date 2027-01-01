// SPDX-License-Identifier: GPL-3.0-or-later
//! Default-settings drift measurement (restored from C# `DefaultSettingsDriftService`).
//! Rows that Windows controls only route to the supported settings page.

use fpm_system::{changed_rows_text, default_settings_summary, recommendation_text};
use serde_json::{Value, json};

use crate::restore_defaults_baseline as base;

pub use crate::restore_defaults_baseline::{accept, restore_proxy};

fn association_row(
    id: &str,
    title: &str,
    description: &str,
    key_path: &str,
    baseline: &str,
    action_text: &str,
) -> Value {
    let current = base::read_prog_id(key_path);
    let current_text = if current.trim().is_empty() {
        "Not configured"
    } else {
        current.as_str()
    };
    let baseline_text = if baseline.trim().is_empty() {
        "Not configured"
    } else {
        baseline
    };
    json!({
        "id": id,
        "title": title,
        "description": description,
        "currentValue": current_text,
        "baselineValue": baseline_text,
        "isChanged": !current.eq_ignore_ascii_case(baseline),
        "isAvailable": true,
        "availabilityReason": "",
        "actionText": action_text,
    })
}

fn proxy_text(enabled: bool, server: &str) -> String {
    if !enabled {
        "Direct connection".to_owned()
    } else if server.trim().is_empty() {
        "Enabled (no server recorded)".to_owned()
    } else {
        format!("Enabled · {server}")
    }
}

fn unavailable_row(id: &str, title: &str, description: &str, reason: &str, action: &str) -> Value {
    json!({
        "id": id,
        "title": title,
        "description": description,
        "currentValue": "Unavailable",
        "baselineValue": "Unavailable",
        "isChanged": false,
        "isAvailable": false,
        "availabilityReason": reason,
        "actionText": action,
    })
}

fn startup_row(baseline: &base::Baseline) -> Value {
    if !baseline.startup_initialized {
        return unavailable_row(
            "startup",
            "Startup entries",
            "Entries added after the accepted baseline.",
            "The startup baseline was not captured; open Startup once or use Keep current.",
            "Open Startup",
        );
    }
    let ids = base::startup_ids();
    let new_count = ids
        .iter()
        .filter(|id| !baseline.startup_ids.contains(id))
        .count();
    json!({
        "id": "startup",
        "title": "Startup entries",
        "description": "Entries added after the accepted baseline.",
        "currentValue": format!("{} entries · {new_count} new", ids.len()),
        "baselineValue": format!("{} baseline entries", baseline.startup_ids.len()),
        "isChanged": new_count > 0,
        "isAvailable": true,
        "availabilityReason": "",
        "actionText": "Open Startup",
    })
}

fn hosts_row(baseline: &base::Baseline) -> Value {
    match base::hosts_blocked_count() {
        Ok(count) => json!({
            "id": "hosts",
            "title": "Hosts block",
            "description": "Only FPM's marked hosts section is compared.",
            "currentValue": format!("{count} domain(s) blocked"),
            "baselineValue": format!("{} at baseline", baseline.hosts_blocked_domains),
            "isChanged": count != baseline.hosts_blocked_domains,
            "isAvailable": true,
            "availabilityReason": "",
            "actionText": "Open Protection",
        }),
        Err(reason) => unavailable_row(
            "hosts",
            "Hosts block",
            "Only FPM's marked hosts section is compared.",
            &reason,
            "Open Protection",
        ),
    }
}

fn explorer_row(baseline: &base::Baseline) -> Value {
    let entries = base::explorer_changes();
    if entries.is_empty() {
        return unavailable_row(
            "explorer",
            "Explorer and taskbar",
            "Changes FPM made through the Debloat journal.",
            "No Explorer/taskbar change is recorded in the FPM debloat journal.",
            "Open Debloat",
        );
    }
    let mut current_ids: Vec<String> = Vec::new();
    let mut titles: Vec<String> = Vec::new();
    for (id, title) in &entries {
        if !current_ids.contains(id) {
            current_ids.push(id.clone());
        }
        if !titles.iter().any(|known| known.eq_ignore_ascii_case(title)) {
            titles.push(title.clone());
        }
    }
    let new_count = current_ids
        .iter()
        .filter(|id| !baseline.explorer_tweak_ids.contains(id))
        .count();
    json!({
        "id": "explorer",
        "title": "Explorer and taskbar",
        "description": "Changes FPM made through the Debloat journal.",
        "currentValue": format!("{} FPM change(s) · {}", current_ids.len(), titles.join(", ")),
        "baselineValue": format!("{} accepted change(s)", baseline.explorer_tweak_ids.len()),
        "isChanged": new_count > 0,
        "isAvailable": true,
        "availabilityReason": "",
        "actionText": "Open Debloat",
    })
}

/// Measures default-setting drift and returns rows, summary and changed-row texts.
#[must_use]
pub fn measure() -> Value {
    let store = crate::shell::settings_store();
    let settings = store.load().settings;
    let (baseline, captured_now) = if let Some(found) = base::load_baseline(&settings) {
        (found, false)
    } else {
        let captured = base::capture();
        let mut updated = settings;
        let value = serde_json::to_value(&captured).unwrap_or(Value::Null);
        updated
            .extra
            .insert("DefaultSettingsBaseline".to_owned(), value);
        let _ = store.save(&updated);
        (captured, true)
    };
    let mut rows = vec![
        association_row(
            "browser",
            "Default browser",
            "Windows controls the http/https association.",
            base::HTTP_CHOICE,
            &baseline.browser_prog_id,
            "Open Default apps",
        ),
        association_row(
            "pdf",
            "PDF handler",
            "Windows controls the .pdf association.",
            base::PDF_CHOICE,
            &baseline.pdf_prog_id,
            "Open Default apps",
        ),
        association_row(
            "image",
            "Image handler",
            "Windows controls the .png association.",
            base::IMAGE_CHOICE,
            &baseline.image_prog_id,
            "Open Default apps",
        ),
        association_row(
            "mail",
            "Mail handler",
            "Windows controls the mailto association.",
            base::MAIL_CHOICE,
            &baseline.mail_prog_id,
            "Open Default apps",
        ),
    ];
    let current_proxy = proxy_text(
        base::read_dword(base::INTERNET_SETTINGS, "ProxyEnable") != 0,
        &base::read_string(base::INTERNET_SETTINGS, "ProxyServer"),
    );
    let baseline_proxy = proxy_text(baseline.proxy_enabled, &baseline.proxy_server);
    rows.push(json!({
        "id": "proxy",
        "title": "Proxy",
        "description": "The current-user WinINET proxy settings.",
        "currentValue": current_proxy,
        "baselineValue": baseline_proxy,
        "isChanged": current_proxy != baseline_proxy,
        "isAvailable": true,
        "availabilityReason": "",
        "actionText": "Restore proxy",
    }));
    rows.push(startup_row(&baseline));
    rows.push(hosts_row(&baseline));
    rows.push(explorer_row(&baseline));
    let changed_count = rows
        .iter()
        .filter(|row| row["isAvailable"] == true && row["isChanged"] == true)
        .count();
    json!({
        "rows": rows,
        "summary": default_settings_summary(captured_now, changed_count),
        "changedText": changed_rows_text(changed_count),
        "recommendation": recommendation_text(changed_count),
        "changedCount": changed_count,
    })
}
