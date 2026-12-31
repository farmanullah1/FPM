// SPDX-License-Identifier: GPL-3.0-or-later
//! Behaviour tests for the package scan/apply engine (V10-R4-07).

use std::collections::VecDeque;

use fpm_adb::command::{AdbCommand, build};
use fpm_adb::engine::{AdbCommandExecutor, BuiltInPackageListProvider, PackageEngine};
use fpm_adb::model::{AdbConnectionKind, AdbDevice, AdbDeviceState};
use fpm_adb::package::{
    PackageAction, PackageActionRequest, PackageApplyOptions, PackageBatchStatus,
    PackageResultStatus, PackageScanStatus, PackageState,
};
use fpm_adb::service::AdbProcessResult;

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

fn ok(stdout: &str) -> AdbProcessResult {
    AdbProcessResult {
        exit_code: 0,
        standard_output: stdout.to_owned(),
        ..AdbProcessResult::default()
    }
}

fn fail(stderr: &str) -> AdbProcessResult {
    AdbProcessResult {
        exit_code: 1,
        standard_error: stderr.to_owned(),
        ..AdbProcessResult::default()
    }
}

struct FakeExecutor {
    responses: VecDeque<AdbProcessResult>,
    seen: Vec<String>,
}

impl AdbCommandExecutor for FakeExecutor {
    fn execute(&mut self, _device: &AdbDevice, command: &AdbCommand) -> AdbProcessResult {
        self.seen.push(build(command).unwrap_or_default().join(" "));
        self.responses
            .pop_front()
            .unwrap_or_else(|| AdbProcessResult {
                exit_code: 1,
                standard_error: "unexpected".to_owned(),
                ..AdbProcessResult::default()
            })
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn engine_scan_and_apply_are_checked_with_a_fake_executor() {
    let scan_outputs = || {
        vec![
            ok("package:com.example.a\npackage:com.example.b\npackage:com.example.c\n"),
            ok("package:com.example.b\n"),
            ok("package:com.example.a\n"),
            ok("package:com.example.b\n"),
        ]
    };
    let mut responses = scan_outputs();
    responses.push(ok("Success"));
    let mut verify = scan_outputs();
    verify[2] = ok("");
    verify[3] = ok("package:com.example.a\npackage:com.example.b\n");
    responses.extend(verify);
    let mut executor = FakeExecutor {
        responses: responses.into(),
        seen: Vec::new(),
    };
    let mut lists = BuiltInPackageListProvider::new();
    let mut engine = PackageEngine::new(&mut lists, &mut executor);
    let result = engine.apply(
        &device(),
        0,
        &[
            PackageActionRequest {
                package_id: "com.example.a".to_owned(),
                action: PackageAction::Disable,
            },
            PackageActionRequest {
                package_id: "com.android.systemui".to_owned(),
                action: PackageAction::Disable,
            },
        ],
        &PackageApplyOptions::default(),
        &|| false,
    );
    assert_eq!(result.status, PackageBatchStatus::Completed);
    assert!(result.verified);
    assert_eq!(result.results.len(), 2);
    assert_eq!(result.results[0].status, PackageResultStatus::Ok);
    assert_eq!(result.results[0].after, Some(PackageState::Disabled));
    assert_eq!(result.results[1].status, PackageResultStatus::Failed);
    assert_eq!(
        result.message,
        "1 succeeded, 0 already, 1 failed, 0 blocked."
    );
    assert_eq!(result.dependency_warnings.len(), 0);
    let mut no_device = device();
    no_device.state = AdbDeviceState::Unauthorized;
    let unavailable = engine.scan(&no_device, 0, &|| false);
    assert_eq!(unavailable.status, PackageScanStatus::Unavailable);
    let mut failure = FakeExecutor {
        responses: vec![fail("error: device offline")].into(),
        seen: Vec::new(),
    };
    let mut failure_lists = BuiltInPackageListProvider::with_catalog(
        fpm_adb::catalog::load_embedded().catalog.expect("catalog"),
    );
    let mut failure_engine = PackageEngine::new(&mut failure_lists, &mut failure);
    let failed = failure_engine.scan(&device(), 0, &|| false);
    assert_eq!(failed.status, PackageScanStatus::Disconnected);
    assert_eq!(failed.message, "Package scan failed: error: device offline");
}
