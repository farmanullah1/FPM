// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM system pages (cards V10-R3-01, V10-R3-02, V10-R3-03): Process page logic ported from
//! `PCManager.Core.Processes`, `ProcessViewModel`, `ProcessRowViewModel` and `ProcessManager`;
//! Startup and boot-time logic ported from `StartupPageViewModel`, `StartupAppViewModel`,
//! `BootTimeViewModel` and `BootTimeModels`; Memory and Boost logic ported from
//! `MemoryViewModel`, `MemoryDiagnosticsService`, `BoostVisualPolicy`, `TempConsentPolicy`,
//! `BoostCoordinator` and `HomeViewModel`.
//!
//! The C# build remains the oracle (L31); pure behaviour is checked with the golden vectors in
//! `contracts/golden/fpm-system/`. The Win32 process wrapper lives in `fpm-win`; the manager here
//! holds the refusal rules, CPU sampling and the end/close flow so the shell can use a fake
//! backend in tests.

#![forbid(unsafe_code)]

mod boost;
mod boost_coordinator;
mod boot_time;
mod list;
mod manager;
mod memory;
mod memory_texts;
mod model;
mod startup;
mod temp_clean;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_boot_time;
#[cfg(windows)]
mod windows_memory;
#[cfg(windows)]
mod windows_startup;

pub use boost::{
    BOOST_BUTTON_TOOLTIP, BUSY_LABEL, BoostFillMode, BoostPhase, BoostPolicy, BoostTrigger,
    BoostVisual, CANCELLED_LABEL, CARD_TITLE, CONSENT_ALLOW_LABEL, CONSENT_CANCEL_LABEL,
    CONSENT_REMEMBER_LABEL, CONSENT_SKIP_LABEL, CONSENT_TITLE, ERROR_COMPACT_LABEL, ERROR_LABEL,
    IDLE_LABEL, INITIAL_BOOST_STATUS, INITIAL_RESULT_TEXT, MEMORY_USAGE_LABEL, RESULT_LABEL,
    SETTLE_DELAY_SECONDS, SMART_OFF, SMART_TOGGLE_LABEL, SMART_TOGGLE_TOOLTIP,
    STATUS_AUTOMATIC_COMPLETE, STATUS_CANCELLED, STATUS_COMPLETE, STATUS_FAILED, TEMP_FILES_LABEL,
    TempConsentChoice, TempConsentDecision, TempConsentPolicy, consent_question, smart_on_text,
    visual_for,
};
pub use boost_coordinator::{BoostBackend, BoostCoordinator, BoostRunError};
pub use boot_time::{
    BOOT_EVENT_LABEL, BootPerformanceSample, BootTimeAvailability, BootTimeReport, HISTORY_DEPTH,
    RawBootEvent, SOURCE_TEXT, build_report, parse_boot_events, parse_iso_utc_seconds,
};
pub use list::{
    SUGGESTED_COUNT, background, filter_and_sort, footprint_text, foreground, is_background,
    is_user_app, suggested,
};
pub use manager::{
    CANCEL_STATUS, CloseOutcome, CpuSampler, EndOutcome, INITIAL_SUMMARY, ProcessBackend,
    ProcessManager, ProcessSample, REFUSAL_SESSION_ZERO, TerminateOutcome, close_result_message,
    end_prompt, end_result_message, refusal, sort_tie_key,
};
pub use memory::{
    MemoryPage, MemoryPressureLevel, MemoryReliefPlan, MemoryReliefResult, MemoryRow,
    MemorySnapshot, MemoryTrimResult, ProcessMemoryItem, delta_bytes, is_protected_process,
    pressure_for_load,
};
pub use memory_texts::{
    CLEAR_LABEL, CLOSE_SELECTED_LABEL, COMPLETED_STATUS, CONFIRM_TITLE,
    DEFAULT_PRESSURE_DESCRIPTION, EMPTY_PLAN_SUMMARY, HEALTHY_DESCRIPTION, HIGH_DESCRIPTION,
    MODERATE_DESCRIPTION, NONE_STATUS, PAGE_SUBTITLE, PAGE_TITLE, PRESSURE_LABEL,
    PRIVATE_BYTES_TOOLTIP, PROTECTED_NOTE, REFRESH_FAILED_STATUS, REFRESH_LABEL, RELIEF_HEADING,
    RELIEF_SUBTITLE, SELECT_SAFE_LABEL, SYSTEM_MEMORY_HEADING, WORKING_SET_TOOLTIP,
    relief_confirm_message, relief_report_text, relief_summary,
};
pub use model::{ICON_KEY, ProcessInfo, ROW_TEXT_SORT_OPTIONS, Tabs};
pub use startup::{
    FILTERS, INITIAL_HEADER, READ_ONLY_NOTE, StartupApp, StartupSource, approved_enabled,
    baseline_ids, baseline_status, can_toggle, filter_apps, folder_entry_name, header_text,
    impact_text, publisher_text, refresh_error, signature_text, source_text, toggle_message,
    undo_done_status, undo_text,
};
pub use temp_clean::{
    clean_safe_user_temp, clean_temp_roots, measure_temp_roots, reclaimable_temp_bytes,
};

#[cfg(windows)]
pub use windows::WindowsProcessBackend;
#[cfg(windows)]
pub use windows_boot_time::{BootTimeRead, read_boot_time};
#[cfg(windows)]
pub use windows_memory::{
    WindowsBoostBackend, eligible_processes, execute_relief_plan, optimize_memory,
    read_memory_snapshot,
};
#[cfg(windows)]
pub use windows_startup::read_startup_apps;
