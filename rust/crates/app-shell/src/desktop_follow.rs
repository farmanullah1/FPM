// SPDX-License-Identifier: GPL-3.0-or-later
//! Virtual-desktop follower (port of C# `VirtualDesktopFollower` / `DesktopFollowLoop`):
//! when the main window or floating toolbar sits on another virtual desktop, move it to the
//! desktop of the foreground window. Hidden and minimised windows are left alone.

use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::shell;

const POLL_INTERVAL: Duration = Duration::from_millis(500);

/// Starts the background 500 ms follower loop once at startup.
pub fn start(app: AppHandle) {
    thread::spawn(move || run(&app));
}

fn run(app: &AppHandle) {
    let mut manager: Option<fpm_win::VirtualDesktopManager> = None;
    loop {
        thread::sleep(POLL_INTERVAL);
        let settings = shell::settings_store().load().settings;
        let follow_main = settings.main_window_follow_desktops;
        let follow_toolbar = settings.toolbar_follow_desktops;
        if !follow_main && !follow_toolbar {
            continue;
        }
        if manager.is_none() {
            manager = fpm_win::VirtualDesktopManager::new();
        }
        let Some(manager) = manager.as_ref() else {
            continue;
        };
        if follow_main {
            follow_window(app, "main", manager);
        }
        if follow_toolbar {
            follow_window(app, "floating-toolbar", manager);
        }
    }
}

fn follow_window(app: &AppHandle, label: &str, manager: &fpm_win::VirtualDesktopManager) {
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    if !window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(false) {
        return;
    }
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let raw = hwnd.0 as isize;
    if manager.is_on_current_desktop(raw) {
        return;
    }
    let foreground = fpm_win::foreground_window();
    if foreground == 0 {
        return;
    }
    let _ = manager.move_to_desktop_of(raw, foreground);
}
