// SPDX-License-Identifier: GPL-3.0-or-later
//! Typed Windows service stop/start wrappers for the elevated helper.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, OpenSCManagerW, OpenServiceW, QueryServiceStatus,
    SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_CONTROL_STOP, SERVICE_QUERY_STATUS, SERVICE_RUNNING,
    SERVICE_START, SERVICE_STATUS, SERVICE_STATUS_CURRENT_STATE, SERVICE_STOP, SERVICE_STOPPED,
    StartServiceW,
};
use windows::core::PCWSTR;

use crate::error::WinError;

/// Stops `service_name` when it is running and waits until it stops or `timeout_ms` passes.
///
/// Returns `Ok(true)` when this call stopped a running service, and `Ok(false)` when the service
/// was not running.
///
/// # Errors
///
/// Returns [`WinError`] when the service manager, service handle, control call or status query
/// fails, or when the service does not reach the stopped state in time.
pub fn stop_service_if_running(service_name: &str, timeout_ms: u32) -> Result<bool, WinError> {
    let manager = Manager::open()?;
    let service = manager.open_service(service_name, SERVICE_QUERY_STATUS | SERVICE_STOP)?;
    let status = service.status()?;
    if status.dwCurrentState == SERVICE_STOPPED {
        return Ok(false);
    }

    let mut control = SERVICE_STATUS::default();
    // SAFETY: `service` is a live service handle; `control` is a valid out-pointer.
    unsafe { ControlService(service.raw(), SERVICE_CONTROL_STOP, &raw mut control) }?;
    service.wait_for(SERVICE_STOPPED, timeout_ms)?;
    Ok(true)
}

/// Starts `service_name` and waits until it reports running or `timeout_ms` passes.
///
/// # Errors
///
/// Returns [`WinError`] when the service handle, start call or status query fails, or when the
/// service does not reach the running state in time.
pub fn start_service(service_name: &str, timeout_ms: u32) -> Result<(), WinError> {
    let manager = Manager::open()?;
    let service = manager.open_service(service_name, SERVICE_QUERY_STATUS | SERVICE_START)?;
    // SAFETY: `service` is a live service handle opened with SERVICE_START; no arguments are passed.
    unsafe { StartServiceW(service.raw(), None) }?;
    service.wait_for(SERVICE_RUNNING, timeout_ms)
}

struct Manager(SC_HANDLE);

impl Manager {
    fn open() -> Result<Self, WinError> {
        // SAFETY: null machine/database names open the local service manager; the returned handle
        // is owned by this wrapper and closed on drop.
        let raw = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }?;
        Ok(Self(raw))
    }

    fn open_service(&self, service_name: &str, access: u32) -> Result<Service, WinError> {
        let wide: Vec<u16> = OsStr::new(service_name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        // SAFETY: `self.0` is a live service manager handle and `wide` is a null-terminated name.
        let raw = unsafe { OpenServiceW(self.0, PCWSTR(wide.as_ptr()), access) }?;
        Ok(Service(raw))
    }
}

impl Drop for Manager {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: the wrapper owns the service manager handle returned by OpenSCManagerW.
            unsafe {
                let _ = CloseServiceHandle(self.0);
            }
        }
    }
}

struct Service(SC_HANDLE);

impl Service {
    fn raw(&self) -> SC_HANDLE {
        self.0
    }

    fn status(&self) -> Result<SERVICE_STATUS, WinError> {
        let mut status = SERVICE_STATUS::default();
        // SAFETY: `self.0` is a live service handle and `status` is a valid out-pointer.
        unsafe { QueryServiceStatus(self.0, &raw mut status) }?;
        Ok(status)
    }

    fn wait_for(
        &self,
        wanted: SERVICE_STATUS_CURRENT_STATE,
        timeout_ms: u32,
    ) -> Result<(), WinError> {
        let deadline = Instant::now() + Duration::from_millis(u64::from(timeout_ms));
        loop {
            let status = self.status()?;
            if status.dwCurrentState == wanted {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(WinError::InvalidData);
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: the wrapper owns the service handle returned by OpenServiceW.
            unsafe {
                let _ = CloseServiceHandle(self.0);
            }
        }
    }
}
