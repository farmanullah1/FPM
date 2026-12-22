// SPDX-License-Identifier: GPL-3.0-or-later
//! Alpha side-by-side identity and one-way v1 data import (card V10-R0-09, plan G1).
//!
//! The alpha (Rust port) build must never overwrite the stable v1 install or its data. It has
//! its own Inno Setup `AppId`, install folder and data directory, and imports a **copy** of the
//! v1 data into its own directory only. Policy: `docs/dev/ALPHA_POLICY.md`.

use std::error::Error;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// Stable v1 Inno Setup `AppId` (never changes; `installer.iss`).
pub const STABLE_APP_ID: &str = "{8A4F2C1E-74B2-4E8F-96E8-9F2B0F1C3A5D}";
/// Alpha Inno Setup `AppId`; distinct from [`STABLE_APP_ID`] so both installs coexist.
pub const ALPHA_APP_ID: &str = "{B7E4D2A9-3C61-4F58-A1D0-6E2F9C4B7A83}";
/// Alpha install folder under Program Files (stable uses `FPM`).
pub const ALPHA_INSTALL_FOLDER: &str = "FPM Alpha";
/// Stable v1 data folder under `%LOCALAPPDATA%`.
pub const STABLE_DATA_FOLDER_NAME: &str = "FPM";
/// Alpha data folder under `%LOCALAPPDATA%`; separate from the v1 folder.
pub const ALPHA_DATA_FOLDER_NAME: &str = "FPM Alpha";

/// Default data folder of the stable v1 build below `local_app_data`.
#[must_use]
pub fn stable_data_dir(local_app_data: &Path) -> PathBuf {
    local_app_data.join(STABLE_DATA_FOLDER_NAME)
}

/// Default data folder of the alpha build below `local_app_data`.
#[must_use]
pub fn alpha_data_dir(local_app_data: &Path) -> PathBuf {
    local_app_data.join(ALPHA_DATA_FOLDER_NAME)
}

/// Summary of a completed one-way import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    /// Regular files copied into the alpha folder.
    pub files_copied: u64,
    /// Total bytes copied.
    pub bytes_copied: u64,
    /// Symbolic links skipped (never followed, so the import cannot leave the v1 folder).
    pub links_skipped: u64,
}

/// Why an import was refused or failed.
#[derive(Debug)]
pub enum ImportError {
    /// The v1 data folder does not exist or is not a directory.
    MissingSource(PathBuf),
    /// The alpha folder overlaps the v1 folder (same path or one inside the other).
    OverlappingPaths {
        /// The v1 data folder passed to the import.
        v1: PathBuf,
        /// The alpha data folder passed to the import.
        alpha: PathBuf,
    },
    /// The alpha folder already has content; the import only fills a new or empty folder.
    DestinationNotEmpty(PathBuf),
    /// A folder or file operation failed.
    Io {
        /// The path involved.
        path: PathBuf,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// The copied file's SHA-256 differs from the v1 source.
    HashMismatch {
        /// The source path whose copy did not verify.
        path: PathBuf,
    },
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSource(path) => {
                write!(f, "v1 data folder not found: {}", path.display())
            }
            Self::OverlappingPaths { v1, alpha } => write!(
                f,
                "alpha data folder {} overlaps v1 data folder {}",
                alpha.display(),
                v1.display()
            ),
            Self::DestinationNotEmpty(path) => {
                write!(f, "alpha data folder is not empty: {}", path.display())
            }
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::HashMismatch { path } => {
                write!(
                    f,
                    "copy of {} does not match the v1 source hash",
                    path.display()
                )
            }
        }
    }
}

impl Error for ImportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Copies the v1 data folder into a new or empty alpha data folder.
///
/// The v1 folder is only read: no file, directory or timestamp under it is changed. Every
/// copied file is verified against the SHA-256 of its v1 source. Symbolic links are skipped.
/// Existing alpha data is never overwritten (the folder must be missing or empty).
///
/// # Errors
///
/// Returns [`ImportError::MissingSource`] when `v1_root` is not a directory,
/// [`ImportError::OverlappingPaths`] when the two folders overlap,
/// [`ImportError::DestinationNotEmpty`] when `alpha_root` already contains entries,
/// [`ImportError::Io`] on a folder or file error, and [`ImportError::HashMismatch`] when a
/// copied file does not match its source.
pub fn import_v1_data(v1_root: &Path, alpha_root: &Path) -> Result<ImportReport, ImportError> {
    if !v1_root.is_dir() {
        return Err(ImportError::MissingSource(v1_root.to_path_buf()));
    }
    let v1 = normalize(v1_root).map_err(|source| ImportError::Io {
        path: v1_root.to_path_buf(),
        source,
    })?;
    let alpha = normalize(alpha_root).map_err(|source| ImportError::Io {
        path: alpha_root.to_path_buf(),
        source,
    })?;
    if same_or_inside(&v1, &alpha) || same_or_inside(&alpha, &v1) {
        return Err(ImportError::OverlappingPaths {
            v1: v1.clone(),
            alpha: alpha.clone(),
        });
    }
    if alpha_root.exists() {
        let mut entries = fs::read_dir(alpha_root).map_err(|source| ImportError::Io {
            path: alpha_root.to_path_buf(),
            source,
        })?;
        if entries.next().is_some() {
            return Err(ImportError::DestinationNotEmpty(alpha_root.to_path_buf()));
        }
    }
    fs::create_dir_all(alpha_root).map_err(|source| ImportError::Io {
        path: alpha_root.to_path_buf(),
        source,
    })?;

    let mut report = ImportReport {
        files_copied: 0,
        bytes_copied: 0,
        links_skipped: 0,
    };
    let mut stack = vec![PathBuf::new()];
    while let Some(relative) = stack.pop() {
        let source_dir = v1_root.join(&relative);
        let target_dir = alpha_root.join(&relative);
        let entries = fs::read_dir(&source_dir).map_err(|source| ImportError::Io {
            path: source_dir.clone(),
            source,
        })?;
        for entry in entries {
            let entry = entry.map_err(|source| ImportError::Io {
                path: source_dir.clone(),
                source,
            })?;
            let file_type = entry.file_type().map_err(|source| ImportError::Io {
                path: entry.path(),
                source,
            })?;
            if file_type.is_symlink() {
                report.links_skipped += 1;
                continue;
            }
            let child = relative.join(entry.file_name());
            if file_type.is_dir() {
                fs::create_dir_all(alpha_root.join(&child)).map_err(|source| ImportError::Io {
                    path: alpha_root.join(&child),
                    source,
                })?;
                stack.push(child);
            } else if file_type.is_file() {
                let copied = copy_verified(&entry.path(), &target_dir.join(entry.file_name()))?;
                report.files_copied += 1;
                report.bytes_copied += copied;
            }
        }
    }
    Ok(report)
}

fn copy_verified(source: &Path, target: &Path) -> Result<u64, ImportError> {
    let bytes = fs::copy(source, target).map_err(|error| ImportError::Io {
        path: source.to_path_buf(),
        source: error,
    })?;
    let source_hash = sha256_file(source)?;
    let target_hash = sha256_file(target)?;
    if source_hash != target_hash {
        return Err(ImportError::HashMismatch {
            path: source.to_path_buf(),
        });
    }
    Ok(bytes)
}

fn sha256_file(path: &Path) -> Result<[u8; 32], ImportError> {
    let mut file = File::open(path).map_err(|source| ImportError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|source| ImportError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().into())
}

/// Absolute path with existing ancestors canonicalized, so missing folders can be compared.
fn normalize(path: &Path) -> io::Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut existing = absolute.as_path();
    let mut missing = Vec::new();
    while !existing.exists() {
        let Some(name) = existing.file_name() else {
            break;
        };
        missing.push(name.to_os_string());
        let Some(parent) = existing.parent() else {
            break;
        };
        existing = parent;
    }
    let mut base = existing.canonicalize()?;
    for part in missing.into_iter().rev() {
        base.push(part);
    }
    Ok(base)
}

/// True when `child` equals `parent` or lies below it (case-insensitive for Windows paths).
fn same_or_inside(child: &Path, parent: &Path) -> bool {
    let child_text = child.to_string_lossy().to_lowercase();
    let parent_text = parent.to_string_lossy().to_lowercase();
    if child_text == parent_text {
        return true;
    }
    let mut prefix = parent_text;
    if !prefix.ends_with(std::path::MAIN_SEPARATOR) {
        prefix.push(std::path::MAIN_SEPARATOR);
    }
    child_text.starts_with(&prefix)
}
