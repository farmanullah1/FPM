// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Rules;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// Settings → Rules (card V9-05): the shipped rules with the user's overrides, a toggle and a
/// threshold per rule, "Test now" against a real measurement pass, and a reset to the shipped file.
/// A rule can only advise; nothing here can widen SafetyGuard (law L17).
/// </summary>
public sealed partial class RulesViewModel : ViewModelBase
{
    private readonly IRuleCatalogService _catalog;
    private readonly IRuleFactSnapshotService _snapshots;
    private readonly IAppLogger _logger;

    public RulesViewModel(
        IRuleCatalogService catalog,
        IRuleFactSnapshotService snapshots,
        IAppLogger logger)
    {
        _catalog = catalog;
        _snapshots = snapshots;
        _logger = logger;
        Reload();
    }

    public ObservableCollection<RuleRowViewModel> Rules { get; } = new();

    /// <summary>Why an override was ignored, if one was.</summary>
    [ObservableProperty]
    private string _warningText = string.Empty;

    [ObservableProperty]
    private string _summaryText = string.Empty;

    [ObservableProperty]
    private string _testStatusText = string.Empty;

    public bool HasWarning => !string.IsNullOrWhiteSpace(WarningText);

    partial void OnWarningTextChanged(string value) => OnPropertyChanged(nameof(HasWarning));

    public void Reload()
    {
        Rules.Clear();

        Dictionary<string, Rule> shipped = _catalog.Shipped.Rules
            .ToDictionary(rule => rule.Id, StringComparer.Ordinal);

        foreach (Rule rule in _catalog.Document.Rules
                     .OrderBy(rule => rule.Scope)
                     .ThenBy(rule => rule.Id, StringComparer.Ordinal))
        {
            Rule baseline = shipped.TryGetValue(rule.Id, out Rule? original) ? original : rule;
            Rules.Add(new RuleRowViewModel(rule, baseline, Save));
        }

        WarningText = string.Join(" ", _catalog.Warnings);
        UpdateSummary();
    }

    [RelayCommand]
    private void Reset()
    {
        _catalog.ResetOverrides();
        Reload();
        TestStatusText = "Overrides removed; the shipped rules are back.";
    }

    [RelayCommand]
    private async Task TestAllAsync()
    {
        IsBusy = true;

        try
        {
            RuleFactSnapshot snapshot = await Task.Run(_snapshots.Capture).ConfigureAwait(true);

            foreach (RuleRowViewModel row in Rules)
            {
                row.ResultText = Describe(row.Rule, snapshot);
            }

            TestStatusText = snapshot.Unavailable.Count == 0
                ? "Every fact was measured."
                : "Not measured: " + string.Join("; ", snapshot.Unavailable);
        }
        catch (Exception ex)
        {
            _logger.Error("The rule test could not run.", ex);
            TestStatusText = "The test could not run: " + ex.Message;
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void Save()
    {
        var entries = new List<RuleOverrideEntry>();

        foreach (RuleRowViewModel row in Rules)
        {
            bool? enabled = row.Enabled != row.ShippedEnabled ? row.Enabled : null;

            Dictionary<string, FactValue>? thresholds = null;

            if (row.HasThreshold && !row.ThresholdValue.Equals(row.ShippedThreshold))
            {
                thresholds = new Dictionary<string, FactValue>(StringComparer.Ordinal)
                {
                    [row.ThresholdFact] = FactValue.FromNumber(row.ThresholdValue),
                };
            }

            if (enabled is not null || thresholds is not null)
            {
                entries.Add(new RuleOverrideEntry(row.Id, enabled, Thresholds: thresholds));
            }
        }

        if (!_catalog.SaveOverrides(entries, out string? error))
        {
            WarningText = "The change could not be saved: " + error;
            return;
        }

        WarningText = string.Join(" ", _catalog.Warnings);
        UpdateSummary();
    }

    private void UpdateSummary()
    {
        int changed = Rules.Count(row => row.IsChanged);
        SummaryText = changed == 0
            ? $"{Rules.Count} rules, all at their shipped values."
            : $"{Rules.Count} rules, {changed} changed.";
    }

    private static string Describe(Rule rule, RuleFactSnapshot snapshot)
    {
        var engine = new RuleEngine(new[] { rule });
        RuleOutcome outcome = engine.Evaluate(snapshot.Facts, DateTimeOffset.Now)[0];
        string evidence = string.Join("; ", outcome.Evidence.Select(item => item.Describe()));

        return evidence.Length == 0
            ? $"{outcome.Status}: {outcome.Reason}"
            : $"{outcome.Status}: {outcome.Reason} ({evidence})";
    }
}
