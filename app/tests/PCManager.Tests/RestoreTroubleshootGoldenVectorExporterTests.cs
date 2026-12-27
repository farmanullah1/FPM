// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Elevation;
using PCManager.Core.Troubleshoot;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-07: emits the Restore/Troubleshoot pure logic vectors from the C# oracle
/// (`TroubleshootCatalog`, `TroubleshootCommandValidator`) and fails on a mismatch.
/// </summary>
public sealed class RestoreTroubleshootGoldenVectorExporterTests
{
    [Fact]
    public void Restore_and_troubleshoot_vectors_match_committed_golden_file()
    {
        var catalog = new JsonArray();
        foreach (TroubleshootFix fix in TroubleshootCatalog.All)
        {
            catalog.Add(new JsonObject
            {
                ["Id"] = fix.Id,
                ["Category"] = TroubleshootCatalog.CategoryLabel(fix.Category),
                ["Title"] = fix.Title,
                ["Explanation"] = fix.Explanation,
                ["Preview"] = fix.Preview,
                ["RequiresElevation"] = fix.RequiresElevation,
                ["HelperCommand"] = fix.HelperCommand?.ToString(),
                ["Action"] = fix.Request?.Action,
                ["ServiceName"] = fix.Request?.ServiceName,
                ["Volume"] = fix.Request?.Volume
            });
        }

        var validators = new JsonArray
        {
            Validate(HelperCommand.RunSfc, new TroubleshootRequest { Action = "VerifyOnly" }),
            Validate(HelperCommand.RunSfc, new TroubleshootRequest { Action = "ScanNow" }),
            Validate(HelperCommand.RunSfc, new TroubleshootRequest { Action = "RestoreHealth" }),
            Validate(HelperCommand.RunDism, new TroubleshootRequest { Action = "RestoreHealth" }),
            Validate(HelperCommand.RestartService, new TroubleshootRequest { ServiceName = "wuauserv" }),
            Validate(HelperCommand.RestartService, new TroubleshootRequest { ServiceName = "not-a-service" }),
            Validate(HelperCommand.ChkdskScan, new TroubleshootRequest { Volume = "c:" }),
            Validate(HelperCommand.ChkdskScan, new TroubleshootRequest { Volume = ".." })
        };

        var timeline = new JsonArray
        {
            new JsonObject
            {
                ["Id"] = "quarantine:q1", ["Type"] = "Cleanup", ["Title"] = "cache.bin",
                ["UndoAvailable"] = true, ["ActionText"] = "Restore", ["Reason"] = ""
            },
            new JsonObject
            {
                ["Id"] = "cleanup:p1", ["Type"] = "Cleanup", ["Title"] = "Cleanup run",
                ["UndoAvailable"] = false, ["ActionText"] = "View report",
                ["Reason"] = "The report can be reviewed, but permanent deletions are not reversible."
            },
            new JsonObject
            {
                ["Id"] = "restore-point:last", ["Type"] = "Restore point",
                ["Title"] = "FPM restore point request", ["UndoAvailable"] = false,
                ["ActionText"] = "Open System Protection",
                ["Reason"] = "Windows owns the restore-point list."
            }
        };

        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = "restore-troubleshoot",
            ["input"] = new JsonObject
            {
                ["category"] = "Internet",
                ["timelineType"] = "Cleanup",
                ["timelineDate"] = "Last 7 days"
            },
            ["expected"] = new JsonObject
            {
                ["catalog"] = catalog,
                ["validators"] = validators,
                ["timeline"] = timeline,
                ["cancel"] = "Fix cancelled. Nothing was run.",
                ["preview"] = "Choose a category, then review one fix.",
                ["runPrefix"] = "Running ",
                ["declined"] = "SKIPPED_ELEVATION",
                ["verified"] = "Verified",
                ["failed"] = "Failed"
            },
            ["source"] = "TroubleshootCatalog, TroubleshootCommandValidator and Restore timeline"
        };

        GoldenVectorExportIo.ExportOrCompare(
            "restore-troubleshoot.json",
            GoldenVectorExportIo.ArrayJson(vector));
    }

    private static JsonObject Validate(HelperCommand command, TroubleshootRequest request)
    {
        bool ok = TroubleshootCommandValidator.TryValidate(
            command,
            request,
            out string action,
            out string service,
            out string volume);
        return new JsonObject
        {
            ["ok"] = ok,
            ["action"] = action,
            ["service"] = service,
            ["volume"] = volume
        };
    }
}
