// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-04: emits the Files page pure logic vectors from the C# oracle (`FilesClassifier`,
/// `FilesPageOrdering`, `DuplicateGroup`, `SelectableFileItem`) and fails on a mismatch.
/// </summary>
public sealed class FilesPageGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };
    private static readonly DateTime Now = new(2026, 11, 29, 12, 0, 0, DateTimeKind.Utc);

    private sealed record Spec(
        string Name,
        string Path,
        long Size,
        DateTime LastWrite,
        LargeFileCategory Category,
        string Detail,
        bool IsInstaller,
        bool IsExtracted);

    private static Spec[] Items()
    {
        DateTime at = Now;
        return
        [
            new("Alpha.mp4", @"C:\Users\A\Videos\Alpha.mp4", 500, at.AddDays(-106),
                LargeFileCategory.Video, "Video folder", false, false),
            new("alpha.zip", @"C:\Users\A\Downloads\alpha.zip", 500, at.AddDays(-4),
                LargeFileCategory.Archive, "Archive folder", false, true),
            new("Beta.iso", @"D:\Images\Beta.iso", 100, at,
                LargeFileCategory.DiskImage, "Disk image", false, false),
            new("setup.exe", @"C:\Downloads\setup.exe", 900, at.AddDays(-59),
                LargeFileCategory.Installer, "Installer", true, false),
            new("notes.txt", @"C:\Users\A\Documents\notes.txt", 100, at.AddDays(-212),
                LargeFileCategory.Other, "Notes", false, false)
        ];
    }

    private static SelectableFileItem Item(Spec spec) => new(
        spec.Name,
        spec.Path,
        spec.Size,
        spec.LastWrite,
        spec.Category,
        spec.Detail,
        spec.IsInstaller,
        spec.IsExtracted,
        () => { });

    private static JsonObject SpecNode(Spec spec) => new()
    {
        ["name"] = spec.Name,
        ["path"] = spec.Path,
        ["sizeBytes"] = spec.Size,
        ["lastWriteUtc"] = Iso(spec.LastWrite),
        ["category"] = spec.Category.ToString(),
        ["detailText"] = spec.Detail,
        ["isInstaller"] = spec.IsInstaller,
        ["isExtracted"] = spec.IsExtracted
    };

    [Fact]
    public void Files_page_vector_matches_committed_golden_file()
    {
        Spec[] items = Items();

        string[] classifyPaths =
        [
            @"C:\a\clip.MP4", "b.mkv", "c.zip", "d.7z", "e.tar.gz", "g.exe", "h.msi", "i.msixbundle",
            "j.iso", "k.vhdx", "l.png", "m", @"C:\a.b\file"
        ];
        var classifyInput = new JsonArray();
        var classifyExpected = new JsonObject();
        foreach (string path in classifyPaths)
        {
            classifyInput.Add(path);
            classifyExpected[path] = FilesClassifier.ClassifyLargeFile(path).ToString();
        }

        var extractedInput = new JsonArray(
            new JsonObject
            {
                ["path"] = @"C:\Dl\setup.zip",
                ["directories"] = new JsonArray(@"C:\Dl\setup")
            },
            new JsonObject
            {
                ["path"] = @"C:\Dl\setup.tar.gz",
                ["directories"] = new JsonArray(@"C:\Dl\setup.tar")
            },
            new JsonObject
            {
                ["path"] = @"C:\Dl\plain.zip",
                ["directories"] = new JsonArray(@"C:\Other\plain")
            },
            new JsonObject
            {
                ["path"] = @"C:\Dl\text.zip.txt",
                ["directories"] = new JsonArray(@"C:\Dl\text.zip")
            });
        var extractedExpected = new JsonArray();
        foreach (JsonNode? node in extractedInput)
        {
            string path = node!["path"]!.GetValue<string>();
            var directories = new HashSet<string>(
                node["directories"]!.AsArray().Select(item => item!.GetValue<string>()),
                StringComparer.OrdinalIgnoreCase);
            extractedExpected.Add(
                FilesClassifier.HasExtractedSibling(path, directories.Contains));
        }

        (string Name, LargeFileSort Sort)[] sortCases =
        [
            ("size", LargeFileSort.Size),
            ("name", LargeFileSort.Name),
            ("modified", LargeFileSort.Modified),
            ("location", LargeFileSort.Location)
        ];
        var sortInput = new JsonArray();
        var sortExpected = new JsonObject();
        foreach ((string name, LargeFileSort sort) in sortCases)
        {
            sortInput.Add(new JsonObject
            {
                ["name"] = name,
                ["sort"] = sort.ToString()
            });
            sortExpected[name] = Names(FilesPageOrdering.SortLargeFiles(items.Select(Item), sort));
        }

        (string Name, DownloadsFilter Filter)[] filterCases =
        [
            ("all", DownloadsFilter.All),
            ("older30", DownloadsFilter.OlderThan30Days),
            ("older90", DownloadsFilter.OlderThan90Days),
            ("older180", DownloadsFilter.OlderThan180Days),
            ("installers", DownloadsFilter.Installers),
            ("extracted", DownloadsFilter.ExtractedArchives)
        ];
        var filterInput = new JsonArray();
        var filterExpected = new JsonObject();
        foreach ((string name, DownloadsFilter filter) in filterCases)
        {
            bool Match(Spec item) => filter switch
            {
                DownloadsFilter.OlderThan30Days => (Now - item.LastWrite.ToUniversalTime()).TotalDays >= 30,
                DownloadsFilter.OlderThan90Days => (Now - item.LastWrite.ToUniversalTime()).TotalDays >= 90,
                DownloadsFilter.OlderThan180Days => (Now - item.LastWrite.ToUniversalTime()).TotalDays >= 180,
                DownloadsFilter.Installers => item.IsInstaller,
                DownloadsFilter.ExtractedArchives => item.IsExtracted,
                _ => true
            };
            filterInput.Add(new JsonObject
            {
                ["name"] = name,
                ["filter"] = filter.ToString(),
                ["nowUtc"] = Iso(Now)
            });
            filterExpected[name] = new JsonArray(
                items.Where(Match).Select(item => (JsonNode?)JsonValue.Create(item.Name)).ToArray());
        }

        (string Name, LargeFileCategory Category, LargeFileSort Sort)[] largeCases =
        [
            ("video", LargeFileCategory.Video, LargeFileSort.Size),
            ("archive", LargeFileCategory.Archive, LargeFileSort.Size),
            ("installer", LargeFileCategory.Installer, LargeFileSort.Size),
            ("diskImage", LargeFileCategory.DiskImage, LargeFileSort.Size),
            ("other", LargeFileCategory.Other, LargeFileSort.Size),
            ("allByName", LargeFileCategory.All, LargeFileSort.Name)
        ];
        var largeInput = new JsonArray();
        var largeExpected = new JsonObject();
        foreach ((string name, LargeFileCategory category, LargeFileSort sort) in largeCases)
        {
            var matching = items
                .Where(item => category == LargeFileCategory.All || item.Category == category)
                .ToList();
            largeInput.Add(new JsonObject
            {
                ["name"] = name,
                ["category"] = category.ToString(),
                ["sort"] = sort.ToString()
            });
            largeExpected[name] = Names(
                FilesPageOrdering.SortLargeFiles(matching.Select(Item), sort));
        }

        var group = new DuplicateGroup
        {
            FileSize = 2_000_000,
            Paths =
            [
                @"C:\Users\A\Videos\a.mp4",
                @"D:\Backup\a.mp4",
                @"C:\Users\A\Downloads\a.mp4"
            ],
            KeepPath = @"C:\Users\A\Videos\a.mp4"
        };
        var lastWrites = new Dictionary<string, DateTime>(StringComparer.OrdinalIgnoreCase)
        {
            [group.Paths[0]] = Now.AddDays(-9),
            [group.Paths[1]] = Now.AddDays(-4),
            [group.Paths[2]] = Now.AddDays(-14)
        };
        DateTime LastWrite(string path) => lastWrites[path];
        (string Name, DuplicateKeepRule Rule, string? Folder, bool WithClock)[] keepCases =
        [
            ("oldest", DuplicateKeepRule.Oldest, null, true),
            ("newest", DuplicateKeepRule.Newest, null, true),
            ("inFolderBackup", DuplicateKeepRule.InFolder, @"D:\Backup", true),
            ("inFolderDownloads", DuplicateKeepRule.InFolder, @"C:\Users\A\Downloads\", true),
            ("inFolderMissing", DuplicateKeepRule.InFolder, @"E:\Nowhere", true),
            ("oldestNoClock", DuplicateKeepRule.Oldest, null, false)
        ];
        var keepInput = new JsonArray();
        var keepExpected = new JsonObject();
        var lastWriteInput = new JsonObject();
        foreach ((string path, DateTime time) in lastWrites)
        {
            lastWriteInput[path] = Iso(time);
        }
        foreach ((string name, DuplicateKeepRule rule, string? folder, bool withClock) in keepCases)
        {
            keepInput.Add(new JsonObject
            {
                ["name"] = name,
                ["rule"] = rule.ToString(),
                ["preferredFolder"] = folder,
                ["withClock"] = withClock
            });
            keepExpected[name] = FilesClassifier.SelectKeepPath(
                group, rule, folder, withClock ? LastWrite : null);
        }
        var emptyGroup = new DuplicateGroup { FileSize = 10, Paths = [], KeepPath = "X" };
        keepInput.Add(new JsonObject
        {
            ["name"] = "emptyGroup",
            ["rule"] = DuplicateKeepRule.Oldest.ToString(),
            ["preferredFolder"] = null,
            ["withClock"] = true
        });
        keepExpected["emptyGroup"] = FilesClassifier.SelectKeepPath(
            emptyGroup, DuplicateKeepRule.Oldest, null, _ => Now);

        SelectableFileItem beta = Item(items[2]);
        var groupNode = new JsonObject
        {
            ["fileSize"] = group.FileSize,
            ["paths"] = new JsonArray(group.Paths.Select(path => (JsonNode?)JsonValue.Create(path)).ToArray()),
            ["keepPath"] = group.KeepPath
        };
        var duplicateGroupExpected = new JsonObject
        {
            ["wasteBytes"] = group.WasteBytes,
            ["sizeText"] = group.SizeText,
            ["wasteText"] = group.WasteText,
            ["countText"] = group.CountText,
            ["displayName"] = group.DisplayName,
            ["keepText"] = group.KeepText,
            ["extraPaths"] = new JsonArray(group.ExtraPaths.Select(path => (JsonNode?)JsonValue.Create(path)).ToArray())
        };

        var summaries = new JsonObject
        {
            ["threshold10Mb"] = $"> {ByteFormatter.Format(10L * 1024 * 1024)}",
            ["threshold100Mb"] = $"> {ByteFormatter.Format(100L * 1024 * 1024)}",
            ["threshold500Mb"] = $"> {ByteFormatter.Format(500L * 1024 * 1024)}",
            ["threshold1Gb"] = $"> {ByteFormatter.Format(1024L * 1024 * 1024)}",
            ["downloadsEmpty"] = "No files found in Downloads.",
            ["downloadsThree"] = $"3 files · {ByteFormatter.Format(5_242_880)}",
            ["largeEmpty"] = $"No files > {ByteFormatter.Format(100L * 1024 * 1024)} found.",
            ["largeTwo"] = $"2 files · {ByteFormatter.Format(3_145_728)}",
            ["duplicatesEmpty"] = "No duplicate files were found.",
            ["duplicatesTwo"] = $"2 duplicate sets · {ByteFormatter.Format(4_194_304)} wasted",
            ["selectionEmpty"] = FilesClassifier.FormatSelectionSummary(0, 0),
            ["selectionTwo"] = FilesClassifier.FormatSelectionSummary(2, 3_145_728),
            ["recycleZero"] = "Move to Recycle Bin",
            ["recycleTwo"] = $"Move to Recycle Bin (2 · {ByteFormatter.Format(2_097_152)})",
            ["reviewHeadline"] = $"Move 2 item(s) ({ByteFormatter.Format(3_145_728)}) to the Recycle Bin",
            ["reviewDuplicateLine"] = $"{group.DisplayName}: recycle {Math.Max(0, group.Paths.Count - 1)} extra(s) · keep {group.KeepPath}",
            ["reviewFileLine"] = $"{beta.Name} ({beta.SizeText}) — {beta.Path}",
            ["recycleStatusClean"] = $"Moved 2 item(s) ({ByteFormatter.Format(2_097_152)}) to the Recycle Bin.",
            ["recycleStatusSkipped"] = $"Moved 1 item(s) ({ByteFormatter.Format(1_048_576)}) to the Recycle Bin; 1 skipped."
        };
        var details = new JsonObject
        {
            ["modifiedText"] = beta.ModifiedText,
            ["automationName"] = beta.AutomationName,
            ["locationText"] = beta.LocationText,
            ["downloadsPlain"] = $"Modified {beta.LastWriteUtc.ToLocalTime():yyyy-MM-dd HH:mm}",
            ["downloadsExtracted"] = $"Modified {beta.LastWriteUtc.ToLocalTime():yyyy-MM-dd HH:mm} · Extracted folder exists (suggestion)",
            ["largeDetail"] = $"{System.IO.Path.GetDirectoryName(beta.Path)} · modified {beta.LastWriteUtc.ToLocalTime():yyyy-MM-dd HH:mm}"
        };

        var itemsNode = new JsonArray(items.Select(spec => (JsonNode?)SpecNode(spec)).ToArray());
        var orderingVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "files-ordering",
            ["input"] = new JsonObject
            {
                ["items"] = itemsNode,
                ["sorts"] = sortInput,
                ["filters"] = filterInput,
                ["largeFilters"] = largeInput
            },
            ["expected"] = new JsonObject
            {
                ["sorts"] = sortExpected,
                ["filters"] = filterExpected,
                ["largeFilters"] = largeExpected
            },
            ["source"] = "FilesPageOrdering+FilesClassifier"
        };
        GoldenVectorExportIo.ExportOrCompare("files-ordering.json", GoldenVectorExportIo.ArrayJson(orderingVector));

        var rulesVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "files-rules",
            ["input"] = new JsonObject
            {
                ["classify"] = classifyInput,
                ["extracted"] = extractedInput,
                ["keepRule"] = new JsonObject
                {
                    ["group"] = groupNode,
                    ["lastWrites"] = lastWriteInput,
                    ["cases"] = keepInput
                },
                ["timestampUtc"] = Iso(Now)
            },
            ["expected"] = new JsonObject
            {
                ["classify"] = classifyExpected,
                ["extracted"] = extractedExpected,
                ["keepRules"] = keepExpected,
                ["duplicateGroup"] = duplicateGroupExpected,
                ["summaries"] = summaries,
                ["details"] = details
            },
            ["source"] = "FilesClassifier+DuplicateGroup"
        };
        GoldenVectorExportIo.ExportOrCompare("files-rules.json", GoldenVectorExportIo.ArrayJson(rulesVector));
    }

    private static JsonArray Names(IEnumerable<SelectableFileItem> items)
    {
        var array = new JsonArray();
        foreach (SelectableFileItem item in items)
        {
            array.Add(item.Name);
        }
        return array;
    }

    private static string Iso(DateTime value) =>
        value.ToUniversalTime().ToString("yyyy-MM-dd'T'HH:mm:ss'Z'", CultureInfo.InvariantCulture);
}
