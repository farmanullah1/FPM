// SPDX-License-Identifier: GPL-3.0-or-later
//! File-system helpers for quarantine (card V10-R2-04): forbidden locations and file names,
//! lexical full paths, SHA-256 hashing with a budget and a timestamp-preserving move.

use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::json_list::{ListError, read_list};
use crate::quarantine_models::QuarantineEntry;

/// Files above this size are recorded without a hash, matching C# `HashLimitBytes`.
pub(crate) const HASH_LIMIT_BYTES: u64 = 4 * 1024 * 1024;

/// Extensions never quarantined (databases, keys and certificate material).
const FORBIDDEN_EXTENSIONS: &[&str] = &[
    ".db", ".db3", ".sqlite", ".sqlite3", ".mdf", ".ldf", ".pfx", ".p12", ".key", ".kdbx", ".pem",
    ".crt", ".ovpn", ".env",
];

/// Name fragments never quarantined (cookies, logins and session files).
const FORBIDDEN_NAME_FRAGMENTS: &[&str] = &[
    "cookies",
    "login data",
    "logins.json",
    "web data",
    "key4.db",
    "key3.db",
    "password",
    "credential",
    "session store",
    "indexeddb",
    "local storage",
];

/// Reads Windows, Program Files and Program Files (x86) from the environment and the temp
/// fallback when a variable is missing.
#[must_use]
pub(crate) fn forbidden_roots() -> Vec<String> {
    let mut roots: Vec<String> = Vec::new();
    for name in ["SystemRoot", "WINDIR", "ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(value) = std::env::var_os(name)
            && let Ok(text) = value.into_string()
            && !text.trim().is_empty()
            && !roots.iter().any(|root| root.eq_ignore_ascii_case(&text))
        {
            roots.push(text);
        }
    }
    roots
}

/// True when the path is under Windows, Program Files, Program Files (x86), has no file name or
/// cannot be turned into a full path.
#[must_use]
pub(crate) fn is_forbidden_location(path: &str, forbidden_roots: &[String]) -> bool {
    let Some(candidate) = full_path(path) else {
        return true;
    };
    if candidate.file_name().is_none() {
        return true;
    }
    let candidate_text = candidate.to_string_lossy().into_owned();
    forbidden_roots
        .iter()
        .any(|root| is_inside(&candidate_text, root))
}

/// True when the extension or name looks like a database, credential or session file.
#[must_use]
pub(crate) fn is_forbidden_file(path: &str) -> bool {
    let name = file_name_of_path(path);
    let lowered = name.to_lowercase();
    let extension = match lowered.rfind('.') {
        Some(index) if index != lowered.len() - 1 => lowered[index..].to_owned(),
        _ => String::new(),
    };
    FORBIDDEN_EXTENSIONS.contains(&extension.as_str())
        || FORBIDDEN_NAME_FRAGMENTS
            .iter()
            .any(|fragment| lowered.contains(fragment))
}

fn file_name_of_path(path: &str) -> String {
    path.trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_owned()
}

/// Lexical absolute path (like C# `Path.GetFullPath`) without touching the disk.
#[must_use]
pub(crate) fn full_path(path: &str) -> Option<PathBuf> {
    let raw = Path::new(path);
    let absolute = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(raw)
    };
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    Some(out)
}

/// True when `path` equals `root` or lies below it (case-insensitive).
#[must_use]
pub(crate) fn is_inside(path: &str, root: &str) -> bool {
    let candidate = normalize_for_compare(path);
    let parent = normalize_for_compare(root);
    if candidate == parent {
        return true;
    }
    let prefix = if parent.ends_with('\\') || parent.ends_with('/') {
        parent
    } else {
        format!("{parent}{sep}", sep = std::path::MAIN_SEPARATOR)
    };
    candidate.starts_with(&prefix)
}

fn normalize_for_compare(path: &str) -> String {
    let trimmed = path.trim_end_matches(['\\', '/']);
    if trimmed.len() == 2 && trimmed.ends_with(':') {
        format!("{}\\", trimmed.to_lowercase())
    } else {
        trimmed.to_lowercase().replace('/', "\\")
    }
}

/// Joins a Windows-style relative path onto `root` without normalising `..`.
#[must_use]
pub(crate) fn join_relative(root: &Path, relative: &str) -> PathBuf {
    let mut out = root.to_path_buf();
    for segment in relative.split(['\\', '/']).filter(|part| !part.is_empty()) {
        out.push(segment);
    }
    out
}

/// File name for a path.
#[must_use]
pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// Upper-case SHA-256 of the file, or empty when it is too large, over budget or unreadable.
#[must_use]
pub(crate) fn try_hash(path: &Path, budget: u64) -> String {
    let Ok(metadata) = fs::metadata(path) else {
        return String::new();
    };
    if metadata.len() > HASH_LIMIT_BYTES || metadata.len() > budget {
        return String::new();
    }
    let Ok(mut file) = fs::File::open(path) else {
        return String::new();
    };
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => hasher.update(&buffer[..read]),
            Err(_) => return String::new(),
        }
    }
    let digest: [u8; 32] = hasher.finalize().into();
    let mut text = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(text, "{byte:02X}");
    }
    text
}

/// Moves a file, preserving its last-write time. Within one volume this is a rename; across
/// volumes the copy is written first and the source removed only after the copy exists.
///
/// # Errors
///
/// Returns the underlying I/O error; a failed delete removes the partial copy first.
pub(crate) fn move_file(source: &Path, destination: &Path) -> io::Result<()> {
    if volume_root(source) == volume_root(destination) {
        return fs::rename(source, destination);
    }
    let modified = fs::metadata(source)?.modified()?;
    fs::copy(source, destination)?;
    match fs::remove_file(source) {
        Ok(()) => {
            let handle = fs::OpenOptions::new().write(true).open(destination)?;
            handle.set_modified(modified)?;
            Ok(())
        }
        Err(error) => {
            let _ = fs::remove_file(destination);
            Err(error)
        }
    }
}

fn volume_root(path: &Path) -> String {
    let text = path.to_string_lossy();
    let bytes = text.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return text[..2].to_lowercase();
    }
    if let Some(rest) = text.strip_prefix("\\\\") {
        return rest
            .split('\\')
            .take(2)
            .collect::<Vec<_>>()
            .join("\\")
            .to_lowercase();
    }
    String::new()
}

/// Reads the manifest file; a missing or non-file path is empty, malformed text is an error.
///
/// # Errors
///
/// Returns a human-readable message when the file exists but cannot be read or parsed.
pub(crate) fn read_manifest(path: &Path) -> Result<Vec<QuarantineEntry>, String> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let json = fs::read_to_string(path).map_err(|error| error.to_string())?;
    if json.trim().is_empty() {
        return Err("The manifest is empty.".to_owned());
    }
    match read_list::<QuarantineEntry>(&json) {
        Ok((_, entries)) => Ok(entries
            .into_iter()
            .filter(|entry| !entry.id.trim().is_empty())
            .collect()),
        Err(ListError::Newer) => Err("The manifest was written by a newer FPM.".to_owned()),
        Err(ListError::Shape) => Err("The manifest has an unknown shape.".to_owned()),
    }
}

/// Writes the manifest atomically through `manifest.json.tmp`.
///
/// # Errors
///
/// Returns an error text when the folder cannot be created, written or renamed.
pub(crate) fn write_manifest(path: &Path, entries: &[QuarantineEntry]) -> Result<(), String> {
    let Some(root) = path.parent() else {
        return Err("The quarantine folder is not valid.".to_owned());
    };
    fs::create_dir_all(root).map_err(|error| error.to_string())?;
    let json = crate::json_list::write_list(entries).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, json).map_err(|error| error.to_string())?;
    fs::rename(&temporary, path).map_err(|error| error.to_string())
}
