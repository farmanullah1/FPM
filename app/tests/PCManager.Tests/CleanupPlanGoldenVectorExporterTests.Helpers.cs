// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Services.Cleanup;
using Xunit;

namespace PCManager.Tests;

public sealed partial class CleanupPlanGoldenVectorExporterTests
{
    private static JsonObject ApprovalVector(string name, string command, string source, params (int Number, bool Selected, CleanupTier Tier, long Bytes)[] rows)
    {
        (JsonArray inputRows, CleanupScanResult scan) = BuildScan(rows);
        CleanupCommandResult result = new CleanupCommandParser().Parse(command, scan);
        Assert.Equal(CleanupCommandKind.Approved, result.Kind);
        Assert.NotNull(result.Plan);
        var numbers = new JsonArray();
        foreach (CleanupPlanItem item in result.Plan!.Items)
        {
            numbers.Add(item.Number);
        }
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = name,
            ["input"] = new JsonObject { ["command"] = command, ["rows"] = inputRows },
            ["expected"] = new JsonObject
            {
                ["kind"] = result.Kind.ToString(),
                ["message"] = result.Message,
                ["itemNumbers"] = numbers,
                ["totalBytes"] = result.Plan.TotalBytes,
                ["totalText"] = result.Plan.TotalText
            },
            ["source"] = source
        };
    }

    private static JsonObject ClarificationVector(string name, string command, string source, params (int Number, bool Selected, CleanupTier Tier, long Bytes)[] rows)
    {
        (JsonArray inputRows, CleanupScanResult scan) = BuildScan(rows);
        CleanupCommandResult result = new CleanupCommandParser().Parse(command, scan);
        Assert.Equal(CleanupCommandKind.Clarification, result.Kind);
        Assert.Null(result.Plan);
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = name,
            ["input"] = new JsonObject { ["command"] = command, ["rows"] = inputRows },
            ["expected"] = new JsonObject
            {
                ["kind"] = result.Kind.ToString(),
                ["message"] = result.Message,
                ["itemNumbers"] = new JsonArray(),
                ["totalBytes"] = 0,
                ["totalText"] = "0 B"
            },
            ["source"] = source
        };
    }

    private static (JsonArray InputRows, CleanupScanResult Scan) BuildScan((int Number, bool Selected, CleanupTier Tier, long Bytes)[] rows)
    {
        var inputRows = new JsonArray();
        var items = new List<CleanupCandidate>();
        foreach (var row in rows)
        {
            inputRows.Add(new JsonObject
            {
                ["number"] = row.Number,
                ["isSelected"] = row.Selected,
                ["tier"] = row.Tier.ToString(),
                ["bytes"] = row.Bytes
            });
            items.Add(new CleanupCandidate
            {
                Number = row.Number,
                Rule = new CleanupRule
                {
                    Id = $"test.{row.Number}",
                    Category = "Test",
                    Application = "Test",
                    Name = $"Row {row.Number}",
                    Description = "Test rule",
                    SafetyNote = "Nothing else is touched.",
                    RebuildImpact = "Rebuilt on demand.",
                    Tier = row.Tier
                },
                Roots = [$@"C:\Fake\Root{row.Number}"],
                Bytes = row.Bytes,
                FileCount = 1,
                IsSelected = row.Selected
            });
        }
        return (inputRows, new CleanupScanResult { Items = items });
    }

    private static (int Number, bool Selected, CleanupTier Tier, long Bytes) Row(int number, bool selected, CleanupTier tier, long bytes) =>
        (number, selected, tier, bytes);

    private static CleanupItemResult Result(int number, CleanupItemOutcome outcome) => new()
    {
        Number = number,
        Name = $"Row {number}",
        PathText = @"C:\Fake\Root1",
        BytesDeleted = 0,
        BytesRemaining = 0,
        FilesDeleted = 0,
        FilesSkipped = 0,
        Outcome = outcome,
        Message = "message"
    };

    private static string Normalize(string text) => text.Replace("\r\n", "\n", StringComparison.Ordinal);

    private static string ContractsGoldenDirectory()
    {
        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            if (Directory.Exists(Path.Combine(directory.FullName, "contracts", "v1")))
            {
                return Path.Combine(directory.FullName, "contracts", "golden");
            }
            directory = directory.Parent;
        }
        throw new DirectoryNotFoundException("Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }
}
