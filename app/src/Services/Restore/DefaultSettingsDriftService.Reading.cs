// SPDX-License-Identifier: GPL-3.0-or-later
using Microsoft.Win32;
using PCManager.Core.Debloat;
using PCManager.Core.Restore;

namespace PCManager.Services.Restore;

public sealed partial class DefaultSettingsDriftService
{
    private DefaultSettingsBaseline Capture()
    {
        var baseline = new DefaultSettingsBaseline
        {
            BrowserProgId = ReadProgId(HttpChoice),
            PdfProgId = ReadProgId(PdfChoice),
            ImageProgId = ReadProgId(ImageChoice),
            MailProgId = ReadProgId(MailChoice),
            ProxyEnabled = ReadDword(InternetSettings, "ProxyEnable") != 0,
            ProxyServer = ReadString(InternetSettings, "ProxyServer"),
            CapturedUtc = DateTime.UtcNow,
        };

        if (TryReadStartupIds(out IReadOnlyList<string> ids, out _))
        {
            baseline.StartupIds = ids.ToList();
            baseline.StartupInitialized = true;
        }

        try
        {
            baseline.HostsBlockedDomains = _hosts.GetState().BlockedDomains;
        }
        catch (Exception ex)
        {
            _logger.Error("Default-settings baseline hosts probe failed.", ex);
        }

        return baseline;
    }

    private DefaultSettingDrift AssociationRow(
        string id,
        string title,
        string description,
        string key,
        string baseline,
        string actionText)
    {
        string current = ReadProgId(key);
        return new DefaultSettingDrift(
            id,
            title,
            description,
            string.IsNullOrWhiteSpace(current) ? "Not configured" : current,
            string.IsNullOrWhiteSpace(baseline) ? "Not configured" : baseline,
            !string.Equals(current, baseline, StringComparison.OrdinalIgnoreCase),
            true,
            string.Empty,
            actionText);
    }

    private bool TryReadStartupIds(out IReadOnlyList<string> ids, out string error)
    {
        try
        {
            ids = _startup.GetStartupApps()
                .Select(app => app.Id)
                .Distinct(StringComparer.Ordinal)
                .ToArray();
            error = string.Empty;
            return true;
        }
        catch (Exception ex)
        {
            ids = Array.Empty<string>();
            error = $"Startup entries could not be read: {ex.Message}";
            return false;
        }
    }

    private static IReadOnlyList<DebloatJournalEntry> ReadExplorerChanges()
    {
        return new DebloatJournalStore()
            .LoadAll(20)
            .Where(run => !run.Undone && !run.RolledBack)
            .SelectMany(run => run.Entries)
            .Where(entry =>
                entry.TweakId.Contains("explorer", StringComparison.OrdinalIgnoreCase) ||
                entry.TweakId.Contains("taskbar", StringComparison.OrdinalIgnoreCase) ||
                entry.Title.Contains("Explorer", StringComparison.OrdinalIgnoreCase) ||
                entry.Title.Contains("taskbar", StringComparison.OrdinalIgnoreCase))
            .GroupBy(entry => entry.TweakId, StringComparer.Ordinal)
            .Select(group => group.OrderByDescending(entry => entry.AppliedAtUtc).First())
            .ToArray();
    }

    private static string ReadProgId(string keyPath)
    {
        try
        {
            using RegistryKey? key = Registry.CurrentUser.OpenSubKey(keyPath);
            return key?.GetValue("ProgId") as string ?? string.Empty;
        }
        catch (Exception)
        {
            return string.Empty;
        }
    }

    private static string ReadString(string keyPath, string valueName)
    {
        try
        {
            using RegistryKey? key = Registry.CurrentUser.OpenSubKey(keyPath);
            return key?.GetValue(valueName) as string ?? string.Empty;
        }
        catch (Exception)
        {
            return string.Empty;
        }
    }

    private static int ReadDword(string keyPath, string valueName)
    {
        try
        {
            using RegistryKey? key = Registry.CurrentUser.OpenSubKey(keyPath);
            return key?.GetValue(valueName) is int value ? value : 0;
        }
        catch (Exception)
        {
            return 0;
        }
    }
}
