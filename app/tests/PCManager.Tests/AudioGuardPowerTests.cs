// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

internal sealed class FakePowerWatcher : IPowerWatcher
{
    public PowerSnapshot Snapshot { get; set; } = new(80, false, false, false, false);
    public bool IsRunning { get; private set; }
    public int StartCalls { get; private set; }
    public int StopCalls { get; private set; }
    public event Action<string>? Changed;

    public void Raise(string reason, PowerSnapshot? snapshot = null)
    {
        if (snapshot is not null)
        {
            Snapshot = snapshot;
        }

        Changed?.Invoke(reason);
    }

    public PowerSnapshot Read() => Snapshot;

    public void Start()
    {
        StartCalls++;
        IsRunning = true;
    }

    public void Stop()
    {
        StopCalls++;
        IsRunning = false;
    }

    public void Dispose() => Stop();
}

public sealed class AudioGuardPowerTests
{
    private static readonly DateTimeOffset T0 = new(2026, 12, 18, 14, 2, 0, TimeSpan.Zero);

    [Fact]
    public void Overnight_quiet_hours_anchor_to_the_day_the_range_starts()
    {
        var weekdays = new HashSet<DayOfWeek>
        {
            DayOfWeek.Monday, DayOfWeek.Tuesday, DayOfWeek.Wednesday, DayOfWeek.Thursday, DayOfWeek.Friday,
        };
        var quiet = new AudioQuietHours(true, new TimeOnly(22, 0), new TimeOnly(7, 0), weekdays);

        Assert.True(quiet.IsActive(new DateTimeOffset(2026, 12, 21, 23, 0, 0, TimeSpan.Zero))); // Monday
        Assert.True(quiet.IsActive(new DateTimeOffset(2026, 12, 22, 2, 0, 0, TimeSpan.Zero)));  // Tuesday from Monday
        Assert.True(quiet.IsActive(new DateTimeOffset(2026, 12, 19, 2, 0, 0, TimeSpan.Zero)));  // Saturday from Friday
        Assert.False(quiet.IsActive(new DateTimeOffset(2026, 12, 19, 23, 0, 0, TimeSpan.Zero))); // Saturday night
        Assert.False(quiet.IsActive(new DateTimeOffset(2026, 12, 20, 23, 0, 0, TimeSpan.Zero))); // Sunday night
        Assert.False(quiet.IsActive(new DateTimeOffset(2026, 12, 21, 6, 0, 0, TimeSpan.Zero)));  // Monday from Sunday
    }

    [Fact]
    public void Daytime_quiet_hours_respect_the_weekday_and_half_open_end()
    {
        var days = new HashSet<DayOfWeek> { DayOfWeek.Wednesday };
        var quiet = new AudioQuietHours(true, new TimeOnly(9, 0), new TimeOnly(17, 0), days);

        Assert.True(quiet.IsActive(new DateTimeOffset(2026, 12, 16, 12, 0, 0, TimeSpan.Zero)));
        Assert.False(quiet.IsActive(new DateTimeOffset(2026, 12, 16, 17, 0, 0, TimeSpan.Zero)));
        Assert.False(quiet.IsActive(new DateTimeOffset(2026, 12, 17, 12, 0, 0, TimeSpan.Zero)));
        Assert.False(AudioQuietHours.Disabled.IsActive(new DateTimeOffset(2026, 12, 16, 12, 0, 0, TimeSpan.Zero)));
    }

    [Fact]
    public void Audio_facts_keep_unavailable_reasons_instead_of_fake_zeroes()
    {
        var builder = new PCManager.Core.Rules.RuleFactSnapshot.Builder();
        PCManager.Core.Rules.RuleFactSnapshot.AddAudio(builder, null);
        var snapshot = builder.Build();

        Assert.False(snapshot.Facts.ContainsKey(AudioRuleFacts.EarphoneBatteryPercent));
        Assert.Contains(snapshot.Unavailable, entry =>
            entry.Contains(AudioRuleFacts.EarphoneBatteryPercent, StringComparison.Ordinal) &&
            entry.Contains("unavailable", StringComparison.Ordinal));

        var partial = new PCManager.Core.Rules.RuleFactSnapshot.Builder();
        PCManager.Core.Rules.RuleFactSnapshot.AddAudio(
            partial,
            new AudioFacts(2, false, true, null, null, false, false, false, 0, false));
        var partialSnapshot = partial.Build();

        Assert.True(partialSnapshot.Facts.ContainsKey(AudioRuleFacts.EndpointCount));
        Assert.False(partialSnapshot.Facts.ContainsKey(AudioRuleFacts.EarphoneBatteryPercent));
        Assert.Contains(partialSnapshot.Unavailable, entry =>
            entry.Contains("does not expose earphone battery", StringComparison.Ordinal));
    }

    [Fact]
    public void Battery_low_rule_uses_plus_five_percent_release_hysteresis()
    {
        string json = """
            {
              "schemaVersion": 1,
              "rules": [
                {
                  "id": "audio.earphones-low-battery",
                  "scope": "audio",
                  "severity": "warning",
                  "enabled": true,
                  "cooldownSeconds": 900,
                  "when": { "all": [ { "fact": "audio.battery.earphones.pct", "op": "<=", "value": 15, "hysteresis": 5 } ] },
                  "explain": "Earphone battery is at or below 15%."
                }
              ]
            }
            """;

        var engine = new PCManager.Core.Rules.RuleEngine(
            PCManager.Core.Rules.RuleFileLoader.Parse(json).Rules);

        static IReadOnlyDictionary<string, PCManager.Core.Rules.FactValue> Facts(int percent) =>
            new Dictionary<string, PCManager.Core.Rules.FactValue>(StringComparer.Ordinal)
            {
                [AudioRuleFacts.EarphoneBatteryPercent] = PCManager.Core.Rules.FactValue.FromNumber(percent),
            };

        Assert.Equal(PCManager.Core.Rules.RuleEvaluationStatus.Fired,
            Assert.Single(engine.Evaluate(Facts(14), T0)).Status);
        Assert.Equal(PCManager.Core.Rules.RuleEvaluationStatus.Cooldown,
            Assert.Single(engine.Evaluate(Facts(18), T0.AddSeconds(1))).Status);
        Assert.Equal(PCManager.Core.Rules.RuleEvaluationStatus.NotMatched,
            Assert.Single(engine.Evaluate(Facts(21), T0.AddSeconds(2))).Status);
    }
}
