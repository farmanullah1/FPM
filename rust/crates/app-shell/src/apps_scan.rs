// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(clippy::assigning_clones)]
//! Read-only leftover scan for one app (card V10-R3-10).

use std::path::Path;

use fpm_system::{
    AppLeftoverItem, AppLeftoverKind, AppLeftoverScanResult, candidate_dirs, candidate_reg_keys,
    folder_item, is_protected, refused_folder_item, registry_item, registry_path,
};

use fpm_win::RegHive;

fn directory_size(path: &str) -> i64 {
    let mut total = 0_i64;
    let mut stack = vec![std::path::PathBuf::from(path)];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                stack.push(entry.path());
            } else if let Ok(meta) = entry.metadata() {
                total += i64::try_from(meta.len()).unwrap_or(0);
            }
        }
    }
    total
}

fn env_dir(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

/// Scans filesystem and registry candidates for leftovers of an app (read-only).
#[must_use]
pub fn scan_leftovers(app_name: &str, publisher: Option<&str>) -> AppLeftoverScanResult {
    let clean = app_name.trim().to_owned();
    if clean.is_empty() || clean.chars().count() < 3 || is_protected(&clean) {
        return AppLeftoverScanResult {
            app_name: clean,
            items: Vec::new(),
            total_bytes: 0,
            reg_key_count: 0,
            found_any: false,
        };
    }
    let guard = fpm_cleanup::SafetyGuard::new(fpm_cleanup::NoWhitelist).ok();
    let mut items: Vec<AppLeftoverItem> = Vec::new();
    let dirs = candidate_dirs(
        &env_dir("LOCALAPPDATA"),
        &env_dir("APPDATA"),
        &env_dir("ProgramData"),
        &clean,
        publisher,
    );
    for dir in dirs {
        if !Path::new(&dir).is_dir() {
            continue;
        }
        let name = Path::new(&dir)
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let verdict = guard
            .as_ref()
            .map(|guard| guard.evaluate_root(&dir, std::slice::from_ref(&dir)));
        match verdict {
            Some(result) if !result.is_allowed() => {
                items.push(refused_folder_item(&name, &dir, result.reason()));
            }
            Some(_) => items.push(folder_item(&name, &dir, directory_size(&dir))),
            None => items.push(refused_folder_item(&name, &dir, "Safety guard unavailable")),
        }
    }
    for (hive, subkey) in candidate_reg_keys(&clean, publisher) {
        let reg_hive = if hive == "LocalMachine" {
            RegHive::LocalMachine
        } else {
            RegHive::CurrentUser
        };
        if fpm_win::registry_key_exists(reg_hive, &subkey).unwrap_or(false) {
            let path = registry_path(hive, &subkey);
            items.push(registry_item(&clean, &path, 1, 1));
        }
    }
    let total_bytes = items
        .iter()
        .filter(|item| item.kind == AppLeftoverKind::Directory)
        .map(|item| item.size_bytes)
        .sum();
    let reg_key_count = items
        .iter()
        .filter(|item| item.kind == AppLeftoverKind::RegistryKey)
        .count();
    let found_any = !items.is_empty();
    AppLeftoverScanResult {
        app_name: clean,
        items,
        total_bytes,
        reg_key_count,
        found_any,
    }
}
