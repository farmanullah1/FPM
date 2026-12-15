// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using System.Text;
using PCManager.Core.Models;

namespace PCManager.Core.Feedback;

/// <summary>The user's answers and optional attachment; no diagnostic data is included by default.</summary>
public sealed record FeedbackDraft(
    string ProblemType,
    string Summary,
    string Description,
    bool IncludeDiagnostics,
    string? ScreenshotPath);

public sealed record FeedbackBundleResult(
    string FolderPath,
    string FilePath,
    bool ScreenshotCopied,
    string? ScreenshotFileName,
    string Message);

/// <summary>
/// FB-01: builds the redacted summary, the local bundle and the pre-filled issue URL. Nothing here
/// uploads, and no local path or user name enters the diagnostic text.
/// </summary>
public static class FeedbackComposer
{
    public const int MaximumIssueBodyLength = 6000;
    public const int MaximumScreenshotBytes = 20 * 1024 * 1024;

    private static readonly string[] AllowedScreenshotExtensions =
    {
        ".png", ".jpg", ".jpeg", ".webp",
    };

    public static string BuildDiagnosticSummary(
        DiagnosticsReport report,
        string version,
        string commit,
        string channel)
    {
        var text = new StringBuilder();
        text.AppendLine($"FPM version: {version}");
        text.AppendLine($"Commit: {commit}");
        text.AppendLine($"Channel: {channel}");
        text.AppendLine($"Runtime: .NET {Environment.Version} · {RuntimeInformation.OSArchitecture} · {RuntimeInformation.ProcessArchitecture}");
        text.AppendLine($"Windows: {RuntimeInformation.OSDescription}");
        text.AppendLine("Privacy: no user name, local path, settings value, token or document is included.");

        if (!report.IsAvailable)
        {
            text.AppendLine($"FPM counters: Unavailable — {report.UnavailableReason}");
            return text.ToString().TrimEnd();
        }

        text.AppendLine($"CPU: {report.CpuText}");
        text.AppendLine($"Working set: {report.WorkingSetText}");
        text.AppendLine($"Private bytes: {report.PrivateText}");
        text.AppendLine($"Threads: {report.ThreadsText}");
        text.AppendLine($"Handles: {report.HandlesText}");
        text.AppendLine($"Managed heap: {report.HeapText}");
        text.AppendLine($"Uptime: {report.UptimeText}");
        text.AppendLine($"GC: {report.CollectionsText}");
        text.AppendLine(report.SampledText);
        return text.ToString().TrimEnd();
    }

    public static string BuildBundleMarkdown(
        FeedbackDraft draft,
        string diagnosticSummary,
        string? screenshotFileName,
        DateTimeOffset createdUtc)
    {
        var text = new StringBuilder();
        text.AppendLine("# FPM feedback");
        text.AppendLine();
        text.AppendLine($"- Created: {createdUtc.ToLocalTime():yyyy-MM-dd HH:mm:ss zzz}");
        text.AppendLine($"- Problem type: {draft.ProblemType}");
        text.AppendLine($"- Summary: {draft.Summary}");
        text.AppendLine();
        text.AppendLine("## Description");
        text.AppendLine();
        text.AppendLine(draft.Description);
        text.AppendLine();

        if (draft.IncludeDiagnostics)
        {
            text.AppendLine("## Redacted diagnostic summary");
            text.AppendLine();
            text.AppendLine(diagnosticSummary);
            text.AppendLine();
        }

        if (!string.IsNullOrWhiteSpace(screenshotFileName))
        {
            text.AppendLine("## Screenshot");
            text.AppendLine();
            text.AppendLine($"Attached in this folder: {screenshotFileName}");
            text.AppendLine();
        }

        text.AppendLine("## Sharing");
        text.AppendLine();
        text.AppendLine(
            "Nothing in this folder was uploaded. Open an issue at " +
            "https://github.com/farmanullah1/FPM/issues and attach this file yourself if you choose.");
        return text.ToString().TrimEnd();
    }

    public static string BuildIssueTitle(FeedbackDraft draft) =>
        $"[{draft.ProblemType}] {draft.Summary.Trim()}";

    public static string BuildIssueBody(
        FeedbackDraft draft,
        string diagnosticSummary,
        string? screenshotFileName)
    {
        var text = new StringBuilder();
        text.AppendLine(draft.Description.Trim());
        text.AppendLine();

        if (draft.IncludeDiagnostics)
        {
            text.AppendLine("### Redacted diagnostic summary");
            text.AppendLine("```");
            text.AppendLine(diagnosticSummary);
            text.AppendLine("```");
            text.AppendLine();
        }

        if (!string.IsNullOrWhiteSpace(screenshotFileName))
        {
            text.AppendLine(
                $"A screenshot was saved locally as `{screenshotFileName}`. " +
                "Attach it to this issue yourself if it is safe to share.");
            text.AppendLine();
        }

        text.AppendLine("Created from FPM's local Feedback page. Nothing was uploaded automatically.");
        string body = text.ToString().TrimEnd();

        if (body.Length <= MaximumIssueBodyLength)
        {
            return body;
        }

        return body[..(MaximumIssueBodyLength - 40)].TrimEnd() +
               "\n\n[Body shortened by FPM to fit the issue URL.]";
    }

    public static string BuildIssueUrl(string title, string body) =>
        $"{FeedbackCatalog.NewIssueUrl}?title={Uri.EscapeDataString(title)}" +
        $"&body={Uri.EscapeDataString(body)}";

    public static bool IsSupportedScreenshot(string path)
    {
        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return false;
        }

        string extension = Path.GetExtension(path);
        bool supported = AllowedScreenshotExtensions.Any(candidate =>
            string.Equals(candidate, extension, StringComparison.OrdinalIgnoreCase));

        if (!supported)
        {
            return false;
        }

        try
        {
            return new FileInfo(path).Length <= MaximumScreenshotBytes;
        }
        catch (IOException)
        {
            return false;
        }
    }
}
