// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Core.Audio;
using PCManager.Core.Rules;
using PCManager.Core.Input;
using PCManager.Services.Audio;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class AudioGuardV912Tests : IDisposable
{
    private static readonly DateTimeOffset T0 = new(2026, 12, 20, 9, 0, 0, TimeSpan.Zero);
    private readonly string _root = Path.Combine(
        Path.GetTempPath(), "fpm-audio-guard-v912-" + Guid.NewGuid().ToString("N"));

    public AudioGuardV912Tests() => Directory.CreateDirectory(_root);

    public void Dispose()
    {
        try
        {
            Directory.Delete(_root, recursive: true);
        }
        catch (IOException)
        {
            // Test cleanup is best effort.
        }
    }

    [Fact]
    public void Audio_Guard_defaults_are_off_and_opt_in()
    {
        var settings = new AppSettings();

        Assert.False(settings.AudioGuardEnabled);
        Assert.False(settings.AudioGuardAutoStart);
        Assert.False(settings.AudioGuardNotificationsEnabled);
        Assert.False(settings.AudioGuardExplainerSeen);
        Assert.False(settings.AudioGuardHotkeyEnabled == false);
        Assert.True(settings.AudioGuardRestoreOnReconnect);
        Assert.Equal(0, settings.AudioGuardRestoreDelaySeconds);
        Assert.Equal("Ctrl+Alt+M", settings.AudioGuardHotkey);
    }

    [Fact]
    public void Hotkey_parse_accepts_letter_and_rejects_missing_modifier()
    {
        Assert.True(AudioGuardHotkey.TryValidate("Ctrl+Alt+M", null, out HotkeyChord chord, out string error));
        Assert.Equal("Ctrl+Alt+M", chord.Display);
        Assert.Equal(string.Empty, error);

        Assert.True(AudioGuardHotkey.TryValidate("ctrl + win + 9", null, out HotkeyChord second, out _));
        Assert.Equal("Ctrl+Win+9", second.Display);

        Assert.False(AudioGuardHotkey.TryValidate("M", null, out _, out string noModifier));
        Assert.Contains("modifier", noModifier);

        Assert.False(AudioGuardHotkey.TryValidate("Ctrl+Nope", null, out _, out string badKey));
        Assert.Contains("not a valid", badKey);
    }

    [Fact]
    public void Hotkey_rejects_the_health_check_chord_and_the_capture_chord()
    {
        Assert.False(AudioGuardHotkey.TryValidate(
            "Ctrl+Alt+Shift+H", null, out _, out string healthError));
        Assert.Contains("Health check", healthError);

        Assert.False(AudioGuardHotkey.TryValidate(
            "Ctrl+Shift+K", "Ctrl+Shift+K", out _, out string captureError));
        Assert.Contains("Capture", captureError);
    }

    [Fact]
    public void Auto_start_writes_the_background_command_and_removes_it()
    {
        var store = new FakeRunValueStore();
        var autoStart = new AudioGuardAutoStart(
            store, new FakePortableMode(), () => @"C:\FPM\FPM.exe");

        Assert.False(autoStart.IsRegistered());

        OperationResult enabled = autoStart.Sync(true);
        Assert.True(enabled.Success);
        Assert.True(autoStart.IsRegistered());
        Assert.Equal("\"C:\\FPM\\FPM.exe\" --background", store.Get(AudioGuardAutoStart.RunValueName));

        OperationResult disabled = autoStart.Sync(false);
        Assert.True(disabled.Success);
        Assert.False(autoStart.IsRegistered());
    }

    [Fact]
    public void Auto_start_is_refused_in_portable_mode_without_writing()
    {
        var store = new FakeRunValueStore();
        var autoStart = new AudioGuardAutoStart(
            store, new FakePortableMode { Blocked = true }, () => @"C:\FPM\FPM.exe");

        OperationResult result = autoStart.Sync(true);

        Assert.False(result.Success);
        Assert.Contains("Portable", result.Message);
        Assert.Empty(store.Values);
    }

    [Fact]
    public void Runtime_stays_inert_when_the_feature_is_off()
    {
        using var harness = new AudioGuardV912Harness(_root);

        harness.Runtime.StartIfEnabled();

        Assert.Equal(AudioGuardState.Off, harness.Runtime.State);
        Assert.Equal(0, harness.Power.StartCalls);
        Assert.Empty(harness.Run.Values);
    }

    [Fact]
    public void Startup_and_enable_do_not_apply_rules_before_an_event()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Watcher.Connected = false;
        harness.Settings.Current.AudioGuardEnabled = true;

        harness.Runtime.StartIfEnabled();

        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
        Assert.Empty(harness.Controller.ActiveEntries);

        harness.Runtime.SetEnabled(false);
        harness.Runtime.SetEnabled(true);

        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Unrelated_power_event_does_not_mute_without_a_disconnect_transition()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Watcher.Connected = false;
        harness.Runtime.SetEnabled(true);

        harness.Power.Raise("battery saver", new PowerSnapshot(80, false, false, false, false));

        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Disconnect_rule_acts_only_after_earphones_were_connected()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Watcher.Connected = true;
        harness.Runtime.SetEnabled(true);
        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);

        harness.Watcher.Connected = false;
        harness.Coordinator.EvaluateNow();

        Assert.Equal(AudioGuardState.MutedByFpm, harness.Runtime.State);
        Assert.Single(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Disabled_disconnect_rule_does_not_mute_on_a_real_disconnect()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Watcher.Connected = true;
        harness.Runtime.SetEnabled(true);
        var rules = harness.Catalog.Document.Rules
            .Select(rule => string.Equals(rule.Id, "audio.earphones-disconnected", StringComparison.Ordinal)
                ? rule with { Enabled = false }
                : rule)
            .ToList();
        harness.Coordinator.ReloadRules(rules);

        harness.Watcher.Connected = false;
        harness.Watcher.RaiseDisconnected("Earphones disconnected");

        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Enabled_disconnect_rule_mutes_on_a_real_disconnect_event()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Watcher.Connected = true;
        harness.Runtime.SetEnabled(true);

        harness.Watcher.Connected = false;
        harness.Watcher.RaiseDisconnected("Earphones disconnected");

        Assert.Equal(AudioGuardState.MutedByFpm, harness.Runtime.State);
        Assert.Single(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Enabling_and_disabling_sync_the_opt_in_run_value()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardAutoStart = true;

        harness.Runtime.SetEnabled(true);

        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
        Assert.True(harness.Run.Values.ContainsKey(AudioGuardAutoStart.RunValueName));

        harness.Runtime.SetEnabled(false);

        Assert.Equal(AudioGuardState.Off, harness.Runtime.State);
        Assert.False(harness.Run.Values.ContainsKey(AudioGuardAutoStart.RunValueName));
    }

    [Fact]
    public void Timed_pause_resumes_when_its_timer_fires()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Runtime.SetEnabled(true);

        harness.Runtime.PauseFor(TimeSpan.FromMinutes(15));

        Assert.Equal(AudioGuardState.Paused, harness.Runtime.State);
        Assert.NotNull(harness.Runtime.PauseUntil);
        Assert.Equal(TimeSpan.FromMinutes(15), harness.Scheduler.Scheduled[0].Delay);

        harness.Scheduler.FireAll();

        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
        Assert.Null(harness.Runtime.PauseUntil);
    }

    [Fact]
    public void Pause_until_restart_stays_paused_until_resumed()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Runtime.SetEnabled(true);

        harness.Runtime.PauseUntilRestart();
        Assert.Equal(AudioGuardState.Paused, harness.Runtime.State);
        Assert.Null(harness.Runtime.PauseUntil);

        harness.Runtime.Resume();
        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
    }

    [Fact]
    public void Mute_now_and_unmute_now_use_the_journal()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Runtime.SetEnabled(true);

        harness.Runtime.MuteNow();
        Assert.Equal(AudioGuardState.MutedByFpm, harness.Runtime.State);
        Assert.Single(harness.Controller.ActiveEntries);

        harness.Runtime.UnmuteNow();
        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Page_shows_off_state_and_the_battery_unavailable_reason()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Battery.Reading = AudioBatteryReading.Unavailable(BatteryReader.NotReportedReason);

        harness.Page.Refresh();

        Assert.Equal("Off", harness.Page.StateText);
        Assert.Contains("Audio Guard is off", harness.Page.DefaultDeviceText);
        Assert.False(harness.Page.HasBattery);
        Assert.Equal(
            "Unavailable — this headset does not report battery to Windows",
            harness.Page.BatteryUnavailableText);
        Assert.False(harness.Page.HasCoexistenceWarning);
    }

    [Fact]
    public void Page_shows_device_connection_and_battery_parts_when_watching()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardEnabled = true;
        harness.Battery.Reading = new AudioBatteryReading(
            true, null, 80, 75, 60, true, "Buds", null);
        harness.Runtime.StartIfEnabled();

        harness.Page.Refresh();

        Assert.Equal("Watching", harness.Page.StateText);
        Assert.Equal("Buds (Bluetooth)", harness.Page.DefaultDeviceText);
        Assert.Contains("connected", harness.Page.ConnectionText);
        Assert.True(harness.Page.HasBattery);
        Assert.Contains("Left 80%", harness.Page.BatteryPartsText);
        Assert.Contains("Right 75%", harness.Page.BatteryPartsText);
        Assert.Contains("Case 60%", harness.Page.BatteryPartsText);
        Assert.Contains("Charging", harness.Page.BatteryPartsText);
    }

    [Fact]
    public void Page_warns_when_another_audio_guard_is_running()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardEnabled = true;
        harness.Guardian.Running = true;

        harness.Runtime.StartIfEnabled();
        harness.Page.Refresh();

        Assert.Equal("Paused", harness.Page.StateText);
        Assert.True(harness.Page.HasCoexistenceWarning);
        Assert.Equal("Another audio guard is running", harness.Page.CoexistenceWarningText);
        Assert.Contains("Another audio guard is running", harness.Page.StateDetail);
    }

    [Fact]
    public void Page_lists_audio_rules_and_toggle_saves_an_override()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardEnabled = true;
        harness.Runtime.StartIfEnabled();
        harness.Page.Refresh();

        int expected = harness.Catalog.Document.Rules.Count(rule => rule.Scope == RuleScope.Audio);
        Assert.Equal(expected, harness.Page.Rules.Count);
        Assert.NotEmpty(harness.Page.Rules);

        AudioGuardRuleRow row = harness.Page.Rules.First(candidate => !candidate.IsEnabled);
        row.IsEnabled = true;

        Assert.True(File.Exists(harness.Catalog.OverridesPath));
        harness.Catalog.Reload();
        Assert.True(harness.Catalog.Document.Rules.First(rule => rule.Id == row.Id).Enabled);
    }

    [Fact]
    public void Page_test_now_reports_the_outcome_without_changing_sound()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardEnabled = true;
        harness.Runtime.StartIfEnabled();
        harness.Page.Refresh();
        AudioGuardRuleRow row = harness.Page.Rules[0];

        harness.Page.TestNowCommand.Execute(row);

        Assert.StartsWith("Would ", row.ResultText);
        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
        Assert.Empty(harness.Controller.ActiveEntries);
    }

    [Fact]
    public void Page_history_undo_restores_the_last_mute()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardEnabled = true;
        harness.Runtime.StartIfEnabled();
        harness.Page.Refresh();

        harness.Page.MuteNowCommand.Execute(null);
        harness.Page.Refresh();
        Assert.True(harness.Page.CanUndo);
        Assert.Single(harness.Controller.ActiveEntries);

        harness.Page.UndoLastCommand.Execute(null);

        Assert.Empty(harness.Controller.ActiveEntries);
        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
        Assert.Contains(harness.Page.History, row => row.Kind == "Restore");
    }

    [Fact]
    public void Page_pause_and_resume_commands_update_the_chip()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardEnabled = true;
        harness.Runtime.StartIfEnabled();

        harness.Page.Pause15Command.Execute(null);
        Assert.True(harness.Page.IsPaused);
        Assert.StartsWith("Paused until", harness.Page.PauseStatusText);

        harness.Page.ResumeCommand.Execute(null);
        Assert.False(harness.Page.IsPaused);
        Assert.Equal(AudioGuardState.Watching, harness.Runtime.State);
    }

    [Fact]
    public void Page_auto_start_toggle_writes_and_removes_the_run_value()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardEnabled = true;
        harness.Runtime.StartIfEnabled();
        harness.Page.Refresh();

        harness.Page.AutoStart = true;
        Assert.True(harness.Run.Values.ContainsKey(AudioGuardAutoStart.RunValueName));
        Assert.Contains("background", harness.Page.AutoStartStatusText);

        harness.Page.AutoStart = false;
        Assert.False(harness.Run.Values.ContainsKey(AudioGuardAutoStart.RunValueName));
    }

    [Fact]
    public void Page_hotkey_rebind_rejects_a_conflict_and_saves_a_valid_chord()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardEnabled = true;
        harness.Runtime.StartIfEnabled();
        harness.Page.Refresh();

        harness.Page.HotkeyText = "Ctrl+Alt+Shift+H";
        harness.Page.ApplyHotkeyCommand.Execute(null);
        Assert.True(harness.Page.HasHotkeyError);
        Assert.Contains("Health check", harness.Page.HotkeyErrorText);
        Assert.Equal("Ctrl+Alt+M", harness.Settings.Current.AudioGuardHotkey);

        harness.Page.HotkeyText = "Ctrl+Shift+M";
        harness.Page.ApplyHotkeyCommand.Execute(null);
        Assert.False(harness.Page.HasHotkeyError);
        Assert.Equal("Ctrl+Shift+M", harness.Settings.Current.AudioGuardHotkey);
        Assert.Contains("Ctrl+Shift+M", harness.Page.HotkeyStatusText);
    }

    [Fact]
    public void Page_per_app_sessions_are_remembered_by_process_name()
    {
        using var harness = new AudioGuardV912Harness(_root);
        harness.Settings.Current.AudioGuardEnabled = true;
        harness.Runtime.StartIfEnabled();
        harness.Sessions.AddSession(new AudioSession("s1", 42, "spotify", "speaker", false, 50f, false));
        harness.Page.Refresh();

        Assert.True(
            harness.Page.Sessions.Any(candidate => candidate.ProcessName == "spotify"),
            $"count={harness.Page.Sessions.Count} names={string.Join(",", harness.Page.Sessions.Select(s => s.ProcessName))} " +
            $"started={harness.Sessions.IsStarted} calls={harness.Sessions.EnumerateCalls} state={harness.Runtime.State} " +
            $"status={harness.Page.StatusMessage}");
        AudioGuardSessionRow row = harness.Page.Sessions.First(candidate => candidate.ProcessName == "spotify");
        Assert.True(row.IsLive);
        row.IsSelected = true;

        Assert.Contains("spotify", harness.Settings.Current.AudioGuardPerAppProcesses);
    }
}
