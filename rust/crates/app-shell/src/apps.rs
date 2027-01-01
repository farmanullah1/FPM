// SPDX-License-Identifier: GPL-3.0-or-later
//! Apps hub and Deep uninstall page commands (card V10-R3-10).
#![allow(clippy::assigning_clones)]

use fpm_system::{
    InstalledApp, InstalledAppSort, UNINSTALL_SORT_OPTIONS, install_location_text,
    installed_matches, installed_read_failed, installed_summary, is_rarely_used, last_used,
    last_used_text, load_store, rarely_used_reason, record_observed_running, save_store,
    sort_from_label, sort_installed_apps, store_matches, store_read_failed, store_summary,
    usage_hint, version_text,
};
use serde_json::{Value, json};

use crate::apps_data;
use crate::apps_leftovers::leftovers_json;
use crate::apps_state::{AppsState, Pending, Session, now_seconds, parse_request, usage_path};

fn refresh_installed(session: &mut Session) {
    match std::panic::catch_unwind(apps_data::read_installed_apps) {
        Ok(apps) => {
            session.installed = apps;
            session.install_error = None;
        }
        Err(_) => session.install_error = Some("the registry read failed".to_owned()),
    }
    let now = now_seconds();
    let store = load_store(&usage_path(), now);
    let mut fresh = store;
    let running: Vec<String> = fpm_win::process_snapshot().map_or_else(
        |_| Vec::new(),
        |entries| entries.into_iter().map(|entry| entry.name).collect(),
    );
    if record_observed_running(&mut fresh, &session.installed, &running, now) {
        save_store(&usage_path(), &fresh);
    }
    session.status = String::new();
}

fn refresh_store(session: &mut Session) {
    match apps_data::read_appx_packages() {
        Ok(packages) => {
            session.store = packages;
            session.store_error = None;
        }
        Err(message) => session.store_error = Some(message),
    }
    session.store_loaded = true;
}

/// Opens the Microsoft Store through a fixed typed argument.
///
/// # Errors
///
/// Returns the failure text when the Store cannot be opened.
pub fn apps_open_store() -> Result<String, String> {
    std::process::Command::new("explorer.exe")
        .arg(fpm_system::STORE_URI)
        .spawn()
        .map(|_| "Opened Microsoft Store.".to_owned())
        .map_err(|error| fpm_system::store_failed(&error.to_string()))
}

/// Opens one installed app's install folder after checking it exists on disk.
///
/// # Errors
///
/// Returns the .NET message when the folder is missing.
pub fn open_install_folder(path: &str) -> Result<String, String> {
    if path.trim().is_empty() || !std::path::Path::new(path).is_dir() {
        return Err("The install folder is unavailable for this app.".to_owned());
    }
    crate::disk::open_folder(path);
    Ok(format!("Opened {path}."))
}

/// Refreshes installed apps, Store packages and observed usage.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn deep_uninstall_refresh(state: &AppsState) -> Result<String, String> {
    let mut session = state.lock()?;
    refresh_installed(&mut session);
    refresh_store(&mut session);
    payload(&session)
}

/// Returns the cached Deep uninstall payload, refreshing once when needed.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn deep_uninstall_state(state: &AppsState) -> Result<String, String> {
    let loaded = state.lock()?.store_loaded;
    if !loaded {
        return deep_uninstall_refresh(state);
    }
    let session = state.lock()?;
    payload(&session)
}

#[allow(clippy::unnecessary_wraps)]
pub(crate) fn payload(session: &Session) -> Result<String, String> {
    let now = now_seconds();
    let usage = load_store(&usage_path(), now);
    let has_tracker = true;
    let mut filtered: Vec<&InstalledApp> = session
        .installed
        .iter()
        .filter(|app| session.search.trim().is_empty() || installed_matches(app, &session.search))
        .filter(|app| !session.rarely_only || is_rarely_used(&usage, app, now).0)
        .collect();
    let usage_ref = &usage;
    let mut ordered = sort_installed_apps(
        &filtered
            .iter()
            .map(|app| (*app).clone())
            .collect::<Vec<_>>(),
        session.sort,
        &|app| last_used(usage_ref, app),
    );
    ordered.truncate(fpm_system::UNINSTALL_MAX_ROWS);
    filtered.clear();

    let apps: Vec<Value> = ordered
        .iter()
        .map(|app| {
            let (rarely, reason) = is_rarely_used(&usage, app, now);
            json!({
                "name": app.name,
                "publisher": app.publisher,
                "installPath": app.install_location,
                "versionText": version_text(&app.version),
                "sizeText": app.size_text(),
                "installDateText": app.install_date_text(),
                "subtitle": app.subtitle(),
                "installLocation": install_location_text(&app.install_location),
                "lastUsedText": last_used_text(last_used(&usage, app), has_tracker),
                "rarelyUsed": rarely,
                "rarelyUsedReason": rarely_used_reason(Some(&reason)),
            })
        })
        .collect();

    let store_rows: Vec<Value> = session
        .store
        .iter()
        .filter(|package| {
            store_matches(
                &package.name,
                &package.publisher,
                &package.version,
                &session.search,
            )
        })
        .take(fpm_system::UNINSTALL_MAX_ROWS)
        .map(|package| {
            json!({
                "name": package.name,
                "subtitle": package.subtitle(),
                "packageFullName": package.package_full_name,
                "canUninstall": package.can_uninstall(),
            })
        })
        .collect();

    let installed_summary = match &session.install_error {
        Some(message) => installed_read_failed(message),
        None => installed_summary(session.installed.len(), apps.len(), has_tracker),
    };
    let store_summary = match &session.store_error {
        Some(message) => store_read_failed(message),
        None => store_summary(session.store.len(), store_rows.len()),
    };
    let pending = session
        .pending
        .as_ref()
        .map(|pending| json!({"kind": pending.kind, "title": pending.title, "body": pending.body}));
    Ok(json!({
        "installedSummary": installed_summary,
        "storeSummary": store_summary,
        "search": session.search,
        "sortOptions": UNINSTALL_SORT_OPTIONS,
        "selectedSort": sort_label(session.sort),
        "rarelyUsedOnly": session.rarely_only,
        "hasUsageData": has_tracker,
        "usageHint": usage_hint(has_tracker, Some(usage.tracking_started_utc)),
        "apps": apps,
        "storeApps": store_rows,
        "leftovers": session.leftovers.as_ref().map(leftovers_json),
        "leftoverInitial": fpm_system::LEFTOVERS_INITIAL_SUMMARY,
        "pending": pending,
        "statusMessage": session.status,
    })
    .to_string())
}

fn sort_label(sort: InstalledAppSort) -> &'static str {
    match sort {
        InstalledAppSort::InstallDate => "Install date",
        InstalledAppSort::LastUsed => "Last used",
        InstalledAppSort::Name => "Name",
        InstalledAppSort::Size => "Size",
    }
}

/// Updates the search text, sort choice or rarely-used filter (`request` is JSON).
///
/// # Errors
///
/// Returns a message for invalid JSON or when the state lock fails.
pub fn deep_uninstall_set(state: &AppsState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let mut session = state.lock()?;
    if let Some(search) = value.get("search").and_then(Value::as_str) {
        session.search = search.to_owned();
    }
    if let Some(sort) = value.get("sort").and_then(Value::as_str) {
        session.sort = sort_from_label(Some(sort));
    }
    if let Some(rarely) = value.get("rarelyOnly").and_then(Value::as_bool) {
        session.rarely_only = rarely;
    }
    payload(&session)
}

/// Asks for confirmation before starting a desktop uninstall (`request` is JSON `{name}`).
///
/// # Errors
///
/// Returns a message for invalid JSON or when the state lock fails.
pub fn uninstall_request(state: &AppsState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let name = value.get("name").and_then(Value::as_str).unwrap_or("");
    let mut session = state.lock()?;
    let Some(app) = session
        .installed
        .iter()
        .find(|app| app.name.eq_ignore_ascii_case(name))
        .cloned()
    else {
        session.status =
            "That app is no longer in the installed list. Refresh the list.".to_owned();
        return payload(&session);
    };
    if app.uninstall_command.trim().is_empty() {
        session.status = fpm_system::open_settings_to_remove(&app.name);
        return payload(&session);
    }
    session.pending = Some(Pending {
        kind: "uninstall",
        title: fpm_system::UNINSTALL_CONFIRM_TITLE.to_owned(),
        body: fpm_system::uninstall_confirm_body(&app.name),
        target: app.name.clone(),
    });
    payload(&session)
}

/// Runs the confirmed uninstaller and reports what the registry shows afterwards.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn uninstall_confirm(state: &AppsState) -> Result<String, String> {
    let mut session = state.lock()?;
    let Some(pending) = session.pending.take() else {
        return payload(&session);
    };
    if pending.kind != "uninstall" {
        session.pending = Some(pending);
        return payload(&session);
    }
    let Some(app) = session
        .installed
        .iter()
        .find(|app| app.name.eq_ignore_ascii_case(&pending.target))
        .cloned()
    else {
        session.status =
            "That app is no longer in the installed list. Refresh the list.".to_owned();
        return payload(&session);
    };
    let (file, arguments) = fpm_system::rewrite_uninstall_command(&app.uninstall_command);
    session.status = fpm_system::starting_status(&app.name);
    match apps_data::launch_uninstaller(&file, &arguments) {
        Ok(()) => {}
        Err(message) => session.status = fpm_system::start_failed(&app.name, &message),
    }
    payload(&session)
}

/// Asks for confirmation before removing a Store package (`request` is JSON `{fullName}`).
///
/// # Errors
///
/// Returns a message for invalid JSON or when the state lock fails.
pub fn store_uninstall_request(state: &AppsState, request: &str) -> Result<String, String> {
    let value = parse_request(request)?;
    let full_name = value.get("fullName").and_then(Value::as_str).unwrap_or("");
    let mut session = state.lock()?;
    let Some(package) = session
        .store
        .iter()
        .find(|package| package.package_full_name.eq_ignore_ascii_case(full_name))
        .cloned()
    else {
        session.status = fpm_system::PACKAGE_STALE.to_owned();
        return payload(&session);
    };
    if !package.can_uninstall() {
        session.status = fpm_system::STORE_PROTECTED.to_owned();
        return payload(&session);
    }
    session.pending = Some(Pending {
        kind: "store",
        title: fpm_system::STORE_CONFIRM_TITLE.to_owned(),
        body: fpm_system::store_confirm_body(&package.name, &package.package_full_name),
        target: package.package_full_name.clone(),
    });
    payload(&session)
}

/// Removes the confirmed Store package for the current user and re-checks the list.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn store_uninstall_confirm(state: &AppsState) -> Result<String, String> {
    let target = {
        let mut session = state.lock()?;
        let Some(pending) = session.pending.take() else {
            return payload(&session);
        };
        if pending.kind != "store" {
            session.pending = Some(pending);
            return payload(&session);
        }
        pending.target
    };
    let outcome = apps_data::remove_appx_package(&target);
    let mut session = state.lock()?;
    match outcome {
        Ok(message) | Err(message) => session.status = message,
    }
    refresh_store(&mut session);
    payload(&session)
}

/// Clears any pending confirmation.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn uninstall_cancel(state: &AppsState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.pending = None;
    payload(&session)
}
