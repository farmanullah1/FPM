// SPDX-License-Identifier: GPL-3.0-or-later
//! Behaviour tests for the ADB service (V10-R4-07).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use fpm_adb::command::{AdbCommand, build};
use fpm_adb::model::{
    AdbConnectionKind, AdbDevice, AdbDeviceState, AdbProvisionResult, AdbStatusKind,
};
use fpm_adb::service::{
    AdbProcessResult, AdbRunner, AdbSearchPaths, AdbService, AdbSignatureVerifier,
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("fpm-adb-test-{label}-{id}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn device() -> AdbDevice {
    AdbDevice {
        serial: "R58M123456".to_owned(),
        state: AdbDeviceState::Device,
        raw_state: "device".to_owned(),
        model: Some("Pixel_7".to_owned()),
        product: Some("panther".to_owned()),
        device: Some("panther".to_owned()),
        transport_id: Some("1".to_owned()),
        connection: AdbConnectionKind::Usb,
    }
}

#[derive(Clone, Default)]
struct SharedRunner {
    calls: Rc<RefCell<Vec<Vec<String>>>>,
    responses: Rc<RefCell<VecDeque<AdbProcessResult>>>,
}

impl SharedRunner {
    fn with(responses: Vec<AdbProcessResult>) -> Self {
        Self {
            calls: Rc::new(RefCell::new(Vec::new())),
            responses: Rc::new(RefCell::new(responses.into())),
        }
    }
}

impl AdbRunner for SharedRunner {
    fn run(&mut self, _executable: &str, command: &AdbCommand) -> AdbProcessResult {
        self.calls
            .borrow_mut()
            .push(build(command).unwrap_or_default());
        self.responses
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| AdbProcessResult {
                exit_code: 1,
                standard_error: "unexpected command".to_owned(),
                ..AdbProcessResult::default()
            })
    }
}

struct Signed(bool);

impl AdbSignatureVerifier for Signed {
    fn is_google_signed(&self, _path: &str) -> bool {
        self.0
    }
}

struct NoProvision;

impl fpm_adb::provisioner::AdbProvisioner for NoProvision {
    fn install(&mut self, consented: bool) -> AdbProvisionResult {
        if consented {
            AdbProvisionResult {
                kind: AdbStatusKind::ProcessFailed,
                executable_path: None,
                message: "no provisioner".to_owned(),
            }
        } else {
            AdbProvisionResult {
                kind: AdbStatusKind::Declined,
                executable_path: None,
                message: "declined".to_owned(),
            }
        }
    }
}

fn paths() -> AdbSearchPaths {
    AdbSearchPaths {
        local_tools_directory: String::new(),
        common_directories: Vec::new(),
        path_directories: Vec::new(),
    }
}

fn ok(stdout: &str) -> AdbProcessResult {
    AdbProcessResult {
        exit_code: 0,
        standard_output: stdout.to_owned(),
        ..AdbProcessResult::default()
    }
}

#[test]
fn locate_reports_missing_unverified_and_ready_and_checks_path_order() {
    let dir = temp_dir("locate");
    let adb = dir.join("adb.exe");
    fs::write(&adb, b"x").expect("adb file");
    let configured = adb.to_string_lossy().into_owned();
    let mut service = AdbService::new(
        paths(),
        Some(configured.clone()),
        Box::new(SharedRunner::default()),
        Box::new(Signed(false)),
        Box::new(NoProvision),
    );
    let unverified = service.locate();
    assert_eq!(unverified.kind, AdbStatusKind::Unverified);
    assert_eq!(
        unverified.executable_path.as_deref(),
        Some(configured.as_str())
    );
    let mut signed = AdbService::new(
        paths(),
        Some(configured),
        Box::new(SharedRunner::default()),
        Box::new(Signed(true)),
        Box::new(NoProvision),
    );
    let ready = signed.locate();
    assert_eq!(ready.kind, AdbStatusKind::Ready);
    assert!(ready.message.starts_with("ADB found via configured: "));
    let mut missing = AdbService::new(
        paths(),
        Some(dir.join("missing").to_string_lossy().into_owned()),
        Box::new(SharedRunner::default()),
        Box::new(Signed(true)),
        Box::new(NoProvision),
    );
    assert_eq!(missing.locate().kind, AdbStatusKind::Missing);
}

#[test]
fn refresh_parses_devices_detects_states_and_owns_only_started_server() {
    let dir = temp_dir("refresh");
    let adb_path = dir.join("adb.exe");
    fs::write(&adb_path, b"x").expect("adb");
    let configured = adb_path.to_string_lossy().into_owned();
    let runner = SharedRunner::with(vec![
        ok("daemon not running; starting now\ndaemon started successfully"),
        ok(
            "List of devices attached\nR58M123456 device product:p model:Pixel_7 device:p transport_id:1\n",
        ),
        ok("[-s, R58M123456, shell, getprop]"),
        ok(""),
    ]);
    let mut service = AdbService::new(
        paths(),
        Some(configured),
        Box::new(runner.clone()),
        Box::new(Signed(true)),
        Box::new(NoProvision),
    );
    let snapshot = service.refresh();
    assert_eq!(snapshot.kind, AdbStatusKind::Ready);
    assert_eq!(snapshot.message, "1 authorized device(s).");
    assert!(snapshot.has_usable_device());
    assert!(snapshot.server_started_by_fpm);
    assert!(snapshot.devices[0].is_usable());
    assert_eq!(snapshot.devices[0].display_name(), "Pixel 7 · R58M123456");
    assert_eq!(snapshot.devices[0].state_text(), "Authorized");
    let users = service.get_users(&snapshot.devices[0]);
    assert_eq!(users.len(), 0);
    service.shutdown();
    assert!(!service.server_started_by_fpm());
    let calls = runner.calls.borrow();
    assert_eq!(calls[0], vec!["start-server"]);
    assert_eq!(calls[1], vec!["devices", "-l"]);
    assert_eq!(
        calls[2],
        vec!["-s", "R58M123456", "shell", "pm", "list", "users"]
    );
    assert_eq!(calls[3], vec!["kill-server"]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn refresh_reports_unauthorized_offline_and_no_permissions_without_starting_server() {
    for (line, kind, message) in [
        (
            "List of devices attached\n4C:12:34 unauthorized transport_id:4\n",
            AdbStatusKind::Unauthorized,
            "A device is waiting for USB debugging authorization.",
        ),
        (
            "List of devices attached\n192.168.1.7:5555 offline transport_id:5\n",
            AdbStatusKind::Offline,
            "A device is offline.",
        ),
        (
            "List of devices attached\n???????????? no permissions\n",
            AdbStatusKind::NoPermissions,
            "Windows denied USB access to a device.",
        ),
        (
            "List of devices attached\n",
            AdbStatusKind::NoDevice,
            "No Android device is connected.",
        ),
    ] {
        let dir = temp_dir("state");
        let adb_path = dir.join("adb.exe");
        fs::write(&adb_path, b"x").expect("adb");
        let runner = SharedRunner::with(vec![ok("already running"), ok(line)]);
        let mut service = AdbService::new(
            paths(),
            Some(adb_path.to_string_lossy().into_owned()),
            Box::new(runner.clone()),
            Box::new(Signed(true)),
            Box::new(NoProvision),
        );
        let snapshot = service.refresh();
        assert_eq!(snapshot.kind, kind);
        assert_eq!(snapshot.message, message);
        assert!(!snapshot.server_started_by_fpm);
        service.shutdown();
        assert_eq!(
            runner.calls.borrow().len(),
            2,
            "already-running server must not be killed"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn device_info_and_wireless_errors_match_oracle() {
    let dir = temp_dir("info");
    let adb_path = dir.join("adb.exe");
    fs::write(&adb_path, b"x").expect("adb");
    let props = "[ro.product.brand]: [Google]\n[ro.product.model]: [Pixel 7]\n[ro.build.version.release]: [15]\n[ro.build.version.sdk]: [35]\n";
    let runner = SharedRunner::with(vec![ok("already running"), ok(props), ok("connected")]);
    let mut service = AdbService::new(
        paths(),
        Some(adb_path.to_string_lossy().into_owned()),
        Box::new(runner),
        Box::new(Signed(true)),
        Box::new(NoProvision),
    );
    service.locate();
    let info = service.get_device_info(&device()).expect("info");
    assert_eq!(info.model, "Pixel 7");
    assert_eq!(info.android_version, "15");
    assert_eq!(info.transport, "USB");
    let bad = service.connect_wireless("8.8.8.8", 5555);
    assert_eq!(bad.exit_code, -1);
    assert_eq!(
        bad.standard_error,
        "Wireless ADB host must be a private IPv4 address. (Parameter 'host')"
    );
    let mut unauthorized = device();
    unauthorized.state = AdbDeviceState::Unauthorized;
    let result = service.execute(&unauthorized, &AdbCommand::devices());
    assert_eq!(
        result.standard_error,
        "The Android device is not authorized."
    );
    let _ = fs::remove_dir_all(&dir);
}
