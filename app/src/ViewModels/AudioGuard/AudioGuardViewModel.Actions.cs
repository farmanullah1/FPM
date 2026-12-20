// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Core.Rules;

namespace PCManager.ViewModels;

/// <summary>V9-12 actions for the Audio Guard page: pause, resume, mute, unmute, undo, Test now.</summary>
public sealed partial class AudioGuardViewModel
{
    private void PauseFor(TimeSpan duration, string message)
    {
        _runtime.PauseFor(duration);
        Record("Event", message);
        Refresh();
    }

    private void PauseUntilRestart()
    {
        _runtime.PauseUntilRestart();
        Record("Event", "Paused until FPM restarts.");
        Refresh();
    }

    private void Resume()
    {
        _runtime.Resume();
        Record("Event", "Audio Guard resumed.");
        Refresh();
    }

    private void MuteNow()
    {
        _runtime.MuteNow();
        Refresh();
    }

    private void UnmuteNow()
    {
        _runtime.UnmuteNow();
        Refresh();
    }

    private void UndoLast()
    {
        IReadOnlyList<AudioGuardJournalEntry> entries = _runtime.Controller.ActiveEntries;
        if (entries.Count == 0)
        {
            return;
        }

        AudioGuardJournalEntry last = entries[^1];
        _runtime.Controller.Restore(last.JournalId);
        Record("Restore", $"Undo: {last.Reason}");
        Refresh();
    }

    private void TestNow(AudioGuardRuleRow? row)
    {
        if (row is null)
        {
            return;
        }

        try
        {
            RuleOutcome? outcome = _runtime.Coordinator.TestNow(row.Id);
            if (outcome is null)
            {
                row.ResultText = "This rule is not in the catalog.";
                return;
            }

            row.ResultText = outcome.Fired
                ? $"Would act now: {outcome.Reason}"
                : $"Would not act now: {outcome.Reason}";
        }
        catch (Exception ex)
        {
            _logger.Info($"Audio rule test failed: {ex.Message}");
            row.ResultText = "The rule could not be tested.";
        }
    }
}
