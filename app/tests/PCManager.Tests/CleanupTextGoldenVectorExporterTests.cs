// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>Card V10-R2-02: cleanup text formatting golden vectors from the C# oracle.</summary>
public sealed class CleanupTextGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;

    [Fact]
    public void Text_vectors_match_committed_golden_file()
    {
        var logs = new CleanupRule
        {
            Id = "windows.logs",
            Category = "Windows cleanup",
            Application = "Windows",
            Name = "Windows log files",
            Description = "CBS logs.",
            SafetyNote = "Only the Logs folder.",
            RebuildImpact = "New logs are written.",
            Tier = CleanupTier.Caution,
            Confidence = DetectionConfidence.Verified,
            Roots = [@"{WINDOWS}\Logs"],
            RequiresElevation = true
        };
        var logsRow = new CleanupCandidate
        {
            Rule = logs,
            Roots = [@"{WINDOWS}\Logs"],
            Bytes = 2048,
            FileCount = 1234,
            FolderCount = 3
        };
        var browser = new CleanupRule
        {
            Id = "browser.edge",
            Category = "Browser & app cache",
            Application = "Microsoft Edge",
            Name = "Microsoft Edge cache",
            Description = "Cache.",
            SafetyNote = "Cookies stay.",
            RebuildImpact = "Cache refills.",
            Tier = CleanupTier.Safe,
            Confidence = DetectionConfidence.Probable,
            Roots = [@"C:\Cache\One", @"C:\Cache\Two"],
            RequiresAppClosed = true
        };
        var browserRow = new CleanupCandidate
        {
            Rule = browser,
            Roots = browser.Roots,
            Bytes = 1536,
            FileCount = 2,
            IsRunning = true
        };
        var recycle = new CleanupRule
        {
            Id = "windows.recycle-bin",
            Category = "Windows cleanup",
            Application = "Recycle Bin",
            Name = "Recycle Bin",
            Description = "Files in the bin.",
            SafetyNote = "Shell API.",
            RebuildImpact = "Cannot be restored.",
            Tier = CleanupTier.OptIn,
            Action = CleanupActionKind.EmptyRecycleBin
        };
        var recycleRow = new CleanupCandidate { Rule = recycle };
        CleanupCandidate[] rows = [logsRow, browserRow, recycleRow];

        var inputRows = new JsonArray();
        var expectedRows = new JsonArray();
        foreach (CleanupCandidate row in rows)
        {
            inputRows.Add(new JsonObject
            {
                ["rule"] = CleanupGoldenSupport.RuleJson(row.Rule),
                ["roots"] = CleanupGoldenSupport.StringArray(row.Roots),
                ["bytes"] = row.Bytes,
                ["fileCount"] = row.FileCount,
                ["folderCount"] = row.FolderCount,
                ["isSelected"] = row.IsSelected,
                ["isRunning"] = row.IsRunning
            });
            expectedRows.Add(new JsonObject
            {
                ["title"] = row.Title,
                ["category"] = row.Category,
                ["application"] = row.Application,
                ["tierText"] = row.TierText,
                ["confidenceText"] = row.ConfidenceText,
                ["isOptIn"] = row.IsOptIn,
                ["isCaution"] = row.IsCaution,
                ["sizeText"] = row.SizeText,
                ["pathText"] = row.PathText,
                ["detailText"] = row.DetailText,
                ["safetyText"] = row.SafetyText,
                ["rebuildText"] = row.RebuildText
            });
        }
        var rowVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "candidate-fields-and-text",
            ["input"] = new JsonObject { ["rows"] = inputRows },
            ["expected"] = new JsonObject { ["rows"] = expectedRows },
            ["source"] = "CleanupLogicTests.Candidate_and_result_text_match_oracle"
        };

        var resultRows = new List<CleanupCandidate>
        {
            new() { Rule = logs, Bytes = 2048, IsSelected = true },
            new() { Rule = logs, Bytes = 1024, IsSelected = true },
            new() { Rule = logs, Bytes = 0, IsSelected = true },
            new() { Rule = logs, Bytes = 4096 }
        };
        var resultInput = new JsonArray();
        foreach (CleanupCandidate row in resultRows)
        {
            resultInput.Add(new JsonObject
            {
                ["bytes"] = row.Bytes,
                ["isSelected"] = row.IsSelected
            });
        }
        var result = new CleanupScanResult { Items = resultRows, Notes = ["note"] };
        var resultVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "scan-result-totals",
            ["input"] = new JsonObject { ["rows"] = resultInput },
            ["expected"] = new JsonObject
            {
                ["selectedBytes"] = result.SelectedBytes,
                ["selectableCount"] = result.SelectableCount,
                ["totalText"] = result.TotalText,
                ["notes"] = CleanupGoldenSupport.StringArray(result.Notes)
            },
            ["source"] = "CleanupLogicTests.Candidate_and_result_text_match_oracle"
        };

        var outcomes = Enum.GetValues<CleanupItemOutcome>();
        var outcomeInput = CleanupGoldenSupport.StringArray(outcomes.Select(outcome => outcome.ToString()));
        var outcomeText = CleanupGoldenSupport.StringArray(outcomes.Select(outcome => new CleanupItemResult
        {
            Name = "x",
            PathText = "x",
            Message = "x",
            Outcome = outcome
        }.OutcomeText));
        var positive = new CleanupDriveMeasurement("C:", 1_048_576, 2_097_152);
        var negative = new CleanupDriveMeasurement("D:", 2_097_152, 1_048_576);
        var zero = new CleanupDriveMeasurement("E:", 1024, 1024);
        CleanupDriveMeasurement[] drives = [positive, negative, zero];
        var driveInput = new JsonArray();
        var driveOutput = new JsonArray();
        foreach (CleanupDriveMeasurement drive in drives)
        {
            driveInput.Add(new JsonObject
            {
                ["drive"] = drive.Drive,
                ["freeBefore"] = drive.FreeBefore,
                ["freeAfter"] = drive.FreeAfter
            });
            driveOutput.Add(new JsonObject
            {
                ["delta"] = drive.Delta,
                ["text"] = drive.Text
            });
        }
        var outcomeVector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "outcome-and-drive-text",
            ["input"] = new JsonObject
            {
                ["outcomes"] = outcomeInput,
                ["drives"] = driveInput
            },
            ["expected"] = new JsonObject
            {
                ["outcomeText"] = outcomeText,
                ["drives"] = driveOutput
            },
            ["source"] = "CleanupLogicTests.Outcome_and_drive_text_match_oracle"
        };

        CleanupGoldenSupport.ExportOrCompare(
            "cleanup-text.json",
            CleanupGoldenSupport.Serialize(new JsonArray(rowVector, resultVector, outcomeVector)));
    }
}
