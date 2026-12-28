// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.Json.Nodes;
using System.Threading.Tasks;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Core.Tools;
using PCManager.Services.Abstractions;
using PCManager.Services.Notifications;
using PCManager.Services.Toolbox;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-12: emits the offline text tool, notification centre and capture-tool vectors from
/// the C# oracle and fails on a mismatch.
/// </summary>
public sealed class CaptureGoldenVectorExporterTests
{
    private static void Emit(string fileName, string behaviour, JsonObject expected, string source)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = behaviour,
            ["input"] = new JsonObject { ["area"] = behaviour },
            ["expected"] = expected,
            ["source"] = "PCManager.Tests.CaptureGoldenVectorExporterTests." + source
        };
        GoldenVectorExportIo.ExportOrCompare(fileName, GoldenVectorExportIo.ArrayJson(vector));
    }

    [Fact]
    public void Text_tools_vectors_match_committed_golden_file()
    {
        (string Input, bool Remove, bool Collapse, TextCaseChange Case)[] textCases =
        [
            ("  hello   world \n next  line  ", false, true, TextCaseChange.Keep),
            ("  hello   world \n next  line  ", true, true, TextCaseChange.Title),
            ("a\tb\r\nc\rd\n", false, false, TextCaseChange.Keep),
            ("a\tb\r\nc\rd\n", true, false, TextCaseChange.Keep),
            ("Mixed CASE Text", false, false, TextCaseChange.Lower),
            ("Mixed CASE Text", false, false, TextCaseChange.Upper),
            ("hello-world foo_bar", false, false, TextCaseChange.Title),
            ("", true, true, TextCaseChange.Title),
        ];
        var texts = new JsonArray();
        foreach ((string input, bool remove, bool collapse, TextCaseChange textCase) in textCases)
        {
            string output = TextCleaner.Clean(input, remove, collapse, textCase);
            texts.Add(new JsonObject
            {
                ["input"] = input,
                ["removeLineBreaks"] = remove,
                ["collapseSpaces"] = collapse,
                ["case"] = textCase.ToString(),
                ["output"] = output,
                ["status"] = $"Cleaned {input.Length} characters into {output.Length}."
            });
        }

        var categories = new JsonArray();
        foreach (UnitCategory category in UnitConverter.Categories)
        {
            var units = new JsonArray();
            foreach (UnitDefinition unit in category.Units)
            {
                units.Add(new JsonObject
                {
                    ["id"] = unit.Id,
                    ["label"] = unit.Label,
                    ["toBase"] = unit.ToBase
                });
            }
            categories.Add(new JsonObject
            {
                ["id"] = category.Id,
                ["label"] = category.Label,
                ["units"] = units
            });
        }

        (string Category, string From, string To, double Value)[] conversions =
        [
            ("length", "km", "m", 1.5),
            ("length", "m", "ft", 3),
            ("mass", "lb", "kg", 10),
            ("temperature", "c", "f", 100),
            ("temperature", "f", "c", 32),
            ("temperature", "k", "f", 273.15),
            ("data", "gb", "mb", 2),
            ("speed", "kmh", "ms", 36),
            ("volume", "l", "ml", 1),
            ("length", "m", "bogus", 1),
        ];
        var unitRows = new JsonArray();
        foreach ((string categoryId, string fromId, string toId, double value) in conversions)
        {
            bool ok = UnitConverter.TryConvert(categoryId, fromId, toId, value, out double result, out string error);
            UnitCategory? category = UnitConverter.Categories.FirstOrDefault(item => item.Id == categoryId);
            UnitDefinition? from = category?.Units.FirstOrDefault(item => item.Id == fromId);
            UnitDefinition? to = category?.Units.FirstOrDefault(item => item.Id == toId);
            string formatted = result.ToString("0.##########", CultureInfo.InvariantCulture);
            string valueText = value.ToString("0.##########", CultureInfo.InvariantCulture);
            string okStatus = ok && from is not null && to is not null
                ? $"{valueText} {from.Label} = {formatted} {to.Label}"
                : error;
            unitRows.Add(new JsonObject
            {
                ["category"] = categoryId,
                ["from"] = fromId,
                ["to"] = toId,
                ["value"] = value,
                ["ok"] = ok,
                ["result"] = ok ? formatted : "",
                ["error"] = error,
                ["status"] = okStatus
            });
        }

        (byte R, byte G, byte B)[] colors =
        [
            (0, 0, 0), (255, 255, 255), (255, 0, 0), (0, 255, 0), (0, 0, 255),
            (128, 64, 32), (1, 2, 3), (12, 200, 99), (30, 30, 30), (200, 100, 250),
        ];
        var colorRows = new JsonArray();
        foreach ((byte r, byte g, byte b) in colors)
        {
            colorRows.Add(new JsonObject
            {
                ["r"] = r,
                ["g"] = g,
                ["b"] = b,
                ["hex"] = ColorFormats.Hex(r, g, b),
                ["rgb"] = ColorFormats.Rgb(r, g, b),
                ["hsl"] = ColorFormats.Hsl(r, g, b)
            });
        }

        var cleanerJson = new JsonObject
        {
            ["textCases"] = texts,
            ["unitInputError"] = "Enter a number and choose both units.",
            ["colorPickStatus"] = "Pick a pixel to read its color.",
            ["colorCopiedStatus"] = "Color copied when you press Copy.",
        };
        Emit("text-cleaner.json", "text-cleaner", cleanerJson, "TextCleaner.Clean");
        var unitJson = new JsonObject
        {
            ["unitCategories"] = categories,
            ["conversions"] = unitRows,
            ["colors"] = colorRows,
        };
        Emit("unit-colors.json", "unit-colors", unitJson, "UnitConverter.TryConvert");
    }

    [Fact]
    public void Notification_vectors_match_committed_golden_file()
    {
        var catalog = new JsonArray();
        foreach (NotificationTypeDefinition definition in NotificationCatalog.All)
        {
            catalog.Add(new JsonObject
            {
                ["kind"] = (int)definition.Kind,
                ["label"] = definition.Label,
                ["description"] = definition.Description
            });
        }
        var routes = new JsonArray();
        foreach (NotificationTypeDefinition definition in NotificationCatalog.All)
        {
            NotificationBalloonTarget target = NotificationBalloonRoute.Resolve(definition.Kind);
            routes.Add(new JsonObject
            {
                ["kind"] = (int)definition.Kind,
                ["pageKey"] = target.PageKey,
                ["surfaceKey"] = target.FeatureSurfaceKey
            });
        }

        var service = new NotificationCenterService();
        service.Add(NotificationKind.Boost, "Boost", "First");
        service.Add(NotificationKind.Cleanup, "Cleanup finished", "128 MB released.");
        int unreadAfterTwo = service.UnreadCount;
        string topAutomation = service.Entries[0].AutomationName;
        string topLabel = service.Entries[0].KindLabel;
        bool newestFirst = service.Entries[0].Title == "Cleanup finished";
        service.MarkAllRead();
        int unreadAfterRead = service.UnreadCount;
        bool markAllChanges = service.UnreadCount == 0 && service.Entries.All(entry => entry.IsRead);

        for (int index = 0; index < 55; index++)
        {
            service.Add(NotificationKind.HealthCheck, "Health " + index, "Message " + index);
        }
        int cappedCount = service.Entries.Count;
        string cappedTop = service.Entries[0].Title;
        string cappedOldest = service.Entries[^1].Title;
        service.Clear();
        int clearedCount = service.Entries.Count;

        var expectedJson = new JsonObject
        {
            ["catalog"] = catalog,
            ["maxEntries"] = 50,
            ["routes"] = routes,
            ["unreadAfterTwo"] = unreadAfterTwo,
            ["topAutomation"] = topAutomation,
            ["topLabel"] = topLabel,
            ["newestFirst"] = newestFirst,
            ["unreadAfterRead"] = unreadAfterRead,
            ["markAllChanges"] = markAllChanges,
            ["cappedCount"] = cappedCount,
            ["cappedTop"] = cappedTop,
            ["cappedOldest"] = cappedOldest,
            ["clearedCount"] = clearedCount,
        };
        Emit("notifications.json", "notifications", expectedJson,
            "NotificationCenterService.Add");
    }

    [Fact]
    public async Task Capture_tools_vectors_match_committed_golden_file()
    {
        string temp = Path.Combine(Path.GetTempPath(), "fpm-capture-golden-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(temp);
        try
        {
            string samplePath = Path.Combine(temp, "sample.bin");
            File.WriteAllText(samplePath, "fpm golden sample");
            var hashes = new FileHashService();
            var results = new JsonArray();
            FileHashResult plain = await hashes.ComputeAsync(samplePath, "");
            FileHashResult sha256Match = await hashes.ComputeAsync(samplePath, "0x" + plain.Sha256.ToLowerInvariant());
            FileHashResult sha1Match = await hashes.ComputeAsync(samplePath, plain.Sha1[..8]);
            FileHashResult mismatch = await hashes.ComputeAsync(samplePath, "deadbeef");
            FileHashResult missing = await hashes.ComputeAsync(Path.Combine(temp, "missing.bin"), "");
            foreach (FileHashResult result in new[] { plain, sha256Match, sha1Match, mismatch, missing })
            {
                results.Add(new JsonObject
                {
                    ["success"] = result.Success,
                    ["message"] = result.Message,
                    ["sha256"] = result.Sha256,
                    ["sha1"] = result.Sha1,
                    ["md5"] = result.Md5,
                    ["matches"] = result.Matches
                });
            }

            var focus = new FocusTimerService();
            try
            {
                var focusRows = new JsonArray();
                void Snapshot(string name)
                {
                    FocusTimerSnapshot snapshot = focus.Snapshot;
                    focusRows.Add(new JsonObject
                    {
                        ["case"] = name,
                        ["running"] = snapshot.IsRunning,
                        ["complete"] = snapshot.IsComplete,
                        ["remainingSeconds"] = (int)snapshot.Remaining.TotalSeconds,
                        ["totalMinutes"] = snapshot.TotalMinutes
                    });
                }
                Snapshot("initial");
                focus.Start(25);
                Snapshot("start_25");
                focus.TogglePause();
                Snapshot("paused");
                focus.TogglePause();
                Snapshot("resumed");
                focus.Reset();
                Snapshot("reset");
                focus.Start(90);
                Snapshot("start_90");
                focus.Start(0);
                Snapshot("start_0");
                focus.Start(999);
                Snapshot("start_999");

                string input = Path.Combine(temp, "in.png");
                string existing = Path.Combine(temp, "out.png");
                File.WriteAllBytes(input, [1, 2, 3]);
                File.WriteAllBytes(existing, [1, 2, 3]);
                var images = new ImageResizeService();
                (string Case, string In, string Out, int MaxSide, int Quality)[] resizeCases =
                [
                    ("missing_input", Path.Combine(temp, "none.png"), Path.Combine(temp, "r.png"), 100, 90),
                    ("bad_extension", input, Path.Combine(temp, "r.webp"), 100, 90),
                    ("same_path", input, input, 100, 90),
                    ("output_exists", input, existing, 100, 90),
                    ("max_side_low", input, Path.Combine(temp, "r1.png"), 15, 90),
                    ("quality_low", input, Path.Combine(temp, "r2.png"), 100, 9),
                ];
                var resizeRows = new JsonArray();
                foreach ((string resizeCase, string resizeIn, string resizeOut, int maxSide, int quality) in resizeCases)
                {
                    OperationResult outcome = await images.ResizeAsync(resizeIn, resizeOut, maxSide, quality);
                    resizeRows.Add(new JsonObject
                    {
                        ["case"] = resizeCase,
                        ["success"] = outcome.Success,
                        ["message"] = outcome.Message
                    });
                }

                var expectedJson = new JsonObject
                {
                    ["sampleText"] = "fpm golden sample",
                    ["hashResults"] = results,
                    ["focus"] = focusRows,
                    ["resizeValidation"] = resizeRows,
                    ["hashReady"] = "Ready to calculate.",
                    ["hashChooseFile"] = "Choose an existing file first.",
                    ["focusReady"] = "Focus timer is ready.",
                    ["focusRunning"] = "Focus is running.",
                    ["focusComplete"] = "Focus complete.",
                    ["focusCompleteQuiet"] =
                        "Focus complete. Quiet mode is active, so no notification was raised.",
                };
                Emit("capture-tools.json", "capture-tools", expectedJson,
                    "FileHashService.ComputeAsync");
            }
            finally
            {
                focus.Dispose();
            }
        }
        finally
        {
            Directory.Delete(temp, recursive: true);
        }
    }
}
