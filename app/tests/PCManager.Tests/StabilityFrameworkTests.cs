// SPDX-License-Identifier: GPL-3.0-or-later

using System.IO;
using System.Text.RegularExpressions;
using PCManager.Core.Diagnostics;
using PCManager.Services.Abstractions;
using PCManager.Services.Diagnostics;
using Xunit;

namespace PCManager.Tests;

public sealed class StabilityFrameworkTests
{
    private sealed class RecordingLogger : IAppLogger
    {
        public string LogFilePath => string.Empty;
        public List<string> Errors { get; } = [];
        public void Info(string message) { }
        public void Error(string message, Exception? exception = null) => Errors.Add(message);
    }

    [Fact]
    public void CrashReportFormatter_RedactsUserProfilePathsAndWritesLocalFile()
    {
        var ex = new InvalidOperationException(@"Failed reading C:\Users\alice\Documents\secret.txt");
        string report = CrashReportFormatter.FormatRedacted("TestSource", ex);

        Assert.DoesNotContain("alice", report, StringComparison.OrdinalIgnoreCase);
        Assert.Contains("%USERPROFILE%", report, StringComparison.Ordinal);
        Assert.Contains("TestSource", report, StringComparison.Ordinal);

        string tempLogs = Path.Combine(Path.GetTempPath(), $"fpm-crash-test-{Guid.NewGuid():N}");
        try
        {
            string written = CrashReportFormatter.WriteCrashFile(tempLogs, "TestSource", ex);
            Assert.True(File.Exists(written));
            string fileText = File.ReadAllText(written);
            Assert.DoesNotContain("alice", fileText, StringComparison.OrdinalIgnoreCase);
        }
        finally
        {
            if (Directory.Exists(tempLogs))
            {
                Directory.Delete(tempLogs, recursive: true);
            }
        }
    }

    [Fact]
    public async Task UiThreadWatchdog_LogsDiagnosticWhenHeartbeatStallsPastThreshold()
    {
        var logger = new RecordingLogger();
        // Drop heartbeat callbacks to simulate a frozen UI dispatcher.
        using var watchdog = new UiThreadWatchdog(
            _ => { },
            logger,
            stallThreshold: TimeSpan.FromMilliseconds(120),
            pollInterval: TimeSpan.FromMilliseconds(40));

        DateTime deadline = DateTime.UtcNow.AddSeconds(3);
        while (watchdog.StallCount == 0 && DateTime.UtcNow < deadline)
        {
            await Task.Delay(30);
        }

        Assert.True(watchdog.StallCount >= 1);
        Assert.Contains(logger.Errors, w => w.Contains("FPM was busy", StringComparison.Ordinal));
    }

    [Fact]
    public async Task UiThreadWatchdog_DoesNotWarnWhenHeartbeatsCompletePromptly()
    {
        var logger = new RecordingLogger();
        using var watchdog = new UiThreadWatchdog(
            action => action(),
            logger,
            stallThreshold: TimeSpan.FromMilliseconds(300),
            pollInterval: TimeSpan.FromMilliseconds(30));

        await Task.Delay(250);

        Assert.Equal(0, watchdog.StallCount);
        Assert.Empty(logger.Errors);
    }

    [Fact]
    public void ViewModelsAndViews_ContainNoKnownBlockingCalls()
    {
        string? repoRoot = FindRepoRoot();
        Assert.NotNull(repoRoot);

        string[] scanDirs =
        [
            Path.Combine(repoRoot!, "app", "src", "ViewModels"),
            Path.Combine(repoRoot!, "app", "src", "PCManager", "Views"),
        ];

        var forbidden = new Regex(
            @"Thread\.Sleep\s*\(|\.GetAwaiter\s*\(\s*\)\s*\.GetResult\s*\(|\.Wait\s*\(|\)\.Result\b",
            RegexOptions.CultureInvariant);

        var hits = new List<string>();
        foreach (string dir in scanDirs)
        {
            foreach (string file in Directory.EnumerateFiles(dir, "*.cs", SearchOption.AllDirectories))
            {
                string content = File.ReadAllText(file);
                Match m = forbidden.Match(content);
                if (m.Success)
                {
                    hits.Add($"{Path.GetRelativePath(repoRoot!, file)}: {m.Value}");
                }
            }
        }

        Assert.Empty(hits);
    }

    private static string? FindRepoRoot()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir is not null)
        {
            if (File.Exists(Path.Combine(dir, "app", "PCManager.sln")))
            {
                return dir;
            }
            dir = Directory.GetParent(dir)?.FullName;
        }
        return null;
    }
}
