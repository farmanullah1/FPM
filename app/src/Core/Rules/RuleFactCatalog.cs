// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Rules;

/// <summary>One fact the engine accepts, with the real code that produces it.</summary>
public sealed record RuleFactDefinition(string Name, string Unit, string Source);

/// <summary>
/// The closed set of fact names a rule may reference. A rule file naming anything else is rejected,
/// so a typo cannot silently disable a rule (card V9-04 step 2). Every entry names the existing
/// service that supplies the measurement; adding a fact means adding its producer first.
/// </summary>
public static class RuleFactCatalog
{
    private static readonly RuleFactDefinition[] Definitions =
    [
        new("ram.used.pct", "% of physical memory in use",
            "Services/Boost/PcBoostService.GetMemorySnapshot (LoadPercent)"),
        new("ram.available.gb", "GB of physical memory available",
            "Services/Boost/PcBoostService.GetMemorySnapshot (AvailableBytes)"),
        new("disk.system.free.pct", "% free on the drive holding Windows",
            "Services/Storage/StorageService + DriveInfo on the system drive"),
        new("startup.enabled.count", "startup entries currently enabled",
            "Services/Process/StartupManager"),
        new("proc.path.in_temp_or_appdata", "a running process started from a temp or app-data folder",
            "Services/Process/ProcessService (executable paths)"),
        new("proc.signature.valid", "the running executable carries a valid Authenticode signature",
            "Services/Apps/AppSignatureService.Inspect"),
        new("battery.pct", "% battery charge",
            "Services/Sensors/WindowsBatteryProbe"),
        new("battery.charging", "the battery is charging",
            "Services/Sensors/WindowsBatteryProbe"),
        new("downloads.active.count", "number of active (running or queued) downloads",
            "Services/Downloads/DownloadsQueueService.ListAsync (Queued + Running states)"),
        new("downloads.bandwidth.bps", "total download bandwidth in bytes per second",
            "Services/Downloads/DownloadsQueueService.ListAsync (sum of BytesPerSecond for Running items)"),
        new(Core.Audio.AudioRuleFacts.EndpointCount, "number of active audio endpoints (playback + capture)",
            "Services/Audio/AudioDeviceWatcher.EnumerateEndpoints"),
        new(Core.Audio.AudioRuleFacts.DefaultBluetooth, "the default playback endpoint is Bluetooth",
            "Services/Audio/AudioDeviceWatcher.DefaultPlaybackIsBluetooth"),
        new(Core.Audio.AudioRuleFacts.EarphonesConnected, "a Bluetooth earphone endpoint is connected",
            "Services/Audio/AudioDeviceWatcher.EarphonesConnected"),
        new(Core.Audio.AudioRuleFacts.EarphoneBatteryPercent, "earphone battery percent when Windows exposes it",
            "Services/Audio/Cfgmgr32BluetoothBatteryReader (cfgmgr32); unavailable when not exposed"),
        new(Core.Audio.AudioRuleFacts.EarphoneCharging, "earphone charging state when Windows exposes it",
            "Services/Audio/Cfgmgr32BluetoothBatteryReader (cfgmgr32); unavailable when not exposed"),
        new(Core.Audio.AudioRuleFacts.BatterySaverActive, "the PC battery saver is active",
            "Services/Audio/PowerWatcher (RegisterPowerSettingNotification, GUID_POWER_SAVING_STATUS)"),
        new(Core.Audio.AudioRuleFacts.LidClosed, "the laptop lid is closed",
            "Services/Audio/PowerWatcher (GUID_LIDSWITCH_STATE_CHANGE)"),
        new(Core.Audio.AudioRuleFacts.SessionLocked, "the Windows session is locked",
            "Services/Audio/PowerWatcher (WTSRegisterSessionNotification)"),
        new(Core.Audio.AudioRuleFacts.CaptureSessionCount, "number of audio sessions with an active capture",
            "Services/Audio/AudioDeviceWatcher + ISessionController (HasActiveCapture)"),
        new(Core.Audio.AudioRuleFacts.QuietHoursActive, "the configured quiet-hours schedule is active now",
            "Services/Audio/AudioRuleCoordinator (QuietHoursWindow)"),
    ];

    private static readonly Dictionary<string, RuleFactDefinition> ByName =
        Definitions.ToDictionary(d => d.Name, StringComparer.Ordinal);

    public static IReadOnlyList<RuleFactDefinition> All => Definitions;

    public static bool Contains(string name) => ByName.ContainsKey(name);

    public static bool TryGet(string name, out RuleFactDefinition definition) =>
        ByName.TryGetValue(name, out definition!);

    /// <summary>The fact names as a sorted list, for error messages and the Rules page.</summary>
    public static IReadOnlyList<string> Names =>
        Definitions.Select(d => d.Name).OrderBy(n => n, StringComparer.Ordinal).ToArray();
}
