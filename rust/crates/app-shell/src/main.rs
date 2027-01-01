// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM Rust app shell (cards V10-R1-06, V10-R1-07, V10-R1-08): Tauri 2 window with custom
//! title bar, design tokens from `data/design/tokens.json`, reduced motion, navigation rail,
//! command palette, keyboard shortcuts sheet, contextual help, registry-backed feature choices,
//! first-run chooser and Settings → Features.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![recursion_limit = "256"]

mod about_info;
mod agents;
mod agents_actions;
mod agents_data;
mod android_actions;
mod android_batch;
mod android_commands;
mod android_payload;
mod android_runtime;
mod android_state;
#[cfg(test)]
mod android_tests;
mod app_startup;
mod appearance;
mod apps;
mod apps_data;
mod apps_hub;
mod apps_leftovers;
mod apps_scan;
mod apps_state;
mod apps_updates;
mod audio_guard;
mod audio_guard_actions;
mod audio_guard_commands;
mod audio_guard_payload;
mod audio_guard_r403;
mod audio_guard_rules;
mod audio_guard_tray;
mod boost;
mod capture_files;
mod capture_page;
mod cleanup;
mod cleanup_json;
mod crash_report;
mod debloat;
mod debloat_advanced;
mod debloat_cli;
mod debloat_cli_core;
mod debloat_commands;
mod debloat_helper;
#[cfg(test)]
mod debloat_helper_tests;
mod debloat_payload;
mod debloat_profiles;
mod debloat_runs;
mod debloat_state;
mod desktop_follow;
mod dialogs_toasts;
#[cfg(test)]
mod dialogs_toasts_tests;
mod disk;
mod disk_growth;
mod downloads_browser;
mod downloads_browser_service;
#[cfg(test)]
mod downloads_browser_service_tests;
mod downloads_commands;
mod downloads_runtime;
mod downloads_supervisor;
#[cfg(test)]
mod downloads_supervisor_tests;
#[cfg(test)]
mod downloads_tests;
mod downloads_view;
mod feedback_page;
mod files;
mod files_state;
mod global_hotkey;
mod health;
mod health_async;
mod health_data;
mod health_json;
mod health_win;
mod helper_bridge;
mod language;
mod memory;
mod notifications_page;
mod onboarding;
mod onboarding_tour;
#[cfg(test)]
mod onboarding_tour_tests;
mod organizer;
#[cfg(test)]
mod organizer_tests;
mod popout;
mod privacy_report;
mod process;
mod protection;
mod protection_commands;
mod protection_more;
mod protection_popup;
mod protection_win;
mod ps_run;
mod readiness;
mod restore_defaults;
mod restore_defaults_baseline;
mod restore_troubleshoot;
mod sensors;
mod sensors_data;
mod settings_page;
mod shell;
mod shell_surfaces;
#[cfg(test)]
mod shell_surfaces_tests;
mod shell_tray;
mod startup;
mod toolbar_dock;
#[cfg(test)]
mod toolbar_dock_tests;
mod toolbar_window;
mod toolbox_launch;
mod toolbox_layout_io;
mod toolbox_page;
mod undo;

use fpm_ui::DESIGN_TOKENS_JSON;
use tauri::Manager;

/// Return the shipped design tokens JSON for the web front end.
/// Apps hub state command (card V10-R3-10).
#[tauri::command]
fn apps_hub_state() -> Result<String, String> {
    apps_hub::apps_hub_state()
}

/// Opens the Microsoft Store (card V10-R3-10).
#[tauri::command]
fn apps_open_store() -> Result<String, String> {
    apps::apps_open_store()
}

/// `deep_uninstall_state command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn deep_uninstall_state(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps::deep_uninstall_state(&state)
}

/// `deep_uninstall_refresh command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn deep_uninstall_refresh(
    state: tauri::State<'_, apps_state::AppsState>,
) -> Result<String, String> {
    apps::deep_uninstall_refresh(&state)
}

/// `deep_uninstall_set command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn deep_uninstall_set(
    state: tauri::State<'_, apps_state::AppsState>,
    request: String,
) -> Result<String, String> {
    apps::deep_uninstall_set(&state, &request)
}

/// Opens an installed app's install folder (Deep uninstall details).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn deep_uninstall_open_folder(path: String) -> Result<String, String> {
    apps::open_install_folder(&path)
}

/// `leftovers_scan command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn leftovers_scan(
    state: tauri::State<'_, apps_state::AppsState>,
    request: String,
) -> Result<String, String> {
    apps_leftovers::leftovers_scan(&state, &request)
}

/// `leftovers_toggle command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn leftovers_toggle(
    state: tauri::State<'_, apps_state::AppsState>,
    request: String,
) -> Result<String, String> {
    apps_leftovers::leftovers_toggle(&state, &request)
}

/// `leftovers_export command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn leftovers_export(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps_leftovers::leftovers_export(&state)
}

/// Clean the selected safe leftover items after a registry backup.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn leftovers_clean(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps_leftovers::leftovers_clean(&state)
}

/// `uninstall_request command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn uninstall_request(
    state: tauri::State<'_, apps_state::AppsState>,
    request: String,
) -> Result<String, String> {
    apps::uninstall_request(&state, &request)
}

/// `uninstall_confirm command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn uninstall_confirm(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps::uninstall_confirm(&state)
}

/// `uninstall_cancel command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn uninstall_cancel(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps::uninstall_cancel(&state)
}

/// `store_uninstall_request command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn store_uninstall_request(
    state: tauri::State<'_, apps_state::AppsState>,
    request: String,
) -> Result<String, String> {
    apps::store_uninstall_request(&state, &request)
}

/// `store_uninstall_confirm command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn store_uninstall_confirm(
    state: tauri::State<'_, apps_state::AppsState>,
) -> Result<String, String> {
    apps::store_uninstall_confirm(&state)
}

/// `updates_state command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn updates_state(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps_updates::updates_state(&state)
}

/// `updates_scan command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn updates_scan(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps_updates::updates_scan(&state)
}

/// `updates_toggle command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn updates_toggle(
    state: tauri::State<'_, apps_state::AppsState>,
    request: String,
) -> Result<String, String> {
    apps_updates::updates_toggle(&state, &request)
}

/// `updates_request command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn updates_request(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps_updates::updates_request(&state)
}

/// `updates_confirm command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn updates_confirm(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps_updates::updates_confirm(&state)
}

/// `updates_cancel command` (card V10-R3-10).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn updates_cancel(state: tauri::State<'_, apps_state::AppsState>) -> Result<String, String> {
    apps_updates::updates_cancel(&state)
}

#[tauri::command]
fn design_tokens() -> &'static str {
    DESIGN_TOKENS_JSON
}

/// Return visible pages, filtered palette, features and chooser flag.
#[tauri::command]
fn shell_data() -> Result<String, String> {
    shell::shell_data()
}

/// Return the nine guided-tour steps.
#[tauri::command]
fn tour_steps() -> String {
    onboarding_tour::steps_json()
}

/// Return the first-run onboarding draft and texts.
#[tauri::command]
fn onboarding_state() -> String {
    onboarding::state_json()
}

/// Apply the answer from the exit dialog (`ExitAll`, `ExitKeepToolbar` or cancel).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn exit_choose(app: tauri::AppHandle, request: String) -> Result<String, String> {
    shell_tray::choose_exit(&app, &request)
}

/// Open or focus the pop-out window for a supported page.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn popout_open(app: tauri::AppHandle, request: String) -> Result<String, String> {
    popout::popout_open(&app, &request)
}

/// Return a pending crash report for the startup dialog, when one exists.
#[tauri::command]
fn crash_state() -> String {
    crash_report::crash_state()
}

/// Capture one frontend error into a local redacted crash report.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn crash_capture(request: String) -> Result<String, String> {
    crash_report::crash_capture(&request)
}

/// Close the crash dialog and clear the pending marker.
#[tauri::command]
fn crash_dismiss() -> String {
    crash_report::crash_dismiss()
}

/// Restart FPM from the crash dialog.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn crash_restart(app: tauri::AppHandle) -> Result<String, String> {
    crash_report::crash_restart(&app)
}

/// Finish or skip onboarding and return the refreshed shell state.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn onboarding_finish(request: String) -> Result<String, String> {
    onboarding::onboarding_finish(&request)
}

/// Run the read-only FPM readiness checks.
#[tauri::command]
fn readiness_check() -> String {
    readiness::readiness_json()
}

/// Save feature choices (`request` is JSON `{choices, markChooser?, preset?}`) and return the
/// refreshed shell data.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn save_features(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    let result = shell::save_features(&request)?;
    audio_guard_commands::refresh_from_settings(&state);
    Ok(result)
}

/// Check an accent colour against the WCAG AA contrast gate.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn check_accent(colour: String) -> String {
    appearance::check_accent(&colour)
}

/// Save appearance choices (`request` is JSON with accent, density, font scale, theme and
/// window defaults) and return the refreshed shell data.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn save_appearance(request: String) -> Result<String, String> {
    appearance::save_appearance(&request)
}

/// Save the display language (`request` is JSON `{language}`) and return refreshed shell data.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn set_language(request: String) -> Result<String, String> {
    language::set_language(&request)
}

/// Settings page state: sections, persisted values, About data and Home tips (card V10-R3-11).
#[tauri::command]
fn settings_state() -> String {
    global_hotkey::with_status(settings_page::settings_state())
}

/// Apply typed Settings changes and return fresh Settings state (card V10-R3-11).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn settings_update(
    app: tauri::AppHandle,
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    let result = settings_page::settings_update(&request)?;
    audio_guard_commands::refresh_from_settings(&state);
    global_hotkey::refresh(&app);
    Ok(global_hotkey::with_status(result))
}

/// Restore one Settings section's defaults (card V10-R3-11).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn settings_reset_section(app: tauri::AppHandle, request: String) -> Result<String, String> {
    let result = settings_page::settings_reset_section(&request)?;
    global_hotkey::refresh(&app);
    Ok(global_hotkey::with_status(result))
}

/// Open one of FPM's own data folders (card V10-R3-11).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn open_data_target(target: String) -> Result<String, String> {
    settings_page::open_data_target(&target)
}

/// Open Windows Startup settings (`ms-settings:startupapps`).
#[tauri::command]
fn startup_open_settings() -> Result<String, String> {
    crate::protection_win::open_uri("ms-settings:startupapps")?;
    Ok("Opened Windows startup settings.".to_owned())
}

/// Open the Recycle Bin through Explorer (Undo Center, matching C#).
#[tauri::command]
fn undo_open_recycle_bin() -> Result<String, String> {
    crate::protection_win::open_uri("shell:RecycleBinFolder")?;
    Ok("Opened the Recycle Bin.".to_owned())
}

/// Open one fixed About link in the default browser (card V10-R3-11).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn open_about_link(link: String) -> Result<String, String> {
    settings_page::open_about_link(&link)
}

/// Privacy & data report with real paths and sizes (card V10-R3-11).
#[tauri::command]
fn privacy_report() -> String {
    privacy_report::privacy_report()
}

/// Feedback page state and diagnostics preview (card V10-R3-11).
#[tauri::command]
fn feedback_state() -> String {
    feedback_page::feedback_state()
}

/// Save a local feedback bundle (card V10-R3-11).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn feedback_save(request: String) -> Result<String, String> {
    feedback_page::feedback_save(&request)
}

/// Save a local feedback bundle and open GitHub issue (card V10-R3-11).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn feedback_open_issue(request: String) -> Result<String, String> {
    feedback_page::feedback_open_issue(&request)
}

/// Run one read-only cleanup scan for the Storage page and return its JSON rows.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn cleanup_scan(state: tauri::State<'_, cleanup::CleanupState>) -> Result<String, String> {
    cleanup::cleanup_scan(&state)
}

/// Apply one Deep cleanup mode preset to the held scan.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn cleanup_apply_mode(
    state: tauri::State<'_, cleanup::CleanupState>,
    request: String,
) -> Result<String, String> {
    cleanup::cleanup_apply_mode(&state, &request)
}

/// Apply a health-check cleanup handoff (`{stages, cards, bytes}`) to the held Storage scan.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn cleanup_apply_health_request(
    state: tauri::State<'_, cleanup::CleanupState>,
    request: String,
) -> Result<String, String> {
    cleanup::cleanup_apply_health_request(&state, &request)
}

/// Return the Home health check and health score card payload.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn health_state(state: tauri::State<'_, health::HealthState>) -> Result<String, String> {
    health::health_state(&state)
}

/// Start the seven health checks and return the running state.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn health_run(state: tauri::State<'_, health::HealthState>) -> Result<String, String> {
    health_async::health_start(&state)
}

/// Cancel the active health check at the next stage boundary.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn health_cancel(state: tauri::State<'_, health::HealthState>) -> Result<String, String> {
    health_async::health_cancel(&state)
}

/// Refresh only the health score from live readings.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn health_score_refresh(state: tauri::State<'_, health::HealthState>) -> Result<String, String> {
    health::health_score_refresh(&state)
}

/// Tick or untick the Space health card (`{stage, ticked}`).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn health_toggle_card(
    state: tauri::State<'_, health::HealthState>,
    request: String,
) -> Result<String, String> {
    health::health_toggle_card(&state, &request)
}

/// Return the Storage cleanup handoff for the current ticked health cards.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn health_optimize(state: tauri::State<'_, health::HealthState>) -> Result<String, String> {
    health::health_optimize(&state)
}

/// Write the Markdown health report to the data directory exports folder.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn health_export_markdown(state: tauri::State<'_, health::HealthState>) -> Result<String, String> {
    health::health_export_markdown(&state)
}

/// Summarize the ticked rows for the Storage page sticky bar.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn cleanup_selection(
    state: tauri::State<'_, cleanup::CleanupState>,
    request: String,
) -> Result<String, String> {
    cleanup::cleanup_selection(&state, &request)
}

/// Parse an approval command for the Storage page review sheet.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn cleanup_approve(
    state: tauri::State<'_, cleanup::CleanupState>,
    request: String,
) -> Result<String, String> {
    cleanup::cleanup_approve(&state, &request)
}

/// Execute a pending approved plan as a dry run or for real.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn cleanup_execute(
    state: tauri::State<'_, cleanup::CleanupState>,
    request: String,
) -> Result<String, String> {
    cleanup::cleanup_execute(&state, &request)
}

/// Return the Undo Center, quarantine and restore-point payload.
#[tauri::command]
fn cleanup_overview() -> String {
    undo::cleanup_overview()
}

/// Restore one quarantined file to its original path.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn quarantine_restore(request: String) -> Result<String, String> {
    undo::quarantine_restore(&request)
}

/// Restore every file a cleanup run moved to quarantine.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn quarantine_restore_many(request: String) -> Result<String, String> {
    undo::quarantine_restore_many(&request)
}

/// Request a System Restore point through the elevated helper.
#[tauri::command]
fn restore_point_create() -> Result<String, String> {
    undo::restore_point_create()
}

/// Refresh the Process page lists and summary.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn process_refresh(state: tauri::State<'_, process::ProcessState>) -> Result<String, String> {
    process::process_refresh(&state)
}

/// Apply search and sort to the held Process page lists.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn process_query(
    state: tauri::State<'_, process::ProcessState>,
    request: String,
) -> Result<String, String> {
    process::process_query(&state, &request)
}

/// Ask one app to close; returns whether the second End task confirm is needed.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn process_end(
    state: tauri::State<'_, process::ProcessState>,
    request: String,
) -> Result<String, String> {
    process::process_end(&state, &request)
}

/// Terminate one app after the explicit second confirm.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn process_confirm(
    state: tauri::State<'_, process::ProcessState>,
    request: String,
) -> Result<String, String> {
    process::process_confirm(&state, &request)
}

/// Keep the app running and clear the End task confirm.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn process_cancel(state: tauri::State<'_, process::ProcessState>) -> Result<String, String> {
    process::process_cancel(&state)
}

/// Refresh the Startup page list, header and boot-time card.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn startup_refresh(state: tauri::State<'_, startup::StartupState>) -> Result<String, String> {
    startup::startup_refresh(&state)
}

/// Apply one filter to the held Startup page list.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn startup_filter(
    state: tauri::State<'_, startup::StartupState>,
    request: String,
) -> Result<String, String> {
    startup::startup_filter(&state, &request)
}

/// Record the current startup entries as the baseline.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn startup_set_baseline(state: tauri::State<'_, startup::StartupState>) -> Result<String, String> {
    startup::startup_set_baseline(&state)
}

/// Re-read Windows boot diagnostics events for the boot-time card.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn startup_refresh_boot(state: tauri::State<'_, startup::StartupState>) -> Result<String, String> {
    startup::startup_refresh_boot(&state)
}

/// Enable or disable one startup entry.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn startup_toggle(
    state: tauri::State<'_, startup::StartupState>,
    request: String,
) -> Result<String, String> {
    startup::startup_toggle(&state, &request)
}

/// Return the Home PC boost card state (tiles, Smart boost, consent and status texts).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn boost_state(state: tauri::State<'_, boost::BoostState>) -> Result<String, String> {
    boost::boost_state(&state)
}

/// Handle a Boost press: open the inline temp consent or run Boost.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn boost_press(state: tauri::State<'_, boost::BoostState>) -> Result<String, String> {
    boost::boost_press(&state)
}

/// Apply the inline temporary-file consent answer and run Boost.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn boost_decide(
    state: tauri::State<'_, boost::BoostState>,
    request: String,
) -> Result<String, String> {
    boost::boost_decide(&state, &request)
}

/// Save the Smart boost toggle.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn boost_set_smart(
    state: tauri::State<'_, boost::BoostState>,
    request: String,
) -> Result<String, String> {
    boost::boost_set_smart(&state, &request)
}

/// Cancel the open inline temporary-file consent without running Boost.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn boost_cancel_consent(state: tauri::State<'_, boost::BoostState>) -> Result<String, String> {
    boost::boost_cancel_consent(&state)
}

/// Refresh the Memory tab (snapshot and eligible process rows).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn memory_refresh(state: tauri::State<'_, memory::MemoryState>) -> Result<String, String> {
    memory::memory_refresh(&state)
}

/// Select all safe rows, clear, or toggle one Memory row.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn memory_select(
    state: tauri::State<'_, memory::MemoryState>,
    request: String,
) -> Result<String, String> {
    memory::memory_select(&state, &request)
}

/// Ask for the explicit confirmation to close the ticked Memory rows.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn memory_close_selected(state: tauri::State<'_, memory::MemoryState>) -> Result<String, String> {
    memory::memory_close_selected(&state)
}

/// Execute the confirmed Memory relief plan.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn memory_confirm(state: tauri::State<'_, memory::MemoryState>) -> Result<String, String> {
    memory::memory_confirm(&state)
}

/// Cancel the pending Memory relief plan.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn memory_cancel(state: tauri::State<'_, memory::MemoryState>) -> Result<String, String> {
    memory::memory_cancel(&state)
}

/// Return the Disk analysis card state (map, treemap, growth and drive health).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_state(state: tauri::State<'_, disk::DiskState>) -> Result<String, String> {
    disk::disk_state(&state)
}

/// Return the Home system-drive usage line and percent.
#[tauri::command]
fn storage_overview() -> Result<String, String> {
    disk::storage_overview()
}

/// Measure the Storage map folders under the current path.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_map_scan(state: tauri::State<'_, disk::DiskState>) -> Result<String, String> {
    disk::disk_map_scan(&state)
}

/// Drill into one measured Storage map folder.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_map_drill(
    state: tauri::State<'_, disk::DiskState>,
    request: String,
) -> Result<String, String> {
    disk::disk_map_drill(&state, &request)
}

/// Move the Storage map one folder up.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_map_up(state: tauri::State<'_, disk::DiskState>) -> Result<String, String> {
    disk::disk_map_up(&state)
}

/// Filter the measured Storage map folders by name.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_map_query(
    state: tauri::State<'_, disk::DiskState>,
    request: String,
) -> Result<String, String> {
    disk::disk_map_query(&state, &request)
}

/// Open one measured Storage map folder in Explorer.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_map_open(
    state: tauri::State<'_, disk::DiskState>,
    request: String,
) -> Result<String, String> {
    disk::disk_map_open(&state, &request)
}

/// Measure the treemap folders under the current path.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_treemap_measure(state: tauri::State<'_, disk::DiskState>) -> Result<String, String> {
    disk::disk_treemap_measure(&state)
}

/// Refresh the Growth watch report (optionally recording a snapshot).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_growth_refresh(
    state: tauri::State<'_, disk::DiskState>,
    request: String,
) -> Result<String, String> {
    disk_growth::disk_growth_refresh(&state, &request)
}

/// Select the Growth watch volume whose limits are edited.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_growth_select(
    state: tauri::State<'_, disk::DiskState>,
    request: String,
) -> Result<String, String> {
    disk_growth::disk_growth_select(&state, &request)
}

/// Pause or resume Growth watch snapshot recording.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_growth_set_paused(
    state: tauri::State<'_, disk::DiskState>,
    request: String,
) -> Result<String, String> {
    disk_growth::disk_growth_set_paused(&state, &request)
}

/// Save the Growth watch snapshot retention.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_growth_set_retention(
    state: tauri::State<'_, disk::DiskState>,
    request: String,
) -> Result<String, String> {
    disk_growth::disk_growth_set_retention(&state, &request)
}

/// Save the Growth watch volume limits.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_growth_set_limits(
    state: tauri::State<'_, disk::DiskState>,
    request: String,
) -> Result<String, String> {
    disk_growth::disk_growth_set_limits(&state, &request)
}

/// Clear the stored Growth watch snapshots.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_growth_clear_history(state: tauri::State<'_, disk::DiskState>) -> Result<String, String> {
    disk_growth::disk_growth_clear_history(&state)
}

/// Export the Growth watch history to the data folder's exports directory.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_growth_export(state: tauri::State<'_, disk::DiskState>) -> Result<String, String> {
    disk_growth::disk_growth_export(&state)
}

/// Open the Growth watch export folder (exporting first when needed).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_growth_open_export(state: tauri::State<'_, disk::DiskState>) -> Result<String, String> {
    disk_growth::disk_growth_open_export(&state)
}

/// Refresh the Disk analysis Drive health rows.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn disk_health_refresh(state: tauri::State<'_, disk::DiskState>) -> Result<String, String> {
    disk::disk_health_refresh(&state)
}

/// Return the Files page state (scans, filters, selection and review).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_state(state: tauri::State<'_, files::FilesState>) -> Result<String, String> {
    files::files_state(&state)
}

/// Run the scan of one Files tab.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_scan(
    state: tauri::State<'_, files::FilesState>,
    request: String,
) -> Result<String, String> {
    files::files_scan(&state, &request)
}

/// Set a large-file threshold chip and scan Large files.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_scan_large(
    state: tauri::State<'_, files::FilesState>,
    request: String,
) -> Result<String, String> {
    files::files_scan_large(&state, &request)
}

/// Update Files page filters, sort, keep rule or scan path.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_set_options(
    state: tauri::State<'_, files::FilesState>,
    request: String,
) -> Result<String, String> {
    files::files_set_options(&state, &request)
}

/// Tick or untick one file row.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_toggle_file(
    state: tauri::State<'_, files::FilesState>,
    request: String,
) -> Result<String, String> {
    files::files_toggle_file(&state, &request)
}

/// Tick or untick one duplicate group row.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_toggle_group(
    state: tauri::State<'_, files::FilesState>,
    request: String,
) -> Result<String, String> {
    files::files_toggle_group(&state, &request)
}

/// Clear every Files page tick and close the review panel.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_clear_selection(state: tauri::State<'_, files::FilesState>) -> Result<String, String> {
    files::files_clear_selection(&state)
}

/// Open the review preview for the current Files page selection.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_review(state: tauri::State<'_, files::FilesState>) -> Result<String, String> {
    files::files_review(&state)
}

/// Close the Files page review panel.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_cancel_review(state: tauri::State<'_, files::FilesState>) -> Result<String, String> {
    files::files_cancel_review(&state)
}

/// Confirm the review. Recycling is deferred in the Rust build and changes nothing.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_recycle(state: tauri::State<'_, files::FilesState>) -> Result<String, String> {
    files::files_recycle(&state)
}

/// Open the folder that holds a Files page row.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn files_open_location(
    state: tauri::State<'_, files::FilesState>,
    request: String,
) -> Result<String, String> {
    files::files_open_location(&state, &request)
}

/// Minimize the main window.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn minimize_window(window: tauri::Window) -> Result<(), String> {
    window.minimize().map_err(|err| err.to_string())
}

/// Toggle maximize/restore on the main window.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn toggle_maximize(window: tauri::Window) -> Result<(), String> {
    let maximized = window.is_maximized().map_err(|err| err.to_string())?;
    if maximized {
        window.unmaximize().map_err(|err| err.to_string())
    } else {
        window.maximize().map_err(|err| err.to_string())
    }
}

/// Close the main window.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn close_window(window: tauri::Window) -> Result<(), String> {
    window.close().map_err(|err| err.to_string())
}

/// Return the Restore page payload.
#[tauri::command]
fn restore_state() -> String {
    restore_troubleshoot::restore_state()
}

/// Run one Restore page action (`request` JSON `{action}`).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn restore_action(request: String) -> String {
    restore_troubleshoot::restore_action(&request)
}

/// Return the Troubleshoot catalog payload for one category.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn troubleshoot_state(category: String) -> String {
    restore_troubleshoot::troubleshoot_state(&category)
}

/// Select one Troubleshoot fix and return its confirmation preview.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn troubleshoot_select(request: String) -> String {
    restore_troubleshoot::troubleshoot_select(&request)
}

/// Run one approved direct action or report an elevated-helper unavailable state.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn troubleshoot_run(request: String) -> String {
    restore_troubleshoot::troubleshoot_run(&request)
}

/// Return the cached Agents page payload.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn agents_state(state: tauri::State<'_, agents::AgentsState>) -> Result<String, String> {
    agents::agents_state(&state)
}

/// Re-run read-only agent discovery and return the refreshed payload.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn agents_refresh(state: tauri::State<'_, agents::AgentsState>) -> Result<String, String> {
    agents::agents_refresh(&state)
}

/// Save the recommendation-only cache budget (`request` JSON `{gb}`).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn agents_set_cache_budget(
    state: tauri::State<'_, agents::AgentsState>,
    request: String,
) -> Result<String, String> {
    agents::agents_set_cache_budget(&state, &request)
}

/// Open the Deep cleanup handoff for one agent cache (`request` JSON `{id}`).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn agents_clean_cache(
    state: tauri::State<'_, agents::AgentsState>,
    request: String,
) -> Result<String, String> {
    agents::agents_clean_cache(&state, &request)
}

/// Report the missing elevated helper for enabling Windows Sandbox.
#[tauri::command]
fn agents_enable_sandbox() -> String {
    agents_actions::agents_enable_sandbox()
}

/// Create a `.wsb` for the first installed agent and ask Windows Sandbox to start it.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn agents_create_sandbox(
    state: tauri::State<'_, agents::AgentsState>,
    request: String,
) -> Result<String, String> {
    agents_actions::agents_create_sandbox(&state, &request)
}

/// Create a `.wsb` for one installed agent and ask Windows Sandbox to start it.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn agents_run_in_sandbox(
    state: tauri::State<'_, agents::AgentsState>,
    request: String,
) -> Result<String, String> {
    agents_actions::agents_run_in_sandbox(&state, &request)
}

/// Write the redacted agent footprint Markdown report to the app data folder.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn agents_export_footprint(state: tauri::State<'_, agents::AgentsState>) -> Result<String, String> {
    agents_actions::agents_export_footprint(&state)
}

/// Open Windows Features so Windows Sandbox can be ticked manually.
#[tauri::command]
fn agents_open_windows_features() -> String {
    agents_actions::agents_open_windows_features()
}

/// Open the sandbox configuration folder.
#[tauri::command]
fn agents_open_sandbox_folder() -> String {
    agents_actions::agents_open_sandbox_folder()
}

/// Return the cached battery and temperature readings, or sample now on first use.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn sensors_state(state: tauri::State<'_, sensors::SensorsState>) -> Result<String, String> {
    sensors::sensors_state(&state)
}

/// Sample the battery and temperature probes again and return the fresh payload.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn sensors_refresh(state: tauri::State<'_, sensors::SensorsState>) -> Result<String, String> {
    sensors::sensors_refresh(&state)
}

/// Save the Celsius/Fahrenheit choice (`request` JSON `{fahrenheit}`) and return fresh state.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn sensors_set_unit(
    state: tauri::State<'_, sensors::SensorsState>,
    request: String,
) -> Result<String, String> {
    sensors::sensors_set_unit(&state, &request)
}

/// Applies an Agents cache handoff to the held Storage scan.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn cleanup_apply_agent_request(
    state: tauri::State<'_, cleanup::CleanupState>,
    request: String,
) -> Result<String, String> {
    cleanup::cleanup_apply_agent_request(&state, &request)
}

/// Tauri command `toolbox_state` (card V10-R3-12).
#[tauri::command]
fn toolbox_state() -> Result<String, String> {
    toolbox_page::toolbox_state()
}

/// Tauri command `toolbox_pin` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn toolbox_pin(request: String) -> Result<String, String> {
    toolbox_page::toolbox_pin(&request)
}

/// Tauri command `toolbox_hide` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn toolbox_hide(request: String) -> Result<String, String> {
    toolbox_page::toolbox_hide(&request)
}

/// Tauri command `toolbox_launch` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn toolbox_launch(request: String) -> Result<String, String> {
    toolbox_page::toolbox_launch(&request)
}

/// Tauri command `toolbox_set_text_selection` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn toolbox_set_text_selection(request: String) -> Result<String, String> {
    toolbox_page::toolbox_set_text_selection(&request)
}

/// Tauri command `toolbox_record_shortcut` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn toolbox_record_shortcut(request: String) -> Result<String, String> {
    toolbox_page::toolbox_record_shortcut(&request)
}

/// Tauri command `toolbox_layout_move` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn toolbox_layout_move(request: String) -> Result<String, String> {
    toolbox_page::toolbox_layout_move(&request)
}

/// Tauri command `toolbox_layout_toggle` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn toolbox_layout_toggle(request: String) -> Result<String, String> {
    toolbox_page::toolbox_layout_toggle(&request)
}

/// Tauri command `toolbox_restore_hidden` (card V10-R3-12).
#[tauri::command]
fn toolbox_restore_hidden() -> Result<String, String> {
    toolbox_page::toolbox_restore_hidden()
}

/// Tauri command `toolbox_clear_shortcut` (card V10-R3-12).
#[tauri::command]
fn toolbox_clear_shortcut() -> Result<String, String> {
    toolbox_page::toolbox_clear_shortcut()
}

/// Tauri command `toolbox_layout_reset` (card V10-R3-12).
#[tauri::command]
fn toolbox_layout_reset() -> Result<String, String> {
    toolbox_page::toolbox_layout_reset()
}

/// Tauri command `toolbox_layout_export` (card V10-R3-12).
#[tauri::command]
fn toolbox_layout_export() -> Result<String, String> {
    toolbox_page::toolbox_layout_export()
}

/// Tauri command `toolbox_layout_import` (card V10-R3-12).
#[tauri::command]
fn toolbox_layout_import() -> Result<String, String> {
    toolbox_page::toolbox_layout_import()
}

/// Tauri command `capture_state` (card V10-R3-12).
#[tauri::command]
fn capture_state() -> String {
    capture_page::capture_state()
}

/// Tauri command `capture_clean_text` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn capture_clean_text(request: String) -> Result<String, String> {
    capture_page::capture_clean_text(&request)
}

/// Tauri command `capture_convert_unit` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn capture_convert_unit(request: String) -> Result<String, String> {
    capture_page::capture_convert_unit(&request)
}

/// Tauri command `capture_hash` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn capture_hash(request: String) -> Result<String, String> {
    capture_files::capture_hash(&request)
}

/// Tauri command `capture_resize` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn capture_resize(request: String) -> Result<String, String> {
    capture_files::capture_resize(&request)
}

/// Tauri command `capture_screen` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn capture_screen(
    state: tauri::State<'_, capture_page::CaptureState>,
    request: String,
) -> Result<String, String> {
    capture_page::capture_screen(&state, &request)
}

/// Tauri command `capture_color_at` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn capture_color_at(
    state: tauri::State<'_, capture_page::CaptureState>,
    request: String,
) -> Result<String, String> {
    capture_page::capture_color_at(&state, &request)
}

/// Tauri command `capture_save_region` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn capture_save_region(
    state: tauri::State<'_, capture_page::CaptureState>,
    request: String,
) -> Result<String, String> {
    capture_page::capture_save_region(&state, &request)
}

/// Tauri command `capture_cancel` (card V10-R3-12).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn capture_cancel(state: tauri::State<'_, capture_page::CaptureState>) -> Result<String, String> {
    capture_page::capture_cancel(&state)
}

/// Tauri command `notifications_state` (card V10-R3-12).
#[tauri::command]
fn notifications_state() -> Result<String, String> {
    notifications_page::notifications_state()
}

/// Tauri command `notifications_mark_all_read` (card V10-R3-12).
#[tauri::command]
fn notifications_mark_all_read() -> Result<String, String> {
    notifications_page::notifications_mark_all_read()
}

/// Tauri command `notifications_clear` (card V10-R3-12).
#[tauri::command]
fn notifications_clear() -> Result<String, String> {
    notifications_page::notifications_clear()
}

/// Tauri command `audio_guard_state` (card V10-R4-01).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_state(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
) -> Result<String, String> {
    audio_guard::audio_guard_state(&state)
}

/// Tauri command `audio_guard_refresh` (card V10-R4-01).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_refresh(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
) -> Result<String, String> {
    audio_guard::audio_guard_refresh(&state)
}

/// Tauri command `audio_guard_pause` (card V10-R4-01).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_pause(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
) -> Result<String, String> {
    audio_guard::audio_guard_pause(&state)
}

/// Tauri command `audio_guard_resume` (card V10-R4-01).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_resume(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
) -> Result<String, String> {
    audio_guard::audio_guard_resume(&state)
}

/// Tauri command `audio_guard_mute_now` (card V10-R4-01).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_mute_now(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
) -> Result<String, String> {
    audio_guard::audio_guard_mute_now(&state)
}

/// Tauri command `audio_guard_restore_all` (card V10-R4-01).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_restore_all(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
) -> Result<String, String> {
    audio_guard::audio_guard_restore_all(&state)
}

/// Tauri command `audio_guard_undo_last` (card V10-R4-01).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_undo_last(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
) -> Result<String, String> {
    audio_guard::audio_guard_undo_last(&state)
}

/// Tauri command `audio_guard_toggle_rule` (card V10-R4-02).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_toggle_rule(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_rules::toggle_rule(&state, &request)
}

/// Tauri command `audio_guard_test_rule` (card V10-R4-02).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_test_rule(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_rules::test_rule(&state, &request)
}

/// Tauri command `audio_guard_set_mode` (card V10-R4-02).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_set_mode(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_rules::set_mode(&state, &request)
}

/// Tauri command `audio_guard_set_option` (card V10-R4-02).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_set_option(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_rules::set_option(&state, &request)
}

/// Tauri command `audio_guard_set_cap` (card V10-R4-02).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_set_cap(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_rules::set_safe_cap(&state, &request)
}

/// Tauri command `audio_guard_set_restore_delay` (card V10-R4-02).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_set_restore_delay(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_rules::set_restore_delay(&state, &request)
}

/// Tauri command `audio_guard_set_quiet_hours` (card V10-R4-02).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_set_quiet_hours(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_rules::set_quiet_hours(&state, &request)
}

/// Tauri command `audio_guard_pause_for` (card V10-R4-03).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_pause_for(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_commands::pause_timed(&state, &request)
}

/// Tauri command `audio_guard_apply_hotkey` (card V10-R4-03).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_apply_hotkey(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_commands::apply_hotkey(&state, &request)
}

/// Tauri command `audio_guard_toggle_app` (card V10-R4-02).
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn audio_guard_toggle_app(
    state: tauri::State<'_, audio_guard::AudioGuardState>,
    request: String,
) -> Result<String, String> {
    audio_guard_rules::toggle_app(&state, &request)
}

#[allow(clippy::too_many_lines)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if fpm_debloat_win::command_line::is_debloat_command(&args) {
        std::process::exit(debloat_cli::run_live(&args));
    }
    let background = args
        .iter()
        .any(|arg| arg.eq_ignore_ascii_case("--background"));
    let toolbar_only = args
        .iter()
        .any(|arg| arg.eq_ignore_ascii_case("--toolbar-only"));
    if background && !audio_guard_commands::is_enabled_at_launch() {
        return Ok(());
    }
    crash_report::install_panic_hook();
    tauri::Builder::default()
        .manage(agents::AgentsState::default())
        .manage(android_state::AndroidState::default())
        .manage(audio_guard::AudioGuardState::default())
        .manage(boost::BoostState::default())
        .manage(cleanup::CleanupState::default())
        .manage(debloat_state::DebloatState::default())
        .manage(disk::DiskState::default())
        .manage(downloads_runtime::DownloadsState::default())
        .manage(files::FilesState::default())
        .manage(health::HealthState::default())
        .manage(memory::MemoryState::default())
        .manage(process::ProcessState::default())
        .manage(sensors::SensorsState::default())
        .manage(capture_page::CaptureState::default())
        .manage(apps_state::AppsState::default())
        .manage(protection::ProtectionState::default())
        .manage(startup::StartupState::default())
        .invoke_handler(tauri::generate_handler![
            design_tokens,
            shell_data,
            tour_steps,
            onboarding_state,
            onboarding_finish,
            exit_choose,
            popout_open,
            crash_state,
            crash_capture,
            crash_dismiss,
            crash_restart,
            readiness_check,
            save_features,
            check_accent,
            save_appearance,
            set_language,
            settings_state,
            settings_update,
            settings_reset_section,
            open_data_target,
            startup_open_settings,
            undo_open_recycle_bin,
            open_about_link,
            privacy_report,
            feedback_state,
            feedback_save,
            feedback_open_issue,
            cleanup_scan,
            cleanup_apply_mode,
            cleanup_apply_health_request,
            cleanup_apply_agent_request,
            health_state,
            health_run,
            health_cancel,
            health_score_refresh,
            health_toggle_card,
            health_optimize,
            health_export_markdown,
            cleanup_selection,
            cleanup_approve,
            cleanup_execute,
            cleanup_overview,
            debloat_commands::debloat_state,
            debloat_commands::debloat_refresh,
            debloat_commands::debloat_set_filter,
            debloat_commands::debloat_set_preset,
            debloat_commands::debloat_toggle_tweak,
            debloat_commands::debloat_select_all,
            debloat_commands::debloat_clear_selection,
            debloat_commands::debloat_review,
            debloat_commands::debloat_close_review,
            debloat_commands::debloat_set_restore_point,
            debloat_commands::debloat_detect,
            debloat_commands::debloat_apply,
            debloat_commands::debloat_undo,
            debloat_commands::debloat_set_target,
            debloat_commands::debloat_refresh_targets,
            debloat_commands::debloat_toggle_app,
            debloat_commands::debloat_export_preset,
            debloat_commands::debloat_import_preset,
            debloat_commands::debloat_check_drift,
            android_commands::android_state,
            downloads_commands::downloads_state,
            downloads_commands::downloads_refresh,
            downloads_commands::downloads_add,
            downloads_commands::downloads_pause,
            downloads_commands::downloads_resume,
            downloads_commands::downloads_cancel,
            downloads_commands::downloads_integration_refresh,
            downloads_commands::downloads_integration_install,
            downloads_commands::downloads_integration_remove,
            android_commands::android_refresh,
            android_commands::android_use_path,
            android_commands::android_select_device,
            android_commands::android_select_user,
            android_commands::android_set_options,
            android_commands::android_toggle_package,
            android_commands::android_refresh_packages,
            android_commands::android_selection_action,
            android_commands::android_review,
            android_commands::android_close_review,
            android_commands::android_apply,
            android_commands::android_undo,
            android_commands::android_create_snapshot,
            android_commands::android_restore_snapshot,
            android_commands::android_export_selection,
            android_commands::android_import_selection,
            android_commands::android_import_list,
            android_commands::android_open_log,
            quarantine_restore,
            quarantine_restore_many,
            restore_point_create,
            process_refresh,
            process_query,
            process_end,
            process_confirm,
            process_cancel,
            startup_refresh,
            startup_filter,
            startup_set_baseline,
            startup_toggle,
            startup_refresh_boot,
            protection_commands::protection_state,
            protection_commands::protection_refresh,
            protection_commands::protection_quick_scan,
            protection_commands::protection_popup_scan,
            protection_commands::protection_popup_allow,
            protection_commands::protection_popup_revoke,
            protection_commands::protection_popup_clear_history,
            protection_commands::protection_hosts_apply,
            protection_commands::protection_hosts_remove,
            protection_commands::protection_network_diagnostics,
            protection_commands::protection_flush_dns,
            protection_commands::protection_speed_test,
            protection_commands::protection_action,
            boost_state,
            boost_press,
            boost_decide,
            boost_set_smart,
            boost_cancel_consent,
            memory_refresh,
            memory_select,
            memory_close_selected,
            memory_confirm,
            memory_cancel,
            disk_state,
            storage_overview,
            disk_map_scan,
            disk_map_drill,
            disk_map_up,
            disk_map_query,
            disk_map_open,
            disk_treemap_measure,
            disk_growth_refresh,
            disk_growth_select,
            disk_growth_set_paused,
            disk_growth_set_retention,
            disk_growth_set_limits,
            disk_growth_clear_history,
            disk_growth_export,
            disk_growth_open_export,
            disk_health_refresh,
            files_state,
            files_scan,
            files_scan_large,
            files_set_options,
            files_toggle_file,
            files_toggle_group,
            files_clear_selection,
            files_review,
            files_cancel_review,
            files_recycle,
            files_open_location,
            minimize_window,
            toggle_maximize,
            close_window,
            restore_state,
            restore_action,
            troubleshoot_state,
            troubleshoot_select,
            troubleshoot_run,
            agents_state,
            agents_refresh,
            agents_set_cache_budget,
            agents_clean_cache,
            agents_enable_sandbox,
            agents_create_sandbox,
            agents_run_in_sandbox,
            agents_export_footprint,
            agents_open_windows_features,
            agents_open_sandbox_folder,
            sensors_state,
            apps_hub_state,
            apps_open_store,
            deep_uninstall_state,
            deep_uninstall_open_folder,
            deep_uninstall_refresh,
            deep_uninstall_set,
            leftovers_scan,
            leftovers_toggle,
            leftovers_export,
            leftovers_clean,
            uninstall_request,
            uninstall_confirm,
            uninstall_cancel,
            store_uninstall_request,
            store_uninstall_confirm,
            updates_state,
            updates_scan,
            updates_toggle,
            updates_request,
            updates_confirm,
            updates_cancel,
            sensors_refresh,
            sensors_set_unit,
            toolbox_state,
            toolbox_pin,
            toolbox_hide,
            toolbox_restore_hidden,
            toolbox_launch,
            toolbox_set_text_selection,
            toolbox_record_shortcut,
            toolbox_clear_shortcut,
            toolbox_layout_move,
            toolbox_layout_toggle,
            toolbox_layout_reset,
            toolbox_layout_export,
            toolbox_layout_import,
            capture_state,
            capture_clean_text,
            capture_convert_unit,
            capture_screen,
            capture_color_at,
            capture_save_region,
            capture_cancel,
            capture_hash,
            capture_resize,
            notifications_state,
            notifications_mark_all_read,
            notifications_clear,
            audio_guard_state,
            audio_guard_refresh,
            audio_guard_pause,
            audio_guard_resume,
            audio_guard_mute_now,
            audio_guard_restore_all,
            audio_guard_undo_last,
            audio_guard_toggle_rule,
            audio_guard_test_rule,
            audio_guard_set_mode,
            audio_guard_set_option,
            audio_guard_set_cap,
            audio_guard_set_restore_delay,
            audio_guard_set_quiet_hours,
            audio_guard_toggle_app,
            audio_guard_pause_for,
            audio_guard_apply_hotkey,
            organizer::organizer_preview,
            organizer::organizer_apply,
            organizer::organizer_undo,
            toolbar_window::toolbar_show,
            toolbar_window::toolbar_hide,
            toolbar_window::toolbar_open_main
        ])
        .setup(move |app| {
            let state = app.state::<audio_guard::AudioGuardState>();
            audio_guard_commands::initialize(&state, app.handle());
            audio_guard::start_at_launch(&state);
            global_hotkey::refresh(app.handle());
            shell_tray::initialize(app.handle(), toolbar_only);
            desktop_follow::start(app.handle().clone());
            if let Some(window) = app.get_webview_window("main") {
                appearance::apply_window_settings(&window);
                if background || toolbar_only {
                    let _ = window.hide();
                } else {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                if toolbar_only {
                    let _ = toolbar_window::toolbar_show(app.handle().clone());
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    appearance::remember_window_bounds(window);
                }
                if shell_tray::close_requested(window) {
                    api.prevent_close();
                }
            }
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
