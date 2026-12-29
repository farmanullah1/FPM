// SPDX-License-Identifier: GPL-3.0-or-later
//! Endpoint enumeration and master mute/volume calls for Audio Guard.

use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, IMMDeviceCollection, eCapture, eConsole, eRender,
};
use windows::Win32::System::Com::CLSCTX_ALL;

use super::{
    AudioEndpointInfo, AudioEndpointLevel, create_enumerator, default_endpoint_id, device_id,
    device_properties, is_bluetooth_name, wide, with_com,
};

fn collect_endpoints(
    enumerator: &windows::Win32::Media::Audio::IMMDeviceEnumerator,
    default_playback: Option<&str>,
    default_capture: Option<&str>,
) -> Vec<AudioEndpointInfo> {
    let mut endpoints = Vec::new();
    for (flow, is_playback) in [(eRender, true), (eCapture, false)] {
        // SAFETY: `enumerator` is live; EnumAudioEndpoints returns an owned collection.
        let Ok(collection): Result<IMMDeviceCollection, _> =
            (unsafe { enumerator.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE) })
        else {
            continue;
        };
        // SAFETY: `collection` is a live COM interface.
        let Ok(count) = (unsafe { collection.GetCount() }) else {
            continue;
        };
        for index in 0..count {
            // SAFETY: `index` is below the count just returned for this collection.
            let Ok(device) = (unsafe { collection.Item(index) }) else {
                continue;
            };
            let Some(id) = device_id(&device) else {
                continue;
            };
            let (friendly, enumerator_name) = device_properties(&device);
            endpoints.push(AudioEndpointInfo {
                id: id.clone(),
                friendly_name: friendly,
                is_playback,
                is_bluetooth: is_bluetooth_name(enumerator_name.as_deref()),
                is_default_playback: is_playback
                    && default_playback.is_some_and(|id_default| id_default == id),
                is_default_capture: !is_playback
                    && default_capture.is_some_and(|id_default| id_default == id),
            });
        }
    }
    endpoints
}

/// Enumerates active playback and capture endpoints in Windows order, with defaults marked.
#[must_use]
pub fn audio_endpoints() -> Vec<AudioEndpointInfo> {
    with_com(|| {
        let Some(enumerator) = create_enumerator() else {
            return Vec::new();
        };
        let default_playback = default_endpoint_id(&enumerator, eRender);
        let default_capture = default_endpoint_id(&enumerator, eCapture);
        collect_endpoints(
            &enumerator,
            default_playback.as_deref(),
            default_capture.as_deref(),
        )
    })
}

/// Returns the default playback endpoint id, or `None` when there is no default device.
#[must_use]
pub fn default_playback_endpoint_id() -> Option<String> {
    with_com(|| {
        let enumerator = create_enumerator()?;
        default_endpoint_id(&enumerator, eRender)
    })
}

/// True when the default playback endpoint uses the `BTHENUM` enumerator.
#[must_use]
pub fn default_playback_is_bluetooth() -> bool {
    with_com(|| {
        let Some(enumerator) = create_enumerator() else {
            return false;
        };
        // SAFETY: `enumerator` is live; the returned device is owned by us.
        let Ok(device) = (unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole) }) else {
            return false;
        };
        let (_, enumerator_name) = device_properties(&device);
        is_bluetooth_name(enumerator_name.as_deref())
    })
}

fn endpoint_volume(endpoint_id: &str) -> Option<IAudioEndpointVolume> {
    if endpoint_id.trim().is_empty() {
        return None;
    }
    let id = wide(endpoint_id);
    let enumerator = create_enumerator()?;
    // SAFETY: `id` is a NUL-terminated UTF-16 string; GetDevice returns an owned device.
    let device = unsafe { enumerator.GetDevice(windows::core::PCWSTR(id.as_ptr())) }.ok()?;
    // SAFETY: `device` is live; Activate returns an owned IAudioEndpointVolume.
    unsafe { device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) }.ok()
}

/// Reads one endpoint's mute and volume; `None` when the endpoint is unavailable.
#[must_use]
pub fn audio_endpoint_state(endpoint_id: &str) -> Option<AudioEndpointLevel> {
    with_com(|| {
        let volume = endpoint_volume(endpoint_id)?;
        // SAFETY: `volume` is a live COM interface.
        let mute = unsafe { volume.GetMute() }.ok()?.0 != 0;
        // SAFETY: `volume` is a live COM interface.
        let scalar = unsafe { volume.GetMasterVolumeLevelScalar() }.ok()?;
        Some(AudioEndpointLevel {
            is_muted: mute,
            volume_percent: (scalar * 100.0).clamp(0.0, 100.0),
        })
    })
}

/// Sets one endpoint's mute state.
#[must_use]
pub fn audio_endpoint_set_mute(endpoint_id: &str, muted: bool) -> bool {
    with_com(|| {
        let Some(volume) = endpoint_volume(endpoint_id) else {
            return false;
        };
        // SAFETY: `volume` is live; a null event-context pointer is allowed by the API.
        unsafe { volume.SetMute(muted, std::ptr::null()) }.is_ok()
    })
}

/// Restores one endpoint's mute and volume.
#[must_use]
pub fn audio_endpoint_restore(
    endpoint_id: &str,
    was_muted: bool,
    previous_volume_percent: f32,
) -> bool {
    with_com(|| {
        let Some(volume) = endpoint_volume(endpoint_id) else {
            return false;
        };
        let scalar = previous_volume_percent.clamp(0.0, 100.0) / 100.0;
        // SAFETY: `volume` is live; a null event-context pointer is allowed by the API.
        let mute_ok = unsafe { volume.SetMute(was_muted, std::ptr::null()) }.is_ok();
        // SAFETY: `volume` is live and `scalar` is clamped to 0..=1.
        let volume_ok =
            unsafe { volume.SetMasterVolumeLevelScalar(scalar, std::ptr::null()) }.is_ok();
        mute_ok && volume_ok
    })
}

/// Sets one endpoint's master volume without touching mute.
#[must_use]
pub fn audio_endpoint_set_volume(endpoint_id: &str, volume_percent: f32) -> bool {
    with_com(|| {
        let Some(volume) = endpoint_volume(endpoint_id) else {
            return false;
        };
        let scalar = volume_percent.clamp(0.0, 100.0) / 100.0;
        // SAFETY: `volume` is live and `scalar` is clamped to 0..=1.
        unsafe { volume.SetMasterVolumeLevelScalar(scalar, std::ptr::null()) }.is_ok()
    })
}
