// SPDX-License-Identifier: GPL-3.0-or-later
//! Crash report text and files are redacted and never overwrite each other.

use fpm_core::RedactionContext;
use fpm_diag::{CrashReport, format_report, watchdog_report, write_report_with_context};

fn context() -> RedactionContext {
    RedactionContext::new(
        r"C:\Users\farman",
        r"C:\Users\farman\AppData\Local",
        r"C:\Users\farman\AppData\Roaming",
        r"C:\Program Files",
    )
}

#[test]
fn report_removes_user_names_and_keeps_the_technical_detail() {
    let report = CrashReport {
        source: "panic",
        message: r"cannot open C:\Users\farman\Documents\secret.txt",
        location: Some("src/main.rs:12:5"),
        backtrace: Some(r"at C:\Users\farman\code\fpm\src\main.rs and /home/alice/x"),
        causes: vec!["device busy".to_owned()],
    };

    let text = format_report(&report, &context());

    assert!(text.contains("FPM "));
    assert!(text.contains("Local Crash Report"));
    assert!(text.contains("Source: panic"));
    assert!(text.contains("Location: src/main.rs:12:5"));
    assert!(text.contains("device busy"));
    assert!(text.contains("Backtrace:"));
    assert!(
        !text.contains("farman"),
        "user name must not appear:\n{text}"
    );
    assert!(!text.contains("alice"), "POSIX user name must not appear");
    assert!(text.contains("%USERPROFILE%"));
    assert!(text.contains("$HOME"));
}

#[test]
fn empty_optional_fields_are_left_out() {
    let text = format_report(&CrashReport::new("startup", "no settings"), &context());
    assert!(text.contains("Message: no settings"));
    assert!(!text.contains("Location:"));
    assert!(!text.contains("Backtrace:"));
    assert!(!text.contains("--- Cause"));
}

#[test]
fn cause_chain_is_capped() {
    let mut report = CrashReport::new("task", "outer");
    report.causes = (0..10).map(|index| format!("cause {index}")).collect();
    let text = format_report(&report, &context());
    assert!(text.contains("--- Cause 1 ---"));
    assert!(text.contains("cause 5"));
    assert!(!text.contains("cause 6"));
}

#[test]
fn watchdog_stall_report_has_its_own_source() {
    let report = watchdog_report();
    assert_eq!(report.source, "watchdog");
    let text = format_report(&report, &context());
    assert!(text.contains("Source: watchdog"));
    assert!(text.contains("no heartbeat received before the deadline"));
}

#[test]
fn written_files_do_not_overwrite_each_other() {
    let folder = tempfile::TempDir::new().unwrap();
    let report = CrashReport::new("panic", r"C:\Users\farman\crash");

    let first = write_report_with_context(folder.path(), &report, &context()).unwrap();
    let second = write_report_with_context(folder.path(), &report, &context()).unwrap();

    assert_ne!(first, second);
    assert!(first.exists() && second.exists());
    let name = first.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with("crash-"), "unexpected name {name}");
    assert!(name.to_ascii_lowercase().ends_with(".txt"));

    let text = std::fs::read_to_string(&first).unwrap();
    assert!(text.contains("%USERPROFILE%"));
    assert!(!text.contains("farman"));
}
