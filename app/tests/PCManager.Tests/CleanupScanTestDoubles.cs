// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Tests;

/// <summary>Deterministic scanner collaborators for the V10-R2-02 golden vectors and tests.</summary>
internal sealed class GoldenScanCatalog(IReadOnlyList<CleanupRule> rules, IReadOnlyList<string> notes)
    : ICleanupRuleCatalog
{
    public IReadOnlyList<CleanupRule> GetRules() => rules;

    public IReadOnlyList<string> GetDiscoveryNotes() => notes;
}

internal sealed class GoldenWhitelist(IEnumerable<string> entries) : IWhitelistService
{
    private readonly string[] _entries = entries.ToArray();

    public string FilePath => "golden-whitelist.json";

    public IReadOnlyList<string> GetEntries() => _entries;

    public bool IsWhitelisted(string path) => _entries.Any(entry =>
        path.Equals(entry, StringComparison.OrdinalIgnoreCase) ||
        path.StartsWith(entry.TrimEnd('\\') + "\\", StringComparison.OrdinalIgnoreCase));

    public void Reload() { }

    public void Add(string path) { }

    public bool Remove(string path) => false;
}

internal sealed class GoldenRecycleBin(long size) : IRecycleBinService
{
    public long GetSize() => size;

    public long Empty() => 0;
}

internal sealed class GoldenLogger : IAppLogger
{
    public string LogFilePath => "golden.log";

    public List<string> Messages { get; } = [];

    public void Info(string message) => Messages.Add(message);

    public void Error(string message, Exception? exception = null) => Messages.Add(message);
}
