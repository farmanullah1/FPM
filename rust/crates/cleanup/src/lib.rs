// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM cleanup engine (cards V10-R2-01, V10-R2-02, V10-R2-03).
//!
//! The safety guard is the hard runtime veto for every cleanup rule. It is a data-driven
//! decision over a normalised Windows path: the rule's own roots are the only places it may
//! touch, and a static table refuses system folders, user document roots, FPM's own data,
//! credential-like names, reparse points and user-whitelisted paths.
//!
//! The rule catalog, the scanner and the review helpers (profiles, modes, groups, health
//! handoff, text formatting, elevated targets) are the read-only half of the cleanup chain:
//! the catalog expands the shared `data/cleanup/rules.json` against the real folders (or a
//! test probe), and the scanner measures rule roots without deleting, moving or calling any
//! shell API.
//!
//! The C# build remains the oracle (L31); behaviour is checked with shared golden vectors in
//! `contracts/golden/fpm-cleanup/` and property tests for path tricks. Differences are listed
//! in `docs/dev/PORT_DIFFERENCES.md`.

#![forbid(unsafe_code)]

mod approval;
mod catalog;
mod datetime;
mod deep_cleanup;
mod delete_contents;
mod discovery;
mod elevated;
mod environment;
mod error;
mod execute_item;
mod executor;
mod executor_report;
mod format;
mod freshness;
mod groups;
mod health;
mod history;
mod json_list;
mod log;
mod plan;
mod probes;
mod profiles;
mod quarantine;
mod quarantine_fs;
mod quarantine_models;
mod quarantine_ops;
mod report;
mod restore_point;
mod roots;
mod safety;
mod scanner;
mod tables;
mod text;
mod undo;
mod validate;
mod windows_path;

pub use approval::{
    ApprovalKind, ApprovalResult, ApprovedPlan, parse as parse_approval,
    parse_at as parse_approval_at,
};
pub use catalog::{Action, Confidence, Rule, RuleCatalog, Tier};
pub use datetime::{format_local_minute, format_utc_time, parse_utc_time};
pub use deep_cleanup::{
    REVIEW_CANCEL_HINT, STEP_LABELS, StepView, confirm_button_text, delete_button_text,
    drive_chip_text, expand_text, from_health_check_text, group_selected_text, method_for,
    method_note, mode_message, path_summary, report_drive_text, report_freed_text,
    report_row_detail, report_skipped_text, report_text, review_headline, review_tier_text,
    scan_measured_text, scan_nothing_text, steps, undo_button_text, undo_summary_text, why_text,
};
pub use elevated::{
    ElevatedCleanTarget, all as elevated_all, get as elevated_get, try_get as elevated_try_get,
};
pub use environment::{CatalogRoots, FsProbe, ProcessFs};
pub use error::Error;
pub use executor::{
    CleanupLog, ElevatedCleaner, ElevationOutcome, Executor, FreeSpaceProbe, MissingElevatedHelper,
    NoFreeSpaceProbe, NoRecycleBinControl, NullLog, QuarantineStore, RecycleBinControl,
};
pub use executor_report::drive_root;
pub use format::{format_bytes, format_delta};
pub use freshness::is_stale as is_plan_stale;
pub use groups::{
    CleanupGroup, CleanupSelection, build_groups, summarize, summarize_all, tier_text,
};
pub use health::{
    ALL_STAGES, HealthCleanupRequest, HealthStage, apply_request as health_apply_request,
    includes_candidate as health_includes_candidate, includes_row as health_includes_row,
    is_actionable,
};
pub use history::{CleanupHistoryEntry, CleanupHistoryService, HistoryNotice};
pub use log::{FileCleanupLog, LOG_FILE_NAME, log_folder, timestamp as log_timestamp};
pub use plan::{CleanupPlan, CleanupPlanItem};
pub use probes::{NoProcessProbe, NoRecycleBin, ProcessProbe, RecycleBinProbe};
#[cfg(windows)]
pub use probes::{
    WindowsFreeSpaceProbe, WindowsProcessProbe, WindowsRecycleBinControl, WindowsRecycleBinProbe,
};
pub use profiles::{
    CleanupMode, CleanupProfile, CleanupProfileKind, ONE_CLICK, apply_mode, find_mode,
    includes as profile_includes, includes_candidate as profile_includes_candidate, modes,
    profiles,
};
pub use quarantine::{QuarantinePolicy, QuarantineService};
pub use quarantine_models::{
    OperationResult, QuarantineEntry, QuarantineFileResult, QuarantinePurgeResult,
    QuarantineRefusalKind,
};
pub use report::{CleanupItemResult, CleanupReport};
pub use restore_point::{MissingRestorePointHelper, RestorePointInfo, RestorePointService};
pub use safety::{NoWhitelist, SafetyGuard, SafetyVerdict, Whitelist};
#[cfg(windows)]
pub use scanner::scan_system;
pub use scanner::{Measurement, ScanCandidate, ScanResult, measure, measure_at, scan, scan_at};
pub use text::{
    CleanupItemOutcome, DriveMeasurement, confidence_text, display_date, group_digits,
    is_recycle_action, utc_date,
};
pub use undo::{
    RECYCLE_BIN_NOTE, RESTORE_INSTRUCTIONS, UndoCenterState, UndoEntry, UndoTarget, build_timeline,
    build_undo_center, restore_many_message, undo_target,
};
