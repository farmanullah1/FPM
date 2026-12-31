// SPDX-License-Identifier: GPL-3.0-or-later
//! Safe Smart Folder Organizer: preview -> approve -> move into category subfolders
//! -> undo manifest. Strictly refuses system roots, skips hidden/dot/symlink entries,
//! and never overwrites existing files.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// One planned or completed file move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveEntry {
    pub from: String,
    pub to: String,
    pub category: String,
    pub size_bytes: u64,
}

/// Preview result returned to the UI before any file is touched.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrganizePlan {
    pub root: String,
    pub moves: Vec<MoveEntry>,
    pub counts_by_category: BTreeMap<String, usize>,
    pub skipped: usize,
    pub can_undo: bool,
    pub message: String,
}

/// Saved manifest enabling one-click undo of the last organize run.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UndoManifest {
    root: String,
    moves: Vec<MoveEntry>,
}

/// Result after applying or undoing an organize operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrganizeResult {
    pub count: usize,
    pub failed: usize,
    pub can_undo: bool,
    pub message: String,
}

const BLOCKED_SUBSTRINGS: [&str; 6] = [
    "\\windows\\",
    "\\program files\\",
    "\\program files (x86)\\",
    "\\programdata\\",
    "\\system32\\",
    "\\syswow64\\",
];

/// Maps a file extension (lowercase, no leading dot) to a clean subfolder name.
#[must_use]
pub fn category_for_extension(ext: &str) -> &'static str {
    match ext {
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "md" | "rtf" | "csv"
        | "odt" | "ods" => "Documents",
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "ico" | "heic" | "tiff" => {
            "Images"
        }
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "m4v" => "Videos",
        "mp3" | "wav" | "flac" | "m4a" | "ogg" | "aac" | "wma" => "Audio",
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "bz2" => "Archives",
        "exe" | "msi" | "msix" | "appx" | "cab" => "Installers",
        "rs" | "cs" | "py" | "js" | "ts" | "jsx" | "tsx" | "html" | "css" | "json" | "toml"
        | "yaml" | "yml" | "xml" | "sql" | "sh" | "ps1" => "Code",
        _ => "Other",
    }
}

/// Validates that `root` is an existing, non-system user directory.
pub fn validate_target_dir(root: &Path) -> Result<PathBuf, String> {
    if !root.exists() {
        return Err("That folder does not exist.".to_owned());
    }
    if !root.is_dir() {
        return Err("That path is not a folder.".to_owned());
    }
    let canonical = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    // Refuse drive roots like C:\ or /
    if canonical.parent().is_none() {
        return Err("Organizing a drive root is not allowed.".to_owned());
    }
    let norm = format!("{}\\", canonical.to_string_lossy().to_lowercase());
    for blocked in BLOCKED_SUBSTRINGS {
        if norm.contains(blocked) {
            return Err("System and Program Files folders cannot be organized.".to_owned());
        }
    }
    Ok(canonical)
}

fn manifest_path() -> PathBuf {
    crate::shell::data_dir()
        .join("organizer")
        .join("last-undo.json")
}

/// Returns true if an undo manifest exists on disk.
#[must_use]
pub fn has_undo_manifest() -> bool {
    manifest_path().is_file()
}

/// Finds a non-colliding destination path (`name (1).ext`, `name (2).ext`, ...).
fn unique_destination(dir: &Path, file_name: &str) -> PathBuf {
    let candidate = dir.join(file_name);
    if !candidate.exists() {
        return candidate;
    }
    let path = Path::new(file_name);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    for index in 1..10_000_u32 {
        let numbered = if ext.is_empty() {
            format!("{stem} ({index})")
        } else {
            format!("{stem} ({index}).{ext}")
        };
        let next = dir.join(numbered);
        if !next.exists() {
            return next;
        }
    }
    candidate
}

/// Scans only top-level loose files in `root` and returns a safe move preview.
pub fn preview_folder(root: &Path) -> Result<OrganizePlan, String> {
    let safe_root = validate_target_dir(root)?;
    let mut moves = Vec::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut skipped = 0_usize;

    let entries = fs::read_dir(&safe_root).map_err(|e| format!("Could not read folder: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            skipped += 1;
            continue;
        };
        if !meta.is_file() || meta.file_type().is_symlink() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            skipped += 1;
            continue;
        };
        if name.starts_with('.') || name.eq_ignore_ascii_case("desktop.ini") {
            skipped += 1;
            continue;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let category = category_for_extension(&ext);
        let target_dir = safe_root.join(category);
        let dest = unique_destination(&target_dir, name);
        *counts.entry(category.to_owned()).or_insert(0) += 1;
        moves.push(MoveEntry {
            from: path.to_string_lossy().into_owned(),
            to: dest.to_string_lossy().into_owned(),
            category: category.to_owned(),
            size_bytes: meta.len(),
        });
    }

    moves.sort_by(|a, b| {
        a.category
            .cmp(&b.category)
            .then_with(|| a.from.cmp(&b.from))
    });
    let message = if moves.is_empty() {
        "No loose files found to organize.".to_owned()
    } else {
        format!(
            "Ready to sort {} file(s) into {} category folder(s). Review before applying.",
            moves.len(),
            counts.len()
        )
    };
    Ok(OrganizePlan {
        root: safe_root.to_string_lossy().into_owned(),
        moves,
        counts_by_category: counts,
        skipped,
        can_undo: has_undo_manifest(),
        message,
    })
}

/// Applies the organizer plan and writes an undo manifest to `manifest_file`.
pub fn apply_folder_with_manifest(
    root: &Path,
    manifest_file: &Path,
) -> Result<OrganizeResult, String> {
    let plan = preview_folder(root)?;
    if plan.moves.is_empty() {
        return Ok(OrganizeResult {
            count: 0,
            failed: 0,
            can_undo: manifest_file.is_file(),
            message: plan.message,
        });
    }
    let mut completed = Vec::new();
    let mut failed = 0_usize;
    for entry in plan.moves {
        let from = PathBuf::from(&entry.from);
        let to = PathBuf::from(&entry.to);
        if let Some(parent) = to.parent()
            && fs::create_dir_all(parent).is_err()
        {
            failed += 1;
            continue;
        }
        let final_dest = if to.exists() {
            let name = to.file_name().and_then(|s| s.to_str()).unwrap_or("file");
            unique_destination(to.parent().unwrap_or(root), name)
        } else {
            to
        };
        if fs::rename(&from, &final_dest).is_ok() {
            completed.push(MoveEntry {
                from: entry.from,
                to: final_dest.to_string_lossy().into_owned(),
                category: entry.category,
                size_bytes: entry.size_bytes,
            });
        } else {
            failed += 1;
        }
    }
    if !completed.is_empty() {
        if let Some(parent) = manifest_file.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let manifest = UndoManifest {
            root: plan.root,
            moves: completed.clone(),
        };
        let json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| format!("Failed to serialize undo manifest: {e}"))?;
        fs::write(manifest_file, json).map_err(|e| format!("Failed to save undo log: {e}"))?;
    }
    let message = if failed == 0 {
        format!(
            "Organized {} file(s). You can undo this anytime.",
            completed.len()
        )
    } else {
        format!(
            "Organized {} file(s) ({} skipped or locked).",
            completed.len(),
            failed
        )
    };
    Ok(OrganizeResult {
        count: completed.len(),
        failed,
        can_undo: !completed.is_empty() || manifest_file.is_file(),
        message,
    })
}

/// Restores all files from `manifest_file` back to their original paths.
pub fn undo_with_manifest(manifest_file: &Path) -> Result<OrganizeResult, String> {
    if !manifest_file.is_file() {
        return Err("No recent organize run to undo.".to_owned());
    }
    let raw =
        fs::read_to_string(manifest_file).map_err(|e| format!("Could not read undo log: {e}"))?;
    let manifest: UndoManifest =
        serde_json::from_str(&raw).map_err(|e| format!("Undo log is invalid: {e}"))?;
    let mut restored = 0_usize;
    let mut failed = 0_usize;
    for entry in manifest.moves.iter().rev() {
        let current = PathBuf::from(&entry.to);
        let original = PathBuf::from(&entry.from);
        if !current.exists() || original.exists() {
            failed += 1;
            continue;
        }
        if fs::rename(&current, &original).is_ok() {
            restored += 1;
            if let Some(parent) = current.parent() {
                // Remove empty category subfolder cleanly; ignores non-empty folders.
                let _ = fs::remove_dir(parent);
            }
        } else {
            failed += 1;
        }
    }
    let _ = fs::remove_file(manifest_file);
    Ok(OrganizeResult {
        count: restored,
        failed,
        can_undo: false,
        message: format!("Restored {restored} file(s) back to their original locations."),
    })
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn organizer_preview(folder: String) -> Result<String, String> {
    let plan = preview_folder(Path::new(folder.trim()))?;
    serde_json::to_string(&plan).map_err(|e| e.to_string())
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn organizer_apply(folder: String) -> Result<String, String> {
    let result = apply_folder_with_manifest(Path::new(folder.trim()), &manifest_path())?;
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn organizer_undo() -> Result<String, String> {
    let result = undo_with_manifest(&manifest_path())?;
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fpm_organizer_test_{}_{}",
            name,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn preview_apply_and_undo_round_trip() {
        let root = temp_dir("roundtrip");
        let manifest = root.join("undo.json");
        fs::write(root.join("report.pdf"), "pdf").unwrap();
        fs::write(root.join("photo.png"), "png").unwrap();
        fs::write(root.join(".hidden"), "dot").unwrap();

        let plan = preview_folder(&root).unwrap();
        assert_eq!(plan.moves.len(), 2);
        assert_eq!(plan.skipped, 1);

        let applied = apply_folder_with_manifest(&root, &manifest).unwrap();
        assert_eq!(applied.count, 2);
        assert!(root.join("Documents").join("report.pdf").is_file());
        assert!(root.join("Images").join("photo.png").is_file());
        assert!(root.join(".hidden").is_file());

        let undone = undo_with_manifest(&manifest).unwrap();
        assert_eq!(undone.count, 2);
        assert!(root.join("report.pdf").is_file());
        assert!(root.join("photo.png").is_file());
        assert!(!root.join("Documents").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn refuses_system_and_missing_dirs() {
        assert!(validate_target_dir(Path::new("C:\\Windows\\System32")).is_err());
        assert!(validate_target_dir(Path::new("C:\\nonexistent_fpm_dir_999")).is_err());
    }

    #[test]
    fn handles_name_collision_without_overwrite() {
        let root = temp_dir("collision");
        let manifest = root.join("undo.json");
        fs::create_dir_all(root.join("Documents")).unwrap();
        fs::write(root.join("Documents").join("notes.txt"), "existing").unwrap();
        fs::write(root.join("notes.txt"), "new").unwrap();

        let applied = apply_folder_with_manifest(&root, &manifest).unwrap();
        assert_eq!(applied.count, 1);
        assert_eq!(
            fs::read_to_string(root.join("Documents").join("notes.txt")).unwrap(),
            "existing"
        );
        assert_eq!(
            fs::read_to_string(root.join("Documents").join("notes (1).txt")).unwrap(),
            "new"
        );

        let _ = fs::remove_dir_all(&root);
    }
}
