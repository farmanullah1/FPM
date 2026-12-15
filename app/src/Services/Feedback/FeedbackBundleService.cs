// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using PCManager.Core;
using PCManager.Core.Feedback;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Feedback;

/// <summary>
/// FB-01: writes a Markdown bundle plus an optional screenshot under the FPM data folder. The
/// source screenshot is copied; the original is never changed or uploaded.
/// </summary>
public sealed class FeedbackBundleService : IFeedbackBundleService
{
    private readonly string _root;

    public FeedbackBundleService(string? dataRoot = null)
        => _root = dataRoot ?? AppInfo.DataFolder;

    public FeedbackBundleResult Save(FeedbackDraft draft, string diagnosticSummary)
    {
        string folder = Path.Combine(_root, "feedback");
        Directory.CreateDirectory(folder);

        DateTimeOffset now = DateTimeOffset.Now;
        string stem = $"feedback-{now:yyyyMMdd-HHmmss}";
        string filePath = UniquePath(folder, stem, ".md");
        string? screenshotName = null;
        bool screenshotCopied = false;
        string? screenshotNote = null;

        if (!string.IsNullOrWhiteSpace(draft.ScreenshotPath))
        {
            if (FeedbackComposer.IsSupportedScreenshot(draft.ScreenshotPath))
            {
                string extension = Path.GetExtension(draft.ScreenshotPath).ToLowerInvariant();
                screenshotName = $"screenshot{extension}";
                string target = UniquePath(folder, stem + "-screenshot", extension);

                try
                {
                    File.Copy(draft.ScreenshotPath, target, overwrite: false);
                    screenshotName = Path.GetFileName(target);
                    screenshotCopied = true;
                }
                catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
                {
                    screenshotNote = "The screenshot could not be copied: " + ex.Message;
                }
            }
            else
            {
                screenshotNote =
                    "The screenshot was not copied because it is missing, over 20 MB or not a " +
                    "PNG, JPEG or WebP file.";
            }
        }

        string markdown = FeedbackComposer.BuildBundleMarkdown(
            draft, diagnosticSummary, screenshotName, now);
        File.WriteAllText(filePath, markdown);

        string message = screenshotNote is null
            ? $"Saved the feedback bundle. Nothing was uploaded. {filePath}"
            : $"Saved the feedback text. {screenshotNote} {filePath}";

        return new FeedbackBundleResult(
            folder,
            filePath,
            screenshotCopied,
            screenshotCopied ? screenshotName : null,
            message);
    }

    private static string UniquePath(string folder, string stem, string extension)
    {
        string path = Path.Combine(folder, stem + extension);

        for (int index = 2; File.Exists(path); index++)
        {
            path = Path.Combine(folder, $"{stem}-{index}{extension}");
        }

        return path;
    }
}
