// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-05: emits the Deep cleanup window and Storage page pure text vectors from the
/// C# oracle (`DeepCleanupViewModel`, `DeepCleanupItems`) and fails when the committed file
/// differs. Only deterministic strings are recorded (no local timezone output).
/// </summary>
public sealed class DeepCleanupGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly DateTime FixedTime = new(2026, 1, 1, 0, 0, 0, DateTimeKind.Utc);

    [Fact]
    public void DeepCleanup_vectors_match_committed_golden_file()
    {
        CleanupGoldenSupport.ExportOrCompare("deep-cleanup-window.json", BuildFile());
    }

    private static string BuildFile()
    {
        var vectors = new JsonArray { WindowVector(), ReportVector() };
        return CleanupGoldenSupport.Serialize(vectors);
    }

    private static JsonObject WindowVector()
    {
        CleanupCandidate[] rows =
        [
            Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 100, @"C:\Cache\one"),
            Candidate(2, "Windows cleanup", "windows.update", CleanupTier.Caution, 200,
                @"C:\Cache\two"),
            Candidate(3, "Windows cleanup", "windows.reports", CleanupTier.Safe, 300,
                @"C:\Cache\three")
        ];
        var scanner = new GoldenScanner(new CleanupScanResult { Items = rows, ScannedUtc = FixedTime });
        DeepCleanupViewModel viewModel = CreateVm(scanner);
        Wait(viewModel.StartAsync());

        var modeMessages = new JsonArray();
        string[] modeIds = ["one-click", "windows", "browsers", "custom"];
        foreach (string id in modeIds)
        {
            viewModel.ApplyModeCommand.Execute(id);
            modeMessages.Add(viewModel.ScanStateText);
        }
        string selectionText = viewModel.SelectionText;
        string deleteButtonText = viewModel.DeleteButtonText;

        viewModel.ReviewCommand.Execute(null);
        var reviewRows = new JsonArray();
        foreach (CleanupReviewRowViewModel row in viewModel.ReviewRows)
        {
            reviewRows.Add(new JsonObject
            {
                ["numberText"] = row.NumberText,
                ["name"] = row.Name,
                ["category"] = row.Category,
                ["sizeText"] = row.SizeText,
                ["tierText"] = row.TierText,
                ["methodText"] = row.MethodText
            });
        }
        var steps = new JsonArray();
        foreach (DeepCleanupStepViewModel step in viewModel.Steps)
        {
            steps.Add(new JsonObject
            {
                ["label"] = step.Label,
                ["current"] = step.IsCurrent,
                ["done"] = step.IsDone
            });
        }
        string headline = viewModel.ReviewHeadline;
        string tierText = viewModel.ReviewTierText;
        string confirmText = viewModel.ConfirmButtonText;
        string methodNote = viewModel.MethodNote;
        viewModel.BackCommand.Execute(null);
        string cancelHint = viewModel.AdvancedHint;
        bool cancelStepOne = viewModel.Steps.Count(step => step.IsCurrent) == 1 &&
            viewModel.Steps.Single(step => step.IsCurrent).Label == "Review";

        // Path summary of a synthetic row with one root, many roots and the Recycle Bin row case.
        string singleRoot = viewModel.Groups[0].Rows[0].PathSummary;
        string singleRootPath = viewModel.Groups[0].Rows[0].OpenTarget;
        var recycleVm = CreateVm(new GoldenScanner(new CleanupScanResult
        {
            Items = [Candidate(1, "Windows cleanup", "windows.recycle-bin", CleanupTier.Safe, 10, null)],
            ScannedUtc = FixedTime
        }));
        Wait(recycleVm.StartAsync());
        string recycleBinSummary = recycleVm.Groups[0].Rows[0].PathSummary;
        var manyCandidate = DeepCleanupGoldenFakes.CandidateWithRoots(1, "Windows cleanup",
            "windows.temp", CleanupTier.Safe, 10,
            [@"C:\Cache\one", @"C:\Cache\two", @"C:\Cache\three"]);
        var manyVm = CreateVm(new GoldenScanner(new CleanupScanResult
        {
            Items = [manyCandidate],
            ScannedUtc = FixedTime
        }));
        Wait(manyVm.StartAsync());
        string manySummary = manyVm.Groups[0].Rows[0].PathSummary;
        var noRoots = new JsonArray();
        var roots = new JsonArray { singleRootPath };

        viewModel.OpenFromHealthCheck(new PCManager.Core.Cleanup.HealthCleanupRequest(
            [PCManager.Core.Health.HealthStage.Space], 3, 600));
        string healthText = viewModel.FromHealthCheckText;
        string groupSelected = viewModel.Groups[0].SelectedText;
        string expandText = viewModel.Groups[0].ExpandText;
        string whyText = viewModel.Groups[0].Rows[0].WhyText;
        string driveChip = viewModel.DriveChipText;

        var input = new JsonObject
        {
            ["modeCases"] = new JsonArray
            {
                new JsonObject { ["label"] = "One-Click", ["ticked"] = 2 },
                new JsonObject { ["label"] = "Windows", ["ticked"] = 2 },
                new JsonObject { ["label"] = "Browser & Apps", ["ticked"] = 0 },
                new JsonObject { ["label"] = "Custom", ["ticked"] = 3 }
            },
            ["selection"] = new JsonObject { ["count"] = 3, ["bytes"] = 600 },
            ["review"] = new JsonObject
            {
                ["count"] = 3,
                ["bytes"] = 600,
                ["caution"] = 1,
                ["optIn"] = 0,
                ["quarantine"] = true,
                ["isRecycleBin"] = false
            },
            ["reviewRows"] = new JsonArray
            {
                new JsonObject { ["number"] = 1, ["name"] = "Row 1", ["category"] = "Windows cleanup",
                    ["sizeBytes"] = 100, ["tier"] = "Safe" },
                new JsonObject { ["number"] = 2, ["name"] = "Row 2", ["category"] = "Windows cleanup",
                    ["sizeBytes"] = 200, ["tier"] = "Caution" },
                new JsonObject { ["number"] = 3, ["name"] = "Row 3", ["category"] = "Windows cleanup",
                    ["sizeBytes"] = 300, ["tier"] = "Safe" }
            },
            ["stepsCurrent"] = 2,
            ["pathCases"] = new JsonArray
            {
                new JsonObject { ["kind"] = "recycleBin", ["roots"] = noRoots },
                new JsonObject { ["kind"] = "single", ["roots"] = roots },
                new JsonObject { ["kind"] = "many",
                    ["roots"] = new JsonArray { @"C:\Cache\one", @"C:\Cache\two", @"C:\Cache\three" } }
            },
            ["healthCards"] = 3,
            ["groupCase"] = new JsonObject { ["selected"] = 3, ["total"] = 3 },
            ["toggles"] = new JsonObject { ["whyVisible"] = false, ["expanded"] = true },
            ["scanEmpty"] = true
        };
        var emptyVm = CreateVm(new GoldenScanner(new CleanupScanResult { Items = [], ScannedUtc = FixedTime }));
        Wait(emptyVm.StartAsync());
        string emptyScanText = emptyVm.ScanStateText;

        var expected = new JsonObject
        {
            ["modeMessages"] = modeMessages,
            ["selectionText"] = selectionText,
            ["deleteButtonText"] = deleteButtonText,
            ["reviewHeadline"] = headline,
            ["reviewTierText"] = tierText,
            ["confirmButtonText"] = confirmText,
            ["methodNote"] = methodNote,
            ["reviewRows"] = reviewRows,
            ["steps"] = steps,
            ["cancelHint"] = cancelHint,
            ["cancelStepIsReview"] = cancelStepOne,
            ["pathSummaries"] = new JsonArray { recycleBinSummary, singleRoot, manySummary },
            ["healthCheckText"] = healthText,
            ["groupSelectedText"] = groupSelected,
            ["expandText"] = expandText,
            ["whyText"] = whyText,
            ["driveChipText"] = driveChip,
            ["emptyScanText"] = emptyScanText
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "deep-cleanup-window",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "DeepCleanupTests.Opening_the_window_scans_and_ticks_the_safe_rows"
        };
    }

    private static JsonObject ReportVector()
    {
        var quarantineEntry = new QuarantineEntry("one", @"C:\Cache\one\file.bin",
            @"files\one-file.bin", FixedTime, string.Empty, 8, "windows.temp", "Quarantined by test.");
        var executor = new GoldenExecutor
        {
            DriveMeasurements = [new CleanupDriveMeasurement("C:", 1000, 2536)],
            QuarantineEntries = [quarantineEntry],
            ResultItems =
            [
                new CleanupItemResult
                {
                    Number = 1, Name = "Row 1", PathText = @"C:\Cache\one", BytesDeleted = 1536,
                    FilesDeleted = 2, Outcome = CleanupItemOutcome.Deleted, Message = "Removed."
                },
                new CleanupItemResult
                {
                    Number = 2, Name = "Row 2", PathText = @"C:\Cache\two", BytesQuarantined = 8,
                    FilesQuarantined = 1, Outcome = CleanupItemOutcome.Quarantined,
                    Message = "Moved to quarantine."
                },
                new CleanupItemResult
                {
                    Number = 3, Name = "Row 3", PathText = @"C:\Cache\three",
                    Outcome = CleanupItemOutcome.SkippedProtected, Message = "Skipped: protected root."
                }
            ],
            Summary = "Cleaned 1 items, released 1.5 KB."
        };
        var quarantine = new GoldenQuarantine();
        DeepCleanupViewModel viewModel = CreateVm(
            new GoldenScanner(new CleanupScanResult
            {
                Items = [Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 1536,
                    @"C:\Cache\one")],
                ScannedUtc = FixedTime
            }),
            executor,
            quarantine);
        Wait(viewModel.StartAsync());
        viewModel.ReviewCommand.Execute(null);
        Wait(viewModel.ConfirmCommand.ExecuteAsync(null));
        var reportRows = new JsonArray();
        foreach (CleanupReportRowViewModel row in viewModel.ReportRows)
        {
            reportRows.Add(new JsonObject
            {
                ["numberText"] = row.NumberText,
                ["name"] = row.Name,
                ["outcomeText"] = row.OutcomeText,
                ["detailText"] = row.DetailText,
                ["isSkipped"] = row.IsSkipped
            });
        }
        string freedText = viewModel.ReportFreedText;
        string skippedText = viewModel.ReportSkippedText;
        string driveText = viewModel.ReportDriveText;
        string reportText = viewModel.ReportText;
        string undoBefore = viewModel.UndoReportText;
        viewModel.UndoReportCommand.Execute(null);
        string runStatus = viewModel.RunStatus;
        string undoAfter = viewModel.UndoReportText;

        var unmeasured = new GoldenExecutor
        {
            ResultItems =
            [
                new CleanupItemResult
                {
                    Number = 1, Name = "Row 1", PathText = @"C:\Cache\one", BytesDeleted = 512,
                    FilesDeleted = 1, Outcome = CleanupItemOutcome.Deleted, Message = "Removed."
                }
            ],
            Summary = "Cleaned 1 items, released 512 B."
        };
        DeepCleanupViewModel unmeasuredVm = CreateVm(
            new GoldenScanner(new CleanupScanResult
            {
                Items = [Candidate(1, "Windows cleanup", "windows.temp", CleanupTier.Safe, 512,
                    @"C:\Cache\one")],
                ScannedUtc = FixedTime
            }),
            unmeasured);
        Wait(unmeasuredVm.StartAsync());
        unmeasuredVm.ReviewCommand.Execute(null);
        Wait(unmeasuredVm.ConfirmCommand.ExecuteAsync(null));
        string unmeasuredFreed = unmeasuredVm.ReportFreedText;
        string unmeasuredDrive = unmeasuredVm.ReportDriveText;

        var input = new JsonObject
        {
            ["items"] = new JsonArray
            {
                new JsonObject { ["number"] = 1, ["name"] = "Row 1",
                    ["outcomeText"] = "DELETED", ["deletedBytes"] = 1536, ["deletedFiles"] = 2,
                    ["quarantinedBytes"] = 0, ["quarantinedFiles"] = 0, ["message"] = "Removed.",
                    ["isSkipped"] = false },
                new JsonObject { ["number"] = 2, ["name"] = "Row 2",
                    ["outcomeText"] = "QUARANTINED", ["deletedBytes"] = 0, ["deletedFiles"] = 0,
                    ["quarantinedBytes"] = 8, ["quarantinedFiles"] = 1,
                    ["message"] = "Moved to quarantine.", ["isSkipped"] = false },
                new JsonObject { ["number"] = 3, ["name"] = "Row 3",
                    ["outcomeText"] = "SKIPPED_PROTECTED", ["deletedBytes"] = 0,
                    ["deletedFiles"] = 0, ["quarantinedBytes"] = 0, ["quarantinedFiles"] = 0,
                    ["message"] = "Skipped: protected root.", ["isSkipped"] = true }
            },
            ["driveMeasurements"] = new JsonArray
            {
                new JsonObject { ["drive"] = "C:", ["freeBefore"] = 1000, ["freeAfter"] = 2536 }
            },
            ["freedCases"] = new JsonArray
            {
                new JsonObject { ["hasMeasured"] = true, ["deletedBytes"] = 1536,
                    ["measuredBytes"] = 1536 },
                new JsonObject { ["hasMeasured"] = false, ["deletedBytes"] = 512,
                    ["measuredBytes"] = 0 }
            },
            ["skippedCount"] = 1,
            ["undo"] = new JsonObject
            {
                ["count"] = 1,
                ["beforeCompleted"] = false,
                ["afterCompleted"] = true,
                ["restored"] = 1,
                ["total"] = 1
            },
            ["summary"] = "Cleaned 1 items, released 1.5 KB."
        };
        var expected = new JsonObject
        {
            ["reportRows"] = reportRows,
            ["reportFreedText"] = freedText,
            ["reportSkippedText"] = skippedText,
            ["reportDriveText"] = driveText,
            ["reportText"] = reportText,
            ["undoBeforeText"] = undoBefore,
            ["runStatus"] = runStatus,
            ["undoAfterText"] = undoAfter,
            ["unmeasuredFreedText"] = unmeasuredFreed,
            ["unmeasuredDriveText"] = unmeasuredDrive
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "deep-cleanup-report",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "DeepCleanupTests.Exporting_the_report_writes_the_measured_report_to_the_reports_folder"
        };
    }

    private static DeepCleanupViewModel CreateVm(
        ICleanupScanner scanner,
        ICleanupExecutor? executor = null,
        IQuarantineService? quarantine = null) =>
        DeepCleanupGoldenFakes.CreateVm(scanner, executor, quarantine);

    private static void Wait(Task task) => task.GetAwaiter().GetResult();

    private static CleanupCandidate Candidate(
        int number,
        string category,
        string ruleId,
        CleanupTier tier,
        long bytes,
        string? root) => DeepCleanupGoldenFakes.Candidate(number, category, ruleId, tier, bytes, root);
}
