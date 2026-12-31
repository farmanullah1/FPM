// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Text.Json.Nodes;
using PCManager.Core.Debloat;
using PCManager.Services.Debloat;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R4-06: debloat page view text and CLI output formatting.</summary>
public sealed class DebloatGoldenR406Tests
{
    private static readonly DebloatCatalog Catalog = DebloatCatalogLoader.LoadEmbedded();
    private static readonly DebloatUserProfile[] Profiles =
    {
        new("Alice", "S-1-5-21-100-100", @"C:\Users\Alice", false) { IsCurrentUser = true },
        new("Bob", "S-1-5-21-100-200", @"C:\Users\Bob", true),
        new("Carol", "S-1-5-21-100-300", @"C:\Users\Carol", false),
    };

    [Fact]
    public void View_vectors_match_the_oracle()
    {
        var engine = new DebloatEngine(null!, null!, null!);
        var viewModel = new DebloatViewModel(engine, null!, new FixedProfiles());
        MethodInfo loadTargets = typeof(DebloatViewModel).GetMethod(
            "LoadTargets", BindingFlags.Instance | BindingFlags.NonPublic)!;
        loadTargets.Invoke(viewModel, null);
        MethodInfo targetLabel = typeof(DebloatViewModel).GetMethod(
            "TargetLabel", BindingFlags.Static | BindingFlags.NonPublic)!;

        var presets = new JsonArray();
        foreach (DebloatPreset preset in DebloatPresetCatalog.All)
        {
            presets.Add(new JsonObject
            {
                ["id"] = preset.Id,
                ["name"] = preset.Name,
                ["description"] = preset.Description,
            });
        }

        var targets = new JsonArray();
        foreach (DebloatTargetOption option in viewModel.Targets)
        {
            targets.Add(new JsonObject
            {
                ["token"] = option.Token,
                ["displayName"] = option.DisplayName,
                ["warning"] = option.Warning,
            });
        }

        var labels = new JsonArray();
        foreach (string token in new[] { "", "current", "default", "sid:S-1-5-21-100-200", "custom" })
        {
            labels.Add(new JsonObject
            {
                ["token"] = token,
                ["label"] = (string)targetLabel.Invoke(null, new object[] { token })!,
            });
        }

        DebloatTweak first = Catalog.Tweaks.First(t => t.Id == "win11debloat.DisableStartRecommended");
        var tweakRows = new JsonArray();
        foreach (DebloatTweakRow row in new[]
        {
            new DebloatTweakRow(first, true, ""),
            new DebloatTweakRow(first, false, "Key deletion needs a typed key snapshot."),
        })
        {
            tweakRows.Add(new JsonObject
            {
                ["title"] = row.Title,
                ["iconKey"] = row.IconKey,
                ["riskText"] = row.RiskText,
                ["impactText"] = row.ImpactText,
                ["stateText"] = row.StateText,
                ["automationName"] = row.AutomationName,
            });
        }

        DebloatTweak[] selected =
        {
            first,
            Catalog.Tweaks.First(t => t.Id == "win11debloat.CombineTaskbarAlways"),
        };
        var review = new JsonArray();
        foreach (DebloatTweak tweak in selected)
        {
            var row = new DebloatTweakRow(tweak, true, "");
            review.Add($"{row.Title} · {row.RiskText}");
            review.Add(DebloatPageCatalog.DescribeActions(tweak));
        }

        string[] planIds =
        {
            "win11debloat.DisableStartRecommended",
            "win11debloat.CombineTaskbarAlways",
            "missing.id",
        };
        DebloatPlan plan = DebloatPlanner.Plan(Catalog, planIds, 22631, true);
        var planRows = new JsonArray();
        foreach (DebloatPlanItem item in plan.Items)
        {
            var row = new DebloatPlanRow(item);
            planRows.Add(new JsonObject
            {
                ["title"] = row.Title,
                ["statusText"] = row.StatusText,
                ["riskText"] = row.RiskText,
                ["isReady"] = row.IsReady,
            });
        }

        DebloatApp app = Catalog.Apps.OrderBy(a => a.Title).First();
        var appRow = new DebloatAppRow(app);

        string latestText = "Latest run run-1 · target " +
            (string)targetLabel.Invoke(null, new object[] { "sid:S-1-5-21-100-200" })! +
            " · restore point Created";
        Emit("debloat-view.json", "debloat-view", new JsonObject
        {
            ["presets"] = presets,
            ["targetOptions"] = targets,
            ["targetLabels"] = labels,
            ["tweakRows"] = tweakRows,
            ["reviewItems"] = review,
            ["planRows"] = planRows,
            ["appRow"] = new JsonObject
            {
                ["title"] = appRow.Title,
                ["recommendation"] = appRow.Recommendation,
                ["packagesText"] = appRow.PackagesText,
                ["removalText"] = appRow.RemovalText,
            },
            ["appsSummary"] = $"{Catalog.Apps.Count} catalog app(s) · live installed detection is not wired yet",
            ["latestHistoryText"] = latestText,
            ["noHistoryText"] = "No debloat runs recorded yet.",
        }, "DebloatViewModel, DebloatPageModels");
    }

    [Fact]
    public void Cli_format_vectors_match_the_oracle()
    {
        DebloatTargetResolution resolution = DebloatTargetResolver.Resolve(
            "current", Profiles, "S-1-5-21-100-100", 22631);
        DebloatTarget target = resolution.Target!;
        string[] presetIds = DebloatPresetCatalog.Select(Catalog, "minimal").ToArray();
        DebloatPlan plan = DebloatPlanner.Plan(Catalog, presetIds, 22631, true);
        DebloatPlan skipped = DebloatPlanner.Plan(Catalog, new[] { "missing.id" }, 22631, true);
        string journal = @"C:\Data\debloat\journal";

        Emit("debloat-cli-output.json", "debloat-cli-output", new JsonObject
        {
            ["product"] = "FPM",
            ["target"] = new JsonObject
            {
                ["displayName"] = target.DisplayName,
                ["warning"] = target.Warning,
            },
            ["presetIds"] = Array(presetIds),
            ["banner"] = DebloatCliFormat.Banner("FPM"),
            ["usage"] = Array(DebloatCliFormat.Usage()),
            ["featureOff"] = Result(DebloatCliFormat.FeatureOff("FPM")),
            ["parseRefusal"] = Result(DebloatCliFormat.ParseRefusal("FPM", "Unknown debloat option '--force'.")),
            ["appsRefusal"] = Result(DebloatCliFormat.AppsRefusal("FPM")),
            ["targetRefusal"] = Result(DebloatCliFormat.TargetRefusal("FPM",
                "No local profile matches 'nobody'. Refresh the profile list and try again.")),
            ["unknownTweaks"] = Result(DebloatCliFormat.UnknownTweaks("FPM", new[] { "bad.one", "bad.two" })),
            ["customNeedsTweaks"] = Result(DebloatCliFormat.CustomNeedsTweaks("FPM")),
            ["planLines"] = Array(DebloatCliFormat.PlanLines(target, plan)),
            ["dryRun"] = Result(DebloatCliFormat.DryRun("FPM", target, plan)),
            ["nothingToApply"] = Result(DebloatCliFormat.NothingToApply("FPM", target, skipped)),
            ["prompt"] = DebloatCliFormat.Prompt(plan.Items.Count(i => i.IsRunnable), target.DisplayName),
            ["declined"] = Result(DebloatCliFormat.Declined("FPM", target, plan)),
            ["appliedLine"] = DebloatCliFormat.AppliedLine("Taskbar search"),
            ["completed"] = Result(DebloatCliFormat.ApplyCompleted(
                "FPM", target, plan, new[] { "Taskbar search" }, 1, "Skipped: low-risk plan", journal)),
            ["rolledBack"] = Result(DebloatCliFormat.ApplyRolledBack(
                "FPM", target, plan, new[] { "Taskbar search" }, "boom", journal)),
            ["stoppedDeclined"] = Result(DebloatCliFormat.ApplyStopped(
                "FPM", target, plan, System.Array.Empty<string>(),
                "Administrator permission was declined before anything changed.")),
            ["stoppedFailed"] = Result(DebloatCliFormat.ApplyStopped(
                "FPM", target, plan, System.Array.Empty<string>(), "Detection failed for 'X': boom")),
        }, "DebloatCliFormat");
    }

    private static JsonObject Result(DebloatCliResult result) => new()
    {
        ["stdout"] = Array(result.Stdout),
        ["stderr"] = Array(result.Stderr),
        ["exitCode"] = result.ExitCode,
        ["prompt"] = result.Prompt,
    };

    private static JsonArray Array(IEnumerable<string> values) =>
        new(values.Select(value => (JsonNode?)JsonValue.Create(value)).ToArray());

    private static void Emit(string fileName, string area, JsonObject expected, string source)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = System.IO.Path.GetFileNameWithoutExtension(fileName),
            ["input"] = new JsonObject { ["area"] = area },
            ["expected"] = expected,
            ["source"] = source,
        };
        GoldenVectorExportIo.ExportOrCompare(fileName, GoldenVectorExportIo.ArrayJson(vector), "fpm-debloat-win");
    }

    private sealed class FixedProfiles : PCManager.Services.Debloat.IDebloatProfileService
    {
        public IReadOnlyList<DebloatUserProfile> GetProfiles() => Profiles;

        public DebloatTargetResolution Resolve(string? token) =>
            DebloatTargetResolver.Resolve(token, Profiles, "S-1-5-21-100-100", 22631);
    }
}
