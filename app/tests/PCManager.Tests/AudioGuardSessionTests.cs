// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

public sealed class AudioGuardSessionTests
{
    private const string Speaker = "speaker-endpoint";

    private static AudioGuardController Create(
        TempJournal temp,
        FakeSessionController sessions,
        FakeEndpointController endpoints,
        FakeDeviceWatcher watcher,
        FakeGuardianProbe guardian,
        bool meetingGuard = false) =>
        new(
            temp.Path,
            endpoints,
            sessions,
            watcher,
            guardian,
            logger: new TestLogger(),
            clock: () => new DateTimeOffset(2026, 12, 18, 14, 2, 0, TimeSpan.Zero),
            meetingGuardEnabled: meetingGuard);

    private static AudioSession Session(
        string id,
        string processName,
        bool muted = false,
        float volume = 80f,
        bool capture = false) =>
        new(id, 4242, processName, Speaker, muted, volume, capture);

    [Fact]
    public void Per_app_mute_journals_the_session_and_reconnect_restores_it()
    {
        using var temp = new TempJournal();
        var sessions = new FakeSessionController();
        sessions.AddSession(Session("session-1", "Spotify", volume: 55f));
        var endpoints = new FakeEndpointController();
        var watcher = new FakeDeviceWatcher { DefaultPlaybackEndpointId = Speaker };
        var controller = Create(temp, sessions, endpoints, watcher, new FakeGuardianProbe());
        var events = new List<string>();
        controller.EventRaised += events.Add;
        controller.Enable();

        Assert.True(controller.MuteApp("Spotify", "Rule fired"));

        Assert.Equal(AudioGuardState.MutedByFpm, controller.State);
        Assert.True(sessions.Find("session-1")!.IsMuted);
        AudioGuardJournalEntry entry = Assert.Single(controller.ActiveEntries);
        Assert.True(entry.IsSession);
        Assert.Equal("session-1", entry.EndpointId);
        Assert.False(entry.WasMuted);
        Assert.Equal(55f, entry.PreviousVolumePercent);
        Assert.Equal("Rule fired", entry.Reason);

        watcher.RaiseReconnected();

        Assert.False(sessions.Find("session-1")!.IsMuted);
        Assert.Equal(55f, sessions.Find("session-1")!.VolumePercent);
        Assert.Empty(controller.ActiveEntries);
        Assert.Empty(new AudioGuardJournal(temp.Path).Entries);
        Assert.Equal(AudioGuardState.Watching, controller.State);
        Assert.Contains(events, message => message.Contains("Restored session", StringComparison.Ordinal));
        controller.Dispose();
    }

    [Fact]
    public void Meeting_guard_skips_only_the_app_with_an_active_capture_session()
    {
        using var temp = new TempJournal();
        var sessions = new FakeSessionController();
        sessions.AddSession(Session("call-1", "Zoom", capture: true));
        sessions.AddSession(Session("music-1", "Spotify", capture: false));
        var controller = Create(
            temp,
            sessions,
            new FakeEndpointController(),
            new FakeDeviceWatcher { DefaultPlaybackEndpointId = Speaker },
            new FakeGuardianProbe(),
            meetingGuard: true);
        var events = new List<string>();
        controller.EventRaised += events.Add;
        controller.Enable();

        Assert.False(controller.MuteApp("Zoom", "Rule fired"));
        Assert.False(sessions.Find("call-1")!.IsMuted);
        Assert.Empty(controller.ActiveEntries);
        Assert.Contains(events, message => message.Contains("meeting guard", StringComparison.Ordinal));

        Assert.True(controller.MuteApp("Spotify", "Rule fired"));
        Assert.True(sessions.Find("music-1")!.IsMuted);
        Assert.False(sessions.Find("call-1")!.IsMuted);
        controller.Dispose();
    }

    [Fact]
    public void Meeting_guard_off_allows_muting_an_app_with_a_capture_session()
    {
        using var temp = new TempJournal();
        var sessions = new FakeSessionController();
        sessions.AddSession(Session("call-1", "Zoom", capture: true));
        var controller = Create(
            temp,
            sessions,
            new FakeEndpointController(),
            new FakeDeviceWatcher { DefaultPlaybackEndpointId = Speaker },
            new FakeGuardianProbe(),
            meetingGuard: false);
        controller.Enable();

        Assert.True(controller.MuteApp("Zoom", "Rule fired"));
        Assert.True(sessions.Find("call-1")!.IsMuted);
        controller.Dispose();
    }

    [Fact]
    public void Per_app_restore_does_nothing_when_the_user_changed_the_session_meanwhile()
    {
        using var temp = new TempJournal();
        var sessions = new FakeSessionController();
        sessions.AddSession(Session("session-1", "Spotify", volume: 55f));
        var controller = Create(
            temp,
            sessions,
            new FakeEndpointController(),
            new FakeDeviceWatcher { DefaultPlaybackEndpointId = Speaker },
            new FakeGuardianProbe());
        var events = new List<string>();
        controller.EventRaised += events.Add;
        controller.Enable();
        controller.MuteApp("Spotify", "Rule fired");
        sessions.SetSession("session-1", muted: true, volumePercent: 30f);

        controller.Restore();

        Assert.True(sessions.Find("session-1")!.IsMuted);
        Assert.Equal(30f, sessions.Find("session-1")!.VolumePercent);
        Assert.Empty(sessions.RestoreCalls);
        Assert.Empty(controller.ActiveEntries);
        Assert.Contains(events, message =>
            message.Contains("user changed it meanwhile", StringComparison.Ordinal));
        controller.Dispose();
    }

    [Fact]
    public void Per_app_restore_drops_the_entry_when_the_session_ended()
    {
        using var temp = new TempJournal();
        var sessions = new FakeSessionController();
        sessions.AddSession(Session("session-1", "Spotify"));
        var controller = Create(
            temp,
            sessions,
            new FakeEndpointController(),
            new FakeDeviceWatcher { DefaultPlaybackEndpointId = Speaker },
            new FakeGuardianProbe());
        controller.Enable();
        controller.MuteApp("Spotify", "Rule fired");
        sessions.RemoveSession("session-1");

        controller.Restore();

        Assert.Empty(controller.ActiveEntries);
        Assert.Empty(new AudioGuardJournal(temp.Path).Entries);
        Assert.Empty(sessions.RestoreCalls);
        controller.Dispose();
    }

    [Fact]
    public void Session_recovery_from_the_journal_starts_and_stops_the_session_controller()
    {
        using var temp = new TempJournal();
        var sessions = new FakeSessionController();
        sessions.AddSession(Session("session-1", "Spotify", volume: 45f));
        var journal = new AudioGuardJournal(temp.Path);
        Assert.True(journal.TryAdd(new AudioGuardJournalEntry(
            "entry-1",
            "session-1",
            WasMuted: false,
            PreviousVolumePercent: 45f,
            Reason: "Crash while muted",
            RecordedAt: new DateTimeOffset(2026, 12, 18, 14, 2, 0, TimeSpan.Zero),
            IsSession: true)));
        sessions.SetSession("session-1", muted: true, volumePercent: 45f);
        var controller = Create(
            temp,
            sessions,
            new FakeEndpointController(),
            new FakeDeviceWatcher { DefaultPlaybackEndpointId = Speaker },
            new FakeGuardianProbe());

        controller.StartFromSettings(enabled: false);

        Assert.False(sessions.Find("session-1")!.IsMuted);
        Assert.Equal(45f, sessions.Find("session-1")!.VolumePercent);
        Assert.Empty(journal.Entries);
        Assert.Equal(1, sessions.StartCalls);
        Assert.Equal(1, sessions.StopCalls);
        Assert.Equal(AudioGuardState.Off, controller.State);
        controller.Dispose();
    }

    [Theory]
    [InlineData("Audio Guardian", true)]
    [InlineData("audio-guardian.exe", true)]
    [InlineData("audio_guardian", true)]
    [InlineData("AUDIOGUARDIAN.EXE", true)]
    [InlineData("FPM", false)]
    [InlineData("", false)]
    public void Guardian_process_name_is_recognised_without_touching_it(string name, bool expected)
    {
        Assert.Equal(expected, AudioGuardianProbe.IsGuardianName(name));
    }

    [Fact]
    public void A_journal_entry_for_an_unavailable_endpoint_is_kept_and_retried_on_reconnect()
    {
        using var temp = new TempJournal();
        const string bluetooth = "bluetooth-endpoint";
        var journal = new AudioGuardJournal(temp.Path);
        Assert.True(journal.TryAdd(new AudioGuardJournalEntry(
            "pending-1",
            bluetooth,
            WasMuted: false,
            PreviousVolumePercent: 60f,
            Reason: "Earphones disconnected before crash",
            RecordedAt: new DateTimeOffset(2026, 12, 18, 14, 2, 0, TimeSpan.Zero))));
        var endpoints = new FakeEndpointController();
        var watcher = new FakeDeviceWatcher { DefaultPlaybackEndpointId = bluetooth };
        var controller = Create(
            temp,
            new FakeSessionController(),
            endpoints,
            watcher,
            new FakeGuardianProbe());

        controller.Enable();
        Assert.Empty(controller.ActiveEntries);
        Assert.Single(new AudioGuardJournal(temp.Path).Entries);

        endpoints.SetEndpoint(bluetooth, muted: true, volumePercent: 60f);
        watcher.RaiseReconnected();

        Assert.False(endpoints.Peek(bluetooth).IsMuted);
        Assert.Equal(60f, endpoints.Peek(bluetooth).VolumePercent);
        Assert.Empty(controller.ActiveEntries);
        Assert.Empty(new AudioGuardJournal(temp.Path).Entries);
        controller.Dispose();
    }

    [Fact]
    public void Meeting_guard_property_can_be_toggled_live()
    {
        using var temp = new TempJournal();
        var sessions = new FakeSessionController();
        sessions.AddSession(Session("call-1", "Zoom", capture: true));
        var controller = Create(
            temp,
            sessions,
            new FakeEndpointController(),
            new FakeDeviceWatcher { DefaultPlaybackEndpointId = Speaker },
            new FakeGuardianProbe());
        Assert.False(controller.MeetingGuardEnabled);
        controller.Enable();
        controller.MeetingGuardEnabled = true;

        Assert.False(controller.MuteApp("Zoom", "Rule fired"));
        Assert.False(sessions.Find("call-1")!.IsMuted);
        controller.Dispose();
    }
}
