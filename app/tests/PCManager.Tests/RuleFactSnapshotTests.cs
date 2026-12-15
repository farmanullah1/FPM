// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Core.Rules;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V9-05: a fact that could not be measured is reported as unavailable with a reason, never as
/// zero, and the aggregates mean what the shipped rules expect.
/// </summary>
public sealed class RuleFactSnapshotTests
{
    [Fact]
    public void Memory_facts_come_from_the_snapshot()
    {
        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddMemory(
            builder,
            new MemorySnapshot
            {
                TotalPhysicalBytes = 16UL * 1024 * 1024 * 1024,
                AvailableBytes = 4UL * 1024 * 1024 * 1024,
                LoadPercent = 75,
            });

        RuleFactSnapshot snapshot = builder.Build();

        Assert.Equal(FactValue.FromNumber(75), snapshot.Facts["ram.used.pct"]);
        Assert.Equal(FactValue.FromNumber(4), snapshot.Facts["ram.available.gb"]);
        Assert.Empty(snapshot.Unavailable);
    }

    [Fact]
    public void A_missing_memory_reading_is_unavailable_not_zero()
    {
        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddMemory(builder, null);

        RuleFactSnapshot snapshot = builder.Build();

        Assert.False(snapshot.Facts.ContainsKey("ram.used.pct"));
        Assert.Equal(2, snapshot.Unavailable.Count);
        Assert.All(snapshot.Unavailable, entry => Assert.Contains("unavailable", entry, StringComparison.Ordinal));
    }

    [Fact]
    public void The_system_drive_fact_is_a_percentage()
    {
        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddSystemDrive(builder, freeBytes: 50, totalBytes: 200);

        Assert.Equal(FactValue.FromNumber(25), builder.Build().Facts["disk.system.free.pct"]);
    }

    [Fact]
    public void A_drive_with_no_size_is_unavailable()
    {
        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddSystemDrive(builder, freeBytes: 0, totalBytes: 0);

        Assert.Single(builder.Build().Unavailable);
    }

    [Fact]
    public void A_machine_without_a_battery_says_so()
    {
        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddBattery(builder, hasBattery: false, percent: null, charging: false);

        RuleFactSnapshot snapshot = builder.Build();

        Assert.False(snapshot.Facts.ContainsKey("battery.pct"));
        Assert.Equal(2, snapshot.Unavailable.Count);
    }

    [Fact]
    public void Battery_facts_carry_the_charge_and_the_charging_flag()
    {
        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddBattery(builder, hasBattery: true, percent: 15, charging: true);

        RuleFactSnapshot snapshot = builder.Build();

        Assert.Equal(FactValue.FromNumber(15), snapshot.Facts["battery.pct"]);
        Assert.Equal(FactValue.FromFlag(true), snapshot.Facts["battery.charging"]);
    }

    [Fact]
    public void The_process_facts_are_aggregates()
    {
        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddProcesses(builder, anyInTempOrAppData: true, anyUnsigned: true);

        RuleFactSnapshot snapshot = builder.Build();

        Assert.Equal(FactValue.FromFlag(true), snapshot.Facts["proc.path.in_temp_or_appdata"]);
        Assert.Equal(FactValue.FromFlag(false), snapshot.Facts["proc.signature.valid"]);
    }

    [Fact]
    public void A_clean_process_list_reports_a_valid_signature()
    {
        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddProcesses(builder, anyInTempOrAppData: false, anyUnsigned: false);

        RuleFactSnapshot snapshot = builder.Build();

        Assert.Equal(FactValue.FromFlag(false), snapshot.Facts["proc.path.in_temp_or_appdata"]);
        Assert.Equal(FactValue.FromFlag(true), snapshot.Facts["proc.signature.valid"]);
    }
}
