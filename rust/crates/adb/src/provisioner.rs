// SPDX-License-Identifier: GPL-3.0-or-later
//! Consent-gated platform-tools provisioner with an injected package source
//! (C# `Services/Android/AdbProvisioner.cs`).
//!
//! No network client lives here. `AdbPackageSource` is implemented outside this crate only
//! after an owner-approved network allow-list entry; this module keeps the consent, pinned
//! SHA-256, staging and signature checks testable with fakes and temp directories.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::{AdbPackage, AdbProvisionResult, AdbStatusKind};
use crate::service::AdbSignatureVerifier;

/// Download and extraction boundary for platform-tools.
pub trait AdbPackageSource {
    /// Downloads `url` to `destination`.
    ///
    /// # Errors
    /// Returns the source error text, or `cancelled` when the download was cancelled.
    fn download(&mut self, url: &str, destination: &Path) -> Result<(), String>;

    /// Extracts only `platform-tools/` entries from `archive` into `destination`.
    ///
    /// # Errors
    /// Returns the source error text, or `cancelled` when the extraction was cancelled.
    fn extract_platform_tools(&mut self, archive: &Path, destination: &Path) -> Result<(), String>;
}

/// Installs the pinned platform-tools archive after consent.
pub trait AdbProvisioner {
    /// Installs platform-tools when `consented` is true.
    fn install(&mut self, consented: bool) -> AdbProvisionResult;
}

/// The only download path for platform-tools, with injected source and verifier.
pub struct PlatformToolsProvisioner {
    source: Box<dyn AdbPackageSource>,
    signature_verifier: Box<dyn AdbSignatureVerifier>,
    tools_directory: String,
    expected_sha256: String,
    work_root: PathBuf,
}

static WORK_COUNTER: AtomicU64 = AtomicU64::new(1);

impl PlatformToolsProvisioner {
    /// Creates a provisioner rooted at `tools_directory`; `expected_sha256` defaults to the pin.
    #[must_use]
    pub fn new(
        source: Box<dyn AdbPackageSource>,
        signature_verifier: Box<dyn AdbSignatureVerifier>,
        tools_directory: String,
        expected_sha256: Option<String>,
    ) -> Self {
        Self {
            source,
            signature_verifier,
            tools_directory,
            expected_sha256: expected_sha256.unwrap_or_else(|| AdbPackage::SHA256.to_owned()),
            work_root: std::env::temp_dir(),
        }
    }

    /// Overrides the temporary work root (tests use a temp folder).
    #[must_use]
    pub fn with_work_root(mut self, work_root: PathBuf) -> Self {
        self.work_root = work_root;
        self
    }

    fn work_directory(&self) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let counter = WORK_COUNTER.fetch_add(1, Ordering::Relaxed);
        self.work_root.join(format!("fpm-adb-{nanos:x}{counter:x}"))
    }
}

impl AdbProvisioner for PlatformToolsProvisioner {
    #[allow(clippy::too_many_lines)]
    fn install(&mut self, consented: bool) -> AdbProvisionResult {
        if !consented {
            return AdbProvisionResult {
                kind: AdbStatusKind::Declined,
                executable_path: None,
                message: "No consent was given; no download was attempted.".to_owned(),
            };
        }
        let work = self.work_directory();
        let archive = work.join(AdbPackage::ARCHIVE_NAME);
        let staging = work.join("platform-tools");
        let outcome = self.install_in(&work, &archive, &staging);
        let _ = fs::remove_dir_all(&work);
        outcome
    }
}

impl PlatformToolsProvisioner {
    fn install_in(&mut self, work: &Path, archive: &Path, staging: &Path) -> AdbProvisionResult {
        let failed = |message: String| AdbProvisionResult {
            kind: AdbStatusKind::DownloadFailed,
            executable_path: None,
            message,
        };
        if let Err(error) = fs::create_dir_all(work) {
            return failed(format!("Platform-tools could not be installed: {error}"));
        }
        if let Err(error) = self.source.download(AdbPackage::DOWNLOAD_URL, archive) {
            return if error.eq_ignore_ascii_case("cancelled") {
                AdbProvisionResult {
                    kind: AdbStatusKind::DownloadFailed,
                    executable_path: None,
                    message: "The platform-tools download was cancelled.".to_owned(),
                }
            } else {
                failed(format!("Platform-tools could not be installed: {error}"))
            };
        }
        let actual = match sha256_file(archive) {
            Ok(hash) => hash,
            Err(error) => return failed(format!("Platform-tools could not be installed: {error}")),
        };
        if !actual.eq_ignore_ascii_case(&self.expected_sha256) {
            return AdbProvisionResult {
                kind: AdbStatusKind::ChecksumMismatch,
                executable_path: None,
                message: format!(
                    "Platform-tools SHA-256 was {actual}; expected {}.",
                    self.expected_sha256
                ),
            };
        }
        if let Err(error) = fs::create_dir_all(staging) {
            return failed(format!("Platform-tools could not be installed: {error}"));
        }
        if let Err(error) = self.source.extract_platform_tools(archive, staging) {
            return if error.eq_ignore_ascii_case("cancelled") {
                AdbProvisionResult {
                    kind: AdbStatusKind::DownloadFailed,
                    executable_path: None,
                    message: "The platform-tools download was cancelled.".to_owned(),
                }
            } else {
                failed(format!("Platform-tools could not be installed: {error}"))
            };
        }
        let staged_adb = staging.join("adb.exe");
        let staged_text = staged_adb.to_string_lossy().into_owned();
        if !staged_adb.is_file() || !self.signature_verifier.is_google_signed(&staged_text) {
            return AdbProvisionResult {
                kind: AdbStatusKind::Unverified,
                executable_path: None,
                message: "The extracted adb.exe is not Google-signed; nothing was installed."
                    .to_owned(),
            };
        }
        let tools_root = PathBuf::from(&self.tools_directory);
        let target = tools_root.join("platform-tools");
        if let Err(error) = fs::create_dir_all(&tools_root) {
            return failed(format!("Platform-tools could not be installed: {error}"));
        }
        if let Err(error) = replace_directory(staging, &target) {
            return failed(format!("Platform-tools could not be installed: {error}"));
        }
        let installed = target.join("adb.exe");
        AdbProvisionResult {
            kind: AdbStatusKind::Ready,
            executable_path: Some(installed.to_string_lossy().into_owned()),
            message: format!(
                "Installed Google platform-tools {} at {}.",
                AdbPackage::VERSION,
                target.to_string_lossy()
            ),
        }
    }
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let mut file = File::open(path).map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 8192];
    loop {
        let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finalize();
    Ok(crate::hex::encode(&digest))
}

fn replace_directory(staging: &Path, target: &Path) -> Result<(), String> {
    let old = target.with_file_name(format!(
        "{}.old-{:x}",
        target.file_name().map_or_else(
            || "platform-tools".to_owned(),
            |name| name.to_string_lossy().into_owned()
        ),
        WORK_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let had_target = target.is_dir();
    if had_target {
        fs::rename(target, &old).map_err(|error| error.to_string())?;
    }
    match fs::rename(staging, target) {
        Ok(()) => {
            if had_target {
                let _ = fs::remove_dir_all(&old);
            }
            Ok(())
        }
        Err(error) => {
            if !target.exists() && old.exists() {
                let _ = fs::rename(&old, target);
            }
            Err(error.to_string())
        }
    }
}

/// Normalizes a zip entry name to a relative path below `platform-tools/`.
/// Returns `Ok(None)` for entries outside `platform-tools/`; rejects traversal as the oracle does.
///
/// # Errors
/// Returns an error when an entry leaves the `platform-tools` folder.
pub fn normalize_platform_tools_entry(entry_name: &str) -> Result<Option<String>, String> {
    let normalized = entry_name.replace('\\', "/");
    let lower = normalized.to_ascii_lowercase();
    let Some(rest) = lower
        .starts_with("platform-tools/")
        .then(|| normalized["platform-tools/".len()..].trim_start_matches('/'))
    else {
        return Ok(None);
    };
    if rest.is_empty() {
        return Ok(None);
    }
    let path = Path::new(rest);
    if path.is_absolute()
        || path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
        || rest.contains(':')
    {
        return Err("The archive contains a path outside platform-tools.".to_owned());
    }
    Ok(Some(rest.to_owned()))
}
