// SPDX-License-Identifier: GPL-3.0-or-later
//! Journal storage and `.reg` backup text matching `DebloatJournal.cs`.

use std::cmp::Reverse;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::model::{DebloatRunRecord, RegistryValueState};

/// Current journal record schema version.
pub const CURRENT_SCHEMA_VERSION: i64 = 1;

/// Saves and loads run records under a journal directory.
#[derive(Clone, Debug)]
pub struct DebloatJournalStore {
    directory: PathBuf,
    skipped_newer_records: usize,
}

impl DebloatJournalStore {
    /// Creates a store rooted at `directory`.
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
            skipped_newer_records: 0,
        }
    }

    /// Journal directory.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Records skipped because a newer schema wrote them.
    #[must_use]
    pub const fn skipped_newer_records(&self) -> usize {
        self.skipped_newer_records
    }

    /// Writes the record as `{run_id}.json`.
    ///
    /// # Errors
    ///
    /// Returns the filesystem error when the directory or file cannot be written.
    pub fn save(&self, record: &DebloatRunRecord) -> Result<(), String> {
        fs::create_dir_all(&self.directory).map_err(|error| error.to_string())?;
        let path = self.directory.join(format!("{}.json", record.run_id));
        let text = serde_json::to_string_pretty(record).map_err(|error| error.to_string())?;
        fs::write(path, text).map_err(|error| error.to_string())
    }

    /// Returns saved runs newest first, bounded by `limit`, skipping corrupt and newer records.
    #[must_use]
    pub fn load_all(&mut self, limit: usize) -> Vec<DebloatRunRecord> {
        self.skipped_newer_records = 0;
        let Ok(entries) = fs::read_dir(&self.directory) else {
            return Vec::new();
        };
        let mut files: Vec<(SystemTime, PathBuf)> = entries
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .path()
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
            })
            .filter_map(|entry| {
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some((modified, entry.path()))
            })
            .collect();
        files.sort_by_key(|item| Reverse(item.0));
        files.truncate(limit);

        let mut records = Vec::new();
        for (_, path) in files {
            let Ok(text) = fs::read_to_string(path) else {
                continue;
            };
            let Ok(record) = serde_json::from_str::<DebloatRunRecord>(&text) else {
                continue;
            };
            if record.schema_version > CURRENT_SCHEMA_VERSION {
                self.skipped_newer_records += 1;
                continue;
            }
            records.push(record);
        }
        records
    }

    /// Returns the newest saved run.
    pub fn load_latest(&mut self) -> Option<DebloatRunRecord> {
        self.load_all(1).into_iter().next()
    }
}

/// Builds a `.reg` backup of every previous value that existed.
/// `created` is the UTC stamp in `yyyy-MM-dd HH:mm:ss` form.
#[must_use]
pub fn reg_backup(states: &[RegistryValueState], created: &str) -> String {
    let mut text = String::from("Windows Registry Editor Version 5.00\n");
    let _ = writeln!(text, "; FPM debloat backup {created} UTC");

    let mut groups: Vec<((&str, &str), Vec<&RegistryValueState>)> = Vec::new();
    for state in states.iter().filter(|state| state.existed) {
        let key = (state.hive.as_str(), state.path.as_str());
        if let Some((_, group)) = groups
            .iter_mut()
            .find(|(existing, _)| existing.0 == key.0 && existing.1 == key.1)
        {
            group.push(state);
        } else {
            groups.push((key, vec![state]));
        }
    }

    for ((hive, path), group) in groups {
        let full = match hive {
            "HKLM" => format!("HKEY_LOCAL_MACHINE\\{path}"),
            "HKU" => format!("HKEY_USERS\\{path}"),
            _ => format!("HKEY_CURRENT_USER\\{path}"),
        };
        text.push('\n');
        let _ = writeln!(text, "[{full}]");
        for state in group {
            let name = state.name.replace('\\', "\\\\").replace('"', "\\\"");
            let _ = writeln!(text, "\"{name}\"={}", literal(state));
        }
    }
    text
}

fn literal(state: &RegistryValueState) -> String {
    let value = state.value.as_ref();
    match state.value_type.as_str() {
        "DWord" => format!("dword:{:08x}", to_u32(value)),
        "QWord" => format!("hex(b):{:016x}", to_u64(value)),
        "MultiString" => {
            let joined = match value {
                Some(serde_json::Value::Array(items)) => {
                    let mut text = items
                        .iter()
                        .map(|item| item.as_str().unwrap_or("").to_owned())
                        .collect::<Vec<_>>()
                        .join("\0");
                    text.push('\0');
                    text
                }
                _ => String::new(),
            };
            format!("hex(7):{}", hex(&utf16le(&joined)))
        }
        "Binary" => format!("hex:{}", hex(&binary(value))),
        "ExpandString" => format!(
            "hex(2):{}",
            hex(&utf16le(&format!("{}\0", string_value(value))))
        ),
        _ => format!("\"{}\"", escape_string(&string_value(value))),
    }
}

fn string_value(value: Option<&serde_json::Value>) -> String {
    match value {
        Some(serde_json::Value::String(text)) => text.clone(),
        _ => String::new(),
    }
}

fn escape_string(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

fn binary(value: Option<&serde_json::Value>) -> Vec<u8> {
    let Some(serde_json::Value::String(text)) = value else {
        return Vec::new();
    };
    if text.len() % 2 != 0 {
        return Vec::new();
    }
    (0..text.len())
        .step_by(2)
        .filter_map(|index| u8::from_str_radix(&text[index..index + 2], 16).ok())
        .collect()
}

fn to_u32(value: Option<&serde_json::Value>) -> u32 {
    value
        .and_then(serde_json::Value::as_u64)
        .and_then(|number| u32::try_from(number).ok())
        .unwrap_or(0)
}

fn to_u64(value: Option<&serde_json::Value>) -> u64 {
    value.and_then(serde_json::Value::as_u64).unwrap_or(0)
}

fn utf16le(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>()
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(",")
}
