// SPDX-License-Identifier: GPL-3.0-or-later

using System.Globalization;
using System.IO;
using System.Text;
using System.Text.RegularExpressions;
using PCManager.Core.Agents;

namespace PCManager.Core.Diagnostics;

/// <summary>
/// V9-91: builds and saves local, redacted crash reports. Never uploads or includes user names/secrets.
/// </summary>
public static partial class CrashReportFormatter
{
    [GeneratedRegex(@"[A-Za-z]:\\Users\\[^\\\r\n]+", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex WindowsUserFolderRegex();

    [GeneratedRegex(@"/(?:home|Users)/[^/\r\n]+", RegexOptions.CultureInvariant)]
    private static partial Regex PosixUserFolderRegex();

    public static string RedactText(string? value)
    {
        if (string.IsNullOrEmpty(value))
        {
            return string.Empty;
        }

        string redacted = AgentCatalog.RedactPath(value);
        redacted = WindowsUserFolderRegex().Replace(redacted, "%USERPROFILE%");
        redacted = PosixUserFolderRegex().Replace(redacted, "$HOME");
        return redacted;
    }

    public static string FormatRedacted(string source, Exception exception)
    {
        ArgumentNullException.ThrowIfNull(exception);

        var sb = new StringBuilder();
        sb.AppendLine($"{AppInfo.ProductName} {AppInfo.Version} — Local Crash Report");
        sb.AppendLine($"Timestamp (UTC): {DateTimeOffset.UtcNow.ToString("O", CultureInfo.InvariantCulture)}");
        sb.AppendLine($"Source: {source}");
        sb.AppendLine($"OS: {Environment.OSVersion.VersionString}");
        sb.AppendLine($".NET: {Environment.Version}");
        sb.AppendLine();

        Exception? current = exception;
        int depth = 0;
        while (current is not null && depth < 6)
        {
            if (depth > 0)
            {
                sb.AppendLine("--- Inner Exception ---");
            }
            sb.AppendLine($"Type: {current.GetType().FullName}");
            sb.AppendLine($"Message: {RedactText(current.Message)}");
            if (!string.IsNullOrWhiteSpace(current.StackTrace))
            {
                sb.AppendLine("StackTrace:");
                sb.AppendLine(RedactText(current.StackTrace));
            }
            current = current.InnerException;
            depth++;
        }

        return sb.ToString();
    }

    public static string WriteCrashFile(string logsFolder, string source, Exception exception)
    {
        Directory.CreateDirectory(logsFolder);
        string stamp = DateTimeOffset.UtcNow.ToString("yyyyMMdd-HHmmss-fff", CultureInfo.InvariantCulture);
        string path = Path.Combine(logsFolder, $"crash-{stamp}.txt");
        File.WriteAllText(path, FormatRedacted(source, exception), Encoding.UTF8);
        return path;
    }
}
