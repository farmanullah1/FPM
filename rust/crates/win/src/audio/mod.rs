// SPDX-License-Identifier: GPL-3.0-or-later
//! Audited Core Audio (WASAPI) wrappers for Audio Guard (card V10-R4-01).
//!
//! Mirrors the C# `ComAudioEndpointController`, `ComAudioSessionController`, `ComAudioHelpers`
//! and the `IMMNotificationClient` part of `AudioDeviceWatcher`. Every call creates and releases
//! its own COM objects inside a per-thread COM scope, so nothing is held while Audio Guard is
//! off. Every function returns plain data; no COM pointer leaves this module.

mod endpoints;
mod notifications;
mod sessions;

use std::sync::{Mutex, MutexGuard};

use windows::Win32::Devices::FunctionDiscovery::{
    PKEY_Device_EnumeratorName, PKEY_Device_FriendlyName,
};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    EDataFlow, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole,
};
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PropVariantClear, PropVariantToStringAlloc,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize, STGM_READ,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::core::PWSTR;

pub use endpoints::{
    audio_endpoint_restore, audio_endpoint_set_mute, audio_endpoint_set_volume,
    audio_endpoint_state, audio_endpoints, default_playback_endpoint_id,
    default_playback_is_bluetooth,
};
pub use notifications::AudioNotifications;
pub use sessions::{audio_render_sessions, audio_session_set_state};

/// One active audio endpoint (playback or capture).
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct AudioEndpointInfo {
    /// Endpoint id from `IMMDevice::GetId`.
    pub id: String,
    /// Friendly device name, absent when Windows could not read it.
    pub friendly_name: Option<String>,
    /// True for a render (playback) endpoint.
    pub is_playback: bool,
    /// True only when the device enumerator is `BTHENUM`.
    pub is_bluetooth: bool,
    /// True for the default console playback endpoint.
    pub is_default_playback: bool,
    /// True for the default console capture endpoint.
    pub is_default_capture: bool,
}

/// Mute and volume state of one endpoint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioEndpointLevel {
    /// True when the endpoint master mute is on.
    pub is_muted: bool,
    /// Master volume scalar as a 0..=100 percentage.
    pub volume_percent: f32,
}

/// One active render session.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioSessionInfo {
    /// Session instance identifier.
    pub id: String,
    /// Owning process id, or zero when unknown.
    pub process_id: u32,
    /// Owning process name without `.exe`, empty when unknown.
    pub process_name: String,
    /// Endpoint id the session renders to.
    pub endpoint_id: String,
    /// True when the session is muted.
    pub is_muted: bool,
    /// Session volume as 0..=100.
    pub volume_percent: f32,
    /// True when the owning process has an active capture session.
    pub has_active_capture: bool,
}

/// COM initialisation scope for one call; `!Send` because COM apartments are per thread.
struct ComScope {
    initialized: bool,
    _not_send: std::marker::PhantomData<*const ()>,
}

impl ComScope {
    fn enter() -> Self {
        // SAFETY: `CoInitializeEx` is called with a null reserved pointer and MTA; the returned
        // HRESULT is checked, and matching CoUninitialize runs in Drop only on success.
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let initialized = hr.is_ok();
        Self {
            initialized,
            _not_send: std::marker::PhantomData,
        }
    }
}

impl Drop for ComScope {
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: COM was initialised successfully on this thread by `ComScope::enter`.
            unsafe { CoUninitialize() };
        }
    }
}

fn with_com<T>(action: impl FnOnce() -> T) -> T {
    let _scope = ComScope::enter();
    action()
}

fn create_enumerator() -> Option<IMMDeviceEnumerator> {
    // SAFETY: `MMDeviceEnumerator` is a windows-crate CLSID constant and the returned interface
    // is managed by the windows crate; the call creates no borrowed pointers.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn read_pwstr(pointer: PWSTR) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    // SAFETY: the pointer is a non-null NUL-terminated UTF-16 string allocated by COM; it is
    // read before being freed with CoTaskMemFree below.
    let text = unsafe { pointer.to_string() }.ok();
    // SAFETY: CoTaskMemFree accepts the pointer returned by the COM allocation functions.
    unsafe { CoTaskMemFree(Some(pointer.0.cast())) };
    text
}

fn default_endpoint_id(enumerator: &IMMDeviceEnumerator, flow: EDataFlow) -> Option<String> {
    // SAFETY: `enumerator` is a live COM interface; the returned device is owned by us.
    let device = unsafe { enumerator.GetDefaultAudioEndpoint(flow, eConsole) }.ok()?;
    device_id(&device)
}

fn device_id(device: &IMMDevice) -> Option<String> {
    // SAFETY: `device` is a live COM interface; GetId returns a CoTaskMem string read and freed.
    read_pwstr(unsafe { device.GetId() }.ok()?).filter(|id| !id.is_empty())
}

fn read_property(store: &IPropertyStore, key: &PROPERTYKEY) -> Option<String> {
    // SAFETY: `store` is live and `key` is a valid static PROPERTYKEY; GetValue returns an
    // owned PROPVARIANT that is cleared below.
    let mut value: PROPVARIANT = unsafe { store.GetValue(key) }.ok()?;
    // SAFETY: `value` is an initialised PROPVARIANT; the returned PWSTR is allocated with
    // CoTaskMemAlloc and freed after reading.
    let text = unsafe { PropVariantToStringAlloc(&raw const value) }.ok();
    let result = text.and_then(read_pwstr).filter(|name| !name.is_empty());
    // SAFETY: `value` was returned by GetValue and has not been cleared yet.
    let _ = unsafe { PropVariantClear(&raw mut value) };
    result
}

fn device_properties(device: &IMMDevice) -> (Option<String>, Option<String>) {
    // SAFETY: `device` is live; OpenPropertyStore returns an owned store.
    let Ok(store) = (unsafe { device.OpenPropertyStore(STGM_READ) }) else {
        return (None, None);
    };
    let friendly = read_property(&store, &PKEY_Device_FriendlyName);
    let enumerator = read_property(&store, &PKEY_Device_EnumeratorName);
    (friendly, enumerator)
}

fn is_bluetooth_name(name: Option<&str>) -> bool {
    name.is_some_and(|text| text.to_ascii_uppercase().starts_with("BTHENUM"))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
