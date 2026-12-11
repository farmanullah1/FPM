// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using Microsoft.Win32;
using PCManager.Core;
using PCManager.Core.Agents;
using PCManager.Core.Formatting;

namespace PCManager.ViewModels;

/// <summary>
/// V8-16 report, budget and sandbox-folder actions, kept separate so each view-model file stays
/// under the project's 400-line limit.
/// </summary>
public sealed partial class AgentsViewModel
{
    private void Apply(AgentDiscoveryResult result)
    {
        Sandbox = result.Sandbox;
        EditionText = $"Windows edition: {result.Sandbox.Edition}";

        Agents.Clear();
        foreach (AiAgentInfo agent in result.Agents
                     .Where(agent => agent.IsInstalled)
                     .OrderBy(agent => agent.Name, StringComparer.CurrentCultureIgnoreCase))
        {
            Agents.Add(agent);
        }

        _footprint = result.Footprint;
        StartupEntries.Clear();
        ScheduledTasks.Clear();
        Folders.Clear();
        Ports.Clear();
        Notes.Clear();

        foreach (AgentStartupFootprint row in _footprint.StartupEntries)
        {
            StartupEntries.Add(row);
        }

        foreach (AgentStartupFootprint row in _footprint.ScheduledTasks)
        {
            ScheduledTasks.Add(row);
        }

        foreach (AgentFolderFootprint row in _footprint.Folders)
        {
            Folders.Add(row);
        }

        foreach (AgentPortFootprint row in _footprint.Ports)
        {
            Ports.Add(row);
        }

        foreach (string note in _footprint.Notes)
        {
            Notes.Add(note);
        }

        SummaryText = result.InstalledCount == 0
            ? "No supported AI agent or IDE install was detected."
            : $"{result.InstalledCount} installed · {result.RunningCount} running · " +
              $"{ByteFormatter.Format(result.CacheBytes)} in supported caches";

        FootprintSummary = result.InstalledCount == 0
            ? "No agent footprint was measured."
            : $"{_footprint.StartupEntries.Count + _footprint.ScheduledTasks.Count} startup item(s) · " +
              $"{_footprint.Folders.Count} folder(s) · {_footprint.Ports.Count} listening port(s) · " +
              $"{_footprint.TotalText}";

        EmptyText = result.Sandbox.State == SandboxAvailabilityState.HomeEdition
            ? "No supported agent was detected. Windows Home also cannot run Windows Sandbox."
            : "No supported AI agent or IDE was detected in the catalog's fixed locations.";

        int configuredGb = (int)Math.Clamp(
            _settings.Current.AgentCacheBudgetBytes / (1024L * 1024L * 1024L),
            1,
            10);

        if (_selectedCacheBudgetGb != configuredGb)
        {
            SelectedCacheBudgetGb = configuredGb;
        }

        ApplyCacheBudget();
        OnPropertyChanged(nameof(HasAgents));
        OnPropertyChanged(nameof(HasFootprint));
        OnPropertyChanged(nameof(IsEmpty));
        ExportFootprintCommand.NotifyCanExecuteChanged();
        CreateSandboxCommand.NotifyCanExecuteChanged();
        RunInSandboxCommand.NotifyCanExecuteChanged();
    }

    private void ApplyCacheBudget()
    {
        long budget = Math.Max(1, SelectedCacheBudgetGb) * 1024L * 1024L * 1024L;
        long measured = Agents.Sum(agent => agent.CacheBytes);
        IsOverCacheBudget = AgentCatalog.IsOverBudget(measured, budget);
        CacheBudgetText = $"Cache budget: {ByteFormatter.Format(measured)} measured of " +
                          $"{ByteFormatter.Format(budget)}";
        CacheAlertText = IsOverCacheBudget
            ? $"Recommendation only: {ByteFormatter.Format(measured - budget)} above the budget. " +
              "Open a row's Clean cache to review it in Deep cleanup; nothing is removed from here."
            : "Within the recommendation-only budget.";
        OnPropertyChanged(nameof(IsOverCacheBudget));
    }

    private void ExportFootprint()
    {
        if (!HasFootprint)
        {
            return;
        }

        var dialog = new SaveFileDialog
        {
            Title = "Export agent footprint report",
            Filter = "Markdown (*.md)|*.md|All files (*.*)|*.*",
            FileName = $"agent-footprint-{DateTime.Now:yyyyMMdd-HHmm}.md",
            AddExtension = true,
            DefaultExt = ".md"
        };

        if (dialog.ShowDialog() != true)
        {
            return;
        }

        try
        {
            string path = _discovery.ExportMarkdownAsync(_footprint, Sandbox, dialog.FileName)
                .GetAwaiter()
                .GetResult();
            StatusMessage = $"Redacted Markdown report written to {path}.";
        }
        catch (Exception ex)
        {
            StatusMessage = "Report export failed: " + ex.Message;
            _logger.Error("Agent footprint export failed.", ex);
        }
    }

    private void OpenWindowsFeatures()
    {
        try
        {
            _launcher.Start("optionalfeatures.exe");
            StatusMessage = "Opened Windows Features. Tick Windows Sandbox, then restart Windows.";
        }
        catch (Exception ex)
        {
            StatusMessage = "Could not open Windows Features: " + ex.Message;
        }
    }

    private void OpenSandboxFolder()
    {
        try
        {
            string path = Path.Combine(AppInfo.DataFolder, "sandboxes");
            Directory.CreateDirectory(path);
            _launcher.OpenFolder(path);
            StatusMessage = "Opened the sandbox configuration folder.";
        }
        catch (Exception ex)
        {
            StatusMessage = "Could not open the sandbox folder: " + ex.Message;
        }
    }
}
