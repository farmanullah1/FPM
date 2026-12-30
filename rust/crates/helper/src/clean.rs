// SPDX-License-Identifier: GPL-3.0-or-later
//! Fixed elevated cleanup rules (C# `Program.CleanRule`).

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fpm_core::format_bytes;

use crate::protocol::{HelperRequest, HelperResponse};

const UPDATE_SERVICES: [&str; 2] = ["wuauserv", "bits"];
const REPARSE_POINT_ATTRIBUTE: u32 = 0x400;

/// Service stop/start operations used by `windows.update-cache`.
pub trait ServiceControl {
    /// Stops `service_name` when it is running; `true` means this call stopped it.
    ///
    /// # Errors
    ///
    /// Returns an error message when the service cannot be stopped.
    fn stop_if_running(&mut self, service_name: &str) -> Result<bool, String>;

    /// Starts `service_name` and waits for it to run.
    ///
    /// # Errors
    ///
    /// Returns an error message when the service cannot be started.
    fn start(&mut self, service_name: &str) -> Result<(), String>;
}

/// Runs the fixed cleanup rule named by `request.rule_id` under `windows_folder`.
pub fn handle_clean_rule(
    request: &HelperRequest,
    windows_folder: &str,
    now: SystemTime,
    services: &mut dyn ServiceControl,
    log: &mut dyn FnMut(&str),
) -> HelperResponse {
    let Some(target) = fpm_cleanup::elevated_get(&request.rule_id, windows_folder) else {
        return HelperResponse::failure(
            request,
            format!("Unknown cleanup rule '{}'.", request.rule_id),
        );
    };
    if !target.roots.iter().any(|root| Path::new(root).exists()) {
        return HelperResponse::success(request, "Nothing to remove; the folder does not exist.");
    }

    let mut stopped: Vec<&str> = Vec::new();
    if target.stop_update_services {
        for service in UPDATE_SERVICES {
            match services.stop_if_running(service) {
                Ok(true) => {
                    stopped.push(service);
                    log(&format!("Stopped service {service}."));
                }
                Ok(false) => {}
                Err(error) => log(&format!("Could not stop {service}: {error}")),
            }
        }
    }

    let (bytes, deleted, skipped) = delete_target(&target, now, log);
    for service in stopped {
        if let Err(error) = services.start(service) {
            log(&format!("Could not restart {service}: {error}"));
        }
    }

    let message = if deleted == 0 {
        if skipped == 0 {
            "Nothing matched the rule; the folder was already clean.".to_owned()
        } else {
            format!(
                "Nothing was removed; {} file(s) were in use or protected.",
                fpm_cleanup::group_digits(u64::from(skipped))
            )
        }
    } else {
        let mut text = format!(
            "{} removed from {} file(s)",
            format_bytes(i64::try_from(bytes).unwrap_or(i64::MAX)),
            fpm_cleanup::group_digits(u64::from(deleted))
        );
        if skipped > 0 {
            text.push_str("; ");
            text.push_str(&fpm_cleanup::group_digits(u64::from(skipped)));
            text.push_str(" skipped.");
        } else {
            text.push('.');
        }
        text
    };
    log(&format!(
        "CleanRule {}: {deleted} deleted, {skipped} skipped, {bytes} bytes.",
        target.rule_id
    ));
    HelperResponse::clean_success(request, bytes, deleted, skipped, message)
}

fn delete_target(
    target: &fpm_cleanup::ElevatedCleanTarget,
    now: SystemTime,
    log: &mut dyn FnMut(&str),
) -> (u64, u32, u32) {
    let age = Duration::from_secs(u64::from(target.minimum_age_minutes) * 60);
    let cutoff = now.checked_sub(age).unwrap_or(UNIX_EPOCH);
    let mut bytes = 0_u64;
    let mut deleted = 0_u32;
    let mut skipped = 0_u32;

    for root in &target.roots {
        if !Path::new(root).exists() {
            continue;
        }
        let (mut root_bytes, mut root_deleted, mut root_skipped) =
            count_and_delete(root, cutoff, log);
        delete_empty_subfolders(root);
        bytes += root_bytes;
        deleted += root_deleted;
        skipped += root_skipped;
        // The helper returns each root's counts; keep the variables mutable for clarity.
        let _ = (&mut root_bytes, &mut root_deleted, &mut root_skipped);
    }
    (bytes, deleted, skipped)
}

fn count_and_delete(root: &str, cutoff: SystemTime, log: &mut dyn FnMut(&str)) -> (u64, u32, u32) {
    let mut files = Vec::new();
    let mut directories = Vec::new();
    collect_tree(root, &mut files, &mut directories);

    let root_prefix = format!(
        "{}\\",
        root.replace('/', "\\").trim_end_matches('\\').to_owned()
    );
    let mut bytes = 0_u64;
    let mut deleted = 0_u32;
    let mut skipped = 0_u32;
    for (path, length, modified, reparse) in files {
        let text = path.to_lowercase();
        if !text.starts_with(&root_prefix.to_lowercase()) {
            skipped += 1;
            continue;
        }
        if reparse {
            skipped += 1;
            continue;
        }
        if modified.is_none_or(|time| time > cutoff) {
            continue;
        }
        let path_ref = Path::new(&path);
        clear_readonly(path_ref);
        match fs::remove_file(path_ref) {
            Ok(()) => {
                bytes += length;
                deleted += 1;
            }
            Err(error) => {
                skipped += 1;
                log(&format!("Delete failed for {path}: {error}"));
            }
        }
    }
    (bytes, deleted, skipped)
}

fn collect_tree(
    directory: &str,
    files: &mut Vec<(String, u64, Option<SystemTime>, bool)>,
    directories: &mut Vec<String>,
) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        let reparse = is_reparse_point(&metadata);
        if metadata.is_dir() {
            if reparse {
                continue;
            }
            let text = path.to_string_lossy().into_owned();
            directories.push(text.clone());
            collect_tree(&text, files, directories);
        } else if metadata.is_file() {
            files.push((
                path.to_string_lossy().into_owned(),
                metadata.len(),
                metadata.modified().ok(),
                reparse,
            ));
        }
    }
}

fn delete_empty_subfolders(root: &str) {
    let mut files = Vec::new();
    let mut directories = Vec::new();
    collect_tree(root, &mut files, &mut directories);
    directories.sort_by_key(|path| std::cmp::Reverse(path.len()));
    for directory in directories {
        let path = Path::new(&directory);
        let empty = fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_none());
        if empty {
            let _ = fs::remove_dir(path);
        }
    }
}

#[cfg(windows)]
#[allow(clippy::permissions_set_readonly_false)]
fn clear_readonly(path: &Path) {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return;
    };
    if metadata.permissions().readonly() {
        let mut permissions = metadata.permissions();
        permissions.set_readonly(false);
        let _ = fs::set_permissions(path, permissions);
    }
}

#[cfg(not(windows))]
fn clear_readonly(_path: &Path) {}

#[cfg(windows)]
fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & REPARSE_POINT_ATTRIBUTE != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_metadata: &fs::Metadata) -> bool {
    false
}
