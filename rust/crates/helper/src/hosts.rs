// SPDX-License-Identifier: GPL-3.0-or-later
//! Hosts-block helper logic: backup retention, validation and the FPM hosts section.

use std::fs;
use std::path::{Path, PathBuf};

use fpm_core::{HostsDomainValidator, HostsFileContent, MAX_DOMAINS_PER_REQUEST};

use crate::protocol::{HelperRequest, HelperResponse};

/// Newest timestamped hosts backups kept by the helper (C# `HostsBackupRetention.DefaultKeep`).
pub const DEFAULT_KEEP: usize = 20;
/// File-name pattern used when listing hosts backups (C# `SearchPattern`).
pub const SEARCH_PATTERN: &str = "hosts-*.hosts";

/// True when `file_name` has the helper's timestamped backup shape
/// `hosts-YYYYMMDD-HHMMSS.hosts` (case-insensitive).
#[must_use]
pub fn is_backup_name(file_name: &str) -> bool {
    let bytes = file_name.as_bytes();
    if bytes.len() != 27 {
        return false;
    }
    if !bytes[..6].eq_ignore_ascii_case(b"hosts-") || bytes[14] != b'-' {
        return false;
    }
    if !bytes[21..].eq_ignore_ascii_case(b".hosts") {
        return false;
    }
    bytes[6..14].iter().all(u8::is_ascii_digit) && bytes[15..21].iter().all(u8::is_ascii_digit)
}

/// Returns the supplied backups outside the newest `keep`, matching
/// C# `HostsBackupRetention.SelectObsolete`.
#[must_use]
pub fn select_obsolete(paths: &[String], keep: usize) -> Vec<String> {
    let retain = keep.max(1);
    let mut backups: Vec<(String, String)> = paths
        .iter()
        .filter(|path| !path.trim().is_empty())
        .filter_map(|path| {
            let name = path_file_name(path)?;
            if !is_backup_name(name) {
                return None;
            }
            Some((name.to_ascii_lowercase(), path.clone()))
        })
        .collect();
    backups.sort_by(|left, right| right.0.cmp(&left.0));
    backups
        .into_iter()
        .skip(retain)
        .map(|(_, path)| path)
        .collect()
}

fn path_file_name(path: &str) -> Option<&str> {
    let name = path.rsplit_once(['\\', '/']).map_or(path, |(_, name)| name);
    if name.is_empty() { None } else { Some(name) }
}

/// Converts `YYYY-MM-DD HH:MM:SS` local time text to the backup file stamp
/// `YYYYMMDD-HHMMSS`.
#[must_use]
pub fn backup_stamp(local_timestamp: &str) -> String {
    let digits: String = local_timestamp
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    if digits.len() >= 14 {
        format!("{}-{}", &digits[..8], &digits[8..14])
    } else {
        "00000000-000000".to_owned()
    }
}

/// Applies or removes the FPM hosts block for `request`, writing a timestamped backup first.
///
/// `stamp` is the local backup file stamp (`YYYYMMDD-HHMMSS`).
pub fn handle_manage_hosts_block(
    request: &HelperRequest,
    hosts_path: &Path,
    backups_dir: &Path,
    stamp: &str,
    log: &mut dyn FnMut(&str),
) -> HelperResponse {
    let mut domains: Vec<String> = Vec::new();
    for raw in &request.domains {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_lowercase();
        if !domains.iter().any(|seen| seen.eq_ignore_ascii_case(&lower)) {
            domains.push(lower);
        }
    }
    if domains.len() > MAX_DOMAINS_PER_REQUEST {
        return HelperResponse::failure(
            request,
            format!("At most {MAX_DOMAINS_PER_REQUEST} domains can be blocked at once."),
        );
    }
    if let Some(invalid) = domains
        .iter()
        .find(|domain| !HostsDomainValidator::is_valid(Some(domain)))
    {
        return HelperResponse::failure(
            request,
            format!("'{invalid}' is not a valid domain name."),
        );
    }

    let original = match fs::read(hosts_path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return HelperResponse::failure(request, "The Windows hosts file was not found.");
        }
        Err(error) => return HelperResponse::failure(request, update_error(&error)),
    };

    if domains.is_empty() {
        if !HostsFileContent::has_block(&original) {
            return HelperResponse::success(request, "No FPM hosts block was present.");
        }
        let backup = match backup_hosts_file(hosts_path, backups_dir, stamp, log) {
            Ok(path) => path,
            Err(message) => return HelperResponse::failure(request, message),
        };
        let updated = HostsFileContent::remove_block(&original);
        if let Err(error) = fs::write(hosts_path, updated) {
            return HelperResponse::failure(request, update_error(&error));
        }
        log("Hosts block removed.");
        return HelperResponse::success(
            request,
            format!("FPM hosts block removed. Backup: {}", backup.display()),
        );
    }

    let domain_refs: Vec<&str> = domains.iter().map(String::as_str).collect();
    let updated = HostsFileContent::apply_block(&original, &domain_refs);
    let backup = match backup_hosts_file(hosts_path, backups_dir, stamp, log) {
        Ok(path) => path,
        Err(message) => return HelperResponse::failure(request, message),
    };
    if let Err(error) = fs::write(hosts_path, updated) {
        return HelperResponse::failure(request, update_error(&error));
    }
    log(&format!(
        "Hosts block written: {} domain(s).",
        domains.len()
    ));
    HelperResponse::success(
        request,
        format!(
            "Blocked {} domain(s) in the hosts file. Backup: {}",
            domains.len(),
            backup.display()
        ),
    )
}

fn backup_hosts_file(
    hosts_path: &Path,
    backups_dir: &Path,
    stamp: &str,
    log: &mut dyn FnMut(&str),
) -> Result<PathBuf, String> {
    fs::create_dir_all(backups_dir).map_err(|error| update_error(&error))?;
    let backup = backups_dir.join(format!("hosts-{stamp}.hosts"));
    fs::copy(hosts_path, &backup).map_err(|error| update_error(&error))?;
    prune_hosts_backups(backups_dir, log);
    Ok(backup)
}

fn prune_hosts_backups(backups_dir: &Path, log: &mut dyn FnMut(&str)) {
    let Ok(entries) = fs::read_dir(backups_dir) else {
        return;
    };
    let paths: Vec<String> = entries
        .flatten()
        .map(|entry| entry.path().to_string_lossy().into_owned())
        .collect();
    for obsolete in select_obsolete(&paths, DEFAULT_KEEP) {
        let path = Path::new(&obsolete);
        match fs::remove_file(path) {
            Ok(()) => log(&format!(
                "Pruned old hosts backup {}.",
                path.file_name().map_or_else(
                    || obsolete.clone(),
                    |name| name.to_string_lossy().into_owned()
                )
            )),
            Err(error) => log(&format!(
                "Could not delete old hosts backup {obsolete}: {error}"
            )),
        }
    }
}

fn update_error(error: &std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::PermissionDenied {
        "Administrator access to the hosts file was denied.".to_owned()
    } else {
        format!("The hosts file could not be updated: {error}")
    }
}
