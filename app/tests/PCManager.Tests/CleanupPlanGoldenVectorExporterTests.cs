// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Services.Cleanup;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-03: emits the cleanup plan/approval, plan-freshness and report-model golden
/// vectors from the C# oracle and fails when the committed files differ. Plan ids and times are
/// never written because they come from the clock; the deterministic approval decisions,
/// messages, readiness flags and report texts are covered.
/// </summary>
public sealed partial class CleanupPlanGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void CleanupPlan_vectors_match_committed_golden_files()
    {
        foreach ((string fileName, string generated) in BuildFiles())
        {
            string path = Path.Combine(ContractsGoldenDirectory(), "fpm-cleanup", fileName);
            if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
            {
                Directory.CreateDirectory(Path.GetDirectoryName(path)!);
                File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
                Assert.True(File.Exists(path));
                continue;
            }

            Assert.True(File.Exists(path), $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
            Assert.Equal(generated, Normalize(File.ReadAllText(path)));
        }
    }

    private static IEnumerable<(string FileName, string Content)> BuildFiles()
    {
        yield return ("plan-approval.json", ApprovalFile());
        yield return ("plan-clarifications.json", ClarificationFile());
        yield return ("plan-freshness.json", FreshnessFile());
        yield return ("report-model.json", ReportModelFile());
    }

    private static string ApprovalFile()
    {
        var vectors = new JsonArray
        {
            ApprovalVector("proceed-approves-only-ticked-rows", "proceed",
                "CleanupCommandParserTests.Proceed_approves_only_ticked_rows",
                Row(1, true, CleanupTier.Safe, 1024), Row(2, false, CleanupTier.Caution, 1024), Row(3, true, CleanupTier.Safe, 2048)),
            ApprovalVector("only-accepts-comma-separated-numbers", "only 1, 2",
                "CleanupCommandParserTests.Only_accepts_comma_separated_numbers",
                Row(1, true, CleanupTier.Safe, 1024), Row(2, true, CleanupTier.Safe, 1024), Row(3, true, CleanupTier.Safe, 1024)),
            ApprovalVector("only-accepts-ranges", "only 3-7",
                "CleanupCommandParserTests.Only_accepts_ranges",
                Row(1, true, CleanupTier.Safe, 1024), Row(2, true, CleanupTier.Safe, 1024), Row(3, true, CleanupTier.Safe, 1024),
                Row(4, true, CleanupTier.Safe, 1024), Row(5, true, CleanupTier.Safe, 1024), Row(6, true, CleanupTier.Safe, 1024),
                Row(7, true, CleanupTier.Safe, 1024)),
            ApprovalVector("keep-removes-listed-rows-from-plan", "keep 1, 2",
                "CleanupCommandParserTests.Keep_removes_the_listed_rows_from_the_plan",
                Row(1, true, CleanupTier.Safe, 1024), Row(2, true, CleanupTier.Safe, 1024), Row(3, true, CleanupTier.Safe, 1024)),
            ApprovalVector("keep-does-not-add-unticked-opt-in-rows", "keep 1",
                "CleanupCommandParserTests.Keep_does_not_add_unticked_opt_in_rows",
                Row(1, true, CleanupTier.Safe, 1024), Row(2, false, CleanupTier.OptIn, 1024), Row(3, true, CleanupTier.Safe, 1024)),
            ApprovalVector("only-can-explicitly-choose-an-opt-in-row", "only 2",
                "CleanupCommandParserTests.Only_can_explicitly_choose_an_opt_in_row",
                Row(1, true, CleanupTier.Safe, 1024), Row(2, false, CleanupTier.OptIn, 2048)),
            ApprovalVector("command-is-trimmed-and-case-insensitive", "  PROCEED  ",
                "CleanupCommandParserTests.Command_is_trimmed_and_case_insensitive",
                Row(1, true, CleanupTier.Safe, 1024), Row(2, true, CleanupTier.Safe, 1024),
                Row(3, false, CleanupTier.Safe, 1024)),
            ApprovalVector("approval-message-states-count-and-size", "proceed",
                "CleanupCommandParserTests.Approval_message_states_count_and_size",
                Row(1, true, CleanupTier.Safe, 1024), Row(2, true, CleanupTier.Safe, 1024))
        };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static string ClarificationFile()
    {
        var two = new[] { Row(1, true, CleanupTier.Safe, 1024), Row(2, true, CleanupTier.Safe, 1024) };
        var vectors = new JsonArray
        {
            ClarificationVector("remove-1-and-2-is-not-a-command", "remove 1 and 2",
                "CleanupCommandParserTests.Unrecognised_or_invalid_commands_produce_no_plan", two),
            ClarificationVector("proceed-please-is-not-a-command", "proceed please",
                "CleanupCommandParserTests.Unrecognised_or_invalid_commands_produce_no_plan", two),
            ClarificationVector("only-without-numbers", "only",
                "CleanupCommandParserTests.Unrecognised_or_invalid_commands_produce_no_plan", two),
            ClarificationVector("only-number-above-the-row-count", "only 9",
                "CleanupCommandParserTests.Unrecognised_or_invalid_commands_produce_no_plan", two),
            ClarificationVector("only-zero-is-not-a-row", "only 0",
                "CleanupCommandParserTests.Unrecognised_or_invalid_commands_produce_no_plan", two),
            ClarificationVector("only-duplicate-number", "only 1, 1",
                "CleanupCommandParserTests.Unrecognised_or_invalid_commands_produce_no_plan", two),
            ClarificationVector("only-backwards-range", "only 3-2",
                "CleanupCommandParserTests.Unrecognised_or_invalid_commands_produce_no_plan",
                Row(1, true, CleanupTier.Safe, 1024), Row(2, true, CleanupTier.Safe, 1024), Row(3, true, CleanupTier.Safe, 1024)),
            ClarificationVector("only-with-word-and", "only 1 and 2",
                "CleanupCommandParserTests.Unrecognised_or_invalid_commands_produce_no_plan", two),
            ClarificationVector("empty-command-lists-the-forms", "",
                "CleanupCommandParserTests.Unrecognised_or_invalid_commands_produce_no_plan", two),
            ClarificationVector("proceed-with-nothing-ticked-is-refused", "proceed",
                "CleanupCommandParserTests.Proceed_with_nothing_ticked_is_refused",
                Row(1, false, CleanupTier.Caution, 1024), Row(2, false, CleanupTier.OptIn, 1024)),
            ClarificationVector("empty-scan-is-refused", "proceed",
                "CleanupCommandParserTests.Empty_scan_is_refused_with_clarification"),
            ClarificationVector("keep-that-leaves-nothing-is-refused", "keep 1, 2",
                "CleanupCommandParserTests.Keep_that_leaves_nothing_is_refused", two)
        };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static string FreshnessFile()
    {
        var cases = new (string Name, long ExpectedBytes, int ExpectedFiles, long ActualBytes, int ActualFiles, string Source)[]
        {
            ("unchanged-folder-is-fresh", 100L * 1024 * 1024, 1_000, 100L * 1024 * 1024, 1_000,
                "CleanupPlanFreshnessTests.Unchanged_folder_is_fresh"),
            ("ordinary-churn-within-tolerance-is-fresh", 100L * 1024 * 1024, 1_000, 103L * 1024 * 1024, 990,
                "CleanupPlanFreshnessTests.Ordinary_churn_within_tolerance_is_fresh"),
            ("material-byte-growth-is-stale", 100L * 1024 * 1024, 1_000, 120L * 1024 * 1024, 1_000,
                "CleanupPlanFreshnessTests.Material_byte_growth_is_stale"),
            ("material-file-count-change-is-stale", 100L * 1024 * 1024, 1_000, 100L * 1024 * 1024, 1_100,
                "CleanupPlanFreshnessTests.Material_file_count_change_is_stale_even_when_size_is_similar"),
            ("small-folder-uses-the-minimum-byte-tolerance", 100L * 1024, 2, 200L * 1024, 2,
                "CleanupPlanFreshnessTests.Small_folder_uses_the_minimum_byte_tolerance"),
            ("zero-baseline-does-not-invalidate-elevated-rows", 0, 0, 5L * 1024 * 1024, 12,
                "CleanupPlanFreshnessTests.An_unmeasurable_zero_baseline_does_not_invalidate_elevated_rows")
        };
        var vectors = new JsonArray();
        foreach (var c in cases)
        {
            vectors.Add(new JsonObject
            {
                ["schema"] = SchemaVersion,
                ["name"] = c.Name,
                ["input"] = new JsonObject
                {
                    ["expectedBytes"] = c.ExpectedBytes,
                    ["expectedFiles"] = c.ExpectedFiles,
                    ["actualBytes"] = c.ActualBytes,
                    ["actualFiles"] = c.ActualFiles
                },
                ["expected"] = new JsonObject
                {
                    ["stale"] = CleanupPlanFreshness.IsStale(c.ExpectedBytes, c.ExpectedFiles, c.ActualBytes, c.ActualFiles)
                },
                ["source"] = c.Source
            });
        }
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static string ReportModelFile()
    {
        CleanupItemOutcome[] outcomes = Enum.GetValues<CleanupItemOutcome>();
        var outcomeNames = new JsonArray();
        var outcomeTexts = new JsonArray();
        foreach (CleanupItemOutcome outcome in outcomes)
        {
            outcomeNames.Add(outcome.ToString());
            outcomeTexts.Add(Result(1, outcome).OutcomeText);
        }

        var driveCases = new (string Drive, long Before, long After)[]
        {
            ("C:", 1_000_000, 1_012_000),
            ("C:", 2_000_000, 1_999_000),
            ("D:", 5_000_000, 5_000_000)
        };
        var driveInput = new JsonArray();
        var driveExpected = new JsonArray();
        foreach (var c in driveCases)
        {
            driveInput.Add(new JsonObject
            {
                ["drive"] = c.Drive,
                ["freeBefore"] = c.Before,
                ["freeAfter"] = c.After
            });
            var measurement = new CleanupDriveMeasurement(c.Drive, c.Before, c.After);
            driveExpected.Add(new JsonObject
            {
                ["delta"] = measurement.Delta,
                ["text"] = measurement.Text
            });
        }

        CleanupItemOutcome[] reportOutcomes =
        [
            CleanupItemOutcome.Deleted, CleanupItemOutcome.PartiallyDeleted,
            CleanupItemOutcome.Quarantined, CleanupItemOutcome.PartiallyQuarantined,
            CleanupItemOutcome.DryRun, CleanupItemOutcome.SkippedProtected,
            CleanupItemOutcome.SkippedLocked, CleanupItemOutcome.SkippedElevation,
            CleanupItemOutcome.SkippedRunning, CleanupItemOutcome.ChangedSinceScan,
            CleanupItemOutcome.Failed
        ];
        var reportInputItems = new JsonArray();
        var reportItems = new List<CleanupItemResult>();
        for (int index = 0; index < reportOutcomes.Length; index++)
        {
            CleanupItemOutcome outcome = reportOutcomes[index];
            reportInputItems.Add(new JsonObject { ["outcome"] = outcome.ToString() });
            reportItems.Add(Result(index + 1, outcome));
        }
        var report = new CleanupReport
        {
            Items = reportItems,
            EstimatedBytes = 100_000,
            BytesDeleted = 90,
            BytesQuarantined = 40,
            FilesDeleted = 3,
            FilesQuarantined = 2,
            FilesSkipped = 5,
            DryRun = false,
            PlanId = "plan",
            Summary = "summary",
            DriveMeasurements =
            [
                new CleanupDriveMeasurement("C:", 1_000_000, 1_012_000),
                new CleanupDriveMeasurement("C:", 1_012_000, 1_010_000)
            ],
            DriveChanges = ["first", "second"]
        };
        var reportInputMeasurements = new JsonArray();
        var reportExpectedChanges = new JsonArray();
        foreach (CleanupDriveMeasurement measurement in report.DriveMeasurements)
        {
            reportInputMeasurements.Add(new JsonObject
            {
                ["drive"] = measurement.Drive,
                ["freeBefore"] = measurement.FreeBefore,
                ["freeAfter"] = measurement.FreeAfter
            });
            reportExpectedChanges.Add(measurement.Text);
        }

        var vectors = new JsonArray
        {
            new JsonObject
            {
                ["schema"] = SchemaVersion,
                ["name"] = "outcome-labels-match-oracle",
                ["input"] = new JsonObject { ["outcomes"] = outcomeNames },
                ["expected"] = new JsonObject { ["texts"] = outcomeTexts },
                ["source"] = "CleanupEngineModelsTests.OutcomeText_has_a_label_for_every_outcome"
            },
            new JsonObject
            {
                ["schema"] = SchemaVersion,
                ["name"] = "drive-measurement-texts",
                ["input"] = new JsonObject { ["cases"] = driveInput },
                ["expected"] = new JsonObject { ["results"] = driveExpected },
                ["source"] = "CleanupReportMeasurementTests.The_executor_re_measures_free_space_after_deleting_and_the_report_uses_that_measurement"
            },
            new JsonObject
            {
                ["schema"] = SchemaVersion,
                ["name"] = "report-counts-and-measured-free-space",
                ["input"] = new JsonObject
                {
                    ["items"] = reportInputItems,
                    ["measurements"] = reportInputMeasurements
                },
                ["expected"] = new JsonObject
                {
                    ["deletedItems"] = report.DeletedItems,
                    ["skippedItems"] = report.SkippedItems,
                    ["measuredFreedBytes"] = report.MeasuredFreedBytes,
                    ["hasMeasuredFreeSpace"] = report.HasMeasuredFreeSpace,
                    ["driveChanges"] = reportExpectedChanges
                },
                ["source"] = "CleanupEngineModelsTests.Report_counts_and_measured_free_space_match_oracle"
            }
        };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

}
