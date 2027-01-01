// SPDX-License-Identifier: GPL-3.0-or-later
//! Main FPM tray icon and app-lifetime rules (port of C# `CreateTrayIcon`, `AppLifetimePolicy`,
//! `ExitDialog` flow): Open FPM, Boost now, every visible page, Hide toolbar and Exit.
//! Closing the main window hides to the tray only while the toolbar is enabled and the user
//! has not turned close-to-tray off. Exit asks (or uses the remembered choice) whether to keep
//! the toolbar in a separate `--toolbar-only` process.

use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use fpm_settings::AppSettings;
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::image::Image;
use tauri::menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::dialogs_toasts::{CloseAction, ExitAction, ExitPreference, decide_close, decide_exit};
use crate::shell_surfaces::TRAY_PAGES;

static TOOLBAR_ONLY: AtomicBool = AtomicBool::new(false);
static EXITING: AtomicBool = AtomicBool::new(false);

/// Creates the tray icon and records whether this process is toolbar-only.
pub fn initialize(app: &AppHandle, toolbar_only: bool) {
    TOOLBAR_ONLY.store(toolbar_only, Ordering::SeqCst);
    let settings = crate::shell::settings_store().load().settings;
    let Ok(menu) = build_menu(app, toolbar_only, &settings) else {
        return;
    };
    let builder = TrayIconBuilder::with_id("fpm-shell")
        .menu(&menu)
        .tooltip("FPM")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = event
            {
                tray_open(tray.app_handle());
            }
        });
    let icon = app
        .default_window_icon()
        .map_or_else(fallback_icon, |image| {
            Image::new_owned(image.rgba().to_vec(), image.width(), image.height())
        });
    let _ = builder.icon(icon).build(app);
}

fn fallback_icon() -> Image<'static> {
    let mut rgba = vec![0_u8; 16 * 16 * 4];
    for y in 0_u8..16 {
        for x in 0_u8..16 {
            let dx = f32::from(x) + 0.5 - 8.0;
            let dy = f32::from(y) + 0.5 - 8.0;
            if dx * dx + dy * dy <= 49.0 {
                let offset = usize::from(y) * 16 * 4 + usize::from(x) * 4;
                rgba[offset] = 217;
                rgba[offset + 1] = 168;
                rgba[offset + 2] = 78;
                rgba[offset + 3] = 255;
            }
        }
    }
    Image::new_owned(rgba, 16, 16)
}

fn item(app: &AppHandle, id: &str, text: &str, enabled: bool) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, text, enabled, None::<&str>)
}

fn build_menu(
    app: &AppHandle,
    toolbar_only: bool,
    settings: &AppSettings,
) -> tauri::Result<Menu<Wry>> {
    let open = item(app, "shell-open", "Open FPM", true)?;
    let boost = if toolbar_only {
        None
    } else {
        Some(item(app, "shell-boost", "Boost now", true)?)
    };
    let pages = if toolbar_only {
        None
    } else {
        let debloat = settings.windows_debloat_enabled || settings.android_debloat_enabled;
        let mut page_items: Vec<MenuItem<Wry>> = Vec::new();
        for route in TRAY_PAGES {
            if route.key == "debloat" && !debloat {
                continue;
            }
            if route.key == "audio-guard" && !settings.audio_guard_enabled {
                continue;
            }
            let id = format!("shell-page:{}", route.key);
            page_items.push(item(app, &id, route.label, true)?);
        }
        let refs: Vec<&dyn IsMenuItem<Wry>> = page_items
            .iter()
            .map(|entry| entry as &dyn IsMenuItem<Wry>)
            .collect();
        Some(Submenu::with_items(app, "Pages", true, &refs)?)
    };
    let windows = {
        let mut window_items: Vec<MenuItem<Wry>> = Vec::new();
        if crate::popout::health_surface_enabled() {
            window_items.push(item(
                app,
                "shell-window:health-check",
                "Health check",
                true,
            )?);
        }
        window_items.push(item(
            app,
            "shell-window:deep-cleanup",
            "Deep cleanup",
            true,
        )?);
        let refs: Vec<&dyn IsMenuItem<Wry>> = window_items
            .iter()
            .map(|entry| entry as &dyn IsMenuItem<Wry>)
            .collect();
        Submenu::with_items(app, "Windows", true, &refs)?
    };
    let hide = if toolbar_only {
        Some(item(app, "shell-hide-toolbar", "Hide toolbar", true)?)
    } else {
        None
    };
    let separator = PredefinedMenuItem::separator(app)?;
    let exit = item(app, "shell-exit", "Exit", true)?;
    let mut refs: Vec<&dyn IsMenuItem<Wry>> = vec![&open];
    if let Some(entry) = &boost {
        refs.push(entry);
    }
    if let Some(entry) = &pages {
        refs.push(entry);
    }
    refs.push(&windows);
    if let Some(entry) = &hide {
        refs.push(entry);
    }
    refs.push(&separator);
    refs.push(&exit);
    Menu::with_items(app, &refs)
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn terminate(app: &AppHandle) {
    EXITING.store(true, Ordering::SeqCst);
    app.exit(0);
}

fn spawn_self(argument: &str) -> bool {
    std::env::current_exe().is_ok_and(|exe| Command::new(exe).arg(argument).spawn().is_ok())
}

fn handoff_full_ui(app: &AppHandle) {
    if spawn_self("--no-splash") {
        terminate(app);
    } else {
        show_main(app);
    }
}

fn tray_open(app: &AppHandle) {
    if TOOLBAR_ONLY.load(Ordering::SeqCst) {
        handoff_full_ui(app);
    } else {
        show_main(app);
    }
}

fn open_page(app: &AppHandle, key: &str) {
    show_main(app);
    let _ = app.emit("fpm-open-page", key);
}

fn hide_toolbar(app: &AppHandle) {
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    settings.show_floating_toolbar = false;
    let _ = store.save(&settings);
    let _ = crate::toolbar_window::toolbar_hide(app.clone());
}

fn boost_now(app: &AppHandle) {
    let handle = app.clone();
    thread::spawn(move || {
        let state = handle.state::<crate::boost::BoostState>();
        match crate::boost::boost_press(&state) {
            Ok(payload) => {
                let consent = serde_json::from_str::<Value>(&payload)
                    .ok()
                    .and_then(|value| value.get("consentOpen").and_then(Value::as_bool))
                    .unwrap_or(false);
                if consent {
                    show_main(&handle);
                    let _ = handle.emit("fpm-open-page", "home");
                }
                let _ = handle.emit("fpm-boost-state", payload);
            }
            Err(error) => {
                let _ = handle.emit("fpm-boost-error", error);
            }
        }
    });
}

fn handle_menu(app: &AppHandle, id: &str) {
    if let Some(key) = id.strip_prefix("shell-page:") {
        open_page(app, key);
        return;
    }
    if let Some(key) = id.strip_prefix("shell-window:") {
        let _ = crate::popout::open_surface(app, key);
        return;
    }
    match id {
        "shell-open" => tray_open(app),
        "shell-boost" => boost_now(app),
        "shell-hide-toolbar" => hide_toolbar(app),
        "shell-exit" => request_exit(app),
        _ => {}
    }
}

fn exit_preference(settings: &AppSettings) -> ExitPreference {
    match settings.extra.get("ExitPreference") {
        Some(Value::String(text)) => ExitPreference::parse(text).unwrap_or(ExitPreference::Ask),
        Some(Value::Number(number)) => match number.as_i64() {
            Some(1) => ExitPreference::ExitAll,
            Some(2) => ExitPreference::ExitKeepToolbar,
            _ => ExitPreference::Ask,
        },
        _ => ExitPreference::Ask,
    }
}

fn toolbar_only_enabled() -> bool {
    TOOLBAR_ONLY.load(Ordering::SeqCst)
}

fn keep_toolbar(app: &AppHandle, store: &fpm_settings::SettingsStore, settings: &mut AppSettings) {
    settings.show_floating_toolbar = true;
    let _ = store.save(settings);
    if spawn_self("--toolbar-only") {
        terminate(app);
        return;
    }
    // Fallback: keep this process running with only the toolbar visible.
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.hide();
    }
    let _ = crate::toolbar_window::toolbar_show(app.clone());
}

fn perform_exit(
    app: &AppHandle,
    store: &fpm_settings::SettingsStore,
    settings: &mut AppSettings,
    action: ExitAction,
    toolbar_only: bool,
) {
    match action {
        ExitAction::Prompt => {
            if toolbar_only {
                settings.show_floating_toolbar = false;
                let _ = store.save(settings);
                terminate(app);
            } else {
                show_main(app);
                let _ = app.emit("fpm-exit-prompt", ());
            }
        }
        ExitAction::ExitKeepToolbar if !toolbar_only => keep_toolbar(app, store, settings),
        ExitAction::ExitAll | ExitAction::ExitKeepToolbar => {
            if toolbar_only {
                // Leaving toolbar-only mode turns the toolbar setting off so it does not reappear.
                settings.show_floating_toolbar = false;
                let _ = store.save(settings);
            }
            terminate(app);
        }
    }
}

fn request_exit(app: &AppHandle) {
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    let toolbar_only = toolbar_only_enabled();
    let action = decide_exit(
        exit_preference(&settings),
        settings.show_floating_toolbar,
        toolbar_only,
    );
    perform_exit(app, &store, &mut settings, action, toolbar_only);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExitChoice {
    choice: Option<String>,
    #[serde(default)]
    remember: bool,
}

/// Applies the answer from the Exit dialog (`ExitAll`, `ExitKeepToolbar` or cancel).
///
/// # Errors
///
/// Returns an error for bad request JSON or an unknown choice.
pub fn choose_exit(app: &AppHandle, request: &str) -> Result<String, String> {
    let request: ExitChoice =
        serde_json::from_str(request).map_err(|error| format!("bad exit request: {error}"))?;
    let Some(choice) = request.choice else {
        return Ok("Exit cancelled.".to_owned());
    };
    let action = match choice.as_str() {
        "ExitAll" => ExitAction::ExitAll,
        "ExitKeepToolbar" => ExitAction::ExitKeepToolbar,
        other => return Err(format!("unknown exit choice: {other}")),
    };
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    if request.remember {
        let preference = if action == ExitAction::ExitAll {
            "ExitAll"
        } else {
            "ExitKeepToolbar"
        };
        settings
            .extra
            .insert("ExitPreference".to_owned(), json!(preference));
        store.save(&settings).map_err(|error| error.to_string())?;
    }
    let toolbar_only = toolbar_only_enabled();
    perform_exit(app, &store, &mut settings, action, toolbar_only);
    Ok("Exiting FPM.".to_owned())
}

/// Applies close-to-tray when the main window asks to close; returns true to prevent the close.
pub fn close_requested(window: &tauri::Window) -> bool {
    if window.label() != "main" || EXITING.load(Ordering::SeqCst) {
        return false;
    }
    let settings = crate::shell::settings_store().load().settings;
    match decide_close(
        settings.close_to_tray,
        settings.show_floating_toolbar,
        false,
    ) {
        CloseAction::HideToTray => {
            let _ = window.hide();
            true
        }
        CloseAction::Exit => {
            terminate(window.app_handle());
            true
        }
    }
}
