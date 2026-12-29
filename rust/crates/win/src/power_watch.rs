// SPDX-License-Identifier: GPL-3.0-or-later
//! Power/session notifications and media key helpers (card V10-R4-02).
//!
//! Mirrors `PowerWatcher`: a background thread owns a hidden top-level window, registers the
//! battery-saver and lid-switch power notifications plus WTS session-lock notifications, and
//! releases them when stopped. Nothing starts until [`PowerNotifications::start`] is called.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, mpsc};
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Power::{
    GetSystemPowerStatus, RegisterPowerSettingNotification, SYSTEM_POWER_STATUS,
    UnregisterPowerSettingNotification,
};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Input::KeyboardAndMouse::{KEYBD_EVENT_FLAGS, keybd_event};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GWLP_WNDPROC, GetMessageW, MSG, PBT_POWERSETTINGCHANGE, PostMessageW, PostQuitMessage,
    SetWindowLongPtrW, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_DESTROY,
    WM_POWERBROADCAST, WM_WTSSESSION_CHANGE, WNDPROC, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};
use windows::core::{GUID, PCWSTR};

/// Local weekday (0 = Sunday) and minute of day for quiet-hours evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalMoment {
    /// Day of week matching .NET `DayOfWeek`: Sunday = 0 through Saturday = 6.
    pub weekday: u8,
    /// Minutes since local midnight.
    pub minutes_of_day: u16,
}

/// Reads the current local weekday and minute of day.
#[must_use]
pub fn local_moment() -> LocalMoment {
    // SAFETY: `GetLocalTime` writes the current local SYSTEMTIME into the returned value and
    // takes no pointers.
    let now = unsafe { GetLocalTime() };
    LocalMoment {
        weekday: u8::try_from(now.wDayOfWeek).unwrap_or(0) % 7,
        minutes_of_day: now.wHour * 60 + now.wMinute,
    }
}

/// True when `GetSystemPowerStatus` reports the PC battery saver flag.
#[must_use]
pub fn system_battery_saver_active() -> bool {
    let mut raw = SYSTEM_POWER_STATUS::default();
    // SAFETY: `raw` is a valid writable SYSTEM_POWER_STATUS on the stack and the call has no
    // other preconditions.
    let ok = unsafe { GetSystemPowerStatus(&raw mut raw) }.is_ok();
    ok && (raw.SystemStatusFlag & 1) != 0
}

/// Sends one media play/pause key press (down then up), matching the C# media-key helper.
pub fn send_media_play_pause() {
    // SAFETY: virtual key `0xB3` is VK_MEDIA_PLAY_PAUSE; scan 0 and 0 extra-info are allowed.
    unsafe {
        keybd_event(0xB3, 0, KEYBD_EVENT_FLAGS(0), 0);
        keybd_event(0xB3, 0, KEYBD_EVENT_FLAGS(2), 0);
    }
}

const GA_POWER_SAVING: u128 = 0xe009_58c0_c213_4ace_ac77_fecc_ed2e_eea5;
const GA_LID_SWITCH: u128 = 0xba3e_0f4d_b817_4094_a2d1_d563_79e6_a0f3;

#[repr(C)]
struct PowerBroadcastSetting {
    power_setting: GUID,
    data_length: u32,
    data: u32,
}

#[derive(Default)]
struct NotificationState {
    battery_saver: bool,
    lid_closed: bool,
    session_locked: bool,
}

type Callback = Arc<dyn Fn(&str) + Send + Sync>;

struct WindowEntry {
    state: Arc<Mutex<NotificationState>>,
    callback: Callback,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn windows_map() -> &'static Mutex<HashMap<isize, Arc<WindowEntry>>> {
    static MAP: OnceLock<Mutex<HashMap<isize, Arc<WindowEntry>>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

fn handle_key(hwnd: HWND) -> isize {
    hwnd.0 as isize
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let mut reason: Option<String> = None;
    if msg == WM_POWERBROADCAST
        && u32::try_from(wparam.0).unwrap_or(0) == PBT_POWERSETTINGCHANGE
        && lparam.0 != 0
    {
        // SAFETY: lparam points to a POWERBROADCAST_SETTING for this message; reading the
        // fixed header is valid for the duration of the message.
        let setting = unsafe { std::ptr::read_unaligned(lparam.0 as *const PowerBroadcastSetting) };
        let value = setting.data != 0;
        let entry = lock(windows_map()).get(&handle_key(hwnd)).cloned();
        if let Some(entry) = entry {
            let mut state = lock(&entry.state);
            if setting.power_setting == GUID::from_u128(GA_POWER_SAVING)
                && state.battery_saver != value
            {
                state.battery_saver = value;
                reason = Some(if value {
                    "Battery saver turned on".to_owned()
                } else {
                    "Battery saver turned off".to_owned()
                });
            } else if setting.power_setting == GUID::from_u128(GA_LID_SWITCH)
                && state.lid_closed != value
            {
                state.lid_closed = value;
                reason = Some(if value {
                    "Lid closed".to_owned()
                } else {
                    "Lid opened".to_owned()
                });
            }
            drop(state);
            if let Some(reason) = reason.as_deref() {
                (entry.callback)(reason);
            }
        }
    } else if msg == WM_WTSSESSION_CHANGE {
        let code = u32::try_from(wparam.0).unwrap_or(0);
        if code == WTS_SESSION_LOCK || code == WTS_SESSION_UNLOCK {
            let locked = code == WTS_SESSION_LOCK;
            let entry = lock(windows_map()).get(&handle_key(hwnd)).cloned();
            if let Some(entry) = entry {
                let mut state = lock(&entry.state);
                if state.session_locked != locked {
                    state.session_locked = locked;
                    reason = Some(if locked {
                        "Session locked".to_owned()
                    } else {
                        "Session unlocked".to_owned()
                    });
                }
                drop(state);
                if let Some(reason) = reason.as_deref() {
                    (entry.callback)(reason);
                }
            }
        }
    } else if msg == WM_CLOSE {
        // SAFETY: `hwnd` is the window receiving this message; DestroyWindow posts WM_DESTROY.
        let _ = unsafe { DestroyWindow(hwnd) };
        return LRESULT(0);
    } else if msg == WM_DESTROY {
        lock(windows_map()).remove(&handle_key(hwnd));
        // SAFETY: posting WM_QUIT for the current thread ends its message loop.
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    // SAFETY: `hwnd`, `msg`, `wparam` and `lparam` are the values passed to this window procedure.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// Running power/session notification window; stops and joins on drop.
pub struct PowerNotifications {
    state: Arc<Mutex<NotificationState>>,
    hwnd: isize,
    join: Mutex<Option<JoinHandle<()>>>,
    running: Arc<AtomicBool>,
}

impl PowerNotifications {
    /// Starts the hidden notification window and registers the three notifications.
    #[must_use]
    #[allow(clippy::needless_pass_by_value, clippy::too_many_lines)]
    pub fn start(callback: Callback) -> Option<Self> {
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Option<isize>>(1);
        let state = Arc::new(Mutex::new(NotificationState::default()));
        let thread_state = Arc::clone(&state);
        let join = thread::spawn(move || {
            let class: Vec<u16> = "STATIC".encode_utf16().chain(std::iter::once(0)).collect();
            let title: Vec<u16> = "FPM.AudioPower"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            // SAFETY: the class and title are valid NUL-terminated UTF-16 strings and all other
            // optional parameters are null; no pointers outlive the call.
            let hwnd = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    PCWSTR(class.as_ptr()),
                    PCWSTR(title.as_ptr()),
                    WINDOW_STYLE(0),
                    0,
                    0,
                    0,
                    0,
                    None,
                    None,
                    None,
                    None,
                )
            };
            let Ok(hwnd) = hwnd else {
                let _ = ready_tx.send(None);
                return;
            };
            let wndproc: WNDPROC = Some(wnd_proc);
            // SAFETY: `hwnd` is a live window and `wndproc` is a valid window procedure pointer.
            unsafe {
                SetWindowLongPtrW(
                    hwnd,
                    GWLP_WNDPROC,
                    wndproc.map_or(0, |f| (f as usize).cast_signed()),
                );
            }
            // SAFETY: `hwnd` is a live window; power setting GUIDs are valid statics.
            let saver = unsafe {
                RegisterPowerSettingNotification(
                    HANDLE(hwnd.0),
                    &GUID::from_u128(GA_POWER_SAVING),
                    DEVICE_NOTIFY_WINDOW_HANDLE,
                )
            };
            let lid = unsafe {
                RegisterPowerSettingNotification(
                    HANDLE(hwnd.0),
                    &GUID::from_u128(GA_LID_SWITCH),
                    DEVICE_NOTIFY_WINDOW_HANDLE,
                )
            };
            // SAFETY: `hwnd` is a live window and the flag asks for the current session.
            let wts = unsafe { WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) };
            let Ok(saver) = saver else {
                if let Ok(handle) = lid {
                    let _ = unsafe { UnregisterPowerSettingNotification(handle) };
                }
                let _ = unsafe { DestroyWindow(hwnd) };
                let _ = ready_tx.send(None);
                return;
            };
            let Ok(lid) = lid else {
                let _ = unsafe { UnregisterPowerSettingNotification(saver) };
                let _ = unsafe { DestroyWindow(hwnd) };
                let _ = ready_tx.send(None);
                return;
            };
            if wts.is_err() {
                let _ = unsafe { UnregisterPowerSettingNotification(saver) };
                let _ = unsafe { UnregisterPowerSettingNotification(lid) };
                let _ = unsafe { DestroyWindow(hwnd) };
                let _ = ready_tx.send(None);
                return;
            }
            lock(&thread_state).battery_saver = system_battery_saver_active();
            lock(windows_map()).insert(
                handle_key(hwnd),
                Arc::new(WindowEntry {
                    state: thread_state,
                    callback,
                }),
            );
            let _ = ready_tx.send(Some(handle_key(hwnd)));

            let mut msg = MSG::default();
            // SAFETY: `msg` is valid writable memory; GetMessageW blocks until a message arrives.
            while unsafe { GetMessageW(&raw mut msg, None, 0, 0) }.0 > 0 {
                // SAFETY: `msg` was filled by GetMessageW for this thread.
                unsafe {
                    let _ = TranslateMessage(&raw const msg);
                    DispatchMessageW(&raw const msg);
                }
            }
            // SAFETY: the message loop ended; release registrations still owned by this thread.
            let _ = unsafe { UnregisterPowerSettingNotification(saver) };
            let _ = unsafe { UnregisterPowerSettingNotification(lid) };
            let _ = unsafe { WTSUnRegisterSessionNotification(hwnd) };
            lock(windows_map()).remove(&handle_key(hwnd));
        });
        let Some(Some(hwnd)) = ready_rx.recv().ok() else {
            let _ = join.join();
            return None;
        };
        Some(Self {
            state,
            hwnd,
            join: Mutex::new(Some(join)),
            running: Arc::new(AtomicBool::new(true)),
        })
    }

    /// True while the hidden window is running.
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Current battery-saver flag as reported by notifications plus `GetSystemPowerStatus`.
    #[must_use]
    pub fn battery_saver_active(&self) -> bool {
        lock(&self.state).battery_saver
    }

    /// Current lid-closed flag as reported by the lid notification.
    #[must_use]
    pub fn lid_closed(&self) -> bool {
        lock(&self.state).lid_closed
    }

    /// Current session-locked flag as reported by WTS notifications.
    #[must_use]
    pub fn session_locked(&self) -> bool {
        lock(&self.state).session_locked
    }

    /// Posts `WM_CLOSE` to the hidden window and waits for the thread to finish.
    pub fn stop(&self) {
        if !self.running.swap(false, Ordering::SeqCst) {
            return;
        }
        // SAFETY: `hwnd` is the hidden window created by this instance; WM_CLOSE posts safely.
        let _ = unsafe {
            PostMessageW(
                Some(HWND(self.hwnd as *mut core::ffi::c_void)),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            )
        };
        if let Some(join) = lock(&self.join).take() {
            let _ = join.join();
        }
    }
}

impl Drop for PowerNotifications {
    fn drop(&mut self) {
        self.stop();
    }
}
