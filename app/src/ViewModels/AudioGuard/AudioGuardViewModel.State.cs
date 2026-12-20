// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using PCManager.Core.Audio;
using PCManager.Core.Models;
using PCManager.Core.Rules;
using PCManager.Services.Audio;

namespace PCManager.ViewModels;

/// <summary>V9-12 state readings for the Audio Guard page; no value is guessed.</summary>
public sealed partial class AudioGuardViewModel
{
    private const string OffReason = "Unavailable — Audio Guard is off.";

    /// <summary>Rebuilds every card from live readings; never invents values.</summary>
    public void Refresh()
    {
        if (_refreshing)
        {
            return;
        }

        _refreshing = true;
        try
        {
            AppSettings current = _settings.Current;
            AudioGuardController controller = _runtime.Controller;
            AudioGuardState state = controller.State;
            bool enabled = current.AudioGuardEnabled;

            _loadingSettings = true;
            IsFeatureOn = enabled;
            StateKey = state.ToString();
            StateText = StateLabel(state);
            CanAct = enabled && state is AudioGuardState.Watching or AudioGuardState.MutedByFpm;
            IsPaused = enabled && state == AudioGuardState.Paused;
            IsWholeSystemMode = current.AudioGuardMode == AudioGuardMode.WholeSystem;
            IsPerAppMode = !IsWholeSystemMode;
            ModeText = IsWholeSystemMode
                ? "Mode: whole system. The default playback device is used by rules."
                : "Mode: per app. Only the ticked apps are muted by rules.";

            bool guardian = SafeGuardianRunning();
            HasCoexistenceWarning = guardian;
            PauseStatusText = BuildPauseText(state, guardian);
            StateDetail = BuildStateDetail(state, enabled, guardian);
            LastEventText = _lastEvent ?? NoEventText;

            RefreshDevice(state);
            RefreshBattery();
            RefreshRules();
            RefreshSessions();
            SyncSettingsFields(current);
            _loadingSettings = false;

            CanUndo = controller.ActiveEntries.Count > 0;
            UndoLastCommand.NotifyCanExecuteChanged();
        }
        catch (Exception ex)
        {
            _loadingSettings = false;
            _logger.Error("Audio Guard page refresh failed.", ex);
            StatusMessage = "Audio Guard readings could not be refreshed.";
        }
        finally
        {
            _refreshing = false;
        }
    }

    private string BuildPauseText(AudioGuardState state, bool guardian)
    {
        if (state != AudioGuardState.Paused)
        {
            return string.Empty;
        }

        if (guardian)
        {
            return "Paused because another audio guard is running.";
        }

        if (_runtime.IsPausedByTimer && _runtime.PauseUntil is { } until)
        {
            return $"Paused until {until.ToLocalTime():HH:mm}.";
        }

        return "Paused until FPM restarts.";
    }

    private static string BuildStateDetail(AudioGuardState state, bool enabled, bool guardian)
    {
        if (!enabled)
        {
            return "Audio Guard is off. Choose Settings → Features to turn it on.";
        }

        if (guardian)
        {
            return "Another audio guard is running. Audio Guard only watches; it does not change sound.";
        }

        return state switch
        {
            AudioGuardState.Watching => "Watching your audio devices. No sound is changed until a rule acts.",
            AudioGuardState.MutedByFpm => "FPM muted your sound and keeps the original state in its journal.",
            AudioGuardState.Paused => "Paused. Rules do not run until you resume.",
            _ => "Audio Guard is off.",
        };
    }

    private bool SafeGuardianRunning()
    {
        try
        {
            return _guardian.IsRunning();
        }
        catch (Exception)
        {
            return false;
        }
    }

    private void RefreshDevice(AudioGuardState state)
    {
        if (state == AudioGuardState.Off)
        {
            DefaultDeviceText = OffReason;
            ConnectionText = OffReason;
            return;
        }

        try
        {
            IReadOnlyList<AudioEndpoint> endpoints = _devices.EnumerateEndpoints();
            AudioEndpoint? playback = endpoints.FirstOrDefault(endpoint => endpoint.IsDefaultPlayback);
            DefaultDeviceText = playback is null
                ? "Unavailable — no default playback device."
                : playback.FriendlyName + (playback.IsBluetooth ? " (Bluetooth)" : string.Empty);
            bool connected = _devices.EarphonesConnected();
            ConnectionText = connected
                ? "Bluetooth earphones connected."
                : "No Bluetooth earphones connected.";
        }
        catch (Exception ex)
        {
            _logger.Info($"Audio Guard device reading failed: {ex.Message}");
            DefaultDeviceText = "Unavailable — the audio devices could not be read.";
            ConnectionText = "Unavailable — the connection state could not be read.";
        }
    }

    private void RefreshBattery()
    {
        AudioBatteryReading reading;
        try
        {
            reading = _battery.Read();
        }
        catch (Exception ex)
        {
            _logger.Info($"Audio Guard battery reading failed: {ex.Message}");
            reading = AudioBatteryReading.Unavailable("the battery could not be read.");
        }

        HasBattery = reading.Available;
        if (!reading.Available)
        {
            BatterySummary = "Unavailable";
            BatteryPartsText = string.Empty;
            BatteryUnavailableText =
                "Unavailable — " + (reading.UnavailableReason ?? "Windows did not report a battery.");
            return;
        }

        var parts = new List<string>();
        if (reading.OverallPercent is { } overall)
        {
            parts.Add($"{overall}%");
        }

        if (reading.LeftPercent is { } left)
        {
            parts.Add($"Left {left}%");
        }

        if (reading.RightPercent is { } right)
        {
            parts.Add($"Right {right}%");
        }

        if (reading.CasePercent is { } casePercent)
        {
            parts.Add($"Case {casePercent}%");
        }

        if (reading.Charging == true)
        {
            parts.Add("Charging");
        }

        BatterySummary = string.IsNullOrWhiteSpace(reading.DeviceName)
            ? "Earphone battery"
            : reading.DeviceName;
        BatteryPartsText = parts.Count > 0
            ? string.Join(" · ", parts)
            : "Windows reports a battery but not the percentage.";
        BatteryUnavailableText = string.Empty;
    }

    private void RefreshRules()
    {
        IReadOnlyList<Rule> audioRules = _catalog.Document.Rules
            .Where(rule => rule.Scope == RuleScope.Audio)
            .ToList();

        bool rebuild = Rules.Count != audioRules.Count ||
            audioRules.Where((rule, index) => index >= Rules.Count || Rules[index].Id != rule.Id).Any();

        if (rebuild)
        {
            Rules.Clear();
            foreach (Rule rule in audioRules)
            {
                Rules.Add(new AudioGuardRuleRow(
                    rule.Id,
                    rule.Explain,
                    $"Scope: Audio · {(rule.ActsAutomatically ? "acts automatically when on" : "advice only")}",
                    rule.Enabled,
                    OnRuleToggled));
            }
        }
        else
        {
            for (int index = 0; index < audioRules.Count; index++)
            {
                Rules[index].SyncEnabled(audioRules[index].Enabled);
            }
        }
    }

    private void RefreshSessions()
    {
        var live = new List<string>();
        try
        {
            foreach (AudioSession session in _sessions.EnumerateSessions())
            {
                if (!string.IsNullOrWhiteSpace(session.ProcessName) &&
                    !live.Contains(session.ProcessName, StringComparer.OrdinalIgnoreCase))
                {
                    live.Add(session.ProcessName);
                }
            }
        }
        catch (Exception ex)
        {
            _logger.Info($"Audio Guard session reading failed: {ex.Message}");
        }

        List<string> selected = _settings.Current.AudioGuardPerAppProcesses;
        var names = live.Concat(selected)
            .Distinct(StringComparer.OrdinalIgnoreCase)
            .OrderBy(name => name, StringComparer.OrdinalIgnoreCase)
            .ToList();

        Sessions.Clear();
        foreach (string name in names)
        {
            Sessions.Add(new AudioGuardSessionRow(
                name,
                selected.Contains(name, StringComparer.OrdinalIgnoreCase),
                live.Contains(name, StringComparer.OrdinalIgnoreCase),
                OnSessionToggled));
        }
    }

    private void OnRuleToggled(AudioGuardRuleRow row, bool enabled)
    {
        if (_loadingSettings || _refreshing)
        {
            return;
        }

        try
        {
            Rule? shipped = _catalog.Shipped.Rules.FirstOrDefault(rule => rule.Id == row.Id);
            List<RuleOverrideEntry> entries = LoadExistingOverrides();
            entries.RemoveAll(entry => string.Equals(entry.Id, row.Id, StringComparison.Ordinal));

            if (shipped is not null && shipped.Enabled != enabled)
            {
                entries.Add(new RuleOverrideEntry(row.Id, Enabled: enabled));
            }

            if (_catalog.SaveOverrides(entries, out string? error))
            {
                _runtime.Coordinator.ReloadRules(_catalog.Document.Rules);
                StatusMessage = $"Rule '{row.Id}' is now {(enabled ? "on" : "off")}.";
            }
            else
            {
                row.SyncEnabled(!enabled);
                StatusMessage = $"The rule toggle was not saved: {error}";
            }
        }
        catch (Exception ex)
        {
            _logger.Error("Saving the audio rule override failed.", ex);
            row.SyncEnabled(!enabled);
            StatusMessage = "The rule toggle was not saved.";
        }
    }

    private List<RuleOverrideEntry> LoadExistingOverrides()
    {
        try
        {
            if (File.Exists(_catalog.OverridesPath))
            {
                return RuleOverridesFile.Load(File.ReadAllText(_catalog.OverridesPath), out _).ToList();
            }
        }
        catch (Exception ex)
        {
            _logger.Info($"Existing rule overrides could not be read: {ex.Message}");
        }

        return new List<RuleOverrideEntry>();
    }

    private void OnSessionToggled(AudioGuardSessionRow row, bool selected)
    {
        if (_loadingSettings || _refreshing)
        {
            return;
        }

        List<string> apps = _settings.Current.AudioGuardPerAppProcesses;
        apps.RemoveAll(name => string.Equals(name, row.ProcessName, StringComparison.OrdinalIgnoreCase));
        if (selected)
        {
            apps.Add(row.ProcessName);
        }

        _settings.Save();
        _runtime.ApplySettings();
        StatusMessage = selected
            ? $"{row.ProcessName} is included in per-app mode."
            : $"{row.ProcessName} is no longer included in per-app mode.";
    }
}
