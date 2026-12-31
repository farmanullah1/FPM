// SPDX-License-Identifier: GPL-3.0-or-later
//! Native-messaging browser integration service ported from `BrowserIntegrationService.cs`
//! (card V10-R5-03). Registers only per-user `HKCU\...` keys, writes the two manifests, reads
//! every value back before claiming success, and removes exactly what it wrote.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use crate::downloads_browser::{
    self, BrowserFamily, BrowserRowPayload, HOST_NAME, TARGETS, build_chromium_manifest,
    build_firefox_manifest, is_chromium_extension_id, read_chromium_extension_id,
};

/// Result of an install or remove action, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrationResult {
    /// True only when every step and read-back verification succeeded.
    pub succeeded: bool,
    /// User-facing summary message.
    pub message: String,
    /// Ordered step-by-step audit lines.
    pub actions: Vec<String>,
}

/// Status snapshot returned by [`BrowserIntegrationService::read`].
#[derive(Debug, Clone)]
pub struct IntegrationStatus {
    /// All six browser rows with their current registered values.
    pub browsers: Vec<BrowserRowPayload>,
    /// Folder containing both manifests.
    pub manifest_folder: String,
    /// Whether `fpm-nmhost.exe` exists beside the app executable.
    pub host_present: bool,
    /// Chromium extension id read back from the existing manifest, if any.
    pub chromium_extension_id: Option<String>,
}

impl IntegrationStatus {
    /// True if at least one browser key points at FPM's manifest.
    #[must_use]
    pub fn any_registered(&self) -> bool {
        self.browsers.iter().any(|row| row.is_registered)
    }
}

/// Minimal per-user registry seam so unit tests never touch the real registry.
pub trait NativeMessagingRegistry {
    /// Reads the default string value of `key_path`.
    fn read(&self, key_path: &str) -> Option<String>;
    /// Writes the default string value of `key_path`.
    ///
    /// # Errors
    /// Returns an error when the key is outside `HKCU\` or the write fails.
    fn write(&mut self, key_path: &str, value: &str) -> Result<(), String>;
    /// Deletes `key_path`; returns `Ok(false)` when absent.
    ///
    /// # Errors
    /// Returns an error when the key is outside `HKCU\` or deletion fails.
    fn delete(&mut self, key_path: &str) -> Result<bool, String>;
}

/// Production Windows registry adapter locked to `HKCU\`.
#[cfg(windows)]
pub struct WindowsHkcuRegistry;

#[cfg(windows)]
impl NativeMessagingRegistry for WindowsHkcuRegistry {
    fn read(&self, key_path: &str) -> Option<String> {
        fpm_win::hkcu_default_get(key_path).ok().flatten()
    }

    fn write(&mut self, key_path: &str, value: &str) -> Result<(), String> {
        fpm_win::hkcu_default_set(key_path, value)
    }

    fn delete(&mut self, key_path: &str) -> Result<bool, String> {
        fpm_win::hkcu_delete_key_tree(key_path)
    }
}

/// Manages the two manifests and six per-user native-messaging keys.
pub struct BrowserIntegrationService<'a, R: NativeMessagingRegistry> {
    registry: &'a mut R,
    manifest_folder: PathBuf,
    host_path: PathBuf,
}

impl<'a, R: NativeMessagingRegistry> BrowserIntegrationService<'a, R> {
    /// Creates a new service targeting `manifest_folder` and `host_path`.
    pub fn new(registry: &'a mut R, manifest_folder: PathBuf, host_path: PathBuf) -> Self {
        Self {
            registry,
            manifest_folder,
            host_path,
        }
    }

    /// Reads the current registry keys and manifests.
    #[must_use]
    pub fn read(&self) -> IntegrationStatus {
        let chromium_manifest = self.manifest_file(BrowserFamily::Chromium);
        let firefox_manifest = self.manifest_file(BrowserFamily::Firefox);
        let browsers = TARGETS
            .iter()
            .map(|target| {
                let manifest = match target.family {
                    BrowserFamily::Firefox => &firefox_manifest,
                    BrowserFamily::Chromium => &chromium_manifest,
                };
                let manifest_text = manifest.to_string_lossy().into_owned();
                let registered_value = self.registry.read(target.registry_key_path);
                let is_registered = registered_value
                    .as_deref()
                    .is_some_and(|val| val.eq_ignore_ascii_case(&manifest_text));
                let family = match target.family {
                    BrowserFamily::Chromium => "Chromium",
                    BrowserFamily::Firefox => "Firefox",
                };
                BrowserRowPayload {
                    browser: target.browser,
                    family,
                    registry_key_path: target.registry_key_path,
                    manifest_path: manifest_text,
                    registered_value,
                    is_registered,
                }
            })
            .collect();
        let chromium_extension_id = std::fs::read_to_string(&chromium_manifest)
            .ok()
            .and_then(|text| read_chromium_extension_id(&text));
        IntegrationStatus {
            browsers,
            manifest_folder: self.manifest_folder.to_string_lossy().into_owned(),
            host_present: self.host_path.is_file(),
            chromium_extension_id,
        }
    }

    /// Writes both manifests and all six `HKCU` keys, verifying each value by read-back.
    pub fn install(&mut self, extension_id: &str) -> IntegrationResult {
        if !self.host_path.is_file() {
            return failure(
                "The native messaging host is not in the application folder. Reinstall FPM to restore fpm-nmhost.exe, then try again.",
                Vec::new(),
            );
        }
        let id = extension_id.trim();
        if !is_chromium_extension_id(id) {
            return failure(
                "The Chromium extension id is 32 letters from a to p. Open chrome://extensions, turn on Developer mode and copy the id of FPM Downloads Bridge.",
                Vec::new(),
            );
        }
        let chromium_manifest = self.manifest_file(BrowserFamily::Chromium);
        let firefox_manifest = self.manifest_file(BrowserFamily::Firefox);
        let host_text = self.host_path.to_string_lossy();
        let mut actions = Vec::new();

        if let Err(err) = std::fs::create_dir_all(&self.manifest_folder) {
            return failure(
                format!("The integration could not be registered: {err}"),
                actions,
            );
        }
        let chromium_body = match build_chromium_manifest(&host_text, id) {
            Ok(body) => body,
            Err(err) => return failure(err, actions),
        };
        let firefox_body = match build_firefox_manifest(&host_text) {
            Ok(body) => body,
            Err(err) => return failure(err, actions),
        };
        if let Err(err) = std::fs::write(&chromium_manifest, chromium_body) {
            return failure(
                format!("The integration could not be registered: {err}"),
                actions,
            );
        }
        if let Err(err) = std::fs::write(&firefox_manifest, firefox_body) {
            return failure(
                format!("The integration could not be registered: {err}"),
                actions,
            );
        }
        actions.push(format!("Wrote {}", chromium_manifest.display()));
        actions.push(format!("Wrote {}", firefox_manifest.display()));

        for target in TARGETS {
            let manifest = match target.family {
                BrowserFamily::Firefox => &firefox_manifest,
                BrowserFamily::Chromium => &chromium_manifest,
            };
            let manifest_text = manifest.to_string_lossy().into_owned();
            if let Err(err) = self
                .registry
                .write(target.registry_key_path, &manifest_text)
            {
                return failure(
                    format!("The integration could not be registered: {err}"),
                    actions,
                );
            }
            let read_back = self.registry.read(target.registry_key_path);
            if !read_back
                .as_deref()
                .is_some_and(|val| val.eq_ignore_ascii_case(&manifest_text))
            {
                return failure(
                    format!(
                        "{} did not keep the value it was given ({}). Nothing else was changed; run Remove integration to clean up.",
                        target.browser, target.registry_key_path
                    ),
                    actions,
                );
            }
            actions.push(format!(
                "{} = {} (read back and verified)",
                target.registry_key_path, manifest_text
            ));
        }

        IntegrationResult {
            succeeded: true,
            message: format!(
                "Registered with {} browsers under the current user. Remove integration deletes every key this wrote.",
                TARGETS.len()
            ),
            actions,
        }
    }

    /// Removes the six keys, both manifests (when no matching key remains), and the empty folder.
    pub fn remove(&mut self) -> IntegrationResult {
        let mut actions = Vec::new();
        let mut removed_keys = 0_usize;

        for target in TARGETS {
            match self.registry.delete(target.registry_key_path) {
                Ok(true) => {
                    removed_keys += 1;
                    actions.push(format!("Removed {}", target.registry_key_path));
                }
                Ok(false) => {}
                Err(err) => {
                    return failure(
                        format!(
                            "The key {} could not be removed: {err}",
                            target.registry_key_path
                        ),
                        actions,
                    );
                }
            }
        }

        let mut removed_files = 0_usize;
        if !self.still_registered(BrowserFamily::Chromium) {
            removed_files += self.delete_manifest(BrowserFamily::Chromium, &mut actions);
        }
        if !self.still_registered(BrowserFamily::Firefox) {
            removed_files += self.delete_manifest(BrowserFamily::Firefox, &mut actions);
        }
        if removed_files > 0
            && self.manifest_folder.is_dir()
            && std::fs::read_dir(&self.manifest_folder)
                .is_ok_and(|mut entries| entries.next().is_none())
            && std::fs::remove_dir(&self.manifest_folder).is_ok()
        {
            actions.push(format!(
                "Removed empty folder {}",
                self.manifest_folder.display()
            ));
        }

        let message = if removed_keys == 0 && removed_files == 0 {
            "Nothing was registered, so there was nothing to remove.".to_owned()
        } else {
            let key_word = if removed_keys == 1 { "key" } else { "keys" };
            let file_word = if removed_files == 1 { "file" } else { "files" };
            format!(
                "Removed {removed_keys} registry {key_word} and {removed_files} manifest {file_word}. No browser key was left behind."
            )
        };
        IntegrationResult {
            succeeded: true,
            message,
            actions,
        }
    }

    fn manifest_file(&self, family: BrowserFamily) -> PathBuf {
        let name = match family {
            BrowserFamily::Firefox => format!("{HOST_NAME}.firefox.json"),
            BrowserFamily::Chromium => format!("{HOST_NAME}.chromium.json"),
        };
        self.manifest_folder.join(name)
    }

    fn still_registered(&self, family: BrowserFamily) -> bool {
        let target_family = match family {
            BrowserFamily::Chromium => "Chromium",
            BrowserFamily::Firefox => "Firefox",
        };
        self.read()
            .browsers
            .into_iter()
            .any(|row| row.family == target_family && row.registered_value.is_some())
    }

    fn delete_manifest(&self, family: BrowserFamily, actions: &mut Vec<String>) -> usize {
        let path = self.manifest_file(family);
        if !path.exists() {
            return 0;
        }
        match std::fs::remove_file(&path) {
            Ok(()) => {
                actions.push(format!("Removed {}", path.display()));
                1
            }
            Err(err) => {
                actions.push(format!("{} could not be removed: {err}", path.display()));
                0
            }
        }
    }
}

fn failure(message: impl Into<String>, actions: Vec<String>) -> IntegrationResult {
    IntegrationResult {
        succeeded: false,
        message: message.into(),
        actions,
    }
}

/// Returns the default `manifest_folder` under `local_app_data`.
#[must_use]
pub fn default_manifest_folder(local_app_data: &Path) -> PathBuf {
    downloads_browser::manifest_folder(local_app_data)
}
