// SPDX-License-Identifier: GPL-3.0-or-later
//! Files page shell commands: Downloads, Large files and Duplicates scans, filters, selection,
//! review and sending selected files or folders to the Windows Recycle Bin.

use std::path::Path;

use fpm_system::{
    DownloadsFilter, DuplicateGroup, DuplicateKeepRule, FileItem, FilesTab, LargeFileCategory,
    LargeFileSort, duplicate_review_lines, file_review_lines, review_headline,
};
use serde_json::{Value, json};

pub use crate::files_state::FilesState;
use crate::files_state::{
    payload, reapply_keep_rule, scan_tab, selection, visible_downloads, visible_large,
};

/// Files page payload (no scan is run).
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn files_state(state: &FilesState) -> Result<String, String> {
    let session = state.lock()?;
    Ok(payload(&session).to_string())
}

/// Runs the scan of one tab.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn files_scan(state: &FilesState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid scan request: {err}"))?;
    let tab = request
        .get("tab")
        .and_then(Value::as_str)
        .and_then(FilesTab::from_name)
        .ok_or_else(|| "Unknown Files tab.".to_owned())?;
    let mut session = state.lock()?;
    if let Some(path) = request.get("scanPath").and_then(Value::as_str)
        && !path.trim().is_empty()
    {
        path.clone_into(&mut session.scan_path);
    }
    if session.tab != tab {
        session.tab = tab;
        session.review_open = false;
    }
    scan_tab(&mut session);
    Ok(payload(&session).to_string())
}

/// Sets a large-file threshold chip (persisted in settings) and scans Large files.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn files_scan_large(state: &FilesState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid scan request: {err}"))?;
    let megabytes = request.get("thresholdMb").and_then(Value::as_i64);
    let mut session = state.lock()?;
    if let Some(path) = request.get("scanPath").and_then(Value::as_str)
        && !path.trim().is_empty()
    {
        path.clone_into(&mut session.scan_path);
    }
    if let Some(mb) = megabytes.filter(|value| *value > 0) {
        session.threshold_bytes = mb.saturating_mul(1024 * 1024);
        let store = crate::shell::settings_store();
        let mut settings = store.load().settings;
        settings.large_file_threshold_bytes = session.threshold_bytes;
        let _ = store.save(&settings);
    }
    session.tab = FilesTab::LargeFiles;
    session.review_open = false;
    scan_tab(&mut session);
    Ok(payload(&session).to_string())
}

/// Updates filters, sort, keep rule, preferred folder or scan path.
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn files_set_options(state: &FilesState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid options request: {err}"))?;
    let mut session = state.lock()?;
    let mut keep_changed = false;
    if let Some(tab) = request
        .get("tab")
        .and_then(Value::as_str)
        .and_then(FilesTab::from_name)
        && session.tab != tab
    {
        session.tab = tab;
        session.review_open = false;
    }
    if let Some(path) = request.get("scanPath").and_then(Value::as_str) {
        path.clone_into(&mut session.scan_path);
    }
    if let Some(category) = request
        .get("category")
        .and_then(Value::as_str)
        .and_then(LargeFileCategory::from_name)
    {
        session.category = category;
    }
    if let Some(sort) = request
        .get("sort")
        .and_then(Value::as_str)
        .and_then(LargeFileSort::from_name)
    {
        session.sort = sort;
    }
    if let Some(filter) = request
        .get("downloadsFilter")
        .and_then(Value::as_str)
        .and_then(DownloadsFilter::from_name)
    {
        session.downloads_filter = filter;
    }
    if let Some(rule) = request
        .get("keepRule")
        .and_then(Value::as_str)
        .and_then(DuplicateKeepRule::from_name)
    {
        session.keep_rule = rule;
        keep_changed = true;
    }
    if let Some(folder) = request.get("preferredFolder").and_then(Value::as_str) {
        folder.clone_into(&mut session.preferred_folder);
        if session.keep_rule == DuplicateKeepRule::InFolder {
            keep_changed = true;
        }
    }
    if keep_changed {
        reapply_keep_rule(&mut session);
    }
    Ok(payload(&session).to_string())
}

/// Ticks or unticks one file row (Downloads or Large files).
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn files_toggle_file(state: &FilesState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid toggle request: {err}"))?;
    let tab = request
        .get("tab")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let path = request
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut session = state.lock()?;
    let list = if tab == FilesTab::Downloads.as_str() {
        &mut session.downloads
    } else {
        &mut session.large
    };
    if let Some(item) = list
        .iter_mut()
        .find(|item| item.path.eq_ignore_ascii_case(path))
    {
        item.selected = !item.selected;
    }
    Ok(payload(&session).to_string())
}

/// Ticks or unticks one duplicate group row.
///
/// # Errors
///
/// Returns a message for invalid request JSON, a bad index or a failed state lock.
pub fn files_toggle_group(state: &FilesState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid toggle request: {err}"))?;
    let index = request
        .get("index")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| "No duplicate group was given.".to_owned())?;
    let mut session = state.lock()?;
    let Some(entry) = session.groups.get_mut(index) else {
        return Err("That duplicate group is not in the list.".to_owned());
    };
    entry.selected = !entry.selected;
    Ok(payload(&session).to_string())
}

/// Clears every tick and closes the review panel.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn files_clear_selection(state: &FilesState) -> Result<String, String> {
    let mut session = state.lock()?;
    for item in &mut session.downloads {
        item.selected = false;
    }
    for item in &mut session.large {
        item.selected = false;
    }
    for entry in &mut session.groups {
        entry.selected = false;
    }
    session.review_open = false;
    Ok(payload(&session).to_string())
}

/// Builds the review preview for the current selection.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn files_review(state: &FilesState) -> Result<String, String> {
    let mut session = state.lock()?;
    let lines = match session.tab {
        FilesTab::Duplicates => {
            let selected: Vec<&DuplicateGroup> = session
                .groups
                .iter()
                .filter(|entry| entry.selected)
                .map(|entry| &entry.group)
                .collect();
            duplicate_review_lines(&selected)
        }
        FilesTab::Downloads => {
            let items = visible_downloads(&session);
            let selected: Vec<FileItem> = items.into_iter().filter(|item| item.selected).collect();
            file_review_lines(&selected)
        }
        FilesTab::LargeFiles => {
            let items = visible_large(&session);
            let selected: Vec<FileItem> = items.into_iter().filter(|item| item.selected).collect();
            file_review_lines(&selected)
        }
    };
    let (count, bytes) = selection(&session);
    session.review_headline = review_headline(count, bytes);
    session.review_open = !lines.is_empty();
    session.review_lines = lines;
    Ok(payload(&session).to_string())
}

/// Closes the review panel.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn files_cancel_review(state: &FilesState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.review_open = false;
    Ok(payload(&session).to_string())
}

/// Confirm step of the review: sends the selected files or folders to the Windows Recycle Bin,
/// then rescans the current tab and reports how many paths were moved.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn files_recycle(state: &FilesState) -> Result<String, String> {
    let mut session = state.lock()?;
    let mut paths: Vec<String> = Vec::new();
    match session.tab {
        FilesTab::Downloads => {
            for item in &mut session.downloads {
                if item.selected {
                    paths.push(item.path.clone());
                    item.selected = false;
                }
            }
        }
        FilesTab::LargeFiles => {
            for item in &mut session.large {
                if item.selected {
                    paths.push(item.path.clone());
                    item.selected = false;
                }
            }
        }
        FilesTab::Duplicates => {
            for entry in &mut session.groups {
                if entry.selected {
                    for path in &entry.group.paths {
                        if !path.eq_ignore_ascii_case(&entry.keep_path) {
                            paths.push(path.clone());
                        }
                    }
                    entry.selected = false;
                }
            }
        }
    }
    session.review_open = false;
    if paths.is_empty() {
        "No files were selected for recycling.".clone_into(&mut session.status_message);
        return Ok(payload(&session).to_string());
    }
    #[cfg(windows)]
    let result = fpm_win::recycle_paths(&paths);
    #[cfg(not(windows))]
    let result: Result<(), String> =
        Err("Recycling files is only available on Windows.".to_owned());
    match result {
        Ok(()) => {
            let count = paths.len();
            scan_tab(&mut session);
            session.status_message = format!("Moved {count} item(s) to the Recycle Bin.");
        }
        Err(error) => {
            session.status_message = format!("Could not recycle the selected files: {error}");
        }
    }
    Ok(payload(&session).to_string())
}

/// Opens the folder that contains one file (or the path itself when it is a folder).
///
/// # Errors
///
/// Returns a message for invalid request JSON or a failed state lock.
pub fn files_open_location(state: &FilesState, request: &str) -> Result<String, String> {
    let _guard = state.lock()?;
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid open request: {err}"))?;
    let path = request
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let candidate = if Path::new(path).is_file() {
        Path::new(path)
            .parent()
            .map_or_else(String::new, |parent| parent.to_string_lossy().into_owned())
    } else {
        path.to_owned()
    };
    if candidate.is_empty() || !Path::new(&candidate).is_dir() {
        return Err("That folder is no longer available.".to_owned());
    }
    crate::disk::open_folder(&candidate);
    Ok(json!({ "statusMessage": "" }).to_string())
}
