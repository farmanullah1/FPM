// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using System.Text.Json.Nodes;
using PCManager.Core.Elevation;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-04: emits the quarantine, cleanup-history and restore-point pure text vectors
/// from the C# oracle and fails when the committed file differs. Timestamps that depend on the
/// machine timezone are never written; only deterministic labels are covered.
/// </summary>
public sealed class CleanupQuarantineGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly DateTime FixedTime = new(2026, 1, 1, 0, 0, 0, DateTimeKind.Utc);

    [Fact]
    public void QuarantineHistory_vectors_match_committed_golden_file()
    {
        CleanupGoldenSupport.ExportOrCompare("quarantine-history.json", BuildFile());
    }

    private static string BuildFile()
    {
        var vectors = new JsonArray
        {
            EntryLabelsVector(),
            PurgeMessagesVector(),
            HistoryLabelsVector(),
            RestorePointVector()
        };
        return CleanupGoldenSupport.Serialize(vectors);
    }

    private static JsonObject EntryLabelsVector()
    {
        var entries = new[]
        {
            new QuarantineEntry("one", @"C:\Temp\cache.bin", @"files\one-cache.bin", FixedTime,
                Convert.ToHexString(System.Security.Cryptography.SHA256.HashData("payload"u8)), 7,
                "rule.dev.npm", "npm cache"),
            new QuarantineEntry("two", @"C:\Temp\big.iso", @"files\two-big.iso", FixedTime, string.Empty,
                7_340_032, "rule", "large file")
        };
        var input = new JsonArray();
        var labels = new JsonArray();
        foreach (QuarantineEntry entry in entries)
        {
            input.Add(new JsonObject
            {
                ["id"] = entry.Id,
                ["originalPath"] = entry.OriginalPath,
                ["storedPath"] = entry.StoredPath,
                ["sha256"] = entry.Sha256,
                ["bytes"] = entry.Bytes,
                ["ruleId"] = entry.RuleId,
                ["reason"] = entry.Reason
            });
            labels.Add(new JsonObject
            {
                ["name"] = entry.Name,
                ["sizeText"] = entry.SizeText,
                ["hashText"] = entry.HashText
            });
        }

        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "quarantine-entry-labels",
            ["input"] = new JsonObject { ["entries"] = input },
            ["expected"] = new JsonObject { ["labels"] = labels },
            ["source"] = "QuarantineServiceTests.Quarantine_moves_the_file_and_records_it_in_the_manifest"
        };
    }

    private static JsonObject PurgeMessagesVector()
    {
        var results = new[]
        {
            new QuarantinePurgeResult(0, 0),
            new QuarantinePurgeResult(1, 7),
            new QuarantinePurgeResult(3, 7_340_032)
        };
        var input = new JsonArray();
        var messages = new JsonArray();
        foreach (QuarantinePurgeResult result in results)
        {
            input.Add(new JsonObject
            {
                ["entriesRemoved"] = result.EntriesRemoved,
                ["bytesRemoved"] = result.BytesRemoved
            });
            messages.Add(result.Message);
        }
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "quarantine-purge-messages",
            ["input"] = new JsonObject { ["cases"] = input },
            ["expected"] = new JsonObject { ["messages"] = messages },
            ["source"] = "QuarantineModels.PurgeResult.Message"
        };
    }

    private static JsonObject HistoryLabelsVector()
    {
        var entries = new[]
        {
            new CleanupHistoryEntry(FixedTime, "plan-one", false, 4096, 4096, 3, 0, "test run"),
            new CleanupHistoryEntry(FixedTime, "plan-two", true, 2048, 0, 12, 4, "dry run")
        };
        var input = new JsonArray();
        var labels = new JsonArray();
        foreach (CleanupHistoryEntry entry in entries)
        {
            input.Add(new JsonObject
            {
                ["planId"] = entry.PlanId,
                ["dryRun"] = entry.DryRun,
                ["bytesDeleted"] = entry.BytesDeleted,
                ["filesDeleted"] = entry.FilesDeleted,
                ["filesSkipped"] = entry.FilesSkipped
            });
            string prefix = entry.CompletedText + " · ";
            string tail = entry.DisplayText.StartsWith(prefix, StringComparison.Ordinal)
                ? entry.DisplayText[prefix.Length..]
                : entry.DisplayText;
            labels.Add(new JsonObject
            {
                ["sizeText"] = entry.SizeText,
                ["modeText"] = entry.ModeText,
                ["displayTail"] = tail
            });
        }
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "history-entry-labels",
            ["input"] = new JsonObject { ["entries"] = input },
            ["expected"] = new JsonObject { ["labels"] = labels },
            ["source"] = "CleanupHistoryTests.Completed_runs_are_kept_newest_first"
        };
    }

    private static JsonObject RestorePointVector()
    {
        var points = new[]
        {
            new RestorePointInfo(7, "Farmanullah PC Manager cleanup",
                DateTime.Parse("2026-12-24T08:30:00", CultureInfo.InvariantCulture)),
            new RestorePointInfo(12, "Checkpoint", DateTime.Parse("2026-01-02T23:59:00", CultureInfo.InvariantCulture))
        };
        var input = new JsonArray();
        var texts = new JsonArray();
        foreach (RestorePointInfo point in points)
        {
            input.Add(new JsonObject
            {
                ["sequenceNumber"] = point.SequenceNumber,
                ["description"] = point.Description,
                ["createdLocal"] = point.CreatedLocal.ToString("yyyy-MM-ddTHH:mm:ss", CultureInfo.InvariantCulture)
            });
            texts.Add(point.DisplayText);
        }
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "restore-point-display-text",
            ["input"] = new JsonObject { ["points"] = input },
            ["expected"] = new JsonObject { ["texts"] = texts },
            ["source"] = "RestorePointInfo.DisplayText"
        };
    }
}
