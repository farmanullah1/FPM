// SPDX-License-Identifier: GPL-3.0-or-later
//! Behaviour tests for the helper's pure and file-system logic (card V10-R4-04).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fpm_core::MAX_DOMAINS_PER_REQUEST;
use fpm_helper::clean::ServiceControl;
use fpm_helper::dispatch::{HelperEnvironment, dispatch};
use fpm_helper::hosts::handle_manage_hosts_block;
use fpm_helper::process_runner::WindowsServiceControl;
use fpm_helper::protocol::{HelperCommand, HelperRequest, TroubleshootRequest};

struct FakeServices {
    stopped: Vec<String>,
    started: Vec<String>,
}

impl ServiceControl for FakeServices {
    fn stop_if_running(&mut self, service_name: &str) -> Result<bool, String> {
        self.stopped.push(service_name.to_owned());
        Ok(true)
    }

    fn start(&mut self, service_name: &str) -> Result<(), String> {
        self.started.push(service_name.to_owned());
        Ok(())
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let path =
        std::env::temp_dir().join(format!("fpm-helper-{label}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&path).expect("create temp dir");
    path
}

fn env<'a>(windows: &'a str, hosts: &'a Path, backups: &'a Path) -> HelperEnvironment<'a> {
    HelperEnvironment {
        windows_folder: windows,
        hosts_path: hosts,
        backups_dir: backups,
        stamp: "20260101-120000",
    }
}

fn hosts_request(domains: &[&str], request_id: &str) -> HelperRequest {
    HelperRequest {
        command: HelperCommand::ManageHostsBlock,
        request_id: request_id.to_owned(),
        domains: domains.iter().map(|domain| (*domain).to_owned()).collect(),
        ..HelperRequest::default()
    }
}

#[test]
fn hosts_block_is_written_backed_up_and_removed() {
    let root = temp_dir("hosts");
    let hosts = root.join("hosts");
    let backups = root.join("backups");
    let original = "# hosts\r\n127.0.0.1 localhost\r\n";
    fs::write(&hosts, original).expect("write hosts");
    let mut logs: Vec<String> = Vec::new();
    let mut log = |message: &str| logs.push(message.to_owned());

    let apply = handle_manage_hosts_block(
        &hosts_request(
            &["Example.COM", "ads.example.net", "example.com", " "],
            "r1",
        ),
        &hosts,
        &backups,
        "20260101-120000",
        &mut log,
    );
    assert!(apply.success, "{}", apply.message);
    assert_eq!(apply.request_id, "r1");
    assert!(apply.message.contains("Blocked 2 domain(s)"));
    let after_apply = fs::read_to_string(&hosts).expect("read hosts");
    assert!(after_apply.contains("# BEGIN FPM"));
    assert!(after_apply.contains("0.0.0.0 example.com"));
    assert!(after_apply.contains("0.0.0.0 ads.example.net"));
    let backup = backups.join("hosts-20260101-120000.hosts");
    assert_eq!(fs::read_to_string(&backup).expect("backup"), original);

    let remove = handle_manage_hosts_block(
        &hosts_request(&[], "r2"),
        &hosts,
        &backups,
        "20260101-120001",
        &mut log,
    );
    assert!(remove.success, "{}", remove.message);
    assert!(remove.message.contains("FPM hosts block removed"));
    let after_remove = fs::read_to_string(&hosts).expect("read hosts");
    assert!(!after_remove.contains("# BEGIN FPM"));
    assert!(after_remove.contains("127.0.0.1 localhost"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn hosts_rejects_invalid_domains_and_missing_file() {
    let root = temp_dir("hosts-invalid");
    let hosts = root.join("hosts");
    let backups = root.join("backups");
    let original = "127.0.0.1 localhost\n";
    fs::write(&hosts, original).expect("write hosts");
    let mut log = |_message: &str| {};

    let invalid = handle_manage_hosts_block(
        &hosts_request(&["not a domain"], "r1"),
        &hosts,
        &backups,
        "20260101-120000",
        &mut log,
    );
    assert!(!invalid.success);
    assert_eq!(
        invalid.message,
        "'not a domain' is not a valid domain name."
    );
    assert_eq!(fs::read_to_string(&hosts).expect("hosts"), original);
    assert!(!backups.exists());

    let too_many: Vec<String> = (0..=MAX_DOMAINS_PER_REQUEST)
        .map(|index| format!("host{index}.example.com"))
        .collect();
    let request = HelperRequest {
        command: HelperCommand::ManageHostsBlock,
        domains: too_many,
        ..HelperRequest::default()
    };
    let rejected =
        handle_manage_hosts_block(&request, &hosts, &backups, "20260101-120000", &mut log);
    assert!(!rejected.success);
    assert!(rejected.message.contains("At most"));
    assert_eq!(fs::read_to_string(&hosts).expect("hosts"), original);

    let missing = handle_manage_hosts_block(
        &hosts_request(&["example.com"], "r2"),
        &root.join("missing-hosts"),
        &backups,
        "20260101-120000",
        &mut log,
    );
    assert!(!missing.success);
    assert_eq!(missing.message, "The Windows hosts file was not found.");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn hosts_backup_retains_newest_twenty() {
    let root = temp_dir("hosts-retention");
    let hosts = root.join("hosts");
    let backups = root.join("backups");
    fs::write(&hosts, "127.0.0.1 localhost\n").expect("write hosts");
    fs::create_dir_all(&backups).expect("backups dir");
    for index in 0..25 {
        let name = format!("hosts-202601{index:02}-120000.hosts");
        fs::write(backups.join(name), "old").expect("write old backup");
    }
    let mut log = |_message: &str| {};
    let response = handle_manage_hosts_block(
        &hosts_request(&["example.com"], "r1"),
        &hosts,
        &backups,
        "20270101-120000",
        &mut log,
    );
    assert!(response.success, "{}", response.message);
    let kept: Vec<String> = fs::read_dir(&backups)
        .expect("read backups")
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    assert_eq!(kept.len(), 20);
    assert!(kept.contains(&"hosts-20270101-120000.hosts".to_owned()));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn clean_rule_deletes_only_old_files_and_reports_counts() {
    let root = temp_dir("clean");
    let windows = root.join("Windows");
    let temp = windows.join("Temp");
    fs::create_dir_all(temp.join("nested")).expect("temp dirs");
    let old = temp.join("old.log");
    let young = temp.join("nested").join("young.tmp");
    fs::write(&old, "1234567890").expect("old");
    fs::write(&young, "young").expect("young");
    let now = SystemTime::now();
    let old_time = now - Duration::from_hours(48);
    fs::File::options()
        .write(true)
        .open(&old)
        .expect("open old")
        .set_modified(old_time)
        .expect("set old mtime");
    let request = HelperRequest {
        command: HelperCommand::CleanRule,
        rule_id: "windows.system-temp".to_owned(),
        request_id: "req-1".to_owned(),
        ..HelperRequest::default()
    };
    let mut services = FakeServices {
        stopped: Vec::new(),
        started: Vec::new(),
    };
    let mut log = |_message: &str| {};
    let response = fpm_helper::clean::handle_clean_rule(
        &request,
        &windows.to_string_lossy(),
        now,
        &mut services,
        &mut log,
    );
    assert!(response.success, "{}", response.message);
    assert_eq!(response.bytes_freed, 10);
    assert_eq!(response.files_deleted, 1);
    assert_eq!(response.files_skipped, 0);
    assert!(response.message.contains("10 B removed from 1 file(s)."));
    assert!(!old.exists());
    assert!(young.exists());
    assert_eq!(services.stopped, Vec::<String>::new());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn update_cache_rule_stops_and_restarts_fixed_services() {
    let root = temp_dir("clean-update");
    let windows = root.join("Windows");
    let downloads = windows.join("SoftwareDistribution").join("Download");
    fs::create_dir_all(&downloads).expect("downloads dir");
    let file = downloads.join("update.bin");
    fs::write(&file, "abcd").expect("update file");
    let request = HelperRequest {
        command: HelperCommand::CleanRule,
        rule_id: "windows.update-cache".to_owned(),
        ..HelperRequest::default()
    };
    let mut services = FakeServices {
        stopped: Vec::new(),
        started: Vec::new(),
    };
    let mut log = |_message: &str| {};
    let response = fpm_helper::clean::handle_clean_rule(
        &request,
        &windows.to_string_lossy(),
        SystemTime::now() + Duration::from_secs(60),
        &mut services,
        &mut log,
    );
    assert!(response.success, "{}", response.message);
    assert!(!file.exists());
    assert_eq!(services.stopped, vec!["wuauserv", "bits"]);
    assert_eq!(services.started, vec!["wuauserv", "bits"]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn unknown_rule_and_invalid_typed_commands_fail_without_running_processes() {
    let root = temp_dir("validation");
    let windows = root.join("Windows");
    let hosts = root.join("hosts");
    let backups = root.join("backups");
    let mut services = WindowsServiceControl;
    let mut log = |_message: &str| {};

    let unknown = dispatch(
        &HelperRequest {
            command: HelperCommand::CleanRule,
            rule_id: "windows.not-a-rule".to_owned(),
            ..HelperRequest::default()
        },
        &env(&windows.to_string_lossy(), &hosts, &backups),
        SystemTime::now(),
        &mut services,
        &mut log,
    );
    assert!(!unknown.success);
    assert_eq!(
        unknown.message,
        "Unknown cleanup rule 'windows.not-a-rule'."
    );

    let sfc = dispatch(
        &HelperRequest {
            command: HelperCommand::RunSfc,
            troubleshoot: TroubleshootRequest {
                action: "Calc".to_owned(),
                ..TroubleshootRequest::default()
            },
            ..HelperRequest::default()
        },
        &env(&windows.to_string_lossy(), &hosts, &backups),
        SystemTime::now(),
        &mut services,
        &mut log,
    );
    assert!(!sfc.success);
    assert_eq!(sfc.message, "Unsupported SFC mode.");

    let dism = dispatch(
        &HelperRequest {
            command: HelperCommand::RunDism,
            troubleshoot: TroubleshootRequest {
                action: "Nope".to_owned(),
                ..TroubleshootRequest::default()
            },
            ..HelperRequest::default()
        },
        &env(&windows.to_string_lossy(), &hosts, &backups),
        SystemTime::now(),
        &mut services,
        &mut log,
    );
    assert!(!dism.success);
    assert_eq!(dism.message, "Unsupported DISM mode.");

    let service = dispatch(
        &HelperRequest {
            command: HelperCommand::RestartService,
            troubleshoot: TroubleshootRequest {
                service_name: "evil-service".to_owned(),
                ..TroubleshootRequest::default()
            },
            ..HelperRequest::default()
        },
        &env(&windows.to_string_lossy(), &hosts, &backups),
        SystemTime::now(),
        &mut services,
        &mut log,
    );
    assert!(!service.success);
    assert_eq!(service.message, "Unsupported service name.");

    let volume = dispatch(
        &HelperRequest {
            command: HelperCommand::ChkdskScan,
            troubleshoot: TroubleshootRequest {
                volume: r"C:\; calc".to_owned(),
                ..TroubleshootRequest::default()
            },
            ..HelperRequest::default()
        },
        &env(&windows.to_string_lossy(), &hosts, &backups),
        SystemTime::now(),
        &mut services,
        &mut log,
    );
    assert!(!volume.success);
    assert_eq!(volume.message, "Unsupported volume.");

    let debloat = dispatch(
        &HelperRequest {
            command: HelperCommand::ApplyTweak,
            tweak_id: "win11debloat.example".to_owned(),
            ..HelperRequest::default()
        },
        &env(&windows.to_string_lossy(), &hosts, &backups),
        SystemTime::now(),
        &mut services,
        &mut log,
    );
    assert!(!debloat.success);
    assert_eq!(debloat.message, "Unknown tweak 'win11debloat.example'.");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn backup_stamp_formats_local_timestamp() {
    assert_eq!(
        fpm_helper::hosts::backup_stamp("2026-12-30 14:05:09"),
        "20261230-140509"
    );
    assert_eq!(fpm_helper::hosts::backup_stamp("bad"), "00000000-000000");
}
