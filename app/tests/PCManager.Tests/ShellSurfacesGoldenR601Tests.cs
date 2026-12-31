// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Input;
using PCManager.Core.Models;
using PCManager.Core.Navigation;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vector for V10-R6-01: JumpListCatalog, TrayRoutes, GlobalHotkeys, and NotificationPolicy.</summary>
public sealed class ShellSurfacesGoldenR601Tests
{
    [Fact]
    public void Shell_surfaces_vectors_match_the_oracle()
    {
        var tasks = new JsonArray();
        foreach (JumpListTaskSpec task in JumpListCatalog.Tasks)
        {
            tasks.Add(new JsonObject
            {
                ["title"] = task.Title,
                ["arguments"] = task.Arguments,
                ["description"] = task.Description,
            });
        }

        string[][] argCases =
        [
            ["--health-check", "--no-splash"],
            ["--deep-cleanup"],
            ["--files"],
            ["--TIPS"],
            ["--toolbar-only"],
            [],
        ];
        var startupCases = new JsonArray();
        foreach (string[] args in argCases)
        {
            startupCases.Add(new JsonObject
            {
                ["args"] = new JsonArray(Array.ConvertAll(args, a => (JsonNode)JsonValue.Create(a)!)),
                ["surface"] = JumpListCatalog.ResolveStartupSurface(args),
            });
        }

        string?[] pipeInputs = ["SHOW", "SHOW:health-check", "SHOW:deep-cleanup", "SHOW:files", "SHOW:tips", "SHOW:unknown", "OTHER", null];
        var pipeCases = new JsonArray();
        foreach (string? input in pipeInputs)
        {
            bool ok = JumpListCatalog.TryParseShowPipeMessage(input, out string? surface);
            pipeCases.Add(new JsonObject
            {
                ["input"] = input,
                ["ok"] = ok,
                ["surface"] = surface,
            });
        }

        var trayPages = new JsonArray();
        foreach (TrayRoute route in TrayRoutes.Pages)
        {
            trayPages.Add(new JsonObject
            {
                ["label"] = route.Label,
                ["key"] = route.Key,
                ["iconKey"] = route.IconKey,
            });
        }

        var notifCatalog = new JsonArray();
        foreach (NotificationTypeDefinition def in NotificationCatalog.All)
        {
            NotificationBalloonTarget target = NotificationBalloonRoute.Resolve(def.Kind);
            notifCatalog.Add(new JsonObject
            {
                ["kind"] = def.Kind.ToString(),
                ["label"] = def.Label,
                ["description"] = def.Description,
                ["pageKey"] = target.PageKey,
                ["surfaceKey"] = target.FeatureSurfaceKey,
            });
        }

        var allOn = new NotificationTypeSettings();
        var boostOff = new NotificationTypeSettings { BoostEnabled = false };
        var policies = new JsonArray
        {
            PolicyJson("all-on-not-quiet", NotificationPolicy.Decide(NotificationKind.Boost, allOn, new QuietModeEvaluation(false, QuietModeTrigger.None))),
            PolicyJson("boost-off", NotificationPolicy.Decide(NotificationKind.Boost, boostOff, new QuietModeEvaluation(false, QuietModeTrigger.None))),
            PolicyJson("quiet-hours", NotificationPolicy.Decide(NotificationKind.Cleanup, allOn, new QuietModeEvaluation(true, QuietModeTrigger.QuietHours))),
            PolicyJson("fullscreen", NotificationPolicy.Decide(NotificationKind.ResourceAlerts, allOn, new QuietModeEvaluation(true, QuietModeTrigger.FullscreenApp))),
        };

        var root = new JsonObject
        {
            ["schema"] = 1,
            ["jumpListTasks"] = tasks,
            ["startupCases"] = startupCases,
            ["pipeCases"] = pipeCases,
            ["trayPages"] = trayPages,
            ["healthCheckHotkey"] = new JsonObject
            {
                ["modifiers"] = GlobalHotkeys.HealthCheck.Modifiers,
                ["virtualKey"] = GlobalHotkeys.HealthCheck.VirtualKey,
                ["display"] = GlobalHotkeys.HealthCheck.Display,
            },
            ["hotkeyKeyNames"] = new JsonObject
            {
                ["H"] = HotkeyChord.KeyName(0x48),
                ["5"] = HotkeyChord.KeyName(0x35),
                ["F1"] = HotkeyChord.KeyName(0x70),
            },
            ["notifications"] = notifCatalog,
            ["policies"] = policies,
        };

        GoldenVectorExportIo.ExportOrCompare(
            "shell-surfaces.json",
            GoldenVectorExportIo.ArrayJson(new JsonObject
            {
                ["schema"] = 1,
                ["name"] = "shell-surfaces",
                ["input"] = new JsonObject { ["area"] = "shell-surfaces" },
                ["expected"] = root,
                ["source"] = "app/tests/PCManager.Tests/ShellSurfacesGoldenR601Tests.cs",
            }),
            "fpm-shell-surfaces");
    }

    private static JsonObject PolicyJson(string name, NotificationDecision decision) => new()
    {
        ["name"] = name,
        ["shouldShow"] = decision.ShouldShow,
        ["reason"] = decision.Reason,
    };
}
