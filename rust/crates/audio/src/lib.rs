// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard pure core (card V10-R4-01).
//!
//! Ports the hardware-independent parts of C# `PCManager.Services.Audio`: the ownership journal
//! (`AudioGuardJournal`, `VersionedList`, `SchemaMigrations.ReadVersion`), the connection
//! debouncer (`AudioConnectionDebouncer`), the Audio Guardian name matcher
//! (`AudioGuardianProbe.IsGuardianName`) and the runtime controller
//! (`AudioGuardController` with lifecycle, mute/cap/restore, meeting guard, coexistence and crash
//! recovery). Every COM call sits behind a trait in [`traits`]; production backends live in
//! `fpm-win` and tests use fakes. This crate has no OS dependencies and forbids `unsafe`.

#![forbid(unsafe_code)]

mod autostart;
mod clock;
mod controller;
mod controller_device;
mod controller_mute;
mod controller_restore;
mod debouncer;
mod guardian;
mod hotkey;
mod journal;
mod models;
mod options;
mod power;
mod rules;
mod rules_runtime;
mod timer;
mod traits;
mod tray;
mod versioned_list;

#[cfg(windows)]
mod backend;
#[cfg(windows)]
mod backend_power;
mod battery;

pub use autostart::{
    AutoStartOutcome, RUN_VALUE_NAME, RunValueStore, is_registered, sync_auto_start,
};
pub use battery::{
    AudioBatteryReading, BatteryReader, BluetoothBatteryDevice, BluetoothBatteryDeviceSource,
    EarphoneBatteryReader, NO_DEVICE_REASON, NOT_REPORTED_REASON,
};
pub use clock::{Clock, SystemClock, format_unix_seconds};
pub use controller::AudioGuardController;
pub use debouncer::{AudioConnectionDebouncer, DEFAULT_DELAY_SECONDS, DebounceObserver};
pub use guardian::is_guardian_name;
pub use hotkey::{
    DEFAULT_HOTKEY, HEALTH_CHECK_MODIFIERS, HEALTH_CHECK_VIRTUAL_KEY, HotkeyChord, MOD_ALT,
    MOD_CONTROL, MOD_SHIFT, MOD_WIN, parse_hotkey, validate_hotkey,
};
pub use journal::{
    AudioGuardJournal, NEWER_JOURNAL_MESSAGE, READ_FAILED_MESSAGE, UNREADABLE_JOURNAL_MESSAGE,
    WRITE_FAILED_MESSAGE,
};
pub use models::{
    AudioEndpoint, AudioEndpointState, AudioGuardJournalEntry, AudioGuardState, AudioSession,
    JOURNAL_DIRECTORY, JOURNAL_FILE_NAME, journal_path,
};
pub use options::ControllerOptions;
pub use power::{
    AudioClock, AudioFactSource, AudioGuardFactSource, AudioGuardMode, AudioQuietHours,
    LocalMoment, PowerListener, PowerSnapshot, PowerWatcher,
};
pub use rules::{AudioRuleCoordinator, AudioRuleOptions, MediaKeySender};
pub use timer::{SystemTimerScheduler, TimerHandle, TimerScheduler};
pub use traits::{
    AudioGuardObserver, AudioLogger, DeviceListener, DeviceWatcher, EndpointController,
    GuardianProbe, SessionController,
};
pub use tray::{MAX_TOOLTIP_CHARS, TrayMenuEnabled, tray_color, tray_menu_enabled, tray_tooltip};
pub use versioned_list::{
    CURRENT_VERSION, ReadProblem, ReadResult, read_list, read_version, write_list,
};

#[cfg(windows)]
pub use backend::{
    WindowsDeviceWatcher, WindowsEndpointController, WindowsGuardianProbe, WindowsSessionController,
};
#[cfg(windows)]
pub use backend_power::{
    SystemAudioClock, WindowsBatteryDeviceSource, WindowsMediaKeySender, WindowsPowerWatcher,
};
