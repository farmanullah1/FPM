// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared state for the Apps hub, Deep uninstall and App updates pages (card V10-R3-10).

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use fpm_system::{AppUpdateScanResult, InstalledApp, InstalledAppSort};
use serde_json::Value;

/// Shared state for the Apps pages.
pub struct AppsState {
    inner: Mutex<Session>,
}

pub(crate) struct Session {
    pub(crate) installed: Vec<InstalledApp>,
    pub(crate) store: Vec<fpm_system::AppxPackage>,
    pub(crate) install_error: Option<String>,
    pub(crate) store_error: Option<String>,
    pub(crate) search: String,
    pub(crate) sort: InstalledAppSort,
    pub(crate) rarely_only: bool,
    pub(crate) store_loaded: bool,
    pub(crate) leftovers: Option<Leftovers>,
    pub(crate) pending: Option<Pending>,
    pub(crate) updates: Option<AppUpdateScanResult>,
    pub(crate) update_submitted: bool,
    pub(crate) update_selected: Vec<String>,
    pub(crate) status: String,
}

pub(crate) struct Leftovers {
    pub(crate) target: String,
    pub(crate) result: fpm_system::AppLeftoverScanResult,
    pub(crate) selected: Vec<bool>,
}

pub(crate) struct Pending {
    pub(crate) kind: &'static str,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) target: String,
}

impl Default for AppsState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Session {
                installed: Vec::new(),
                store: Vec::new(),
                install_error: None,
                store_error: None,
                search: String::new(),
                sort: InstalledAppSort::Size,
                rarely_only: false,
                store_loaded: false,
                leftovers: None,
                pending: None,
                updates: None,
                update_submitted: false,
                update_selected: Vec::new(),
                status: String::new(),
            }),
        }
    }
}

impl AppsState {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The Apps state is unavailable. Restart the app.".to_owned())
    }
}

pub(crate) fn usage_path() -> PathBuf {
    crate::shell::data_dir().join("app-usage.json")
}

pub(crate) fn now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| i64::try_from(duration.as_secs()).unwrap_or(0))
}

pub(crate) fn parse_request(request: &str) -> Result<Value, String> {
    serde_json::from_str(request).map_err(|error| format!("Invalid request: {error}"))
}
