// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Rules;
using PCManager.Services.Rules;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V9-05: the shipped rules load from the embedded file, an override round-trips through
/// <c>overrides.json</c>, and resetting restores exactly what the file ships.
/// </summary>
public sealed class RuleCatalogServiceTests : IDisposable
{
    private readonly string _root = Path.Combine(
        Path.GetTempPath(),
        "fpm-rules-" + Guid.NewGuid().ToString("N"));

    public RuleCatalogServiceTests() => Directory.CreateDirectory(_root);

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
    public void The_shipped_rules_load_from_the_embedded_file()
    {
        var service = new RuleCatalogService(new TestLogger(), Path.Combine(_root, "overrides.json"));

        Assert.NotEmpty(service.Document.Rules);
        Assert.Empty(service.Warnings);
    }

    [Fact]
    public void An_override_round_trips_through_the_file_and_is_applied()
    {
        string path = Path.Combine(_root, "overrides.json");
        var service = new RuleCatalogService(new TestLogger(), path);
        Rule first = service.Document.Rules[0];

        bool saved = service.SaveOverrides(
            new[] { new RuleOverrideEntry(first.Id, Enabled: !first.Enabled) },
            out string? error);

        Assert.True(saved, error);
        Assert.True(File.Exists(path));

        var reloaded = new RuleCatalogService(new TestLogger(), path);
        Assert.Equal(!first.Enabled, reloaded.Document.Rules[0].Enabled);

        reloaded.ResetOverrides();

        Assert.False(File.Exists(path));
        Assert.Equal(first.Enabled, reloaded.Document.Rules[0].Enabled);
    }

    [Fact]
    public void A_threshold_override_changes_the_condition_and_survives_a_reload()
    {
        string path = Path.Combine(_root, "overrides.json");
        var service = new RuleCatalogService(new TestLogger(), path);
        Rule rule = service.Document.Rules.First(r => r.When.Conditions.Count > 0);
        RuleCondition condition = rule.When.Conditions[0];
        FactValue raised = condition.Value.Kind == FactKind.Number
            ? FactValue.FromNumber(condition.Value.Number + 5)
            : condition.Value;

        Assert.True(
            service.SaveOverrides(
                new[]
                {
                    new RuleOverrideEntry(
                        rule.Id,
                        Thresholds: new Dictionary<string, FactValue> { [condition.Fact] = raised }),
                },
                out string? error),
            error);

        var reloaded = new RuleCatalogService(new TestLogger(), path);
        Rule changed = reloaded.Document.Rules.First(r => r.Id == rule.Id);

        Assert.Equal(raised, changed.When.Conditions[0].Value);
    }

    [Fact]
    public void The_file_round_trips_without_losing_entries()
    {
        var entries = new[]
        {
            new RuleOverrideEntry(
                "ram-high",
                Enabled: false,
                ForSeconds: 30,
                CooldownSeconds: 600,
                Thresholds: new Dictionary<string, FactValue>
                {
                    ["ram.used.pct"] = FactValue.FromNumber(91.5),
                    ["disk.free.pct"] = FactValue.FromNumber(4),
                }),
        };

        string json = RuleOverridesFile.Save(entries);
        IReadOnlyList<RuleOverrideEntry> loaded = RuleOverridesFile.Load(json, out IReadOnlyList<string> warnings);

        Assert.Empty(warnings);
        RuleOverrideEntry entry = Assert.Single(loaded);
        Assert.Equal("ram-high", entry.Id);
        Assert.False(entry.Enabled);
        Assert.Equal(30, entry.ForSeconds);
        Assert.Equal(600, entry.CooldownSeconds);
        Assert.Equal(FactValue.FromNumber(91.5), entry.Thresholds!["ram.used.pct"]);
    }

    [Fact]
    public void A_newer_override_file_is_reported_and_not_used()
    {
        IReadOnlyList<RuleOverrideEntry> loaded = RuleOverridesFile.Load(
            "{\"schemaVersion\":99,\"rules\":[{\"id\":\"x\",\"enabled\":false}]}",
            out IReadOnlyList<string> warnings);

        Assert.Empty(loaded);
        Assert.Contains(warnings, warning => warning.Contains("newer FPM", StringComparison.Ordinal));
    }
}
