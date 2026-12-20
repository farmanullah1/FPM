// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Core.Rules;
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

internal sealed class FakeMediaKeySender : IMediaKeySender
{
    public int Calls { get; private set; }

    public void SendPlayPause() => Calls++;
}

internal sealed class FakeEarphoneBatteryReader : IEarphoneBatteryReader
{
    public AudioBatteryReading Reading { get; set; } = AudioBatteryReading.Unavailable(BatteryReader.NotReportedReason);

    public AudioBatteryReading Read() => Reading;
}

public sealed class AudioGuardRuleTests
{
    private const string Speaker = "speaker-endpoint";
    private static readonly DateTimeOffset T0 = new(2026, 12, 18, 14, 2, 0, TimeSpan.Zero);

    private sealed class Harness : IDisposable
    {
        public Harness(string rulesJson, AudioRuleOptions? options = null, PowerSnapshot? power = null)
        {
            Temp = new TempJournal();
            Endpoints = new FakeEndpointController();
            Endpoints.SetEndpoint(Speaker, muted: false, volumePercent: 70f);
            Sessions = new FakeSessionController();
            Watcher = new FakeDeviceWatcher
            {
                DefaultPlaybackEndpointId = Speaker,
                Connected = true,
            };
            Guardian = new FakeGuardianProbe();
            Clock = new FakeClock(T0);
            Power = new FakePowerWatcher { Snapshot = power ?? new PowerSnapshot(80, false, false, false, false) };
            Battery = new FakeEarphoneBatteryReader();
            Controller = new AudioGuardController(
                Temp.Path, Endpoints, Sessions, Watcher, Guardian, clock: Clock.Read);
            Facts = new AudioGuardFactSource(
                Watcher, Sessions, Battery, Power, AudioQuietHours.Disabled, Clock.Read);
            Engine = new RuleEngine(RuleFileLoader.Parse(rulesJson).Rules);
            Media = new FakeMediaKeySender();
            Notifications = new List<string>();
            Options = options ?? new AudioRuleOptions();
            Coordinator = new AudioRuleCoordinator(
                Engine, Controller, Power, Watcher, Endpoints, Facts, Options,
                Media, Notifications.Add, Clock.Read);
        }

        public TempJournal Temp { get; }
        public FakeEndpointController Endpoints { get; }
        public FakeSessionController Sessions { get; }
        public FakeDeviceWatcher Watcher { get; }
        public FakeGuardianProbe Guardian { get; }
        public FakeClock Clock { get; }
        public FakePowerWatcher Power { get; }
        public FakeEarphoneBatteryReader Battery { get; }
        public AudioGuardController Controller { get; }
        public AudioGuardFactSource Facts { get; }
        public RuleEngine Engine { get; }
        public FakeMediaKeySender Media { get; }
        public List<string> Notifications { get; }
        public AudioRuleOptions Options { get; }
        public AudioRuleCoordinator Coordinator { get; }

        public void Dispose()
        {
            Coordinator.Dispose();
            Controller.Dispose();
            Temp.Dispose();
        }
    }

    private const string SpeakerRules = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "audio.battery-saver",
              "scope": "audio",
              "severity": "info",
              "enabled": true,
              "when": { "all": [ { "fact": "audio.pcsaver.active", "op": "==", "value": true } ] },
              "explain": "The PC battery saver is active.",
              "actsAutomatically": true,
              "audioAction": "mute-speaker"
            },
            {
              "id": "audio.saver-ended",
              "scope": "audio",
              "severity": "info",
              "enabled": true,
              "when": { "all": [ { "fact": "audio.pcsaver.active", "op": "==", "value": false } ] },
              "explain": "The PC battery saver ended.",
              "actsAutomatically": true,
              "audioAction": "unmute-speaker"
            }
          ]
        }
        """;

    private const string CapRules = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "audio.cap",
              "scope": "audio",
              "severity": "info",
              "enabled": true,
              "when": { "all": [ { "fact": "audio.pcsaver.active", "op": "==", "value": true } ] },
              "explain": "The PC battery saver is active.",
              "actsAutomatically": true,
              "audioAction": "cap-speaker"
            }
          ]
        }
        """;

    [Fact]
    public void Power_event_mutes_by_rule_and_restores_when_the_condition_ends()
    {
        using var harness = new Harness(SpeakerRules, power: new PowerSnapshot(80, false, true, false, false));
        harness.Controller.Enable();
        harness.Coordinator.Attach();

        harness.Coordinator.EvaluateNow();

        Assert.True(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Equal(AudioGuardState.MutedByFpm, harness.Controller.State);
        Assert.Single(harness.Controller.ActiveEntries);

        harness.Power.Raise("battery saver", new PowerSnapshot(80, false, false, false, false));

        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Equal(70f, harness.Endpoints.Peek(Speaker).VolumePercent);
        Assert.Equal(AudioGuardState.Watching, harness.Controller.State);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Coordinator_does_nothing_while_the_feature_is_off()
    {
        using var harness = new Harness(SpeakerRules, power: new PowerSnapshot(80, false, true, false, false));
        harness.Coordinator.Attach();

        Assert.Empty(harness.Coordinator.EvaluateNow());
        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Equal(0, harness.Endpoints.TotalCalls);
    }

    [Fact]
    public void A_disabled_rule_is_reported_disabled_and_test_now_never_acts()
    {
        string disabled = SpeakerRules.Replace(
            "\"enabled\": true,", "\"enabled\": false,", StringComparison.Ordinal);
        using var harness = new Harness(disabled, power: new PowerSnapshot(80, false, true, false, false));
        harness.Controller.Enable();
        harness.Coordinator.Attach();

        IReadOnlyList<RuleOutcome> outcomes = harness.Coordinator.EvaluateNow();
        Assert.All(outcomes, outcome => Assert.Equal(RuleEvaluationStatus.Disabled, outcome.Status));

        RuleOutcome? test = harness.Coordinator.TestNow("audio.battery-saver");
        Assert.NotNull(test);
        Assert.Equal(RuleEvaluationStatus.Fired, test!.Status);
        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Null(harness.Coordinator.TestNow("missing.rule"));
    }

    [Fact]
    public void Cap_rule_lowers_volume_with_a_journal_entry_and_restores_only_if_unchanged()
    {
        using var harness = new Harness(
            CapRules,
            new AudioRuleOptions(SafeVolumeCapPercent: 30f),
            new PowerSnapshot(80, false, true, false, false));
        harness.Controller.Enable();
        harness.Coordinator.Attach();

        harness.Coordinator.EvaluateNow();

        Assert.Equal(30f, harness.Endpoints.Peek(Speaker).VolumePercent, 1);
        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        AudioGuardJournalEntry entry = Assert.Single(harness.Controller.ActiveEntries);
        Assert.Equal(70f, entry.PreviousVolumePercent);
        Assert.Equal(30f, entry.TargetVolumePercent);

        harness.Endpoints.SetVolume(Speaker, 55f); // The user changed the volume meanwhile.
        harness.Controller.Restore();

        Assert.Equal(55f, harness.Endpoints.Peek(Speaker).VolumePercent);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Cap_restore_returns_the_original_volume_when_still_owned()
    {
        using var harness = new Harness(
            CapRules,
            new AudioRuleOptions(SafeVolumeCapPercent: 30f),
            new PowerSnapshot(80, false, true, false, false));
        harness.Controller.Enable();
        harness.Coordinator.Attach();
        harness.Coordinator.EvaluateNow();

        harness.Controller.Restore();

        Assert.Equal(70f, harness.Endpoints.Peek(Speaker).VolumePercent);
        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Per_app_mode_mutes_the_configured_app_not_the_speaker()
    {
        using var harness = new Harness(
            SpeakerRules,
            new AudioRuleOptions(
                Mode: AudioGuardMode.PerApp,
                PerAppProcessNames: new HashSet<string>(StringComparer.OrdinalIgnoreCase) { "meeting.exe" }),
            new PowerSnapshot(80, false, true, false, false));
        harness.Sessions.AddSession(new AudioSession("s1", 42, "meeting.exe", Speaker, false, 80f, false));
        harness.Controller.Enable();
        harness.Coordinator.Attach();

        harness.Coordinator.EvaluateNow();

        Assert.True(harness.Sessions.Find("s1")!.IsMuted);
        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
    }

    [Fact]
    public void Pause_media_key_is_sent_only_when_opted_in()
    {
        using var enabled = new Harness(
            SpeakerRules,
            new AudioRuleOptions(PauseMediaOnDisconnect: true),
            new PowerSnapshot(80, false, false, false, false));
        enabled.Watcher.Connected = true;
        enabled.Controller.Enable();
        enabled.Coordinator.Attach();
        enabled.Watcher.Connected = false;
        enabled.Watcher.RaiseDisconnected();

        Assert.Equal(1, enabled.Media.Calls);

        using var disabled = new Harness(SpeakerRules);
        disabled.Watcher.Connected = true;
        disabled.Controller.Enable();
        disabled.Coordinator.Attach();
        disabled.Watcher.Connected = false;
        disabled.Watcher.RaiseDisconnected();

        Assert.Equal(0, disabled.Media.Calls);
    }

    [Fact]
    public void Per_device_volume_memory_remembers_and_reapplies_user_volume()
    {
        using var harness = new Harness(
            SpeakerRules,
            new AudioRuleOptions(RememberVolumePerDevice: true));
        harness.Controller.Enable();
        harness.Controller.Pause(); // Keep the automatic watcher mute out of this memory test.
        harness.Coordinator.Attach();

        harness.Watcher.Connected = false;
        harness.Watcher.RaiseDisconnected();
        Assert.Equal(70f, harness.Coordinator.VolumeMemory[Speaker]);

        harness.Endpoints.SetVolume(Speaker, 25f);
        harness.Watcher.Connected = true;
        harness.Watcher.RaiseReconnected();

        Assert.Equal(70f, harness.Endpoints.Peek(Speaker).VolumePercent);
    }

    [Fact]
    public void Low_battery_notification_fires_once_and_respects_the_cooldown()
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
                  "explain": "Earphone battery is at or below 15%.",
                  "actsAutomatically": true,
                  "audioAction": "notify"
                }
              ]
            }
            """;
        using var harness = new Harness(json);
        harness.Battery.Reading = new AudioBatteryReading(true, 12, null, null, null, false, "Buds", null);
        harness.Controller.Enable();
        harness.Coordinator.Attach();

        harness.Coordinator.EvaluateNow();
        harness.Coordinator.EvaluateNow();

        Assert.Single(harness.Notifications);
        Assert.Equal("Earphone battery is at or below 15%.", harness.Notifications[0]);
    }
}
