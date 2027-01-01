// SPDX-License-Identifier: GPL-3.0-or-later
//! Audited Windows wrappers for the Rust port (law L30).
//!
//! This is the **only** crate in the workspace allowed to use `unsafe`. Every `unsafe` block
//! carries a `// SAFETY:` comment, and the public API is safe and small:
//!
//! - [`UserOnlyPipe`]: a named pipe created with a protected DACL that grants full control to the
//!   signed-in user's SID only (closes the process-default DACL gap in `docs/dev/DOWNLOADS_IPC.md`).
//! - [`RegKey`] and [`FakeRegKey`]: read-only registry access behind a trait, with an in-memory
//!   fake for tests. Tests never read or write the real registry.
//!
//! `unsafe_op_in_unsafe_fn` is denied crate-wide, so every unsafe operation is inside an explicit
//! unsafe block.

#![cfg(windows)]
#![deny(unsafe_op_in_unsafe_fn)]

mod audio;
mod battery;
mod drives;
mod error;
mod helper;
mod helper_client;
mod hotkey;
mod memory;
mod native_messaging;
mod pipe;
mod power;
mod power_watch;
mod privilege;
mod process;
mod reg;
mod registry_ops;
mod run_value;
mod services;
mod startup;
mod startup_approved;
mod system;
mod version;
mod virtual_desktop;

pub use audio::{
    AudioEndpointInfo, AudioEndpointLevel, AudioNotifications, AudioSessionInfo,
    audio_endpoint_restore, audio_endpoint_set_mute, audio_endpoint_set_volume,
    audio_endpoint_state, audio_endpoints, audio_render_sessions, audio_session_set_state,
    default_playback_endpoint_id, default_playback_is_bluetooth,
};
pub use battery::{BluetoothBatteryInfo, bluetooth_battery_devices};
pub use drives::{DiskSpace, DriveVolume, disk_space, fixed_drives};
pub use error::WinError;
pub use helper::process_image_path;
pub use helper_client::{
    ElevatedProcess, PipeClient, attach_parent_console, launch_elevated_process, random_hex,
};
pub use hotkey::{HOTKEY_ID, HotkeyCallback, HotkeyRegistration};
pub use memory::{
    MemoryProcessEntry, MemoryStatus, memory_process_snapshot, memory_status,
    terminate_process_and_wait, trim_working_set,
};
pub use native_messaging::{hkcu_default_get, hkcu_default_set, hkcu_delete_key_tree};
pub use pipe::{UserOnlyPipe, UserOnlyPipeConnection, current_user_sid};
pub use power::{PowerStatus, power_status};
pub use power_watch::{
    LocalMoment, PowerNotifications, local_moment, send_media_play_pause,
    system_battery_saver_active,
};
pub use process::{
    CloseResult, PopupWindowInfo, ProcessSnapshotEntry, popup_windows, process_snapshot,
    request_close_process, terminate_process,
};
pub use reg::{FakeRegKey, RegData, RegHive, RegKey};
pub use registry_ops::{
    RegistryData, delete_value as registry_delete_value, key_exists as registry_any_key_exists,
    load_hive as registry_load_hive, os_build_number, read_value as registry_read_value,
    unload_hive as registry_unload_hive, write_value as registry_write_value,
};
pub use run_value::{RUN_KEY_PATH, run_value_delete, run_value_get, run_value_set};
pub use services::{start_service, stop_service_if_running};
pub use startup::{
    RegView, registry_binary_first_byte, registry_dword, registry_dword_in, registry_key_exists,
    registry_multi_string_present, registry_string, registry_string_in, registry_string_values,
    registry_subkeys, registry_subkeys_in,
};
pub use startup_approved::registry_set_binary;
pub use system::{
    CalendarDate, available_free_space, empty_recycle_bin, local_date, local_timestamp,
    process_is_running, recycle_bin_size, recycle_paths, utc_date,
};
pub use version::file_version;
pub use virtual_desktop::{VirtualDesktopManager, foreground_window};
