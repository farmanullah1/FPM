// SPDX-License-Identifier: GPL-3.0-or-later
//! Documented Windows virtual-desktop API wrapper (`IVirtualDesktopManager`).
//! Only windows owned by this process can be moved; the COM move does not activate the window.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    IVirtualDesktopManager, VirtualDesktopManager as VirtualDesktopManagerClsid,
};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

/// Safe wrapper around the shell's `IVirtualDesktopManager` COM object.
pub struct VirtualDesktopManager {
    manager: Option<IVirtualDesktopManager>,
    com_initialized: bool,
}

impl VirtualDesktopManager {
    /// Creates the COM object on the calling thread; returns `None` where it is unavailable.
    #[must_use]
    pub fn new() -> Option<Self> {
        let com_initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let result = unsafe { CoCreateInstance(&VirtualDesktopManagerClsid, None, CLSCTX_ALL) };
        if let Ok(manager) = result {
            Some(Self {
                manager: Some(manager),
                com_initialized,
            })
        } else {
            if com_initialized {
                // SAFETY: balances the successful CoInitializeEx above.
                unsafe { CoUninitialize() };
            }
            None
        }
    }

    /// True when the window is on the desktop the user is viewing.
    #[must_use]
    pub fn is_on_current_desktop(&self, hwnd: isize) -> bool {
        let Some(manager) = self.manager.as_ref() else {
            return false;
        };
        if hwnd == 0 {
            return false;
        }
        let window = HWND(hwnd as *mut core::ffi::c_void);
        // SAFETY: `window` is a top-level handle supplied by the caller; the COM pointer is live.
        unsafe { manager.IsWindowOnCurrentVirtualDesktop(window) }
            .is_ok_and(windows_core::BOOL::as_bool)
    }

    /// Moves our window to the desktop of the source window (the foreground window).
    #[must_use]
    pub fn move_to_desktop_of(&self, hwnd: isize, source_hwnd: isize) -> bool {
        let Some(manager) = self.manager.as_ref() else {
            return false;
        };
        if hwnd == 0 || source_hwnd == 0 {
            return false;
        }
        let source = HWND(source_hwnd as *mut core::ffi::c_void);
        let Ok(desktop) = (unsafe { manager.GetWindowDesktopId(source) }) else {
            return false;
        };
        if desktop == windows_core::GUID::from_u128(0) {
            return false;
        }
        let window = HWND(hwnd as *mut core::ffi::c_void);
        // SAFETY: both handles are live top-level windows and the desktop id came from Windows.
        unsafe { manager.MoveWindowToDesktop(window, &raw const desktop) }.is_ok()
    }
}

impl Drop for VirtualDesktopManager {
    fn drop(&mut self) {
        self.manager = None;
        if self.com_initialized {
            // SAFETY: balances the successful CoInitializeEx on this thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// Handle of the current foreground window, or `0` when none.
#[must_use]
pub fn foreground_window() -> isize {
    // SAFETY: GetForegroundWindow takes no pointers and returns a handle or null.
    unsafe { GetForegroundWindow().0 as isize }
}
