// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Cleanup;
using PCManager.ViewModels;

namespace PCManager.Tests;

/// <summary>Deterministic collaborators for the V10-R2-05 Deep cleanup window golden vectors.</summary>
internal static class DeepCleanupGoldenFakes
{
    public static DeepCleanupViewModel CreateVm(
        ICleanupScanner scanner,
        ICleanupExecutor? executor = null,
        IQuarantineService? quarantine = null) =>
        new(
            scanner,
            new CleanupCommandParser(),
            executor ?? new GoldenExecutor(),
            new GoldenHistory(),
            new GoldenStorage(),
            new GoldenLauncher(),
            new TestLogger(),
            quarantine: quarantine);

    public static CleanupCandidate Candidate(
        int number,
        string category,
        string ruleId,
        CleanupTier tier,
        long bytes,
        string? root) => CandidateWithRoots(number, category, ruleId, tier, bytes,
            root is null ? [] : [root]);

    public static CleanupCandidate CandidateWithRoots(
        int number,
        string category,
        string ruleId,
        CleanupTier tier,
        long bytes,
        string[] roots) => new()
    {
        Number = number,
        Bytes = bytes,
        Rule = new CleanupRule
        {
            Id = ruleId,
            Category = category,
            Application = "Windows",
            Name = $"Row {number}",
            Description = "Measured cache",
            SafetyNote = "Only cache files; nothing a person saved.",
            RebuildImpact = "The app rebuilds this cache on first use.",
            Tier = tier
        },
        Roots = roots
    };
}

internal sealed class GoldenScanner(CleanupScanResult result) : ICleanupScanner
{
    public Task<CleanupScanResult> ScanAsync(CancellationToken cancellationToken = default) =>
        Task.FromResult(result);
}

internal sealed class GoldenExecutor : ICleanupExecutor
{
    public IReadOnlyList<CleanupDriveMeasurement> DriveMeasurements { get; init; } = [];
    public IReadOnlyList<QuarantineEntry> QuarantineEntries { get; init; } = [];
    public IReadOnlyList<CleanupItemResult> ResultItems { get; init; } = [];
    public string Summary { get; init; } = "Cleaned.";

    public Task<CleanupReport> ExecuteAsync(
        CleanupPlan plan,
        bool dryRun,
        bool quarantine = false,
        CancellationToken cancellationToken = default,
        Action<CleanupItemResult>? onItemFinished = null) =>
        Task.FromResult(new CleanupReport
        {
            PlanId = plan.PlanId,
            EstimatedBytes = plan.TotalBytes,
            BytesDeleted = plan.TotalBytes,
            DriveMeasurements = DriveMeasurements,
            QuarantineEntries = QuarantineEntries,
            Items = ResultItems,
            Summary = Summary
        });
}

internal sealed class GoldenHistory : ICleanupHistoryService
{
    public string HistoryFilePath => "history.json";
    public IReadOnlyList<CleanupHistoryEntry> GetRecent(int maximum = 20) => [];
    public void Add(CleanupReport report) { }
    public void Clear() { }
}

internal sealed class GoldenStorage : IStorageService
{
    public Task<IReadOnlyList<DriveSpace>> GetDrivesAsync(CancellationToken cancellationToken = default) =>
        Task.FromResult<IReadOnlyList<DriveSpace>>([]);
    public Task<IReadOnlyList<LargeFile>> FindLargeFilesAsync(string path, long minSizeBytes,
        CancellationToken cancellationToken = default) =>
        Task.FromResult<IReadOnlyList<LargeFile>>([]);
    public bool GetStorageSenseEnabled() => false;
    public OperationResult SetStorageSenseEnabled(bool enabled) => OperationResult.Ok("unchanged");
}

internal sealed class GoldenLauncher : IToolLauncher
{
    public void Start(string fileName, string? arguments = null) { }
    public void OpenUri(string uri) { }
    public void OpenFolder(string path) { }
}

internal sealed class GoldenQuarantine : IQuarantineService
{
    public string RootPath => "quarantine";
    public string ManifestPath => "quarantine.json";
    public IReadOnlyList<QuarantineEntry> GetEntries() => [];
    public IReadOnlyList<QuarantineFileResult> QuarantineFiles(IReadOnlyList<string> filePaths,
        string ruleId, string reason) => [];
    public OperationResult Restore(string entryId) => OperationResult.Ok("restored");
    public QuarantinePurgeResult Purge(TimeSpan retention, long maximumBytes) => new(0, 0);
}
