// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Audio;
using PCManager.Core.Models;
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

public sealed class AudioGuardCoreTests
{
    private static readonly DateTimeOffset FixedNow =
        new(2026, 12, 18, 14, 2, 0, TimeSpan.Zero);

    private const string Speaker = "speaker-endpoint";

    private sealed class Harness : IDisposable
    {
        public Harness(bool meetingGuard = false)
        {
            Temp = new TempJournal();
            Endpoints = new FakeEndpointController();
            Endpoints.SetEndpoint(Speaker, muted: false, volumePercent: 70f);
            Sessions = new FakeSessionController();
            Watcher = new FakeDeviceWatcher { DefaultPlaybackEndpointId = Speaker };
            Guardian = new FakeGuardianProbe();
            Clock = new FakeClock(FixedNow);
            Controller = new AudioGuardController(
                Temp.Path,
                Endpoints,
                Sessions,
                Watcher,
                Guardian,
                logger: new TestLogger(),
                clock: Clock.Read,
                meetingGuardEnabled: meetingGuard);
        }

        public TempJournal Temp { get; }
        public FakeEndpointController Endpoints { get; }
        public FakeSessionController Sessions { get; }
        public FakeDeviceWatcher Watcher { get; }
        public FakeGuardianProbe Guardian { get; }
        public FakeClock Clock { get; }
        public AudioGuardController Controller { get; }

        public List<AudioGuardState> States { get; } = new();
        public List<string> Events { get; } = new();
        public List<string> Warnings { get; } = new();

        public void RecordEvents()
        {
            Controller.StateChanged += States.Add;
            Controller.EventRaised += Events.Add;
            Controller.WarningRaised += Warnings.Add;
        }

        public void Dispose()
        {
            Controller.Dispose();
            Temp.Dispose();
        }
    }

    [Fact]
    public void Audio_guard_is_off_by_default_and_starting_disabled_touches_no_backend()
    {
        Assert.False(new AppSettings().AudioGuardEnabled);

        using var harness = new Harness();
        harness.RecordEvents();

        harness.Controller.StartFromSettings(enabled: false);

        Assert.Equal(AudioGuardState.Off, harness.Controller.State);
        Assert.Equal(0, harness.Endpoints.TotalCalls);
        Assert.Equal(0, harness.Sessions.TotalCalls);
        Assert.Equal(0, harness.Watcher.StartCalls);
        Assert.Equal(0, harness.Watcher.DefaultPlaybackCalls);
        Assert.Equal(0, harness.Guardian.Calls);
        Assert.Empty(harness.States);
        Assert.Empty(harness.Events);
        Assert.Empty(harness.Warnings);
    }

    [Fact]
    public void Enable_watching_disable_off_is_the_lifecycle()
    {
        using var harness = new Harness();
        harness.RecordEvents();

        harness.Controller.Enable();
        Assert.Equal(AudioGuardState.Watching, harness.Controller.State);
        Assert.Equal(1, harness.Watcher.StartCalls);
        Assert.Equal(1, harness.Sessions.StartCalls);
        Assert.Equal(new[] { AudioGuardState.Watching }, harness.States);

        harness.Controller.Disable();
        Assert.Equal(AudioGuardState.Off, harness.Controller.State);
        Assert.Equal(1, harness.Watcher.StopCalls);
        Assert.Equal(1, harness.Sessions.StopCalls);
        Assert.Equal(new[] { AudioGuardState.Watching, AudioGuardState.Off }, harness.States);
    }

    [Fact]
    public void Disconnect_mutes_the_speaker_with_a_journal_entry_and_reconnect_restores_it()
    {
        using var harness = new Harness();
        harness.RecordEvents();
        harness.Controller.Enable();

        harness.Watcher.RaiseDisconnected("Earphones disconnected");

        Assert.Equal(AudioGuardState.MutedByFpm, harness.Controller.State);
        Assert.True(harness.Endpoints.Peek(Speaker).IsMuted);
        AudioGuardJournalEntry entry = Assert.Single(harness.Controller.ActiveEntries);
        Assert.Equal(Speaker, entry.EndpointId);
        Assert.False(entry.WasMuted);
        Assert.Equal(70f, entry.PreviousVolumePercent);
        Assert.Equal("Earphones disconnected", entry.Reason);
        Assert.Equal(FixedNow, entry.RecordedAt);
        Assert.False(entry.IsSession);
        Assert.True(File.Exists(harness.Temp.Path));
        Assert.Contains("\"schemaVersion\": 1", File.ReadAllText(harness.Temp.Path), StringComparison.Ordinal);

        harness.Watcher.RaiseReconnected("Earphones reconnected");

        Assert.Equal(AudioGuardState.Watching, harness.Controller.State);
        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Equal(70f, harness.Endpoints.Peek(Speaker).VolumePercent);
        Assert.Empty(harness.Controller.ActiveEntries);
        Assert.Empty(new AudioGuardJournal(harness.Temp.Path).Entries);
        Assert.Contains(harness.Events, message => message.Contains("Restored", StringComparison.Ordinal));
    }

    [Fact]
    public void Mute_event_uses_the_friendly_device_name_not_the_raw_id()
    {
        using var harness = new Harness();
        harness.Watcher.Endpoints.Add(
            new AudioEndpoint(Speaker, "Speakers (Test Audio)", true, false, true, false));
        harness.RecordEvents();
        harness.Controller.Enable();

        harness.Watcher.RaiseDisconnected("Earphones disconnected");

        Assert.Contains(harness.Events, message => message == "Muted Speakers (Test Audio): Earphones disconnected");
        Assert.DoesNotContain(harness.Events, message => message.Contains(Speaker, StringComparison.Ordinal));
    }

    [Fact]
    public void Disconnect_skips_a_missing_default_endpoint_or_already_muted_or_silent_endpoint()
    {
        using var harness = new Harness();
        harness.Controller.Enable();
        harness.Watcher.DefaultPlaybackEndpointId = null;
        harness.Watcher.RaiseDisconnected();
        Assert.Equal(AudioGuardState.Watching, harness.Controller.State);
        Assert.Empty(harness.Endpoints.MuteCalls);

        harness.Watcher.DefaultPlaybackEndpointId = Speaker;
        harness.Endpoints.SetEndpoint(Speaker, muted: true, volumePercent: 70f);
        harness.Watcher.RaiseDisconnected();
        Assert.Empty(harness.Endpoints.MuteCalls);

        harness.Endpoints.SetEndpoint(Speaker, muted: false, volumePercent: 0f);
        harness.Watcher.RaiseDisconnected();
        Assert.Empty(harness.Endpoints.MuteCalls);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Restore_does_nothing_when_the_user_changed_the_endpoint_meanwhile()
    {
        using var harness = new Harness();
        harness.RecordEvents();
        harness.Controller.Enable();
        harness.Watcher.RaiseDisconnected();
        Assert.True(harness.Endpoints.Peek(Speaker).IsMuted);

        // The user turns sound back on by hand before the earphones return.
        harness.Endpoints.SetEndpoint(Speaker, muted: false, volumePercent: 70f);
        harness.Watcher.RaiseReconnected();

        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Equal(70f, harness.Endpoints.Peek(Speaker).VolumePercent);
        Assert.Empty(harness.Endpoints.RestoreCalls);
        Assert.Empty(harness.Controller.ActiveEntries);
        Assert.Empty(new AudioGuardJournal(harness.Temp.Path).Entries);
        Assert.Contains(harness.Events, message =>
            message.Contains("user changed it meanwhile", StringComparison.Ordinal));
    }

    [Fact]
    public void Restore_does_nothing_when_the_user_changed_the_volume_meanwhile()
    {
        using var harness = new Harness();
        harness.Controller.Enable();
        harness.Watcher.RaiseDisconnected();
        harness.Endpoints.SetEndpoint(Speaker, muted: true, volumePercent: 40f);

        harness.Watcher.RaiseReconnected();

        Assert.Equal(40f, harness.Endpoints.Peek(Speaker).VolumePercent);
        Assert.True(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Empty(harness.Endpoints.RestoreCalls);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void A_failed_mute_is_rolled_back_and_a_failed_restore_keeps_the_journal_entry()
    {
        using var harness = new Harness();
        harness.Controller.Enable();
        harness.Endpoints.FailMute.Add(Speaker);
        harness.Watcher.RaiseDisconnected();
        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Empty(harness.Controller.ActiveEntries);
        Assert.Empty(new AudioGuardJournal(harness.Temp.Path).Entries);

        harness.Endpoints.FailMute.Clear();
        harness.Endpoints.FailRestore.Add(Speaker);
        harness.Watcher.RaiseDisconnected();
        Assert.Single(harness.Controller.ActiveEntries);
        harness.Watcher.RaiseReconnected();
        Assert.Single(harness.Controller.ActiveEntries);
        Assert.Single(new AudioGuardJournal(harness.Temp.Path).Entries);
        Assert.Equal(AudioGuardState.MutedByFpm, harness.Controller.State);
    }

    [Fact]
    public void Pause_ignores_disconnects_and_resume_keeps_the_active_muted_state()
    {
        using var harness = new Harness();
        harness.Controller.Enable();
        harness.Watcher.RaiseDisconnected();
        harness.Controller.Pause();
        Assert.Equal(AudioGuardState.Paused, harness.Controller.State);

        int muteCalls = harness.Endpoints.MuteCalls.Count;
        harness.Watcher.DefaultPlaybackEndpointId = "second-speaker";
        harness.Endpoints.SetEndpoint("second-speaker", muted: false, volumePercent: 50f);
        harness.Watcher.RaiseDisconnected();
        Assert.Equal(muteCalls, harness.Endpoints.MuteCalls.Count);

        harness.Controller.Resume();
        Assert.Equal(AudioGuardState.MutedByFpm, harness.Controller.State);
    }

    [Fact]
    public void Disable_and_dispose_restore_owned_mutes()
    {
        using var harness = new Harness();
        harness.Controller.Enable();
        harness.Watcher.RaiseDisconnected();
        harness.Controller.Disable();
        Assert.Equal(AudioGuardState.Off, harness.Controller.State);
        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Empty(harness.Controller.ActiveEntries);

        harness.Controller.Enable();
        harness.Watcher.RaiseDisconnected();
        harness.Controller.Dispose();
        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Empty(new AudioGuardJournal(harness.Temp.Path).Entries);
        Assert.Equal(1, harness.Watcher.DisposeCalls);
        Assert.Equal(1, harness.Sessions.DisposeCalls);
    }

    [Fact]
    public void A_journal_from_an_earlier_crash_is_restored_on_next_start_even_when_disabled()
    {
        using var harness = new Harness();
        WriteCrashJournal(harness.Temp.Path, Speaker, previousVolume: 65f);
        harness.Endpoints.SetEndpoint(Speaker, muted: true, volumePercent: 65f);

        harness.Controller.StartFromSettings(enabled: false);

        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Equal(65f, harness.Endpoints.Peek(Speaker).VolumePercent);
        Assert.Equal(AudioGuardState.Off, harness.Controller.State);
        Assert.Empty(new AudioGuardJournal(harness.Temp.Path).Entries);
        Assert.Equal(0, harness.Watcher.StartCalls);
        Assert.Equal(1, harness.Sessions.StartCalls);
        Assert.Equal(1, harness.Sessions.StopCalls);
    }

    [Fact]
    public void A_journal_from_an_earlier_crash_is_restored_when_enabled()
    {
        using var harness = new Harness();
        WriteCrashJournal(harness.Temp.Path, Speaker, previousVolume: 65f);
        harness.Endpoints.SetEndpoint(Speaker, muted: true, volumePercent: 65f);
        harness.RecordEvents();

        harness.Controller.Enable();

        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Equal(65f, harness.Endpoints.Peek(Speaker).VolumePercent);
        Assert.Equal(AudioGuardState.Watching, harness.Controller.State);
        Assert.Empty(harness.Controller.ActiveEntries);
        Assert.Empty(new AudioGuardJournal(harness.Temp.Path).Entries);
        Assert.Equal(new[] { AudioGuardState.Watching }, harness.States);
    }

    [Fact]
    public void Newer_or_malformed_journal_blocks_muting_and_is_left_untouched()
    {
        using var harness = new Harness();
        const string newer = "{\"schemaVersion\":99,\"entries\":[]}";
        Directory.CreateDirectory(Path.GetDirectoryName(harness.Temp.Path)!);
        File.WriteAllText(harness.Temp.Path, newer);
        harness.Controller.Enable();

        harness.Watcher.RaiseDisconnected();

        Assert.False(harness.Endpoints.Peek(Speaker).IsMuted);
        Assert.Equal(AudioGuardState.Watching, harness.Controller.State);
        Assert.True(harness.Controller.IsJournalBlocked);
        Assert.Equal(newer, File.ReadAllText(harness.Temp.Path));
    }

    [Fact]
    public void Coexistence_warns_once_and_never_double_acts()
    {
        using var harness = new Harness();
        harness.Guardian.Running = true;
        harness.RecordEvents();

        harness.Controller.Enable();

        Assert.Equal(AudioGuardState.Paused, harness.Controller.State);
        Assert.Equal(new[] { "Another audio guard is running" }, harness.Warnings);

        Assert.False(harness.Controller.MuteSpeaker("rule", Speaker));
        Assert.False(harness.Controller.MuteSpeaker("rule", Speaker));
        Assert.Empty(harness.Endpoints.MuteCalls);
        Assert.Single(harness.Warnings);

        harness.Controller.Resume();
        Assert.Equal(AudioGuardState.Paused, harness.Controller.State);
        Assert.Single(harness.Warnings);

        harness.Guardian.Running = false;
        harness.Controller.Resume();
        Assert.Equal(AudioGuardState.Watching, harness.Controller.State);
        Assert.True(harness.Controller.MuteSpeaker("rule", Speaker));
        Assert.True(harness.Endpoints.Peek(Speaker).IsMuted);
    }

    [Fact]
    public void Guardian_starting_later_pauses_fpm_on_the_next_action()
    {
        using var harness = new Harness();
        harness.RecordEvents();
        harness.Controller.Enable();
        harness.Guardian.Running = true;

        Assert.False(harness.Controller.MuteSpeaker("rule", Speaker));

        Assert.Equal(AudioGuardState.Paused, harness.Controller.State);
        Assert.Single(harness.Warnings);
        Assert.Empty(harness.Endpoints.MuteCalls);
    }

    private static void WriteCrashJournal(string path, string endpointId, float previousVolume)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(path)!);
        var entry = new AudioGuardJournalEntry(
            "crash-entry",
            endpointId,
            WasMuted: false,
            PreviousVolumePercent: previousVolume,
            Reason: "Earphones disconnected before crash",
            RecordedAt: FixedNow);
        File.WriteAllText(
            path,
            JsonSerializer.Serialize(
                new { schemaVersion = 1, entries = new[] { entry } },
                new JsonSerializerOptions { WriteIndented = true }));
    }
}
