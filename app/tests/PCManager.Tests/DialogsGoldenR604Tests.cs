// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vector for V10-R6-04: AppLifetimePolicy, UndoToast lifetime, CrashDialog text, and PopupSourceInfo.SeenLabel.</summary>
public sealed class DialogsGoldenR604Tests
{
    [Fact]
    public void Dialogs_and_toasts_vectors_match_the_oracle()
    {
        var closeCases = new JsonArray();
        foreach (bool closeToTray in new[] { false, true })
        foreach (bool toolbarEnabled in new[] { false, true })
        foreach (bool exiting in new[] { false, true })
        {
            closeCases.Add(new JsonObject
            {
                ["closeToTray"] = closeToTray,
                ["toolbarEnabled"] = toolbarEnabled,
                ["exiting"] = exiting,
                ["action"] = AppLifetimePolicy.DecideClose(closeToTray, toolbarEnabled, exiting).ToString(),
            });
        }

        var exitCases = new JsonArray();
        foreach (ExitPreference pref in Enum.GetValues<ExitPreference>())
        foreach (bool toolbarEnabled in new[] { false, true })
        foreach (bool toolbarOnly in new[] { false, true })
        {
            exitCases.Add(new JsonObject
            {
                ["preference"] = pref.ToString(),
                ["toolbarEnabled"] = toolbarEnabled,
                ["toolbarOnly"] = toolbarOnly,
                ["action"] = AppLifetimePolicy.DecideExit(pref, toolbarEnabled, toolbarOnly).ToString(),
            });
        }

        var seenCases = new JsonArray();
        foreach (int count in new[] { 0, 1, 2, 5 })
        {
            var info = new PopupSourceInfo("example.exe", "Popup", 1234, 1, false, count);
            seenCases.Add(new JsonObject
            {
                ["seenCount"] = count,
                ["label"] = info.SeenLabel,
            });
        }

        var root = new JsonObject
        {
            ["schema"] = 1,
            ["undoToastLifetimeSecs"] = UndoToastViewModel.Lifetime.TotalSeconds,
            ["closeCases"] = closeCases,
            ["exitCases"] = exitCases,
            ["seenCases"] = seenCases,
        };

        GoldenVectorExportIo.ExportOrCompare(
            "dialogs-toasts.json",
            GoldenVectorExportIo.ArrayJson(new JsonObject
            {
                ["schema"] = 1,
                ["name"] = "dialogs-toasts",
                ["input"] = new JsonObject { ["area"] = "dialogs-toasts" },
                ["expected"] = root,
                ["source"] = "app/tests/PCManager.Tests/DialogsGoldenR604Tests.cs",
            }),
            "fpm-dialogs");
    }
}
