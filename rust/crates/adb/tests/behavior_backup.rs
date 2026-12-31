// SPDX-License-Identifier: GPL-3.0-or-later
//! Behaviour tests for the provisioner and backup/selection services (V10-R4-07).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fpm_adb::backup::{
    AndroidBackupService, build_snapshot, hash_serial, log_lines, normalize_selection,
    parse_selection, restore_requests, selection_export_text,
};
use fpm_adb::catalog::load_embedded;
use fpm_adb::model::{
    AdbConnectionKind, AdbDevice, AdbDeviceState, AdbPackage, AdbStatusKind, AdbUser,
};
use fpm_adb::package::{
    AndroidPackage, PackageAction, PackageActionResult, PackageResultStatus, PackageScan,
    PackageState,
};
use fpm_adb::provisioner::{
    AdbPackageSource, AdbProvisioner, PlatformToolsProvisioner, normalize_platform_tools_entry,
};
use fpm_adb::service::AdbSignatureVerifier;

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

struct Signed(bool);

impl AdbSignatureVerifier for Signed {
    fn is_google_signed(&self, _path: &str) -> bool {
        self.0
    }
}

struct FakeSource {
    bytes: Vec<u8>,
    signed_file: bool,
    cancel: bool,
}

impl AdbPackageSource for FakeSource {
    fn download(&mut self, _url: &str, destination: &Path) -> Result<(), String> {
        if self.cancel {
            return Err("cancelled".to_owned());
        }
        fs::write(destination, &self.bytes).map_err(|error| error.to_string())
    }

    fn extract_platform_tools(
        &mut self,
        _archive: &Path,
        destination: &Path,
    ) -> Result<(), String> {
        if self.signed_file {
            fs::write(destination.join("adb.exe"), b"signed").map_err(|error| error.to_string())
        } else {
            fs::write(destination.join("other.txt"), b"x").map_err(|error| error.to_string())
        }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut text, byte| {
            use std::fmt::Write as _;
            let _ = write!(text, "{byte:02x}");
            text
        })
}

#[test]
#[allow(clippy::too_many_lines)]
fn provisioner_enforces_consent_checksum_signature_and_replaces_target() {
    let dir = temp_dir("provision");
    let tools = dir.join("tools");
    let work = dir.join("work");
    let bytes = b"fake archive".to_vec();
    let good_hash = sha256_hex(&bytes);
    let make = |consented_source: FakeSource, expected: Option<String>, signed: bool| {
        PlatformToolsProvisioner::new(
            Box::new(consented_source),
            Box::new(Signed(signed)),
            tools.to_string_lossy().into_owned(),
            expected,
        )
        .with_work_root(work.clone())
    };
    let declined = make(
        FakeSource {
            bytes: bytes.clone(),
            signed_file: true,
            cancel: false,
        },
        Some(good_hash.clone()),
        true,
    )
    .install(false);
    assert_eq!(declined.kind, AdbStatusKind::Declined);
    assert!(!declined.success());
    let mismatch = make(
        FakeSource {
            bytes: bytes.clone(),
            signed_file: true,
            cancel: false,
        },
        Some("00".repeat(32)),
        true,
    )
    .install(true);
    assert_eq!(mismatch.kind, AdbStatusKind::ChecksumMismatch);
    let unverified = make(
        FakeSource {
            bytes: bytes.clone(),
            signed_file: false,
            cancel: false,
        },
        Some(good_hash.clone()),
        true,
    )
    .install(true);
    assert_eq!(unverified.kind, AdbStatusKind::Unverified);
    assert!(!tools.join("platform-tools").exists());
    let old_target = tools.join("platform-tools");
    fs::create_dir_all(&old_target).expect("old target");
    fs::write(old_target.join("old.txt"), b"old").expect("old file");
    let ready = make(
        FakeSource {
            bytes: bytes.clone(),
            signed_file: true,
            cancel: false,
        },
        Some(good_hash.clone()),
        true,
    )
    .install(true);
    assert_eq!(ready.kind, AdbStatusKind::Ready);
    assert!(ready.success());
    let installed = ready.executable_path.expect("installed path");
    assert!(Path::new(&installed).is_file());
    assert!(
        installed.ends_with("platform-tools\\adb.exe")
            || installed.ends_with("platform-tools/adb.exe")
    );
    assert!(!old_target.join("old.txt").exists());
    assert!(ready.message.contains(AdbPackage::VERSION));
    let cancelled = make(
        FakeSource {
            bytes,
            signed_file: true,
            cancel: true,
        },
        Some(good_hash),
        true,
    )
    .install(true);
    assert_eq!(cancelled.kind, AdbStatusKind::DownloadFailed);
    assert_eq!(
        cancelled.message,
        "The platform-tools download was cancelled."
    );
    assert_eq!(
        normalize_platform_tools_entry("platform-tools/adb.exe").unwrap(),
        Some("adb.exe".to_owned())
    );
    assert_eq!(
        normalize_platform_tools_entry("other/adb.exe").unwrap(),
        None
    );
    assert!(normalize_platform_tools_entry("platform-tools/../evil").is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
#[allow(clippy::too_many_lines)]
fn snapshots_log_and_selection_round_trip() {
    let dir = temp_dir("backup");
    let service = AndroidBackupService::under_data_folder(&dir);
    let user = AdbUser {
        id: 0,
        name: "Owner".to_owned(),
        flags: "c13".to_owned(),
        is_running: true,
        is_work_profile: false,
    };
    let scan = PackageScan {
        serial: "R58M123456".to_owned(),
        user_id: 0,
        packages: vec![
            AndroidPackage {
                id: "com.example.b".to_owned(),
                state: PackageState::Disabled,
                is_system: false,
                metadata: None,
            },
            AndroidPackage {
                id: "com.example.a".to_owned(),
                state: PackageState::Enabled,
                is_system: false,
                metadata: None,
            },
        ],
    };
    let snapshot = service
        .create_snapshot(&device(), &user, &scan)
        .expect("create snapshot");
    assert_eq!(snapshot.device_serial_hash, hash_serial("R58M123456"));
    assert_eq!(snapshot.device_model, "Pixel_7");
    assert_eq!(snapshot.packages[0].package_id, "com.example.a");
    assert_eq!(snapshot.user_id, 0);
    let listed = service.list_snapshots();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, snapshot.id);
    let path = dir
        .join("android")
        .join("backups")
        .join(format!("{}.json", snapshot.id));
    let text = fs::read_to_string(&path).expect("snapshot json");
    assert!(text.contains("\"Packages\""));
    assert!(text.contains("\"State\": 0") || text.contains("\"State\": 1"));
    let read = service.read_snapshot(&path).expect("read snapshot");
    assert_eq!(read, snapshot);
    let requests = restore_requests(&snapshot);
    assert_eq!(requests[0].action, PackageAction::Enable);
    assert_eq!(requests[1].action, PackageAction::Disable);
    let built = build_snapshot(
        &device(),
        &user,
        &scan,
        "2026-12-31T00:00:00.000+00:00",
        "20261231000000000",
    );
    assert!(
        built
            .id
            .starts_with(&format!("{}_0_", &hash_serial("R58M123456")[..12]))
    );
    let lines = log_lines(
        &device(),
        &user,
        &[PackageActionResult {
            package_id: "com.example.a".to_owned(),
            requested_action: PackageAction::Enable,
            action: PackageAction::Enable,
            before: PackageState::Disabled,
            after: Some(PackageState::Enabled),
            status: PackageResultStatus::Ok,
            message: "line1\nline2".to_owned(),
        }],
        "2026-12-31T00:00:00.0000000+00:00",
    );
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("model=Pixel_7"));
    assert!(lines[0].contains("action=Enable"));
    assert!(lines[0].contains("result=Ok:line1 line2"));
    assert!(lines[0].starts_with("2026-12-31T00:00:00.0000000+00:00\tserial="));
    service
        .append_log(
            &device(),
            &user,
            &[PackageActionResult {
                package_id: "com.example.a".to_owned(),
                requested_action: PackageAction::Enable,
                action: PackageAction::Enable,
                before: PackageState::Disabled,
                after: Some(PackageState::Enabled),
                status: PackageResultStatus::Ok,
                message: "ok".to_owned(),
            }],
        )
        .expect("append log");
    assert!(service.log_file_path().is_file());
    let catalog = load_embedded().catalog.expect("catalog");
    let selection_text = "com.example.a\ncom.android.systemui\nbad id\n";
    let parsed = parse_selection(selection_text, false, &catalog);
    assert_eq!(parsed.package_ids.len(), 2);
    assert_eq!(
        parsed.unknown_ids,
        vec!["com.example.a".to_owned(), "bad id".to_owned()]
    );
    assert_eq!(
        parsed.message,
        "2 package id(s) imported; 2 unknown id(s) ignored."
    );
    let json_text =
        r#"{"packages":[{"id":"com.example.a"},"com.android.systemui","com.example.a"]}"#;
    let parsed_json = parse_selection(json_text, true, &catalog);
    assert_eq!(
        parsed_json.package_ids,
        vec![
            "com.example.a".to_owned(),
            "com.android.systemui".to_owned()
        ]
    );
    assert_eq!(parsed_json.unknown_ids, vec!["com.example.a".to_owned()]);
    assert_eq!(
        normalize_selection(&[
            "b.b".to_owned(),
            "bad id".to_owned(),
            "a.a".to_owned(),
            "a.a".to_owned()
        ]),
        vec!["a.a".to_owned(), "b.b".to_owned()]
    );
    assert_eq!(
        selection_export_text(&["b.b".to_owned(), "a.a".to_owned()], true),
        "a.a\r\nb.b\r\n"
    );
    let export_path = dir.join("export.json");
    service
        .export_selection(&export_path, &["b.b".to_owned(), "a.a".to_owned()], false)
        .expect("export");
    let exported = fs::read_to_string(&export_path).expect("export text");
    let reparsed = parse_selection(&exported, true, &catalog);
    assert_eq!(
        reparsed.package_ids,
        vec!["a.a".to_owned(), "b.b".to_owned()]
    );
    let _ = fs::remove_dir_all(&dir);
}
