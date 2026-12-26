// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM Rust app shell (cards V10-R1-06, V10-R1-07, V10-R1-08): Tauri 2 window with custom
//! title bar, design tokens from `data/design/tokens.json`, reduced motion, navigation rail,
//! command palette, keyboard shortcuts sheet, contextual help, registry-backed feature choices,
//! first-run chooser and Settings → Features.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod appearance;
mod boost;
mod cleanup;
mod cleanup_json;
mod language;
mod memory;
mod process;
mod shell;
mod startup;
mod undo;

use fpm_ui::DESIGN_TOKENS_JSON;
use tauri::Manager;

/// Return the shipped design tokens JSON for the web front end.
#[tauri::command]
fn design_tokens() -> &'static str {
    DESIGN_TOKENS_JSON
}

/// Return visible pages, filtered palette, features and chooser flag.
#[tauri::command]
fn shell_data() -> Result<String, String> {
    shell::shell_data()
}

/// Save feature choices (`request` is JSON `{choices, markChooser?, preset?}`) and return the
/// refreshed shell data.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
fn save_features(request: String) -> Result<String, String> {
    shell::save_features(&request)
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tauri::Builder::default()
        .manage(boost::BoostState::default())
        .manage(cleanup::CleanupState::default())
        .manage(memory::MemoryState::default())
        .manage(process::ProcessState::default())
        .manage(startup::StartupState::default())
        .invoke_handler(tauri::generate_handler![
            design_tokens,
            shell_data,
            save_features,
            check_accent,
            save_appearance,
            set_language,
            cleanup_scan,
            cleanup_apply_mode,
            cleanup_selection,
            cleanup_approve,
            cleanup_execute,
            cleanup_overview,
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
            startup_refresh_boot,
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
            minimize_window,
            toggle_maximize,
            close_window
        ])
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                appearance::apply_window_settings(&window);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                appearance::remember_window_bounds(window);
            }
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
