// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Generic;
using System.Text.Json.Nodes;
using PCManager.Core.Tour;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vector for V10-R6-05: TourCatalog, TourPlan.Move, and TourViewModel state transitions.</summary>
public sealed class OnboardingTourGoldenR605Tests
{
    [Fact]
    public void Onboarding_and_tour_vectors_match_the_oracle()
    {
        var stepsJson = new JsonArray();
        foreach (TourStep step in TourCatalog.Steps)
        {
            stepsJson.Add(new JsonObject
            {
                ["id"] = step.Id,
                ["title"] = step.Title,
                ["body"] = step.Body,
                ["pageKey"] = step.PageKey,
                ["anchorKey"] = step.AnchorKey,
            });
        }

        var unavailable = new HashSet<string> { "health", "storage" };
        var moveCases = new JsonArray
        {
            MoveCase("next-from-0-skips-health", 0, 1, unavailable),
            MoveCase("next-from-2-skips-storage", 2, 1, unavailable),
            MoveCase("back-from-4-skips-storage", 4, -1, unavailable),
            MoveCase("zero-direction", 0, 0, unavailable),
            MoveCase("past-end", TourCatalog.Steps.Count - 1, 1, unavailable),
            MoveCase("before-start", 0, -1, unavailable),
        };

        var vm = new TourViewModel();
        vm.Start();
        string startProgress = vm.ProgressText;
        string startNextLabel = vm.NextLabel;
        bool startIsFirst = vm.IsFirst;
        bool startIsLast = vm.IsLast;
        vm.GoTo(TourCatalog.Steps.Count - 1);
        string lastProgress = vm.ProgressText;
        string lastNextLabel = vm.NextLabel;
        bool lastIsLast = vm.IsLast;
        vm.GoNext();
        bool closedAfterFinish = !vm.IsOpen;

        var root = new JsonObject
        {
            ["schema"] = 1,
            ["steps"] = stepsJson,
            ["unavailableAnchors"] = new JsonArray("health", "storage"),
            ["moveCases"] = moveCases,
            ["vmStates"] = new JsonObject
            {
                ["startProgress"] = startProgress,
                ["startNextLabel"] = startNextLabel,
                ["startIsFirst"] = startIsFirst,
                ["startIsLast"] = startIsLast,
                ["lastProgress"] = lastProgress,
                ["lastNextLabel"] = lastNextLabel,
                ["lastIsLast"] = lastIsLast,
                ["closedAfterFinish"] = closedAfterFinish,
            },
        };

        GoldenVectorExportIo.ExportOrCompare(
            "onboarding-tour.json",
            GoldenVectorExportIo.ArrayJson(new JsonObject
            {
                ["schema"] = 1,
                ["name"] = "onboarding-tour",
                ["input"] = new JsonObject { ["area"] = "onboarding-tour" },
                ["expected"] = root,
                ["source"] = "app/tests/PCManager.Tests/OnboardingTourGoldenR605Tests.cs",
            }),
            "fpm-onboarding");
    }

    private static JsonObject MoveCase(string name, int from, int dir, HashSet<string> unavailable) => new()
    {
        ["name"] = name,
        ["from"] = from,
        ["direction"] = dir,
        ["result"] = TourPlan.Move(TourCatalog.Steps, from, dir, unavailable),
    };
}
