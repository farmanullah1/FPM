// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard tray icon, menu and state colours (card V10-R4-03).
//!
//! A background worker owns the Tauri tray icon so blocking menu/tooltip calls never run on the
//! event-loop thread. The worker receives small snapshots and rebuilds the menu only when the
//! Audio Guard state or owned-entry count changes. The icon exists only while Audio Guard is on.

use std::sync::mpsc::{self, Sender};
use std::thread;

use fpm_audio::{AudioGuardState, tray_color, tray_menu_enabled, tray_tooltip};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Wry};

use crate::audio_guard_actions;

const TRAY_ID: &str = "fpm-audio-guard";

/// One tray update sent to the worker.
#[derive(Clone, Copy)]
pub(crate) struct TrayUpdate {
    pub(crate) enabled: bool,
    pub(crate) state: AudioGuardState,
    pub(crate) active_entries: usize,
}

#[derive(Clone)]
struct TrayMessage {
    update: TrayUpdate,
}

/// Non-blocking handle commands and observers use to keep the tray icon in sync.
#[derive(Clone)]
pub(crate) struct TrayHandle {
    sender: Sender<TrayMessage>,
}

impl TrayHandle {
    /// Sends the latest enabled/state snapshot to the tray worker.
    pub(crate) fn sync(&self, enabled: bool, state: AudioGuardState, active_entries: usize) {
        let _ = self.sender.send(TrayMessage {
            update: TrayUpdate {
                enabled,
                state,
                active_entries,
            },
        });
    }
}

/// Starts the tray worker thread; it creates, updates or removes the icon as requested.
pub(crate) fn start(app: AppHandle) -> TrayHandle {
    let (sender, receiver) = mpsc::channel::<TrayMessage>();
    thread::spawn(move || {
        let mut tray: Option<TrayIcon<Wry>> = None;
        let mut last: Option<TrayUpdate> = None;
        let mut last_changed = false;
        for message in receiver {
            let update = message.update;
            let changed = last.is_none_or(|previous| {
                previous.state != update.state
                    || previous.active_entries != update.active_entries
                    || previous.enabled != update.enabled
            });
            if !changed {
                continue;
            }
            let was_enabled = last.is_some_and(|previous| previous.enabled);
            last = Some(update);
            if !update.enabled {
                if tray.take().is_some() {
                    last_changed = true;
                }
                continue;
            }
            if tray.is_none() {
                match build_tray(&app, &update) {
                    Ok(icon) => {
                        tray = Some(icon);
                        last_changed = true;
                    }
                    Err(_) => continue,
                }
            }
            if was_enabled
                && !last_changed
                && let Some(icon) = tray.as_ref()
            {
                let _ = icon.set_tooltip(Some(tray_tooltip(update.state)));
                let _ = icon.set_icon(Some(circle_icon(tray_color(update.state))));
                if let Ok(menu) = build_menu(&app, update) {
                    let _ = icon.set_menu(Some(menu));
                }
            }
            last_changed = false;
        }
    });
    TrayHandle { sender }
}

fn build_tray(app: &AppHandle, update: &TrayUpdate) -> tauri::Result<TrayIcon<Wry>> {
    let menu = build_menu(app, *update)?;
    let icon = circle_icon(tray_color(update.state));
    let tooltip = tray_tooltip(update.state);
    TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .icon(icon)
        .tooltip(tooltip)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            audio_guard_actions::handle_tray_action(app, event.id().as_ref());
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = event
            {
                audio_guard_actions::handle_tray_action(tray.app_handle(), "open");
            }
        })
        .build(app)
}

fn item(app: &AppHandle, id: &str, text: &str, enabled: bool) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, text, enabled, None::<&str>)
}

fn build_menu(app: &AppHandle, update: TrayUpdate) -> tauri::Result<Menu<Wry>> {
    let enabled = tray_menu_enabled(update.state, update.active_entries);
    let open = item(app, "open", "Open Audio Guard", true)?;
    let pause15 = item(app, "pause15", "Pause 15 min", enabled.pause15)?;
    let pause60 = item(app, "pause60", "Pause 1 h", enabled.pause60)?;
    let pause_until = item(
        app,
        "pause-until-restart",
        "Pause until restart",
        enabled.pause_until_restart,
    )?;
    let resume = item(app, "resume", "Resume", enabled.resume)?;
    let mute = item(app, "mute", "Mute now", enabled.mute_now)?;
    let unmute = item(app, "unmute", "Unmute now", enabled.unmute_now)?;
    let quit = item(app, "quit", "Quit FPM", true)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let sep3 = PredefinedMenuItem::separator(app)?;
    Menu::with_items(
        app,
        &[
            &open,
            &sep1,
            &pause15,
            &pause60,
            &pause_until,
            &resume,
            &sep2,
            &mute,
            &unmute,
            &sep3,
            &quit,
        ],
    )
}

fn circle_icon(color: [u8; 3]) -> Image<'static> {
    let mut rgba = vec![0_u8; 16 * 16 * 4];
    for y in 0_u8..16 {
        for x in 0_u8..16 {
            let dx = f32::from(x) + 0.5 - 8.0;
            let dy = f32::from(y) + 0.5 - 8.0;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance < 6.0 {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let alpha = ((6.0 - distance).min(1.0) * 255.0) as u8;
                let index = (usize::from(y) * 16 + usize::from(x)) * 4;
                rgba[index] = color[0];
                rgba[index + 1] = color[1];
                rgba[index + 2] = color[2];
                rgba[index + 3] = alpha;
            }
        }
    }
    Image::new_owned(rgba, 16, 16)
}
