// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Rules;
using PCManager.Services.Abstractions;
using PCManager.Services.Rules;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V9-05: a toggle or a threshold edit is written to the override file, reset restores the
/// shipped values, and "Test now" reports what was measured and what was not.
/// </summary>
public sealed class RulesViewModelTests : IDisposable
{
    private readonly string _root = Path.Combine(
        Path.GetTempPath(),
        "fpm-rulesvm-" + Guid.NewGuid().ToString("N"));

    public RulesViewModelTests() => Directory.CreateDirectory(_root);

    public void Dispose()
    {
        try
        {
            Directory.Delete(_root, recursive: true);
        }
        catch (IOException)
        {
            // A locked file must not fail the run.
        }
    }

    [Fact]
    public void Toggling_a_rule_writes_an_override_and_survives_a_reload()
    {
        string path = Path.Combine(_root, "overrides.json");
        RulesViewModel viewModel = Create(path);
        RuleRowViewModel row = viewModel.Rules[0];
        bool shipped = row.ShippedEnabled;

        row.Enabled = !shipped;

        Assert.True(File.Exists(path));
        Assert.Contains("changed", viewModel.SummaryText, StringComparison.Ordinal);

        RulesViewModel reloaded = Create(path);
        Assert.Equal(!shipped, reloaded.Rules.First(r => r.Id == row.Id).Enabled);
    }

    [Fact]
    public void Reset_restores_the_shipped_values_and_removes_the_file()
    {
        string path = Path.Combine(_root, "overrides.json");
        RulesViewModel viewModel = Create(path);
        RuleRowViewModel row = viewModel.Rules[0];
        bool shipped = row.ShippedEnabled;
        row.Enabled = !shipped;

        viewModel.ResetCommand.Execute(null);

        Assert.False(File.Exists(path));
        Assert.Equal(shipped, viewModel.Rules.First(r => r.Id == row.Id).Enabled);
        Assert.Contains("all at their shipped values", viewModel.SummaryText, StringComparison.Ordinal);
    }

    [Fact]
    public void A_threshold_edit_is_saved_and_an_invalid_value_is_refused()
    {
        string path = Path.Combine(_root, "overrides.json");
        RulesViewModel viewModel = Create(path);
        RuleRowViewModel row = viewModel.Rules.First(r => r.HasThreshold);

        row.ThresholdText = "not a number";
        Assert.NotEmpty(row.ThresholdError);
        Assert.False(File.Exists(path));

        row.ThresholdText = "42";
        Assert.Empty(row.ThresholdError);
        Assert.True(File.Exists(path));

        RulesViewModel reloaded = Create(path);
        RuleRowViewModel again = reloaded.Rules.First(r => r.Id == row.Id);
        Assert.Equal(42, again.ThresholdValue);
    }

    [Fact]
    public async Task Test_now_reports_the_status_and_the_facts_that_were_not_measured()
    {
        RulesViewModel viewModel = Create(Path.Combine(_root, "overrides.json"));

        await viewModel.TestAllCommand.ExecuteAsync(null);

        Assert.All(viewModel.Rules, row => Assert.False(string.IsNullOrWhiteSpace(row.ResultText)));
        Assert.Contains("Not measured", viewModel.TestStatusText, StringComparison.Ordinal);
        Assert.Contains("disk.system.free.pct", viewModel.TestStatusText, StringComparison.Ordinal);
        Assert.DoesNotContain("ram.used.pct", viewModel.TestStatusText, StringComparison.Ordinal);
    }

    private RulesViewModel Create(string overridesPath) => new(
        new RuleCatalogService(new TestLogger(), overridesPath),
        new StubSnapshots(),
        new TestLogger());

    private sealed class StubSnapshots : IRuleFactSnapshotService
    {
        public RuleFactSnapshot Capture()
        {
            var builder = new RuleFactSnapshot.Builder();
            builder.Add("ram.used.pct", FactValue.FromNumber(90));
            builder.AddUnavailable("disk.system.free.pct", "not measured in this test");
            return builder.Build();
        }
    }
}
