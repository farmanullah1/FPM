// SPDX-License-Identifier: GPL-3.0-or-later
//! `IMMNotificationClient` bridge for Audio Guard endpoint-change events.

#![allow(clippy::inline_always, clippy::borrow_as_ptr, clippy::ref_as_ptr)]

use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    DEVICE_STATE, EDataFlow, ERole, IMMNotificationClient, IMMNotificationClient_Impl, eRender,
};

use super::{create_enumerator, lock, with_com};

#[windows::core::implement(IMMNotificationClient)]
struct AudioNotificationClient(Arc<dyn Fn() + Send + Sync>);

impl IMMNotificationClient_Impl for AudioNotificationClient_Impl {
    fn OnDeviceStateChanged(
        &self,
        _device_id: &windows::core::PCWSTR,
        _new_state: DEVICE_STATE,
    ) -> windows::core::Result<()> {
        (self.0)();
        Ok(())
    }

    fn OnDeviceAdded(&self, _device_id: &windows::core::PCWSTR) -> windows::core::Result<()> {
        (self.0)();
        Ok(())
    }

    fn OnDeviceRemoved(&self, _device_id: &windows::core::PCWSTR) -> windows::core::Result<()> {
        (self.0)();
        Ok(())
    }

    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        _role: ERole,
        _device_id: &windows::core::PCWSTR,
    ) -> windows::core::Result<()> {
        if flow == eRender {
            (self.0)();
        }
        Ok(())
    }

    fn OnPropertyValueChanged(
        &self,
        _device_id: &windows::core::PCWSTR,
        _key: &PROPERTYKEY,
    ) -> windows::core::Result<()> {
        (self.0)();
        Ok(())
    }
}

/// A live endpoint-notification registration; dropping it unregisters the client.
pub struct AudioNotifications {
    stop: Mutex<Option<Sender<()>>>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

impl AudioNotifications {
    /// Registers an `IMMNotificationClient` on a dedicated MTA thread.
    ///
    /// Returns `None` when the audio service or the registration is unavailable.
    #[must_use]
    pub fn start(callback: impl Fn() + Send + Sync + 'static) -> Option<Self> {
        let callback: Arc<dyn Fn() + Send + Sync> = Arc::new(callback);
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let (ready_tx, ready_rx) = mpsc::channel::<bool>();
        let handle = thread::Builder::new()
            .name("fpm-audio-notify".to_owned())
            .spawn(move || {
                let registered = with_com(|| {
                    let Some(enumerator) = create_enumerator() else {
                        return false;
                    };
                    let client: IMMNotificationClient = AudioNotificationClient(callback).into();
                    // SAFETY: `enumerator` and `client` are live COM objects on this thread.
                    if unsafe { enumerator.RegisterEndpointNotificationCallback(&client) }.is_err()
                    {
                        return false;
                    }
                    if ready_tx.send(true).is_err() {
                        // SAFETY: the client was registered above and is live.
                        let _ =
                            unsafe { enumerator.UnregisterEndpointNotificationCallback(&client) };
                        return false;
                    }
                    let _ = stop_rx.recv();
                    // SAFETY: the client was registered above and is live.
                    let _ = unsafe { enumerator.UnregisterEndpointNotificationCallback(&client) };
                    true
                });
                if !registered {
                    let _ = ready_tx.send(false);
                }
            })
            .ok()?;
        let ready = ready_rx.recv().unwrap_or(false);
        if !ready {
            let _ = handle.join();
            return None;
        }
        Some(Self {
            stop: Mutex::new(Some(stop_tx)),
            handle: Mutex::new(Some(handle)),
        })
    }

    /// Unregisters the client and joins the notification thread; idempotent.
    pub fn stop(&self) {
        if let Some(sender) = lock(&self.stop).take() {
            let _ = sender.send(());
        }
        if let Some(handle) = lock(&self.handle).take() {
            let _ = handle.join();
        }
    }
}

impl Drop for AudioNotifications {
    fn drop(&mut self) {
        self.stop();
    }
}
