// SPDX-License-Identifier: GPL-3.0-or-later
//! Closed set of fact names and their real producers (port of C# `RuleFactCatalog`).

/// One fact the engine accepts, with the real code that produces it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleFactDefinition {
    /// Fact name.
    pub name: &'static str,
    /// Unit or meaning.
    pub unit: &'static str,
    /// Existing service that supplies the measurement.
    pub source: &'static str,
}

/// Audio Guard fact names (port of C# `AudioRuleFacts`).
pub mod audio_facts {
    /// Number of active audio endpoints (playback and capture).
    pub const ENDPOINT_COUNT: &str = "audio.endpoints.count";
    /// The default playback endpoint is Bluetooth.
    pub const DEFAULT_BLUETOOTH: &str = "audio.bluetooth.default";
    /// A Bluetooth earphone endpoint is connected.
    pub const EARPHONES_CONNECTED: &str = "audio.earphones.connected";
    /// Earphone battery percent when Windows exposes it.
    pub const EARPHONE_BATTERY_PERCENT: &str = "audio.battery.earphones.pct";
    /// Earphone charging state when Windows exposes it.
    pub const EARPHONE_CHARGING: &str = "audio.battery.earphones.charging";
    /// The PC battery saver is active.
    pub const BATTERY_SAVER_ACTIVE: &str = "audio.pcsaver.active";
    /// The laptop lid is closed.
    pub const LID_CLOSED: &str = "audio.lid.closed";
    /// The Windows session is locked.
    pub const SESSION_LOCKED: &str = "audio.session.locked";
    /// Number of audio sessions with an active capture.
    pub const CAPTURE_SESSION_COUNT: &str = "audio.capture.sessions.count";
    /// The configured quiet-hours schedule is active now.
    pub const QUIET_HOURS_ACTIVE: &str = "audio.quiet.hours.active";
}

/// Every fact a rule may reference, in C# declaration order.
pub const ALL: &[RuleFactDefinition] = &[
    RuleFactDefinition {
        name: "ram.used.pct",
        unit: "% of physical memory in use",
        source: "Services/Boost/PcBoostService.GetMemorySnapshot (LoadPercent)",
    },
    RuleFactDefinition {
        name: "ram.available.gb",
        unit: "GB of physical memory available",
        source: "Services/Boost/PcBoostService.GetMemorySnapshot (AvailableBytes)",
    },
    RuleFactDefinition {
        name: "disk.system.free.pct",
        unit: "% free on the drive holding Windows",
        source: "Services/Storage/StorageService + DriveInfo on the system drive",
    },
    RuleFactDefinition {
        name: "startup.enabled.count",
        unit: "startup entries currently enabled",
        source: "Services/Process/StartupManager",
    },
    RuleFactDefinition {
        name: "proc.path.in_temp_or_appdata",
        unit: "a running process started from a temp or app-data folder",
        source: "Services/Process/ProcessService (executable paths)",
    },
    RuleFactDefinition {
        name: "proc.signature.valid",
        unit: "the running executable carries a valid Authenticode signature",
        source: "Services/Apps/AppSignatureService.Inspect",
    },
    RuleFactDefinition {
        name: "battery.pct",
        unit: "% battery charge",
        source: "Services/Sensors/WindowsBatteryProbe",
    },
    RuleFactDefinition {
        name: "battery.charging",
        unit: "the battery is charging",
        source: "Services/Sensors/WindowsBatteryProbe",
    },
    RuleFactDefinition {
        name: "downloads.active.count",
        unit: "number of active (running or queued) downloads",
        source: "Services/Downloads/DownloadsQueueService.ListAsync (Queued + Running states)",
    },
    RuleFactDefinition {
        name: "downloads.bandwidth.bps",
        unit: "total download bandwidth in bytes per second",
        source: "Services/Downloads/DownloadsQueueService.ListAsync (sum of BytesPerSecond for Running items)",
    },
    RuleFactDefinition {
        name: audio_facts::ENDPOINT_COUNT,
        unit: "number of active audio endpoints (playback + capture)",
        source: "Services/Audio/AudioDeviceWatcher.EnumerateEndpoints",
    },
    RuleFactDefinition {
        name: audio_facts::DEFAULT_BLUETOOTH,
        unit: "the default playback endpoint is Bluetooth",
        source: "Services/Audio/AudioDeviceWatcher.DefaultPlaybackIsBluetooth",
    },
    RuleFactDefinition {
        name: audio_facts::EARPHONES_CONNECTED,
        unit: "a Bluetooth earphone endpoint is connected",
        source: "Services/Audio/AudioDeviceWatcher.EarphonesConnected",
    },
    RuleFactDefinition {
        name: audio_facts::EARPHONE_BATTERY_PERCENT,
        unit: "earphone battery percent when Windows exposes it",
        source: "Services/Audio/Cfgmgr32BluetoothBatteryReader (cfgmgr32); unavailable when not exposed",
    },
    RuleFactDefinition {
        name: audio_facts::EARPHONE_CHARGING,
        unit: "earphone charging state when Windows exposes it",
        source: "Services/Audio/Cfgmgr32BluetoothBatteryReader (cfgmgr32); unavailable when not exposed",
    },
    RuleFactDefinition {
        name: audio_facts::BATTERY_SAVER_ACTIVE,
        unit: "the PC battery saver is active",
        source: "Services/Audio/PowerWatcher (RegisterPowerSettingNotification, GUID_POWER_SAVING_STATUS)",
    },
    RuleFactDefinition {
        name: audio_facts::LID_CLOSED,
        unit: "the laptop lid is closed",
        source: "Services/Audio/PowerWatcher (GUID_LIDSWITCH_STATE_CHANGE)",
    },
    RuleFactDefinition {
        name: audio_facts::SESSION_LOCKED,
        unit: "the Windows session is locked",
        source: "Services/Audio/PowerWatcher (WTSRegisterSessionNotification)",
    },
    RuleFactDefinition {
        name: audio_facts::CAPTURE_SESSION_COUNT,
        unit: "number of audio sessions with an active capture",
        source: "Services/Audio/AudioDeviceWatcher + ISessionController (HasActiveCapture)",
    },
    RuleFactDefinition {
        name: audio_facts::QUIET_HOURS_ACTIVE,
        unit: "the configured quiet-hours schedule is active now",
        source: "Services/Audio/AudioRuleCoordinator (QuietHoursWindow)",
    },
];

/// True when `name` is a fact some FPM code produces.
#[must_use]
pub fn contains(name: &str) -> bool {
    ALL.iter().any(|definition| definition.name == name)
}

/// Returns the definition for `name`, if known.
#[must_use]
pub fn try_get(name: &str) -> Option<&'static RuleFactDefinition> {
    ALL.iter().find(|definition| definition.name == name)
}

/// The fact names as a sorted list, for error messages and the Rules page.
#[must_use]
pub fn names() -> Vec<&'static str> {
    let mut result: Vec<&'static str> = ALL.iter().map(|definition| definition.name).collect();
    result.sort_unstable();
    result
}
