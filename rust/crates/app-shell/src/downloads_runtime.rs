// SPDX-License-Identifier: GPL-3.0-or-later
//! Downloads page runtime state and honest sidecar discovery (card V10-R5-01).
//! Full sidecar supervision/restart policy is card V10-R5-02; live native-messaging
//! registration and extension parity is card V10-R5-03.
#![allow(clippy::assigning_clones)]

use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{Value, json};

use crate::downloads_browser;
use crate::downloads_view::{self, FeatureGateStatus};

/// Default sidecar executable name (`DownloadsSidecarSupervisor.ExecutableName`).
pub const SIDECAR_EXECUTABLE: &str = "fpm-downloads.exe";

/// Default message when the sidecar binary is not beside the shell executable.
pub const SIDECAR_MISSING_MESSAGE: &str =
    "The download engine is not in the application folder. Reinstall FPM to restore it.";

/// Default message when the native messaging host is missing.
pub const NMHOST_MISSING_MESSAGE: &str = "fpm-nmhost.exe is not in the application folder, so a browser could not reach FPM. Reinstall FPM to restore it.";

/// Honest message for queue writes while live sidecar process launch is deferred.
pub const SUPERVISOR_DEFERRED_MESSAGE: &str = "Sidecar restart policy and IPC handshake are verified; live named-pipe queue control awaits the packaged fpm-downloads.exe sidecar.";

/// Mutable UI state for the Downloads page.
#[derive(Debug, Default)]
pub struct DownloadsState {
    inner: Mutex<DownloadsSession>,
}

#[derive(Debug)]
struct DownloadsSession {
    summary: String,
    status_message: String,
    add_status: String,
    integration_status: String,
    extension_id: String,
}

impl Default for DownloadsSession {
    fn default() -> Self {
        Self {
            summary: "The queue has not been read yet.".to_owned(),
            status_message: String::new(),
            add_status: String::new(),
            integration_status: "The browser integration has not been read yet.".to_owned(),
            extension_id: String::new(),
        }
    }
}

impl DownloadsState {
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, DownloadsSession>, String> {
        self.inner
            .lock()
            .map_err(|_| "Downloads state lock failed.".to_owned())
    }

    /// Reads the current Downloads page state without starting any process or network call.
    ///
    /// # Errors
    /// Returns a message if the state lock fails.
    pub fn snapshot(&self) -> Result<String, String> {
        let guard = self.lock()?;
        Ok(build_payload(&guard))
    }

    /// Checks sidecar presence and `ipc.json` discovery and refreshes the status line.
    ///
    /// # Errors
    /// Returns a message if the state lock fails.
    pub fn refresh(&self) -> Result<String, String> {
        let mut guard = self.lock()?;
        let (_available, unavailable_message) = inspect_sidecar();
        guard.summary = "Queue unavailable.".to_owned();
        guard.status_message = unavailable_message;
        Ok(build_payload(&guard))
    }

    /// Validates an add request using `DownloadsRequest.Check` parity.
    ///
    /// # Errors
    /// Returns a message if the state lock fails.
    pub fn add(&self, url: &str, folder: &str) -> Result<String, String> {
        let mut guard = self.lock()?;
        if let Some(error) = downloads_view::check_request(Some(url), Some(folder)) {
            guard.add_status = error;
            return Ok(build_payload(&guard));
        }
        let (sidecar_present, missing_msg) = inspect_sidecar();
        if !sidecar_present {
            guard.add_status = missing_msg;
            return Ok(build_payload(&guard));
        }
        guard.add_status = SUPERVISOR_DEFERRED_MESSAGE.to_owned();
        Ok(build_payload(&guard))
    }

    /// Reports honest status for queue item actions until V10-R5-02.
    ///
    /// # Errors
    /// Returns a message if the state lock fails.
    pub fn queue_action(&self, action: &str, id: &str) -> Result<String, String> {
        let mut guard = self.lock()?;
        guard.status_message =
            format!("Cannot {action} download '{id}': {SUPERVISOR_DEFERRED_MESSAGE}");
        Ok(build_payload(&guard))
    }

    /// Reads browser integration status from HKCU and checks `fpm-nmhost.exe` presence.
    ///
    /// # Errors
    /// Returns a message if the state lock fails.
    pub fn refresh_integration(&self) -> Result<String, String> {
        let mut guard = self.lock()?;
        #[cfg(windows)]
        {
            let mut reg = crate::downloads_browser_service::WindowsHkcuRegistry;
            let folder =
                crate::downloads_browser_service::default_manifest_folder(&local_app_data());
            let host = host_exe_path().unwrap_or_default();
            let svc = crate::downloads_browser_service::BrowserIntegrationService::new(
                &mut reg, folder, host,
            );
            let status = svc.read();
            if guard.extension_id.is_empty()
                && let Some(id) = status.chromium_extension_id
            {
                guard.extension_id = id;
            }
            guard.integration_status = if status.host_present {
                let count = status.browsers.iter().filter(|b| b.is_registered).count();
                if count == 0 {
                    "Not registered with any browser.".to_owned()
                } else {
                    format!(
                        "Registered with {count} of {} browsers.",
                        status.browsers.len()
                    )
                }
            } else {
                NMHOST_MISSING_MESSAGE.to_owned()
            };
        }
        #[cfg(not(windows))]
        {
            let host_present = host_exe_path().is_some_and(|path| path.is_file());
            guard.integration_status = if host_present {
                "Not registered with any browser.".to_owned()
            } else {
                NMHOST_MISSING_MESSAGE.to_owned()
            };
        }
        Ok(build_payload(&guard))
    }

    /// Writes both manifests and all six HKCU keys with read-back verification.
    ///
    /// # Errors
    /// Returns a message if the state lock fails.
    pub fn install_integration(&self, extension_id: &str) -> Result<String, String> {
        let mut guard = self.lock()?;
        let trimmed = extension_id.trim();
        trimmed.clone_into(&mut guard.extension_id);
        #[cfg(windows)]
        {
            let mut reg = crate::downloads_browser_service::WindowsHkcuRegistry;
            let folder =
                crate::downloads_browser_service::default_manifest_folder(&local_app_data());
            let host = host_exe_path().unwrap_or_default();
            let mut svc = crate::downloads_browser_service::BrowserIntegrationService::new(
                &mut reg, folder, host,
            );
            let result = svc.install(trimmed);
            guard.integration_status = result.message;
        }
        #[cfg(not(windows))]
        {
            guard.integration_status = INTEGRATION_WRITE_DEFERRED_MESSAGE.to_owned();
        }
        Ok(build_payload(&guard))
    }

    /// Removes the six HKCU keys, both manifests, and the empty folder.
    ///
    /// # Errors
    /// Returns a message if the state lock fails.
    pub fn remove_integration(&self) -> Result<String, String> {
        let mut guard = self.lock()?;
        #[cfg(windows)]
        {
            let mut reg = crate::downloads_browser_service::WindowsHkcuRegistry;
            let folder =
                crate::downloads_browser_service::default_manifest_folder(&local_app_data());
            let host = host_exe_path().unwrap_or_default();
            let mut svc = crate::downloads_browser_service::BrowserIntegrationService::new(
                &mut reg, folder, host,
            );
            let result = svc.remove();
            guard.integration_status = result.message;
        }
        #[cfg(not(windows))]
        {
            guard.integration_status = INTEGRATION_WRITE_DEFERRED_MESSAGE.to_owned();
        }
        Ok(build_payload(&guard))
    }
}

/// True when `tools.downloads` is enabled in settings (defaults to on per `registry.json`).
#[must_use]
pub fn downloads_enabled() -> bool {
    let settings = crate::shell::settings_store().load().settings;
    settings
        .feature_choices
        .get("tools.downloads")
        .copied()
        .unwrap_or(true)
}

fn app_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(PathBuf::from))
}

fn sidecar_exe_path() -> Option<PathBuf> {
    app_dir().map(|dir| dir.join(SIDECAR_EXECUTABLE))
}

fn host_exe_path() -> Option<PathBuf> {
    app_dir().map(|dir| dir.join(downloads_browser::HOST_EXECUTABLE_NAME))
}

fn default_download_folder() -> String {
    let base = std::env::var_os("USERPROFILE").map_or_else(crate::shell::data_dir, PathBuf::from);
    base.join("Downloads")
        .join("FPM")
        .to_string_lossy()
        .into_owned()
}

fn discovery_path() -> PathBuf {
    crate::shell::data_dir().join("downloads").join("ipc.json")
}

fn inspect_sidecar() -> (bool, String) {
    let exe_present = sidecar_exe_path().is_some_and(|path| path.is_file());
    if !exe_present {
        return (false, SIDECAR_MISSING_MESSAGE.to_owned());
    }
    let path = discovery_path();
    let Ok(text) = std::fs::read_to_string(&path) else {
        return (
            true,
            "The download engine did not start. Restart FPM to try again.".to_owned(),
        );
    };
    let Some(entry) = downloads_view::parse_discovery(&text) else {
        return (
            true,
            "The download engine discovery file could not be read.".to_owned(),
        );
    };
    if !entry.speaks_supported_protocol() {
        return (
            true,
            format!(
                "The download engine speaks protocol {} (expected {}). Update FPM.",
                entry.protocol,
                downloads_view::SUPPORTED_PROTOCOL
            ),
        );
    }
    (true, SUPERVISOR_DEFERRED_MESSAGE.to_owned())
}

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map_or_else(crate::shell::data_dir, PathBuf::from)
}

fn build_payload(session: &DownloadsSession) -> String {
    let settings = crate::shell::settings_store().load().settings;
    let gates = FeatureGateStatus::from_settings(&settings);
    let (_sidecar_present, unavailable_message) = inspect_sidecar();
    let host_present = host_exe_path().is_some_and(|path| path.is_file());
    let local_app_data = local_app_data();
    let manifest_folder = downloads_browser::manifest_folder(&local_app_data)
        .to_string_lossy()
        .into_owned();
    #[cfg(windows)]
    let browsers = {
        let mut reg = crate::downloads_browser_service::WindowsHkcuRegistry;
        let folder = crate::downloads_browser_service::default_manifest_folder(&local_app_data);
        let host = host_exe_path().unwrap_or_default();
        crate::downloads_browser_service::BrowserIntegrationService::new(&mut reg, folder, host)
            .read()
            .browsers
    };
    #[cfg(not(windows))]
    let browsers = downloads_browser::build_rows(&local_app_data);
    let registered_count = browsers.iter().filter(|row| row.is_registered).count();
    let integration_summary = if registered_count == 0 {
        "Not registered with any browser.".to_owned()
    } else {
        format!(
            "Registered with {registered_count} of {} browsers.",
            browsers.len()
        )
    };
    let restart_summary = crate::downloads_supervisor::SidecarRestartPolicy::summary_text();
    let payload: Value = json!({
        "enabled": downloads_enabled(),
        "summary": session.summary,
        "restartPolicy": restart_summary,
        "statusMessage": if session.status_message.is_empty() {
            unavailable_message.clone()
        } else {
            session.status_message.clone()
        },
        "isUnavailable": true,
        "unavailableMessage": unavailable_message,
        "isEmpty": false,
        "items": [],
        "defaultFolder": default_download_folder(),
        "addStatus": session.add_status,
        "featureGates": gates,
        "featureGatesDisabledMessage": downloads_view::FEATURES_DISABLED_MESSAGE,
        "integrationAvailable": host_present,
        "integrationUnavailableMessage": if host_present { "" } else { NMHOST_MISSING_MESSAGE },
        "integrationStatus": session.integration_status,
        "integrationSummary": integration_summary,
        "manifestFolder": manifest_folder,
        "extensionId": session.extension_id,
        "browsers": browsers,
    });
    payload.to_string()
}
