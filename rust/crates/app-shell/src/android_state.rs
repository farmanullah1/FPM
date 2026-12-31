// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared state and ADB/device lifecycle for the Android tab (card V10-R4-08).
#![allow(clippy::assigning_clones)]

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard};

use fpm_adb::backup::{AndroidBackupService, AndroidPackageSnapshot};
use fpm_adb::catalog::{self, FpmPackageLoadStatus};
use fpm_adb::engine::{BuiltInPackageListProvider, PackageEngine, PackageListProvider};
use fpm_adb::model::{AdbDevice, AdbOnboarding, AdbUser};
use fpm_adb::package::{PackageActionResult, PackageScan};
use fpm_adb::view;

use crate::android_runtime::{self, ServiceExecutor};

/// Per-process Android tab session.
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct AndroidSession {
    pub(crate) lists: BuiltInPackageListProvider,
    pub(crate) package_list_loaded: bool,
    pub(crate) adb_path_override: String,
    pub(crate) adb_status_text: String,
    pub(crate) adb_path_text: String,
    pub(crate) onboarding: String,
    pub(crate) devices: Vec<AdbDevice>,
    pub(crate) selected_serial: Option<String>,
    pub(crate) users: Vec<AdbUser>,
    pub(crate) selected_user_id: Option<i32>,
    pub(crate) device_info_text: String,
    pub(crate) profile_text: String,
    pub(crate) health_text: String,
    pub(crate) scan: Option<PackageScan>,
    pub(crate) selected_packages: BTreeSet<String>,
    pub(crate) package_list_status: String,
    pub(crate) package_list_info: String,
    pub(crate) package_list_diff: String,
    pub(crate) status_text: String,
    pub(crate) search_text: String,
    pub(crate) list_filter: String,
    pub(crate) removal_filter: String,
    pub(crate) state_filter: String,
    pub(crate) selected_only: bool,
    pub(crate) safety_acknowledged: bool,
    pub(crate) disable_instead_of_uninstall: bool,
    pub(crate) expert_mode: bool,
    pub(crate) expert_confirmation: String,
    pub(crate) review_text: String,
    pub(crate) review_open: bool,
    pub(crate) result_text: String,
    pub(crate) last_applied: Vec<PackageActionResult>,
    pub(crate) selected_snapshot: Option<String>,
    pub(crate) log_path_text: String,
}

impl AndroidSession {
    fn new() -> Self {
        let settings = crate::shell::settings_store().load().settings;
        let backup = backup_service();
        let selected_snapshot = backup
            .list_snapshots()
            .into_iter()
            .next()
            .map(|snapshot| snapshot.id);
        Self {
            lists: BuiltInPackageListProvider::new(),
            package_list_loaded: false,
            adb_path_override: settings.adb_path,
            adb_status_text: view::ADB_STATUS_NOT_CHECKED.to_owned(),
            adb_path_text: view::ADB_NOT_LOCATED.to_owned(),
            onboarding: AdbOnboarding::text(fpm_adb::model::AdbStatusKind::Missing).to_owned(),
            devices: Vec::new(),
            selected_serial: None,
            users: Vec::new(),
            selected_user_id: None,
            device_info_text: view::NO_DEVICE_SELECTED.to_owned(),
            profile_text: view::PROFILES_NOT_READ.to_owned(),
            health_text: view::HEALTH_PRE_CHECK.to_owned(),
            scan: None,
            selected_packages: BTreeSet::new(),
            package_list_status: view::PACKAGE_LIST_NOT_LOADED.to_owned(),
            package_list_info: view::PACKAGE_LIST_INFO.to_owned(),
            package_list_diff: view::PACKAGE_LIST_DIFF.to_owned(),
            status_text: view::PACKAGES_UNAVAILABLE.to_owned(),
            search_text: String::new(),
            list_filter: "All".to_owned(),
            removal_filter: "All".to_owned(),
            state_filter: "All".to_owned(),
            selected_only: false,
            safety_acknowledged: settings.android_safety_acknowledged,
            disable_instead_of_uninstall: false,
            expert_mode: false,
            expert_confirmation: String::new(),
            review_text: view::REVIEW_DEFAULT.to_owned(),
            review_open: false,
            result_text: view::RESULT_DEFAULT.to_owned(),
            last_applied: Vec::new(),
            selected_snapshot,
            log_path_text: backup.log_file_path().to_string_lossy().into_owned(),
        }
    }

    /// Selected device row, if any.
    #[must_use]
    pub(crate) fn selected_device(&self) -> Option<&AdbDevice> {
        let serial = self.selected_serial.as_deref()?;
        self.devices.iter().find(|device| device.serial == serial)
    }

    /// Selected Android user, if any.
    #[must_use]
    pub(crate) fn selected_user(&self) -> Option<&AdbUser> {
        let id = self.selected_user_id?;
        self.users.iter().find(|user| user.id == id)
    }
}

/// Shell state shared by the Android Tauri commands.
#[derive(Default)]
pub struct AndroidState {
    inner: Mutex<Option<AndroidSession>>,
}

impl AndroidState {
    /// Locks and lazily creates the Android session.
    ///
    /// # Errors
    /// Returns a message when the state lock is poisoned.
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Option<AndroidSession>>, String> {
        self.inner
            .lock()
            .map_err(|_| "Android state lock is unavailable.".to_owned())
    }
}

/// Initializes a session inside the lock when absent.
pub(crate) fn ensure_session<'a>(
    guard: &'a mut MutexGuard<'_, Option<AndroidSession>>,
) -> &'a mut AndroidSession {
    guard.get_or_insert_with(AndroidSession::new)
}

/// True when Android extras is enabled in settings.
pub(crate) fn android_enabled() -> bool {
    crate::shell::settings_store()
        .load()
        .settings
        .android_debloat_enabled
}

/// Android backup service rooted in the shell data folder.
#[must_use]
pub(crate) fn backup_service() -> AndroidBackupService {
    AndroidBackupService::under_data_folder(&crate::shell::data_dir())
}

/// Loads the built-in package list once, mirroring `PackageListViewModel.LoadAsync`.
pub(crate) fn ensure_package_list_loaded(session: &mut AndroidSession) {
    if session.package_list_loaded {
        return;
    }
    session.package_list_loaded = true;
    session.package_list_status = view::PACKAGE_LIST_LOADING.to_owned();
    let result = session.lists.load_built_in();
    if result.status == FpmPackageLoadStatus::Ready
        && let Some(catalog) = session.lists.current_catalog()
    {
        let (status, info) = view::catalog_texts(catalog);
        session.package_list_status = status;
        session.package_list_info = info;
    } else {
        session.package_list_status = view::PACKAGE_LIST_UNAVAILABLE.to_owned();
        session.package_list_info = result.message;
    }
}

/// Snapshot rows and the selected snapshot id for the payload.
#[must_use]
pub(crate) fn snapshot_state(
    backup: &AndroidBackupService,
    preferred: Option<&str>,
) -> (Vec<AndroidPackageSnapshot>, Option<String>) {
    let snapshots = backup.list_snapshots();
    let selected = preferred
        .filter(|id| snapshots.iter().any(|snapshot| snapshot.id == *id))
        .map(str::to_owned)
        .or_else(|| snapshots.first().map(|snapshot| snapshot.id.clone()));
    (snapshots, selected)
}

pub(crate) fn service_for(session: &AndroidSession) -> fpm_adb::service::AdbService {
    let mut service = android_runtime::new_service(Some(session.adb_path_override.clone()));
    let _ = service.locate();
    service
}

/// Runs a closure with the package engine over a fresh ADB service and list provider.
pub(crate) fn with_engine<T>(
    session: &mut AndroidSession,
    action: impl FnOnce(&mut PackageEngine<'_>) -> T,
) -> T {
    let mut service = service_for(session);
    let mut executor = ServiceExecutor {
        service: &mut service,
    };
    let mut engine = PackageEngine::new(&mut session.lists, &mut executor);
    action(&mut engine)
}

/// Refreshes ADB, devices and selected device details.
///
/// The 2 s visible-tab poll keeps the current device selection and loaded package scan
/// while the device list is unchanged, so a steady poll cannot wipe a scan or selection.
pub(crate) fn refresh_session(session: &mut AndroidSession) {
    let mut service = service_for(session);
    let snapshot = service.refresh();
    session.adb_status_text = view::adb_status_text(snapshot.kind, &snapshot.message);
    session.adb_path_text = view::adb_path_text(snapshot.executable_path.as_deref());
    session.onboarding = AdbOnboarding::text(snapshot.kind).to_owned();
    let devices_unchanged = session.devices == snapshot.devices;
    let previous_serial = session.selected_serial.clone();
    session.devices = snapshot.devices;
    let keep_previous = session.selected_serial.as_deref().is_some_and(|serial| {
        session.devices.iter().any(|device| {
            device.serial == serial
                && (device.is_usable()
                    || !session
                        .devices
                        .iter()
                        .any(fpm_adb::model::AdbDevice::is_usable))
        })
    });
    if !keep_previous {
        session.selected_serial = session
            .devices
            .iter()
            .find(|device| device.is_usable())
            .or_else(|| session.devices.first())
            .map(|device| device.serial.clone());
    }
    let selection_changed = session.selected_serial != previous_serial;
    if devices_unchanged && !selection_changed && session.selected_device().is_some() {
        return;
    }
    load_selected_device(session);
}

/// Loads identity, users, battery and resets package state for the selected device.
pub(crate) fn load_selected_device(session: &mut AndroidSession) {
    session.users.clear();
    session.selected_user_id = None;
    session.device_info_text = view::NO_DEVICE_SELECTED.to_owned();
    session.profile_text = view::PROFILES_NOT_READ.to_owned();
    session.health_text = view::HEALTH_PRE_CHECK.to_owned();
    session.scan = None;
    session.selected_packages.clear();
    session.review_open = false;
    let Some(device) = session.selected_device().cloned() else {
        session.status_text = view::PACKAGES_UNAVAILABLE_AUTHORIZED.to_owned();
        return;
    };
    if !device.is_usable() {
        session.status_text = view::PACKAGES_UNAVAILABLE_AUTHORIZED.to_owned();
        session.device_info_text = view::unusable_device_info_text(&device);
        return;
    }
    session.status_text = view::DEVICE_SELECTED_REFRESH.to_owned();
    session.device_info_text = view::READING_DEVICE_IDENTITY.to_owned();
    session.profile_text = view::PROFILES_READING.to_owned();
    let mut service = service_for(session);
    let info = service.get_device_info(&device);
    let users = service.get_users(&device);
    session.users = users;
    session.selected_user_id = session
        .users
        .iter()
        .find(|user| user.is_running)
        .or_else(|| session.users.first())
        .map(|user| user.id);
    session.device_info_text = info.as_ref().map_or_else(
        || view::DEVICE_IDENTITY_UNAVAILABLE.to_owned(),
        view::device_info_text,
    );
    session.profile_text = view::profile_text(&session.users);
    let battery = service.get_battery(&device);
    let percent = battery
        .success()
        .then(|| fpm_adb::parsers::parse_battery_percent(&battery.standard_output))
        .flatten();
    session.health_text = view::health_text(&device, percent);
}

/// True when the package refresh command is enabled (`CanRefresh` in C#).
#[must_use]
pub(crate) fn can_refresh(session: &AndroidSession) -> bool {
    session.safety_acknowledged
        && session
            .selected_device()
            .is_some_and(fpm_adb::model::AdbDevice::is_usable)
        && session.selected_user().is_some()
}

/// Runs a package scan for the selected device and user, mirroring `RefreshAsync`.
pub(crate) fn refresh_scan(session: &mut AndroidSession) {
    if !can_refresh(session) {
        return;
    }
    let Some(device) = session.selected_device().cloned() else {
        return;
    };
    let Some(user) = session.selected_user().cloned() else {
        return;
    };
    ensure_package_list_loaded(session);
    session.review_open = false;
    session.status_text = view::SCANNING_PACKAGES.to_owned();
    session.scan = None;
    session.selected_packages.clear();
    let result = with_engine(session, |engine| engine.scan(&device, user.id, &|| false));
    match (result.scan, result.status) {
        (Some(scan), fpm_adb::package::PackageScanStatus::Ready) => {
            session.status_text = view::scan_summary_text(&scan);
            session.scan = Some(scan);
        }
        (_, _) => {
            session.status_text = result.message;
        }
    }
}

/// Imports a user-provided package list into the current provider.
pub(crate) fn import_package_list(session: &mut AndroidSession, path: &str) {
    if path.trim().is_empty() {
        return;
    }
    session.package_list_status = view::PACKAGE_LIST_IMPORTING.to_owned();
    let mut result = catalog::load_from_file(std::path::Path::new(path));
    if result.status != FpmPackageLoadStatus::Ready {
        session.package_list_status = view::PACKAGE_LIST_IMPORT_FAILED.to_owned();
        session.package_list_diff = result.message;
        return;
    }
    let destination = crate::shell::data_dir()
        .join("android")
        .join("lists")
        .join("imported-uad-list.json");
    if let Err(error) = copy_imported_list(std::path::Path::new(path), &destination) {
        session.package_list_status = view::PACKAGE_LIST_IMPORT_FAILED.to_owned();
        session.package_list_diff =
            format!("Package list validated but could not be stored: {error}");
        return;
    }
    result
        .message
        .push_str("; saved a copy to the FPM data folder");
    if let Some(loaded) = result.catalog {
        let (status, info) = view::catalog_texts(&loaded);
        session.lists.set_current(loaded);
        session.package_list_status = status;
        session.package_list_info = info;
        session.package_list_diff = result.message;
        session.package_list_loaded = true;
    }
}

fn copy_imported_list(
    source: &std::path::Path,
    destination: &std::path::Path,
) -> Result<(), String> {
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let same = std::fs::canonicalize(source).ok() == std::fs::canonicalize(destination).ok();
    if !same {
        std::fs::copy(source, destination).map_err(|error| error.to_string())?;
    }
    Ok(())
}
