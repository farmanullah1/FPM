// SPDX-License-Identifier: GPL-3.0-or-later
//! Process model and display helpers ported from C# `ProcessInfo`, `ProcessRowViewModel` and
//! `ProcessViewModel` (card V10-R3-01).

use fpm_core::format_bytes;

/// Icon key used by every process row, mirroring `ProcessRowViewModel.IconKey`.
pub const ICON_KEY: &str = "Process";

/// Sort options shown by the Process page, in oracle order.
pub const ROW_TEXT_SORT_OPTIONS: [&str; 3] = ["Memory", "CPU", "Name"];

/// Tab identifiers, matching `ProcessViewModel.AppsTab`, `BackgroundTab` and `MemoryTab`.
pub struct Tabs;

impl Tabs {
    /// The Apps tab.
    pub const APPS: &'static str = "apps";
    /// The Background tab.
    pub const BACKGROUND: &'static str = "background";
    /// The Memory tab (hosted once the Memory page exists, card V10-R3-03).
    pub const MEMORY: &'static str = "memory";
}

/// Snapshot of a running process, matching C# `ProcessInfo`.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessInfo {
    /// Operating-system process id.
    pub process_id: u32,
    /// Image name without `.exe`, as `Process.ProcessName` reports it.
    pub name: String,
    /// CPU usage since the previous sample, in percent of all cores.
    pub cpu_percent: f64,
    /// Working set in bytes.
    pub memory_bytes: i64,
    /// True for session-0, critical and protected processes.
    pub is_system: bool,
    /// Publisher text; this build claims no publisher extraction.
    pub publisher: String,
    /// Signature status; nothing is claimed as verified unless measured.
    pub signature_status: String,
    /// Startup impact; Windows does not expose it through this source.
    pub impact_text: String,
    /// True when the process owns a visible top-level window.
    pub has_main_window: bool,
}

impl ProcessInfo {
    /// Creates a snapshot with the oracle default metadata texts.
    #[must_use]
    pub fn new(
        process_id: u32,
        name: String,
        cpu_percent: f64,
        memory_bytes: i64,
        is_system: bool,
        has_main_window: bool,
    ) -> Self {
        Self {
            process_id,
            name,
            cpu_percent,
            memory_bytes,
            is_system,
            publisher: "Unavailable".to_owned(),
            signature_status: "Unverified".to_owned(),
            impact_text: "Impact not measured".to_owned(),
            has_main_window,
        }
    }

    /// CPU text with one decimal, e.g. `2.5%`, matching `ProcessInfo.CpuText`.
    #[must_use]
    pub fn cpu_text(&self) -> String {
        format!("{:.1}%", self.cpu_percent)
    }

    /// Working-set text, matching `ProcessInfo.MemoryText`.
    #[must_use]
    pub fn memory_text(&self) -> String {
        format_bytes(self.memory_bytes)
    }

    /// Row PID text, e.g. `PID 7`, matching `ProcessRowViewModel.PidText`.
    #[must_use]
    pub fn pid_text(&self) -> String {
        format!("PID {}", self.process_id)
    }

    /// Row second line, e.g. `PID 7 · Memory usage: 976.56 KB`, matching
    /// `ProcessRowViewModel.MemoryLine`.
    #[must_use]
    pub fn memory_line(&self) -> String {
        format!(
            "PID {} · Memory usage: {}",
            self.process_id,
            self.memory_text()
        )
    }
}
