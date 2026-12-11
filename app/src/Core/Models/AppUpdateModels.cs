// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;

namespace PCManager.Core.Models;

/// <summary>One package winget reports as upgradable. Read-only until the user confirms an update.</summary>
public sealed record AppUpdateInfo(
    string Name,
    string Id,
    string InstalledVersion,
    string AvailableVersion,
    string Source);

/// <summary>
/// Result of asking winget for upgradable packages. An unavailable result always carries a
/// reason; the UI must show it instead of an empty list pretending nothing is pending.
/// </summary>
public sealed record AppUpdateScanResult(
    bool IsAvailable,
    string Message,
    IReadOnlyList<AppUpdateInfo> Updates)
{
    public static AppUpdateScanResult Available(IReadOnlyList<AppUpdateInfo> updates) =>
        new(true, updates.Count == 0
            ? "No upgradable packages were reported by winget."
            : $"{updates.Count} upgradable package(s) reported by winget.", updates);

    public static AppUpdateScanResult Unavailable(string message) =>
        new(false, message, Array.Empty<AppUpdateInfo>());
}

/// <summary>
/// Parses the table printed by <c>winget upgrade</c>. The column positions are read from the
/// header, never guessed, so package names may contain spaces and versions may contain <c>&lt;</c>.
/// Returns null when the output is not a reliable winget upgrade table.
/// </summary>
public static class WingetOutputParser
{
    public static IReadOnlyList<AppUpdateInfo>? Parse(string? output)
    {
        if (string.IsNullOrWhiteSpace(output))
        {
            return null;
        }

        string[] lines = output
            .Replace("\r\n", "\n", StringComparison.Ordinal)
            .Replace('\r', '\n')
            .Split('\n');

        int headerIndex = -1;
        for (int index = 0; index < lines.Length; index++)
        {
            string line = lines[index];
            if (line.Contains("Name", StringComparison.Ordinal) &&
                line.Contains("Id", StringComparison.Ordinal) &&
                line.Contains("Version", StringComparison.Ordinal) &&
                line.Contains("Available", StringComparison.Ordinal))
            {
                headerIndex = index;
                break;
            }
        }

        if (headerIndex < 0)
        {
            return null;
        }

        string header = lines[headerIndex];
        int idIndex = header.IndexOf("Id", StringComparison.Ordinal);
        int versionIndex = header.IndexOf("Version", StringComparison.Ordinal);
        int availableIndex = header.IndexOf("Available", StringComparison.Ordinal);

        if (idIndex <= 0 || versionIndex <= idIndex || availableIndex <= versionIndex)
        {
            return null;
        }

        int sourceIndex = header.IndexOf("Source", StringComparison.Ordinal);
        var updates = new List<AppUpdateInfo>();
        bool sawRow = false;

        for (int index = headerIndex + 1; index < lines.Length; index++)
        {
            string line = lines[index];
            string trimmed = line.Trim();

            if (trimmed.Length == 0)
            {
                if (sawRow)
                {
                    break;
                }

                continue;
            }

            if (!sawRow && trimmed.All(character => character == '-' || character == ' '))
            {
                continue;
            }

            if (trimmed.StartsWith("No installed package", StringComparison.OrdinalIgnoreCase) ||
                trimmed.StartsWith("No applicable upgrade", StringComparison.OrdinalIgnoreCase) ||
                IsFooter(trimmed))
            {
                break;
            }

            string name = Slice(line, 0, idIndex).Trim();
            string id = Slice(line, idIndex, versionIndex - idIndex).Trim();
            string installed = Slice(line, versionIndex, availableIndex - versionIndex).Trim();
            string available = Slice(
                line,
                availableIndex,
                sourceIndex > availableIndex ? sourceIndex - availableIndex : int.MaxValue).Trim();
            string source = sourceIndex > availableIndex
                ? Slice(line, sourceIndex, int.MaxValue).Trim()
                : string.Empty;

            if (name.Length == 0 || id.Length == 0 || available.Length == 0)
            {
                return null;
            }

            updates.Add(new AppUpdateInfo(name, id, installed, available, source));
            sawRow = true;
        }

        return updates;
    }

    private static bool IsFooter(string text)
    {
        string firstWord = text.Split(' ', StringSplitOptions.RemoveEmptyEntries).FirstOrDefault() ?? string.Empty;
        return int.TryParse(firstWord, NumberStyles.Integer, CultureInfo.InvariantCulture, out _) &&
               text.Contains("upgrade", StringComparison.OrdinalIgnoreCase);
    }

    private static string Slice(string value, int start, int length)
    {
        if (start >= value.Length)
        {
            return string.Empty;
        }

        int count = Math.Min(length, value.Length - start);
        return count <= 0 ? string.Empty : value.Substring(start, count);
    }
}

/// <summary>Typed winget arguments. Values are passed through <c>ArgumentList</c>, never a command string.</summary>
public static class WingetArguments
{
    public static IReadOnlyList<string> ListUpgrades { get; } =
        new[] { "upgrade", "--include-unknown", "--disable-interactivity" };

    public static IReadOnlyList<string> Upgrade(string packageId) =>
        new[] { "upgrade", "--id", packageId, "--exact", "--disable-interactivity" };
}
