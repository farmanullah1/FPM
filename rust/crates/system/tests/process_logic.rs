// SPDX-License-Identifier: GPL-3.0-or-later
//! Rust-only tests for Process page safety rules and CPU sampling (card V10-R3-01).

use fpm_system::{
    CANCEL_STATUS, CloseOutcome, CpuSampler, ProcessBackend, ProcessManager, ProcessSample,
    TerminateOutcome, close_result_message, end_result_message, refusal,
};

#[test]
fn refusal_follows_the_csharp_order_and_texts() {
    assert_eq!(
        refusal(4, "System", 1, 999, "FPM").as_deref(),
        Some("System is a critical system process and cannot be ended.")
    );
    assert_eq!(
        refusal(50, "svchost", 1, 999, "FPM").as_deref(),
        Some("svchost is a critical system process and cannot be ended.")
    );
    assert_eq!(
        refusal(50, "fpm-app-shell", 1, 50, "FPM").as_deref(),
        Some("FPM cannot end its own process.")
    );
    assert_eq!(
        refusal(60, "FPM.Helper", 1, 999, "FPM").as_deref(),
        Some(
            "FPM.Helper is protected. Microsoft PC Manager and FPM are never terminated from here."
        )
    );
    assert_eq!(
        refusal(61, "MSPCManagerService", 1, 999, "FPM").as_deref(),
        Some(
            "MSPCManagerService is protected. Microsoft PC Manager and FPM are never terminated from here."
        )
    );
    assert_eq!(
        refusal(62, "worker", 0, 999, "FPM").as_deref(),
        Some(fpm_system::REFUSAL_SESSION_ZERO)
    );
    assert_eq!(refusal(70, "notepad", 1, 999, "FPM"), None);
}

#[test]
fn result_messages_match_the_oracle() {
    assert_eq!(
        close_result_message("editor", &CloseOutcome::Closed),
        "editor closed itself."
    );
    assert_eq!(
        close_result_message("editor", &CloseOutcome::StillRunning),
        "editor is still running after the close request."
    );
    assert_eq!(
        close_result_message("editor", &CloseOutcome::NoWindow),
        "editor has no window to close."
    );
    assert_eq!(
        close_result_message("editor", &CloseOutcome::Gone),
        "editor is no longer running."
    );
    assert_eq!(
        end_result_message("editor", 7, &TerminateOutcome::Ended),
        "editor (PID 7) was ended."
    );
    assert_eq!(
        end_result_message(
            "editor",
            7,
            &TerminateOutcome::AccessDenied("denied".to_owned())
        ),
        "Access denied: denied Run PC Manager as administrator for elevated processes."
    );
    assert_eq!(
        end_result_message("editor", 7, &TerminateOutcome::Missing("gone".to_owned())),
        "gone"
    );
    assert_eq!(CANCEL_STATUS, "The app was left running.");
}

#[test]
fn cpu_sampler_needs_two_samples_and_clamps() {
    let mut sampler = CpuSampler::new();
    assert!(sampler.is_empty());
    assert!(sampler.record(1, 1_000_000, 1_000, 4).abs() < f64::EPSILON);
    // 100 ms of CPU over 1 s wall time on 4 cores = 2.5 %.
    assert!((sampler.record(1, 2_000_000, 2_000, 4) - 2.5).abs() < f64::EPSILON);
    // A clock that did not advance reports 0 instead of a huge number.
    assert!(sampler.record(1, 9_000_000, 2_000, 4).abs() < f64::EPSILON);
    // More CPU time than wall time is clamped to 100.
    assert!((sampler.record(1, 90_000_000, 3_000, 4) - 100.0).abs() < f64::EPSILON);
    assert_eq!(sampler.len(), 1);
    sampler.retain(&[]);
    assert!(sampler.is_empty());
}

struct Stub {
    rows: Vec<ProcessSample>,
    close: CloseOutcome,
    terminate: TerminateOutcome,
}

impl ProcessBackend for Stub {
    fn snapshot(&mut self) -> Result<Vec<ProcessSample>, String> {
        Ok(self.rows.clone())
    }

    fn request_close(&mut self, _pid: u32, _wait_ms: u32) -> Result<CloseOutcome, String> {
        Ok(self.close.clone())
    }

    fn terminate(&mut self, _pid: u32) -> TerminateOutcome {
        self.terminate.clone()
    }
}

fn row(pid: u32, name: &str, session: u32, window: bool) -> ProcessSample {
    ProcessSample {
        process_id: pid,
        name: name.to_owned(),
        cpu_ticks: 0,
        memory_bytes: 1024,
        session_id: session,
        has_main_window: window,
    }
}

#[test]
fn refresh_marks_system_rows_and_sorts_by_cpu_then_memory() {
    let mut manager = ProcessManager::new(
        Stub {
            rows: vec![
                row(10, "notepad", 1, true),
                row(11, "svchost", 1, false),
                row(12, "explorer", 1, true),
                row(13, "session-zero", 0, false),
                row(14, "fpm-app-shell", 1, true),
            ],
            close: CloseOutcome::Closed,
            terminate: TerminateOutcome::Ended,
        },
        500,
        "FPM".to_owned(),
    );
    let rows = manager.refresh(1_000, 4).expect("refresh");
    // Every row has 0 % CPU and the same memory, so the stable sort keeps the snapshot order.
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "notepad",
            "svchost",
            "explorer",
            "session-zero",
            "fpm-app-shell"
        ]
    );
    let by_name = |name: &str| {
        rows.iter()
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("missing row {name}"))
    };
    assert!(!by_name("notepad").is_system);
    assert!(by_name("svchost").is_system, "svchost is protected");
    assert!(
        by_name("explorer").is_system,
        "explorer is on the AppInfo protected list"
    );
    assert!(by_name("session-zero").is_system, "session 0 is system");
    assert!(
        by_name("fpm-app-shell").is_system,
        "FPM itself is protected"
    );
}

#[test]
fn protected_or_unknown_processes_are_refused_before_any_action() {
    let mut manager = ProcessManager::new(
        Stub {
            rows: vec![row(7, "notepad", 1, true), row(8, "svchost", 1, false)],
            close: CloseOutcome::Closed,
            terminate: TerminateOutcome::Ended,
        },
        500,
        "FPM".to_owned(),
    );
    manager.refresh(1_000, 4).expect("refresh");
    let error = manager.request_close(8, 1_000).expect_err("refused");
    assert!(error.contains("critical system process"));
    let error = manager.confirm_end(999).expect_err("missing");
    assert_eq!(error, "Process 999 is no longer running.");
}

#[test]
fn access_denied_from_terminate_is_reported_with_the_admin_hint() {
    let mut manager = ProcessManager::new(
        Stub {
            rows: vec![row(7, "notepad", 1, true)],
            close: CloseOutcome::NoWindow,
            terminate: TerminateOutcome::AccessDenied("Access is denied.".to_owned()),
        },
        500,
        "FPM".to_owned(),
    );
    manager.refresh(1_000, 4).expect("refresh");
    let outcome = manager.request_close(7, 1_000).expect("close");
    assert_eq!(outcome.message, "notepad has no window to close.");
    assert!(outcome.needs_confirm);
    let ended = manager.confirm_end(7).expect("end");
    assert!(!ended.success);
    assert!(ended.message.starts_with("Access denied: "));
    assert!(ended.message.contains("Run PC Manager as administrator"));
}
