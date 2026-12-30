// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard global hotkey registration (card V10-R4-03).
//!
//! Ports C# `AudioGuardHotkeyService`: a dedicated thread owns a message-only window and
//! registers one chord with `MOD_NOREPEAT`; `WM_HOTKEY` invokes the callback. Nothing is
//! registered until [`HotkeyRegistration::start`] is called, and [`HotkeyRegistration::stop`]
//! unregisters the chord and joins the thread.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, mpsc};
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_WNDPROC, GetMessageW,
    HWND_MESSAGE, MSG, PostMessageW, PostQuitMessage, SetWindowLongPtrW, TranslateMessage,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_DESTROY, WM_HOTKEY, WNDPROC,
};
use windows::core::PCWSTR;

/// Hotkey identifier matching C# `AudioGuardHotkeyService.HotkeyId`.
pub const HOTKEY_ID: i32 = 0x4650;

/// Callback invoked on the registration thread when the chord fires.
pub type HotkeyCallback = Arc<dyn Fn() + Send + Sync>;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn callback_map() -> &'static Mutex<HashMap<isize, HotkeyCallback>> {
    static MAP: OnceLock<Mutex<HashMap<isize, HotkeyCallback>>> = OnceLock::new();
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
    if msg == WM_HOTKEY && i32::try_from(wparam.0).ok() == Some(HOTKEY_ID) {
        let callback = lock(callback_map()).get(&handle_key(hwnd)).cloned();
        if let Some(callback) = callback {
            callback();
        }
        return LRESULT(0);
    }
    if msg == WM_CLOSE {
        // SAFETY: `hwnd` is the window receiving this message; DestroyWindow posts WM_DESTROY.
        let _ = unsafe { DestroyWindow(hwnd) };
        return LRESULT(0);
    }
    if msg == WM_DESTROY {
        lock(callback_map()).remove(&handle_key(hwnd));
        // SAFETY: posting WM_QUIT for the current thread ends its message loop.
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    // SAFETY: `hwnd`, `msg`, `wparam` and `lparam` are the values passed to this window procedure.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// One active global hotkey registration; stops and joins on drop.
pub struct HotkeyRegistration {
    hwnd: isize,
    join: Mutex<Option<JoinHandle<()>>>,
    running: Arc<AtomicBool>,
}

impl HotkeyRegistration {
    /// Creates the message-only window and registers `modifiers + virtual_key`.
    ///
    /// Returns `None` when the window or registration fails (for example, another app owns it).
    #[must_use]
    #[allow(clippy::needless_pass_by_value)]
    pub fn start(modifiers: u32, virtual_key: u32, callback: HotkeyCallback) -> Option<Self> {
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Option<isize>>(1);
        let join = thread::spawn(move || {
            let class: Vec<u16> = "STATIC".encode_utf16().chain(std::iter::once(0)).collect();
            let title: Vec<u16> = "FPM Audio Guard Hotkey"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            // SAFETY: the class and title are valid NUL-terminated UTF-16 strings; the parent is
            // the message-only window sentinel and no pointers outlive the call.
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
                    Some(HWND_MESSAGE),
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
            let fs_modifiers = HOT_KEY_MODIFIERS(modifiers) | MOD_NOREPEAT;
            // SAFETY: `hwnd` is a live message-only window; the chord values come from the
            // validated parser and the id is a constant.
            let registered =
                unsafe { RegisterHotKey(Some(hwnd), HOTKEY_ID, fs_modifiers, virtual_key) };
            if registered.is_err() {
                // SAFETY: `hwnd` was created by this thread and is not used again.
                let _ = unsafe { DestroyWindow(hwnd) };
                let _ = ready_tx.send(None);
                return;
            }
            lock(callback_map()).insert(handle_key(hwnd), callback);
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
            // SAFETY: the loop ended; unregister the chord owned by this message-only window.
            let _ = unsafe { UnregisterHotKey(Some(hwnd), HOTKEY_ID) };
            lock(callback_map()).remove(&handle_key(hwnd));
        });
        let Some(Some(hwnd)) = ready_rx.recv().ok() else {
            let _ = join.join();
            return None;
        };
        Some(Self {
            hwnd,
            join: Mutex::new(Some(join)),
            running: Arc::new(AtomicBool::new(true)),
        })
    }

    /// True while the message-only window is running.
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Posts `WM_CLOSE` to the message-only window and joins the thread.
    pub fn stop(&self) {
        if !self.running.swap(false, Ordering::SeqCst) {
            return;
        }
        // SAFETY: `hwnd` was created by this instance; WM_CLOSE posts safely.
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

impl Drop for HotkeyRegistration {
    fn drop(&mut self) {
        self.stop();
    }
}
