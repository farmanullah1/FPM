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
}
