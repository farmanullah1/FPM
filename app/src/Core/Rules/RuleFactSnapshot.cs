// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Core.Rules;

/// <summary>
/// One measurement pass over the facts the rules use (card V9-05). A fact that could not be measured
/// is absent from <see cref="Facts"/> and named in <see cref="Unavailable"/> with the reason, so the
/// Rules page can say why a rule did not fire instead of showing a zero.
/// </summary>
public sealed class RuleFactSnapshot
{
    private RuleFactSnapshot(
        IReadOnlyDictionary<string, FactValue> facts,
        IReadOnlyList<string> unavailable)
    {
        Facts = facts;
        Unavailable = unavailable;
    }

    public IReadOnlyDictionary<string, FactValue> Facts { get; }

    /// <summary>Entries of the form <c>fact.name — reason</c>.</summary>
    public IReadOnlyList<string> Unavailable { get; }

    public static RuleFactSnapshot Empty { get; } = new(
        new Dictionary<string, FactValue>(StringComparer.Ordinal),
        Array.Empty<string>());

    /// <summary>Collects facts and reasons, then freezes them.</summary>
    public sealed class Builder
    {
        private readonly Dictionary<string, FactValue> _facts = new(StringComparer.Ordinal);
        private readonly List<string> _unavailable = new();

        public Builder Add(string fact, FactValue value)
        {
            _facts[fact] = value;
            return this;
        }

        public Builder AddUnavailable(string fact, string reason)
        {
            _unavailable.Add($"{fact} — {reason}");
            return this;
        }

        public RuleFactSnapshot Build() => new(_facts, _unavailable);
    }

    /// <summary>Memory facts; a null snapshot means the reading failed.</summary>
    public static void AddMemory(Builder builder, MemorySnapshot? memory)
    {
        ArgumentNullException.ThrowIfNull(builder);

        if (memory is null || memory.TotalPhysicalBytes == 0)
        {
            builder.AddUnavailable("ram.used.pct", "the memory reading is unavailable");
            builder.AddUnavailable("ram.available.gb", "the memory reading is unavailable");
            return;
        }

        builder.Add("ram.used.pct", FactValue.FromNumber(memory.LoadPercent));
        builder.Add(
            "ram.available.gb",
            FactValue.FromNumber(memory.AvailableBytes / 1024d / 1024d / 1024d));
    }

    /// <summary>Free space on the system drive, as a percentage.</summary>
    public static void AddSystemDrive(Builder builder, long freeBytes, long totalBytes)
    {
        ArgumentNullException.ThrowIfNull(builder);

        if (totalBytes <= 0)
        {
            builder.AddUnavailable("disk.system.free.pct", "the system drive could not be measured");
            return;
        }

        builder.Add("disk.system.free.pct", FactValue.FromNumber(freeBytes * 100d / totalBytes));
    }

    /// <summary>How many startup entries are enabled.</summary>
    public static void AddStartup(Builder builder, int enabledCount)
    {
        ArgumentNullException.ThrowIfNull(builder);
        builder.Add("startup.enabled.count", FactValue.FromNumber(enabledCount));
    }

    /// <summary>Battery charge and charging state; a machine without a battery says so.</summary>
    public static void AddBattery(Builder builder, bool hasBattery, int? percent, bool charging)
    {
        ArgumentNullException.ThrowIfNull(builder);

        if (!hasBattery || percent is not { } value)
        {
            builder.AddUnavailable("battery.pct", "this PC reports no battery");
            builder.AddUnavailable("battery.charging", "this PC reports no battery");
            return;
        }

        builder.Add("battery.pct", FactValue.FromNumber(value));
        builder.Add("battery.charging", FactValue.FromFlag(charging));
    }

    /// <summary>
    /// The two process facts are aggregates over the running processes: "some process runs from a
    /// temp or app-data folder" and "some running executable has no valid signature".
    /// </summary>
    public static void AddProcesses(Builder builder, bool anyInTempOrAppData, bool anyUnsigned)
    {
        ArgumentNullException.ThrowIfNull(builder);
        builder.Add("proc.path.in_temp_or_appdata", FactValue.FromFlag(anyInTempOrAppData));
        builder.Add("proc.signature.valid", FactValue.FromFlag(!anyUnsigned));
    }

    /// <summary>Downloads facts from the queue.</summary>
    public static void AddDownloads(Builder builder, int activeCount, long totalBandwidthBps)
    {
        ArgumentNullException.ThrowIfNull(builder);
        builder.Add("downloads.active.count", FactValue.FromNumber(activeCount));
        builder.Add("downloads.bandwidth.bps", FactValue.FromNumber(totalBandwidthBps));
    }

    /// <summary>
    /// Audio Guard facts. A null reading adds every audio fact as unavailable; a partial reading
    /// (for example a headset that does not report battery) names only the missing fact and why.
    /// </summary>
    public static void AddAudio(Builder builder, Core.Audio.AudioFacts? facts)
    {
        ArgumentNullException.ThrowIfNull(builder);

        if (facts is null)
        {
            const string reason = "the audio fact source is unavailable";
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.EndpointCount, reason);
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.DefaultBluetooth, reason);
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.EarphonesConnected, reason);
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.EarphoneBatteryPercent, reason);
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.EarphoneCharging, reason);
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.BatterySaverActive, reason);
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.LidClosed, reason);
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.SessionLocked, reason);
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.CaptureSessionCount, reason);
            builder.AddUnavailable(Core.Audio.AudioRuleFacts.QuietHoursActive, reason);
            return;
        }

        AddFact(builder, Core.Audio.AudioRuleFacts.EndpointCount,
            facts.EndpointCount is { } endpoints ? FactValue.FromNumber(endpoints) : null,
            "audio endpoints could not be read");
        AddFact(builder, Core.Audio.AudioRuleFacts.DefaultBluetooth,
            facts.DefaultPlaybackIsBluetooth is { } bluetooth ? FactValue.FromFlag(bluetooth) : null,
            "the default playback device could not be read");
        AddFact(builder, Core.Audio.AudioRuleFacts.EarphonesConnected,
            facts.EarphonesConnected is { } connected ? FactValue.FromFlag(connected) : null,
            "the Bluetooth earphone state could not be read");
        AddFact(builder, Core.Audio.AudioRuleFacts.EarphoneBatteryPercent,
            facts.EarphoneBatteryPercent is { } percent ? FactValue.FromNumber(percent) : null,
            "Windows does not expose earphone battery for this headset");
        AddFact(builder, Core.Audio.AudioRuleFacts.EarphoneCharging,
            facts.EarphoneCharging is { } charging ? FactValue.FromFlag(charging) : null,
            "Windows does not expose earphone charging state for this headset");
        AddFact(builder, Core.Audio.AudioRuleFacts.BatterySaverActive,
            facts.BatterySaverActive is { } saver ? FactValue.FromFlag(saver) : null,
            "the power watcher is unavailable");
        AddFact(builder, Core.Audio.AudioRuleFacts.LidClosed,
            facts.LidClosed is { } lid ? FactValue.FromFlag(lid) : null,
            "the power watcher is unavailable");
        AddFact(builder, Core.Audio.AudioRuleFacts.SessionLocked,
            facts.SessionLocked is { } locked ? FactValue.FromFlag(locked) : null,
            "the power watcher is unavailable");
        AddFact(builder, Core.Audio.AudioRuleFacts.CaptureSessionCount,
            facts.CaptureSessionCount is { } captures ? FactValue.FromNumber(captures) : null,
            "audio capture sessions could not be read");
        builder.Add(Core.Audio.AudioRuleFacts.QuietHoursActive, FactValue.FromFlag(facts.QuietHoursActive));
    }

    private static void AddFact(Builder builder, string fact, FactValue? value, string unavailableReason)
    {
        if (value is { } present)
        {
            builder.Add(fact, present);
        }
        else
        {
            builder.AddUnavailable(fact, unavailableReason);
        }
    }
}
