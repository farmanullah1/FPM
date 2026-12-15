// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.Core.Cleanup;

/// <summary>Structured CLI report formatting (JSON and Markdown) for <c>--report-json</c> / <c>--report-md</c>.</summary>
public static class CleanupCliFormatter
{
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    public static string FormatScanJson(CleanupScanResult scan)
    {
        var payload = new
        {
            scannedUtc = scan.ScannedUtc,
            totalBytes = scan.Items.Sum(i => i.Bytes),
            itemCount = scan.Items.Count,
            notes = scan.Notes,
            items = scan.Items.Select(i => new
            {
                number = i.Number,
                id = i.Rule.Id,
                category = i.Category,
                name = i.Title,
                tier = i.TierText,
                bytes = i.Bytes,
                fileCount = i.FileCount,
                roots = i.Roots
            }).ToArray()
        };

        return JsonSerializer.Serialize(payload, JsonOptions);
    }

    public static string FormatScanMarkdown(CleanupScanResult scan)
    {
        var sb = new StringBuilder();
        sb.AppendLine("# FPM Cleanup Scan");
        sb.AppendLine();
        sb.AppendLine($"Total measured: {ByteFormatter.Format(scan.Items.Sum(i => i.Bytes))} across {scan.Items.Count} row(s).");
        sb.AppendLine();
        sb.AppendLine("| # | Tier | Category | Name | Size |");
        sb.AppendLine("|---|---|---|---|---|");
        foreach (CleanupCandidate item in scan.Items)
        {
            sb.AppendLine($"| {item.Number} | {item.TierText} | {item.Category} | {item.Title} | {item.SizeText} |");
        }

        return sb.ToString();
    }

    public static string FormatReportJson(CleanupReport report)
    {
        var payload = new
        {
            summary = report.Summary,
            dryRun = report.DryRun,
            expired = report.Expired,
            bytesDeleted = report.BytesDeleted,
            bytesQuarantined = report.BytesQuarantined,
            measuredFreedBytes = report.MeasuredFreedBytes,
            filesDeleted = report.FilesDeleted,
            filesSkipped = report.FilesSkipped,
            items = report.Items.Select(i => new
            {
                number = i.Number,
                name = i.Name,
                outcome = i.OutcomeText,
                bytesDeleted = i.BytesDeleted,
                bytesQuarantined = i.BytesQuarantined,
                message = i.Message
            }).ToArray()
        };

        return JsonSerializer.Serialize(payload, JsonOptions);
    }

    public static string FormatReportMarkdown(CleanupReport report)
    {
        var sb = new StringBuilder();
        sb.AppendLine("# FPM Cleanup Report");
        sb.AppendLine();
        sb.AppendLine(report.Summary);
        sb.AppendLine();
        sb.AppendLine("| # | Outcome | Name | Size |");
        sb.AppendLine("|---|---|---|---|");
        foreach (CleanupItemResult item in report.Items)
        {
            long bytes = item.BytesDeleted > 0 ? item.BytesDeleted : item.BytesQuarantined;
            string size = bytes > 0 ? ByteFormatter.Format(bytes) : "—";
            sb.AppendLine($"| {item.Number} | {item.OutcomeText} | {item.Name} | {size} |");
        }

        return sb.ToString();
    }
}
