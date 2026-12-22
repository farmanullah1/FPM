// SPDX-License-Identifier: GPL-3.0-or-later
//! Schema version inspection and backup-protected upgrade helpers.
//!
//! Mirrors `PCManager.Core.Persistence.SchemaMigrations` (card V9-74).

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::SettingsError;

/// The settings schema shape this build writes.
pub const CURRENT_SCHEMA_VERSION: i32 = 1;

/// Reads `schemaVersion` (ASCII case-insensitive) from a JSON document.
///
/// Returns `0` when the input is blank or omits `schemaVersion` (legacy 1.0 files that must be
/// migrated), and `-1` when the text is not a JSON object or the field is not a valid `i32`.
#[must_use]
pub fn read_schema_version(json: &str) -> i32 {
    if json.trim().is_empty() {
        return 0;
    }

    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(json) else {
        return -1;
    };

    for (key, value) in &map {
        if !key.eq_ignore_ascii_case("schemaVersion") {
            continue;
        }
        return value
            .as_i64()
            .and_then(|v| i32::try_from(v).ok())
            .unwrap_or(-1);
    }

    0
}

/// Copies `path` to `<name>.v<from_version>.bak` and then runs `upgrade`.
///
/// Returns `Ok(None)` if `path` does not exist. If the backup cannot be written, `upgrade` is
/// never called. If `upgrade` returns an error, the original bytes are restored and the backup
/// file is left in place.
///
/// # Errors
///
/// Returns [`SettingsError::BackupFailed`] if the backup cannot be created,
/// [`SettingsError::Io`] if reading the original file fails, or
/// [`SettingsError::UpgradeFailed`] if `upgrade` returns an error.
pub fn try_upgrade_file<F>(
    path: &Path,
    from_version: i32,
    upgrade: F,
) -> Result<Option<PathBuf>, SettingsError>
where
    F: FnOnce(&Path) -> Result<(), String>,
{
    if !path.exists() {
        return Ok(None);
    }

    let original = fs::read(path).map_err(|source| SettingsError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let mut backup_os = path.as_os_str().to_os_string();
    backup_os.push(format!(".v{from_version}.bak"));
    let backup = PathBuf::from(backup_os);

    fs::write(&backup, &original).map_err(|source| SettingsError::BackupFailed {
        path: path.to_path_buf(),
        source,
    })?;

    if let Err(message) = upgrade(path) {
        let _ = fs::write(path, &original);
        return Err(SettingsError::UpgradeFailed {
            path: path.to_path_buf(),
            message,
        });
    }

    Ok(Some(backup))
}
