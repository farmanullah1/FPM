// SPDX-License-Identifier: GPL-3.0-or-later
//! Render-session enumeration and per-session mute/volume calls for Audio Guard.

use std::collections::{HashMap, HashSet};

use windows::Win32::Media::Audio::{
    AudioSessionStateActive, EDataFlow, IAudioSessionControl, IAudioSessionControl2,
    IAudioSessionEnumerator, IAudioSessionManager2, ISimpleAudioVolume, eCapture, eConsole,
    eRender,
};
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::core::Interface;

use crate::process_snapshot;

use super::{AudioSessionInfo, create_enumerator, device_id, read_pwstr, with_com};

fn default_session_manager(flow: EDataFlow) -> Option<(IAudioSessionManager2, String)> {
    let enumerator = create_enumerator()?;
    // SAFETY: `enumerator` is live; the returned device is owned by us.
    let device = unsafe { enumerator.GetDefaultAudioEndpoint(flow, eConsole) }.ok()?;
    let id = device_id(&device)?;
    // SAFETY: `device` is live; Activate returns an owned IAudioSessionManager2.
    let manager = unsafe { device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) }.ok()?;
    Some((manager, id))
}

fn visit_sessions(manager: &IAudioSessionManager2, mut visit: impl FnMut(&IAudioSessionControl)) {
    // SAFETY: `manager` is live; GetSessionEnumerator returns an owned enumerator.
    let Ok(enumerator): Result<IAudioSessionEnumerator, _> =
        (unsafe { manager.GetSessionEnumerator() })
    else {
        return;
    };
    // SAFETY: `enumerator` is live.
    let Ok(count) = (unsafe { enumerator.GetCount() }) else {
        return;
    };
    for index in 0..count {
        // SAFETY: `index` is within the count just returned for this enumerator.
        let Ok(control) = (unsafe { enumerator.GetSession(index) }) else {
            continue;
        };
        visit(&control);
    }
}

fn active_capture_process_ids() -> HashSet<u32> {
    let mut ids = HashSet::new();
    let Some((manager, _)) = default_session_manager(eCapture) else {
        return ids;
    };
    visit_sessions(&manager, |control| {
        let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
            return;
        };
        // SAFETY: interfaces are live COM objects.
        let active =
            unsafe { control.GetState() }.is_ok_and(|state| state == AudioSessionStateActive);
        // SAFETY: `control2` is live; S_OK means the system-sounds session.
        let system = unsafe { control2.IsSystemSoundsSession() }.is_ok();
        if !active || system {
            return;
        }
        // SAFETY: `control2` is live.
        if let Ok(process_id) = unsafe { control2.GetProcessId() }
            && process_id != 0
        {
            ids.insert(process_id);
        }
    });
    ids
}

fn process_names() -> HashMap<u32, String> {
    process_snapshot().map_or_else(
        |_| HashMap::new(),
        |entries| {
            entries
                .into_iter()
                .map(|entry| (entry.process_id, entry.name))
                .collect()
        },
    )
}

/// Enumerates active render sessions of the default playback endpoint.
#[must_use]
pub fn audio_render_sessions() -> Vec<AudioSessionInfo> {
    with_com(|| {
        let Some((manager, endpoint_id)) = default_session_manager(eRender) else {
            return Vec::new();
        };
        let capture_processes = active_capture_process_ids();
        let names = process_names();
        let mut sessions = Vec::new();
        visit_sessions(&manager, |control| {
            let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
                return;
            };
            // SAFETY: `control2` is live; the returned PWSTR is read and freed by read_pwstr.
            let Some(id) = (unsafe { control2.GetSessionInstanceIdentifier() })
                .ok()
                .and_then(read_pwstr)
                .filter(|id| !id.is_empty())
            else {
                return;
            };
            // SAFETY: interfaces are live COM objects.
            if unsafe { control2.IsSystemSoundsSession() }.is_ok()
                || unsafe { control.GetState() }.is_err()
            {
                return;
            }
            // SAFETY: `control2` is live.
            let process_id = unsafe { control2.GetProcessId() }.unwrap_or(0);
            let mut muted = false;
            let mut volume_percent = 100.0_f32;
            if let Ok(simple) = control.cast::<ISimpleAudioVolume>() {
                // SAFETY: `simple` is live.
                if let Ok(state) = unsafe { simple.GetMute() } {
                    muted = state.0 != 0;
                }
                // SAFETY: `simple` is live.
                if let Ok(scalar) = unsafe { simple.GetMasterVolume() } {
                    volume_percent = (scalar * 100.0).clamp(0.0, 100.0);
                }
            }
            sessions.push(AudioSessionInfo {
                id,
                process_id,
                process_name: names.get(&process_id).cloned().unwrap_or_default(),
                endpoint_id: endpoint_id.clone(),
                is_muted: muted,
                volume_percent,
                has_active_capture: process_id != 0 && capture_processes.contains(&process_id),
            });
        });
        sessions
    })
}

/// Mutes/unmutes one render session and optionally sets its volume.
#[must_use]
pub fn audio_session_set_state(session_id: &str, muted: bool, volume_percent: Option<f32>) -> bool {
    if session_id.trim().is_empty() {
        return false;
    }
    with_com(|| {
        let Some((manager, _)) = default_session_manager(eRender) else {
            return false;
        };
        let mut applied = false;
        visit_sessions(&manager, |control| {
            if applied {
                return;
            }
            let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
                return;
            };
            // SAFETY: `control2` is live; read_pwstr reads and frees the returned string.
            let Some(id) = (unsafe { control2.GetSessionInstanceIdentifier() })
                .ok()
                .and_then(read_pwstr)
            else {
                return;
            };
            if id != session_id {
                return;
            }
            let Ok(simple) = control.cast::<ISimpleAudioVolume>() else {
                return;
            };
            // SAFETY: `simple` is live; a null event-context pointer is allowed.
            let volume_ok = volume_percent.is_none_or(|percent| {
                let scalar = percent.clamp(0.0, 100.0) / 100.0;
                // SAFETY: `simple` is live and `scalar` is clamped to 0..=1.
                unsafe { simple.SetMasterVolume(scalar, std::ptr::null()) }.is_ok()
            });
            // SAFETY: `simple` is live; a null event-context pointer is allowed.
            let mute_ok = unsafe { simple.SetMute(muted, std::ptr::null()) }.is_ok();
            applied = volume_ok && mute_ok;
        });
        applied
    })
}
