// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Services.Cleanup;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-02: emits the full read-only scan golden vector (ordering, root filtering,
/// running-app/tier selection, recycle bin, zero-byte row and result texts) from the C# oracle.
/// </summary>
public sealed class CleanupScanGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;

    [Fact]
    public async Task CleanupScan_vectors_match_committed_golden_file()
    {
        string root = Path.Combine(Path.GetTempPath(), "fpm-golden-scan-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(root);
        try
        {
            (string Path, int Bytes, int AgeMinutes)[] files =
            [
                ("safe/old.bin", 100, 120),
                ("safe/sub/old.log", 50, 90),
                ("caution/c.bin", 200, 120),
                ("appclosed/a.bin", 400, 120),
                ("zero/z.bin", 0, 120),
                ("blocked/x.bin", 500, 120),
                ("fresh/y.bin", 600, 5)
            ];
            WriteFiles(root, files);

            CleanupRule[] templateRules =
            [
                Rule("test.safe", CleanupTier.Safe, [@"{ROOT}\safe"], 30),
                new CleanupRule
                {
                    Id = "test.recycle",
                    Category = "Windows cleanup",
                    Application = "Recycle Bin",
                    Name = "Recycle Bin",
                    Description = "Files already in the Recycle Bin.",
                    SafetyNote = "Emptied through the shell API.",
                    RebuildImpact = "Deleted files cannot be restored.",
                    Tier = CleanupTier.Safe,
                    Action = CleanupActionKind.EmptyRecycleBin
                },
                Rule("test.caution", CleanupTier.Caution, [@"{ROOT}\caution"], 0),
                new CleanupRule
                {
                    Id = "test.app-closed",
                    Category = "Browser & app cache",
                    Application = "Test browser",
                    Name = "Test cache",
                    Description = "Cache while the app is closed.",
                    SafetyNote = "Cache only.",
                    RebuildImpact = "Cache refills.",
                    Tier = CleanupTier.Safe,
                    Confidence = DetectionConfidence.Verified,
                    Action = CleanupActionKind.DeleteContents,
                    Roots = [@"{ROOT}\appclosed"],
                    RequiresAppClosed = true,
                    ProcessName = "fpm-no-such-process"
                },
                Rule("test.zero", CleanupTier.Safe, [@"{ROOT}\zero"], 0),
                Rule("test.filtered", CleanupTier.Safe, [@"{ROOT}\blocked", @"{ROOT}\fresh"], 60)
            ];

            CleanupRule[] actualRules = templateRules
                .Select(rule => rule with
                {
                    Roots = rule.Roots.Select(path => path.Replace("{ROOT}", root, StringComparison.Ordinal)).ToArray()
                })
                .ToArray();
            string whitelist = Path.Combine(root, "blocked");
            var scanner = new CleanupScanner(
                new GoldenScanCatalog(actualRules, []),
                new GoldenWhitelist([whitelist]),
                new GoldenRecycleBin(4096),
                new GoldenLogger());

            CleanupScanResult result = await scanner.ScanAsync();

            var inputFiles = new JsonArray();
            foreach ((string relative, int bytes, int ageMinutes) in files)
            {
                inputFiles.Add(new JsonObject
                {
                    ["path"] = relative,
                    ["bytes"] = bytes,
                    ["ageMinutes"] = ageMinutes
                });
            }

            var inputRules = new JsonArray();
            foreach (CleanupRule rule in templateRules)
            {
                inputRules.Add(CleanupGoldenSupport.RuleJson(rule));
            }

            var expectedItems = new JsonArray();
            foreach (CleanupCandidate item in result.Items)
            {
                expectedItems.Add(new JsonObject
                {
                    ["number"] = item.Number,
                    ["ruleId"] = item.Rule.Id,
                    ["roots"] = CleanupGoldenSupport.StringArray(item.Roots.Select(TokenizeRoot(root))),
                    ["bytes"] = item.Bytes,
                    ["fileCount"] = item.FileCount,
                    ["folderCount"] = item.FolderCount,
                    ["isSelected"] = item.IsSelected,
                    ["isRunning"] = item.IsRunning,
                    ["sizeText"] = item.SizeText,
                    ["tierText"] = item.TierText,
                    ["confidenceText"] = item.ConfidenceText,
                    ["pathText"] = TokenizeRoot(root)(item.PathText)
                });
            }

            var vector = new JsonObject
            {
                ["schema"] = SchemaVersion,
                ["name"] = "scan-filters-orders-and-selects-rows",
                ["input"] = new JsonObject
                {
                    ["rules"] = inputRules,
                    ["files"] = inputFiles,
                    ["whitelist"] = CleanupGoldenSupport.StringArray([@"{ROOT}\blocked"]),
                    ["recycleBinBytes"] = 4096,
                    ["runningProcesses"] = new JsonArray()
                },
                ["expected"] = new JsonObject
                {
                    ["items"] = expectedItems,
                    ["notes"] = CleanupGoldenSupport.StringArray(result.Notes),
                    ["selectedBytes"] = result.SelectedBytes,
                    ["selectableCount"] = result.SelectableCount,
                    ["totalText"] = result.TotalText
                },
                ["source"] = "CleanupScannerTests.Scan_filters_orders_and_selects_rows"
            };
            CleanupGoldenSupport.ExportOrCompare(
                "scanner-scan.json",
                CleanupGoldenSupport.Serialize(new JsonArray(vector)));
        }
        finally
        {
            try { Directory.Delete(root, recursive: true); } catch { }
        }
    }

    private static CleanupRule Rule(string id, CleanupTier tier, string[] roots, int minimumAgeMinutes) => new()
    {
        Id = id,
        Category = id.StartsWith("test.filtered", StringComparison.Ordinal) ? "Filtered" : "Test cache",
        Application = "Test app",
        Name = id,
        Description = "Test rule",
        SafetyNote = "Test safety note",
        RebuildImpact = "Test rebuild",
        Tier = tier,
        Confidence = DetectionConfidence.Verified,
        Action = CleanupActionKind.DeleteContents,
        Roots = roots,
        MinimumAge = TimeSpan.FromMinutes(minimumAgeMinutes)
    };

    private static void WriteFiles(string root, (string Path, int Bytes, int AgeMinutes)[] files)
    {
        DateTime now = DateTime.UtcNow;
        foreach ((string relative, int bytes, int ageMinutes) in files)
        {
            string full = Path.Combine(root, relative.Replace('/', Path.DirectorySeparatorChar));
            Directory.CreateDirectory(Path.GetDirectoryName(full)!);
            File.WriteAllBytes(full, new byte[bytes]);
            File.SetLastWriteTimeUtc(full, now.AddMinutes(-ageMinutes));
        }
    }

    private static Func<string, string> TokenizeRoot(string root) =>
        value => value.Replace(root, "{ROOT}", StringComparison.OrdinalIgnoreCase);
}
