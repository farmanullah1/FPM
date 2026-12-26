// SPDX-License-Identifier: GPL-3.0-or-later
//! Files page session state, payload builder and scan helpers (card V10-R3-04).

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use fpm_system::{
    DEFAULT_THRESHOLD_BYTES, DOWNLOADS_COMPLETE, DUPLICATE_MIN_BYTES, DUPLICATES_COMPLETE,
    DownloadsFilter, DuplicateGroup, DuplicateGroupRow, DuplicateKeepRule, FileItem, FilesTab,
    INITIAL_STATUS, LARGE_COMPLETE, LARGE_RESULT_LIMIT, LargeFileCategory, LargeFileSort,
    NOT_SCANNED, SCANNING_DOWNLOADS, SCANNING_DUPLICATES, downloads_failed_text, downloads_summary,
    duplicates_summary, filter_downloads, filter_large_files, find_duplicates, large_summary,
    large_threshold_text, recycle_button_text, scan_downloads, scan_large_files,
    scanning_large_text, select_keep_path, selection_summary, unix_secs,
};
use serde_json::{Value, json};

/// Status shown when the deferred Recycle Bin move is requested.
pub const RECYCLE_UNAVAILABLE: &str =
    "Recycling files is unavailable in the Rust build; nothing was changed.";

pub(crate) struct GroupItem {
    pub(crate) group: DuplicateGroup,
    pub(crate) keep_path: String,
    pub(crate) selected: bool,
}

pub(crate) struct Session {
    pub(crate) tab: FilesTab,
    pub(crate) scan_path: String,
    pub(crate) threshold_bytes: i64,
    pub(crate) category: LargeFileCategory,
    pub(crate) sort: LargeFileSort,
    pub(crate) downloads_filter: DownloadsFilter,
    pub(crate) keep_rule: DuplicateKeepRule,
    pub(crate) preferred_folder: String,
    pub(crate) downloads: Vec<FileItem>,
    pub(crate) large: Vec<FileItem>,
    pub(crate) groups: Vec<GroupItem>,
    pub(crate) downloads_summary: String,
    pub(crate) large_summary: String,
    pub(crate) duplicates_summary: String,
    pub(crate) status_message: String,
    pub(crate) review_open: bool,
    pub(crate) review_headline: String,
    pub(crate) review_lines: Vec<String>,
}

/// Shell state shared by the Files page commands.
pub struct FilesState {
    inner: Mutex<Session>,
}

fn default_scan_path() -> String {
    std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".to_owned())
}

fn saved_threshold() -> i64 {
    let settings = crate::shell::settings_store().load().settings;
    if settings.large_file_threshold_bytes > 0 {
        settings.large_file_threshold_bytes
    } else {
        DEFAULT_THRESHOLD_BYTES
    }
}

impl Default for FilesState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Session {
                tab: FilesTab::Downloads,
                scan_path: default_scan_path(),
                threshold_bytes: saved_threshold(),
                category: LargeFileCategory::All,
                sort: LargeFileSort::Size,
                downloads_filter: DownloadsFilter::All,
                keep_rule: DuplicateKeepRule::Oldest,
                preferred_folder: String::new(),
                downloads: Vec::new(),
                large: Vec::new(),
                groups: Vec::new(),
                downloads_summary: NOT_SCANNED.to_owned(),
                large_summary: NOT_SCANNED.to_owned(),
                duplicates_summary: NOT_SCANNED.to_owned(),
                status_message: INITIAL_STATUS.to_owned(),
                review_open: false,
                review_headline: String::new(),
                review_lines: Vec::new(),
            }),
        }
    }
}

impl FilesState {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The Files page state is unavailable. Restart the app.".to_owned())
    }
}

fn now_secs() -> i64 {
    unix_secs(std::time::SystemTime::now())
}

pub(crate) fn item_json(item: &FileItem) -> Value {
    json!({
        "name": item.name,
        "path": item.path,
        "sizeBytes": item.size_bytes,
        "sizeText": item.size_text(),
        "modifiedText": item.modified_text(),
        "category": item.category.as_str(),
        "categoryText": item.category_text(),
        "detailText": item.detail_text,
        "isInstaller": item.is_installer,
        "isExtracted": item.is_extracted,
        "selected": item.selected,
        "automationName": item.automation_name(),
        "locationText": item.location_text()
    })
}

pub(crate) fn row_json(row: &DuplicateGroupRow) -> Value {
    json!({
        "displayName": row.display_name,
        "countText": row.count_text,
        "groupTotalText": row.group_total_text,
        "wasteText": row.waste_text,
        "wasteBytes": row.waste_bytes,
        "extraCount": row.extra_count,
        "keepPath": row.keep_path,
        "keepText": row.keep_text,
        "extraPaths": row.extra_paths,
        "selected": row.selected,
        "thumbnailPath": row.thumbnail_path,
        "automationName": row.automation_name()
    })
}

pub(crate) fn visible_downloads(session: &Session) -> Vec<FileItem> {
    filter_downloads(&session.downloads, session.downloads_filter, now_secs())
}

pub(crate) fn visible_large(session: &Session) -> Vec<FileItem> {
    filter_large_files(&session.large, session.category, session.sort)
}

pub(crate) fn selection(session: &Session) -> (usize, i64) {
    match session.tab {
        FilesTab::Downloads => {
            let items = visible_downloads(session);
            sum_selected(items.iter().filter(|item| item.selected))
        }
        FilesTab::LargeFiles => {
            let items = visible_large(session);
            sum_selected(items.iter().filter(|item| item.selected))
        }
        FilesTab::Duplicates => session.groups.iter().filter(|group| group.selected).fold(
            (0_usize, 0_i64),
            |(count, bytes), group| {
                let extras = group.group.paths.len().saturating_sub(1);
                (
                    count.saturating_add(extras),
                    bytes.saturating_add(group.group.waste_bytes()),
                )
            },
        ),
    }
}

pub(crate) fn sum_selected<'a>(items: impl Iterator<Item = &'a FileItem>) -> (usize, i64) {
    items.fold((0_usize, 0_i64), |(count, bytes), item| {
        (
            count.saturating_add(1),
            bytes.saturating_add(item.size_bytes),
        )
    })
}

pub(crate) fn payload(session: &Session) -> Value {
    let downloads = visible_downloads(session);
    let large = visible_large(session);
    let groups: Vec<Value> = session
        .groups
        .iter()
        .map(|entry| {
            row_json(&DuplicateGroupRow::from_group(
                &entry.group,
                &entry.keep_path,
                entry.selected,
            ))
        })
        .collect();
    let (count, bytes) = selection(session);
    let threshold_text = large_threshold_text(session.threshold_bytes);
    let option = |value: &str, label: &str| json!({ "value": value, "label": label });
    let category_options: Vec<Value> = [
        ("all", "All"),
        ("video", "Video"),
        ("archive", "Archive"),
        ("installer", "Installer"),
        ("diskImage", "Disk image"),
        ("other", "Other"),
    ]
    .iter()
    .map(|(value, label)| option(value, label))
    .collect();
    let download_filter_options: Vec<Value> = [
        ("all", "All"),
        ("olderThan30Days", "> 30 days"),
        ("olderThan90Days", "> 90 days"),
        ("olderThan180Days", "> 180 days"),
        ("installers", "Installers (.exe/.msi)"),
        ("extractedArchives", "Extracted archives"),
    ]
    .iter()
    .map(|(value, label)| option(value, label))
    .collect();
    let sort_options: Vec<Value> = [
        ("size", "Largest first"),
        ("name", "Name"),
        ("modified", "Newest first"),
        ("location", "Location"),
    ]
    .iter()
    .map(|(value, label)| option(value, label))
    .collect();
    let keep_rule_options: Vec<Value> = [
        ("oldest", "Keep oldest"),
        ("newest", "Keep newest"),
        ("inFolder", "Keep in folder"),
    ]
    .iter()
    .map(|(value, label)| option(value, label))
    .collect();
    let threshold_chips: Vec<Value> = [10_i64, 50, 100, 500, 1024]
        .iter()
        .map(|mb| json!({ "megabytes": mb, "label": format!("> {mb} MB") }))
        .collect();
    json!({
        "tab": session.tab.as_str(),
        "scanPath": session.scan_path,
        "thresholdBytes": session.threshold_bytes,
        "thresholdText": threshold_text,
        "category": session.category.as_str(),
        "sort": session.sort.as_str(),
        "downloadsFilter": session.downloads_filter.as_str(),
        "keepRule": session.keep_rule.as_str(),
        "preferredFolder": session.preferred_folder,
        "downloadsSummary": session.downloads_summary,
        "largeSummary": session.large_summary,
        "duplicatesSummary": session.duplicates_summary,
        "statusMessage": session.status_message,
        "visibleDownloads": downloads.iter().map(item_json).collect::<Vec<_>>(),
        "visibleLargeFiles": large.iter().map(item_json).collect::<Vec<_>>(),
        "groups": groups,
        "selectedCount": count,
        "selectedBytes": bytes,
        "selectionSummary": selection_summary(count, bytes),
        "hasSelection": count > 0,
        "recycleButtonText": recycle_button_text(count, bytes),
        "reviewOpen": session.review_open,
        "reviewHeadline": session.review_headline,
        "reviewPreviewLines": session.review_lines,
        "downloadCount": session.downloads.len(),
        "largeCount": session.large.len(),
        "groupCount": session.groups.len(),
        "categoryOptions": category_options,
        "downloadFilterOptions": download_filter_options,
        "sortOptions": sort_options,
        "keepRuleOptions": keep_rule_options,
        "thresholdChips": threshold_chips
    })
}

pub(crate) fn last_write_of(path: &str) -> i64 {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .map_or(i64::MAX, unix_secs)
}

pub(crate) fn reapply_keep_rule(session: &mut Session) {
    let rule = session.keep_rule;
    let folder = session.preferred_folder.clone();
    let folder = if folder.trim().is_empty() {
        None
    } else {
        Some(folder.as_str())
    };
    for entry in &mut session.groups {
        entry.keep_path = select_keep_path(&entry.group, rule, folder, Some(&last_write_of));
    }
}

pub(crate) fn downloads_folder() -> String {
    let profile = default_scan_path();
    format!("{profile}\\Downloads")
}

pub(crate) fn scan_tab(session: &mut Session) {
    match session.tab {
        FilesTab::Downloads => {
            SCANNING_DOWNLOADS.clone_into(&mut session.downloads_summary);
            SCANNING_DOWNLOADS.clone_into(&mut session.status_message);
            match scan_downloads(&downloads_folder()) {
                Ok(items) => {
                    let total: i64 = items.iter().map(|item| item.size_bytes).sum();
                    session.downloads_summary = downloads_summary(items.len(), total);
                    session.downloads = items;
                    DOWNLOADS_COMPLETE.clone_into(&mut session.status_message);
                }
                Err(message) => {
                    session.downloads.clear();
                    session.downloads_summary = downloads_failed_text(&message);
                    session.status_message = session.downloads_summary.clone();
                }
            }
        }
        FilesTab::LargeFiles => {
            session.large_summary =
                scanning_large_text(&session.scan_path, session.threshold_bytes);
            session.status_message = session.large_summary.clone();
            if !Path::new(&session.scan_path).is_dir() {
                session.large.clear();
                session.large_summary =
                    large_summary(0, 0, &large_threshold_text(session.threshold_bytes));
                LARGE_COMPLETE.clone_into(&mut session.status_message);
                return;
            }
            let items = scan_large_files(
                &session.scan_path,
                session.threshold_bytes,
                LARGE_RESULT_LIMIT,
            );
            let total: i64 = items.iter().map(|item| item.size_bytes).sum();
            session.large_summary = large_summary(
                items.len(),
                total,
                &large_threshold_text(session.threshold_bytes),
            );
            session.large = items;
            LARGE_COMPLETE.clone_into(&mut session.status_message);
        }
        FilesTab::Duplicates => {
            SCANNING_DUPLICATES.clone_into(&mut session.duplicates_summary);
            SCANNING_DUPLICATES.clone_into(&mut session.status_message);
            let groups = find_duplicates(&session.scan_path, DUPLICATE_MIN_BYTES);
            let waste: i64 = groups.iter().map(DuplicateGroup::waste_bytes).sum();
            session.groups = groups
                .into_iter()
                .map(|group| GroupItem {
                    keep_path: group.keep_path.clone(),
                    group,
                    selected: false,
                })
                .collect();
            reapply_keep_rule(session);
            session.duplicates_summary = duplicates_summary(session.groups.len(), waste);
            DUPLICATES_COMPLETE.clone_into(&mut session.status_message);
            session.review_open = false;
        }
    }
}
