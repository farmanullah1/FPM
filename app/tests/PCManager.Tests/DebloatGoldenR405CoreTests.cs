// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Debloat;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R4-05: Windows debloat catalog, planner and presets.</summary>
public sealed class DebloatGoldenR405CoreTests
{
    private static readonly JsonSerializerOptions Web = new(JsonSerializerDefaults.Web);
    private static readonly DebloatCatalog Catalog = DebloatCatalogLoader.LoadEmbedded();

    [Fact]
    public void Catalog_and_validator_vectors_match_the_oracle()
    {
        var validatorCases = new JsonArray();
        AddValidation(validatorCases, "valid-embedded", "valid", Catalog);
        AddValidation(validatorCases, "tampered-path", "path-run", Mutate(c => c.Tweaks[0].Actions[0].Path = "Run"));
        AddValidation(validatorCases, "protected-app", "protected-app", Mutate(c => c.Apps[0].Id = "Microsoft.SecHealthUI"));
        AddValidation(validatorCases, "duplicate-id", "duplicate-id", Mutate(c => c.Tweaks.Add(new DebloatTweak
        {
            Id = c.Tweaks[0].Id, Category = c.Tweaks[0].Category, Title = "Duplicate", Risk = "Low",
            AppliesTo = "CurrentUser",
            Actions = { new RegistryDeleteAction { Hive = "HKCU", Path = "Software\\X", RegistryName = "Y" } },
            Revert = { new RegistryDeleteAction { Hive = "HKCU", Path = "Software\\X", RegistryName = "Y" } },
            Detect = { new RegistryAbsentProbe { Hive = "HKCU", Path = "Software\\X", RegistryName = "Y" } },
        })));
        Emit("debloat-catalog.json", "debloat-catalog", new JsonObject
        {
            ["version"] = Catalog.Version,
            ["source"] = Catalog.Source,
            ["generatedBy"] = Catalog.GeneratedBy,
            ["categoryNames"] = Array(Catalog.Categories.Select(c => c.Name)),
            ["tweakIds"] = Array(Catalog.Tweaks.Select(t => t.Id)),
            ["tweakCount"] = Catalog.Tweaks.Count,
            ["appCount"] = Catalog.Apps.Count,
            ["appSelectedByDefault"] = Catalog.Apps.Count(a => a.SelectedByDefault),
            ["appPresetNames"] = Array(Catalog.AppPresets.Select(p => p.Name)),
            ["excludedFeatureIds"] = Array(Catalog.ExcludedFeatures.Select(f => f.FeatureId)),
            ["protectedPackages"] = Array(DebloatCatalogValidator.ProtectedPackages),
            ["allowedHives"] = Array(DebloatCatalogValidator.AllowedHives),
            ["allowedValueTypes"] = Array(DebloatCatalogValidator.AllowedValueTypes),
            ["validatorCases"] = validatorCases,
        }, "DebloatCatalogLoader, DebloatCatalogValidator");
    }

    [Fact]
    public void Planner_vectors_match_the_oracle()
    {
        var cases = new JsonArray();
        AddPlan(cases, "embedded-conflict", Catalog,
            new[] { "win11debloat.DisableStartRecommended", "win11debloat.DisableStartAllApps" }, 22631, true);
        AddPlan(cases, "embedded-mixed-gates", Catalog,
            new[] { "win11debloat.DisableStartRecommended", "win11debloat.DisableWidgets", "win11debloat.Unknown" }, 19045, false);
        AddPlan(cases, "synthetic-order-conflict-os", SyntheticPlanCatalog(),
            new[] { "z.tweak", "a.tweak", "b.tweak", "protected", "keydel", "appx", "missing" }, 22000, true);
        Emit("debloat-planner-embedded.json", "debloat-planner-embedded", new JsonObject
        {
            ["cases"] = new JsonArray(cases[0]!.DeepClone(), cases[1]!.DeepClone()),
        }, "DebloatPlanner, DebloatConflicts");
        Emit("debloat-planner-synthetic.json", "debloat-planner-synthetic", new JsonObject
        {
            ["cases"] = new JsonArray(cases[2]!.DeepClone()),
        }, "DebloatPlanner, DebloatConflicts");
    }

    [Fact]
    public void Preset_and_preset_file_vectors_match_the_oracle()
    {
        var definitions = new JsonArray();
        foreach (DebloatPreset definition in DebloatPresetCatalog.All)
        {
            definitions.Add(new JsonObject
            {
                ["id"] = definition.Id,
                ["name"] = definition.Name,
                ["description"] = definition.Description,
            });
        }

        var selections = new JsonArray();
        foreach (DebloatPreset definition in DebloatPresetCatalog.All)
        {
            selections.Add(new JsonObject
            {
                ["id"] = definition.Id,
                ["tweakIds"] = Array(DebloatPresetCatalog.Select(Catalog, definition.Id)),
            });
        }

        var parseCases = new JsonArray();
        AddPresetParse(parseCases, "roundtrip", Catalog,
            "{\"version\":1,\"tweaks\":[\"win11debloat.DisableStartRecommended\",\"win11debloat.Missing\"],\"apps\":[\"app.missing\"]}");
        AddPresetParse(parseCases, "version-error", Catalog,
            "{\"version\":2,\"tweaks\":[\"win11debloat.DisableStartRecommended\"],\"apps\":[]}");
        AddPresetParse(parseCases, "duplicates", Catalog,
            "{\"version\":1,\"tweaks\":[\"a\",\"a\",\"b\"],\"apps\":[\"x\",\"x\"]}");

        Emit("debloat-presets.json", "debloat-presets", new JsonObject
        {
            ["definitions"] = definitions,
            ["selections"] = selections,
            ["serialize"] = DebloatPresetFile.Serialize(
                new[] { "win11debloat.HideMusic", "win11debloat.DisableStartRecommended", "win11debloat.HideMusic" },
                new[] { "Microsoft.549981C3F5F10" }).Replace("\r\n", "\n", StringComparison.Ordinal),
            ["parseCases"] = parseCases,
        }, "DebloatPresetCatalog, DebloatPresetFile");
    }

    private static DebloatCatalog Mutate(Action<DebloatCatalog> change)
    {
        var copy = JsonSerializer.Deserialize<DebloatCatalog>(JsonSerializer.Serialize(Catalog, Web), Web) ?? new();
        change(copy);
        return copy;
    }

    private static DebloatCatalog SyntheticPlanCatalog()
    {
        var a = new RegistrySetAction { Hive = "HKCU", Path = "Software\\A", RegistryName = "One", ValueType = "DWord", Value = JsonSerializer.SerializeToElement(1u) };
        var b = new RegistrySetAction { Hive = "HKCU", Path = "Software\\A", RegistryName = "One", ValueType = "DWord", Value = JsonSerializer.SerializeToElement(2u) };
        var probeA = new RegistryEqualsProbe { Hive = "HKCU", Path = "Software\\A", RegistryName = "One", ValueType = "DWord", Value = JsonSerializer.SerializeToElement(1u) };
        var probeB = new RegistryEqualsProbe { Hive = "HKCU", Path = "Software\\A", RegistryName = "One", ValueType = "DWord", Value = JsonSerializer.SerializeToElement(2u) };
        DebloatTweak atweak = Tweak("a.tweak", "Alpha", "Medium", new DebloatAction[] { a }, new DebloatProbe[] { probeA });
        atweak.RequiresReboot = true;
        return new DebloatCatalog
        {
            Version = "1.0",
            Categories = new() { new() { Id = "a", Name = "Alpha" }, new() { Id = "b", Name = "Beta" } },
            Tweaks = new()
            {
                Tweak("z.tweak", "Beta", "Low", new DebloatAction[] { b }, new DebloatProbe[] { probeB }),
                atweak,
                Tweak("b.tweak", "Alpha", "Low", new DebloatAction[] { a }, new DebloatProbe[] { probeA }),
                Tweak("protected", "Beta", "Low",
                    new DebloatAction[] { new AppxRemoveAction { PackageId = "Microsoft.SecHealthUI" } },
                    new DebloatProbe[] { new AppxAbsentProbe { PackageId = "Microsoft.SecHealthUI" } }),
                Tweak("keydel", "Beta", "Low",
                    new DebloatAction[] { new RegistryKeyDeleteAction { Hive = "HKCU", Path = "Software\\X" } },
                    new DebloatProbe[] { new RegistryKeyAbsentProbe { Hive = "HKCU", Path = "Software\\X" } }),
                Tweak("appx", "Beta", "Low",
                    new DebloatAction[] { new AppxRemoveAction { PackageId = "Other.App" } },
                    new DebloatProbe[] { new AppxAbsentProbe { PackageId = "Other.App" } }),
            },
        };
    }

    private static DebloatTweak Tweak(string id, string category, string risk, DebloatAction[] actions, DebloatProbe[] probes) => new()
    {
        Id = id, Category = category, Title = id, Risk = risk, AppliesTo = "CurrentUser",
        Actions = actions.ToList(), Revert = actions.ToList(), Detect = probes.ToList(),
    };

    private static void AddValidation(JsonArray cases, string name, string mutation, DebloatCatalog catalog) =>
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["mutation"] = mutation,
            ["errors"] = Array(DebloatCatalogValidator.Validate(catalog)),
        });

    private static void AddPlan(JsonArray cases, string name, DebloatCatalog catalog, string[] ids, int build, bool win11)
    {
        DebloatPlan plan = DebloatPlanner.Plan(catalog, ids, build, win11);
        var items = new JsonArray();
        foreach (DebloatPlanItem item in plan.Items)
        {
            items.Add(new JsonObject
            {
                ["id"] = item.Tweak.Id,
                ["status"] = item.Status.ToString(),
                ["reason"] = item.Reason,
            });
        }

        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["input"] = new JsonObject
            {
                ["source"] = catalog == Catalog ? "embedded" : "inline",
                ["catalog"] = catalog == Catalog ? null : JsonSerializer.SerializeToNode(catalog, Web),
                ["tweakIds"] = Array(ids),
                ["osBuild"] = build,
                ["isWindows11"] = win11,
            },
            ["expected"] = new JsonObject
            {
                ["items"] = items,
                ["runnableIds"] = Array(plan.Runnable.Select(t => t.Id)),
                ["requiresReboot"] = plan.RequiresReboot,
                ["requiresExplorerRestart"] = plan.RequiresExplorerRestart,
                ["hasHighRisk"] = plan.HasHighRisk,
            },
        });
    }

    private static void AddPresetParse(JsonArray cases, string name, DebloatCatalog catalog, string input)
    {
        try
        {
            DebloatPresetImport parsed = DebloatPresetFile.Parse(input, catalog);
            cases.Add(new JsonObject
            {
                ["name"] = name,
                ["input"] = input,
                ["success"] = true,
                ["error"] = null,
                ["tweakIds"] = Array(parsed.TweakIds),
                ["appIds"] = Array(parsed.AppIds),
                ["warnings"] = Array(parsed.Warnings),
            });
        }
        catch (Exception ex) when (ex is InvalidDataException or JsonException)
        {
            cases.Add(new JsonObject
            {
                ["name"] = name,
                ["input"] = input,
                ["success"] = false,
                ["error"] = ex.Message,
                ["tweakIds"] = null,
                ["appIds"] = null,
                ["warnings"] = null,
            });
        }
    }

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
}
