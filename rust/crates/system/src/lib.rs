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
mod agents_catalog;
mod agents_models;
mod agents_page;
mod agents_sandbox;
mod boost;
mod boost_coordinator;
mod boot_time;
mod drive_health;
mod files_logic;
mod files_ordering;
mod files_rules;
mod files_scan;
mod growth_calc;
mod growth_models;
mod growth_service;
mod health_cards;
mod health_check;
mod health_factors;
mod health_markdown;
mod health_models;
mod health_score;
mod health_texts;
mod health_verdict;
mod health_view;
mod list;
mod local_time;
mod manager;
mod memory;
mod memory_texts;
mod model;
mod protection;
mod protection_actions;
mod protection_popup;
mod restore;
mod startup;
mod storage_map;
mod storage_map_measure;
mod temp_clean;
mod troubleshoot;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_boot_time;
#[cfg(windows)]
mod windows_memory;
#[cfg(windows)]
mod windows_startup;
#[cfg(windows)]
mod windows_storage;
pub use agents_catalog::{
    AgentCategory, AiAgentDefinition, CACHE_BUDGET_OPTIONS, DEFAULT_CACHE_BUDGET_BYTES,
    RedactionRoots, agent_for_startup, catalog as agent_catalog, expand_definition, expand_path,
    find as find_agent, is_over_budget, matches_startup, redact_path,
};
pub use agents_models::{
    AgentDiscoveryResult, AgentFolderFootprint, AgentFootprintReport, AgentPortFootprint,
    AgentStartupFootprint, AiAgentInfo,
};
pub use agents_page::{
    ListeningPort, build_markdown, cache_alert_text, cache_budget_bytes, cache_budget_gb,
    cache_budget_text, empty_text, footprint_summary, parse_listening_ports, parse_utc_seconds,
    summary_text,
};
pub use agents_sandbox::{
    SandboxAvailability, SandboxAvailabilityState, SandboxMappedFolder, SandboxOptions,
    build_sandbox_configuration, evaluate_sandbox,
};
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
pub use drive_health::{
    DISK_TABS, DriveHealthInfo, GROWTH_CLEAR_BODY, GROWTH_CLEAR_TITLE, GROWTH_HISTORY_CLEARED,
    GROWTH_INITIAL_SNAPSHOT, GROWTH_LIMITS_INVALID, GROWTH_NO_ALERTS, GROWTH_PAUSED,
    GROWTH_REFRESHED, GROWTH_RESUMED, GROWTH_RETENTION_UNLIMITED, HEALTH_FAILED, HEALTH_NONE,
    HEALTH_READING, HEALTH_UNAVAILABLE, TREEMAP_EMPTY, TREEMAP_FAILED, TREEMAP_INITIAL,
    TREEMAP_MEASURING, TREEMAP_UNAVAILABLE, TRIM_DISABLED, TRIM_ENABLED, TRIM_NOT_AVAILABLE,
    growth_export_failed, growth_export_folder_unavailable, growth_exported, growth_limits_saved,
    growth_refresh_failed, growth_retention_days, growth_unavailable, health_reported,
    treemap_measured,
};
pub use files_logic::{DuplicateGroup, FileItem, format_selection_summary, select_keep_path};
pub use files_ordering::{
    DEFAULT_THRESHOLD_BYTES, DOWNLOADS_COMPLETE, DUPLICATE_MIN_BYTES, DUPLICATES_COMPLETE,
    DuplicateGroupRow, INITIAL_STATUS, LARGE_COMPLETE, NOT_SCANNED, SCANNING_DOWNLOADS,
    SCANNING_DUPLICATES, display_file_name, downloads_detail, downloads_failed_text,
    downloads_summary, duplicate_review_lines, duplicate_selection, duplicates_failed_text,
    duplicates_summary, file_review_lines, filter_downloads, filter_large_files, large_detail,
    large_failed_text, large_summary, large_threshold_text, order_downloads, recycle_button_text,
    recycle_failed_status, recycle_status, review_headline, scanning_large_text, selection_summary,
    sort_large_files,
};
pub use files_rules::{
    DownloadsFilter, DuplicateKeepRule, FilesTab, LargeFileCategory, LargeFileSort,
    classify_large_file, extension, file_name, file_stem, has_extracted_sibling, is_archive,
    is_image_file, is_installer, parent_dir,
};
pub use files_scan::{
    DUPLICATE_FILE_CAP, DUPLICATE_GROUP_LIMIT, LARGE_FILE_CAP, LARGE_RESULT_LIMIT, find_duplicates,
    scan_downloads, scan_large_files, unix_secs,
};
pub use growth_calc::{
    analyze, change_text, confidence_for, format_iso_utc, format_one_decimal, parse_iso_utc,
};
pub use growth_models::{
    BASELINE_FLOOR_BYTES, ForecastConfidence, GrowthAvailability, GrowthWatchSettings,
    GrowthWatchStateDoc, MINIMUM_SAMPLES, MINIMUM_SPAN_DAYS, SECONDS_PER_DAY,
    STABLE_TOLERANCE_BYTES, SnapshotRetention, StorageGrowthReport, StorageSnapshotDoc,
    UNUSUAL_GROWTH_FLOOR_BYTES, VolumeGrowthRow, VolumeLimits, VolumePoint, VolumeSnapshot,
};
pub use growth_service::{GrowthWatchService, SNAPSHOT_INTERVAL_SECONDS};
pub use health_cards::{HealthResultCard, build_cards as build_health_cards};
pub use health_check::{CHECK_TEXTS, HealthCheckProbe, HealthCheckRunner, ProbeResult};
pub use health_markdown::build_markdown as build_health_markdown;
pub use health_models::{
    HealthCheckOutcome, HealthCheckReport, HealthCheckStageResult, HealthStage,
};
pub use health_score::{HealthFactor, HealthScoreCalculator, HealthScoreInputs, HealthScoreReport};
pub use health_texts::{
    PcDriveReading, PcInformationInput, PcMemoryReading, SCORE_FAILED_PREFIX,
    SCORE_REFRESHED_STATUS, SCORE_UNAVAILABLE_BAND, SCORE_UNAVAILABLE_MESSAGE, apps_stage,
    defaults_stage, defaults_unavailable, export_file_stamp, local_minute_of_timestamp,
    network_stage, pc_information_stage, previous_check_text, relative_check_time, space_stage,
    startup_stage, usage_traces_stage, usage_traces_unavailable,
};
pub use health_verdict::{HealthVerdict, HealthVerdictLevel};
pub use health_view::{
    APPS_CARD_SUBTITLE, CANCELLED_DETAIL, COULD_NOT_CHECK_PREFIX, HealthCheckRing,
    HealthChipPosition, HealthRailItem, INITIAL_DETAIL, INITIAL_SUBTITLE, INITIAL_TITLE,
    NOT_CHECKED_CARD_SUBTITLE, NOT_RUN_DETAIL, SCANNING_DETAIL, StageWords,
    USAGE_TRACES_CARD_SUBTITLE, chip_positions, progress_text, rail_items, stage_words,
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
pub use protection::{
    DEFENDER_UNAVAILABLE, DNS_FLUSH_OK, DNS_FLUSHING, DefenderStatus, HOSTS_APPLY_UNAVAILABLE,
    HostsFileState, MAX_HOSTS_DOMAINS, NETWORK_DIAGNOSTICS_UNAVAILABLE, ProtectionBanner,
    QUICK_SCAN_CANCELLED, QUICK_SCAN_CANCELLING, QUICK_SCAN_DISPATCHED, QUICK_SCAN_HISTORY_LIMIT,
    QUICK_SCAN_STARTED, QUICK_SCAN_STARTING, SPEED_TEST_UNAVAILABLE, UpdateStatus, checked_status,
    describe_defender, dns_flush_failed, extract_command_executable, friendly_browser_name,
    hosts_state_detail, parse_hosts_domains, protection_banner, push_quick_scan_history,
    quick_scan_elapsed, quick_scan_error, quick_scan_history_line, update_status_text,
    validate_speed_endpoint,
};
pub use protection_popup::{
    POPUP_CLEAR_STATUS, POPUP_CLEAR_SUMMARY, POPUP_EMPTY_SUMMARY, POPUP_INITIAL_SUMMARY,
    POPUP_SCANNING_SUMMARY, POPUP_UNAVAILABLE_SUMMARY, PopupSourceInfo, PopupWindow,
    group_popup_sources, history_count, is_ignored_popup_process, popup_revoke_status,
    popup_scan_summary, popup_toggle_status, record_sightings, seen_label, sorted_allowed,
};
pub use restore::{
    RestoreTimelineEntry, TIMELINE_DATE_FILTERS, TIMELINE_TYPES, changed_rows_text,
    default_settings_summary, filter_timeline, recommendation_text,
};
pub use startup::{
    FILTERS, INITIAL_HEADER, READ_ONLY_NOTE, StartupApp, StartupSource, approved_enabled,
    baseline_ids, baseline_status, can_toggle, filter_apps, folder_entry_name, header_text,
    impact_text, publisher_text, refresh_error, signature_text, source_text, toggle_message,
    undo_done_status, undo_text,
};
pub use storage_map::{
    INITIAL_EMPTY_TEXT, INITIAL_SUMMARY_TEXT, StorageFolderItem, StorageMapState, TOP_FOLDER_COUNT,
    classify_folder, default_root, measuring_status, normalise_path, parent_path, path_root,
};
pub use storage_map_measure::{MEASURE_DEPTH, measure_storage_map, percent_of_drive};
pub use temp_clean::{
    clean_safe_user_temp, clean_temp_roots, measure_temp_roots, reclaimable_temp_bytes,
};
pub use troubleshoot::{
    TROUBLESHOOT_CANCELLED, TROUBLESHOOT_FAILED_PREFIX, TROUBLESHOOT_PREVIEW_HINT,
    TROUBLESHOOT_RUNNING_PREFIX, TROUBLESHOOT_SKIPPED_ELEVATION, TROUBLESHOOT_VERIFIED_PREFIX,
    TroubleshootCategory, TroubleshootFix, ValidatedCommand, catalog, find_fix, fixes_for,
    validate_command, validate_service, validate_typed_action, validate_volume,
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
#[cfg(windows)]
pub use windows_storage::{
    directory_exists, fixed_drive_snapshots, measure_storage, read_drive_health, trim_enabled,
};
