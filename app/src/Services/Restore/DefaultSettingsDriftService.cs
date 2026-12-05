using Microsoft.Win32;
using PCManager.Core.Models;
using PCManager.Core.Restore;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Restore;

/// <summary>
/// Reads the associations, proxy, startup entries and FPM hosts block that Windows exposes and
/// compares them with the baseline the user accepted. Windows deliberately protects browser and
/// file-association changes, so those rows route to the supported settings page instead of writing
/// a UserChoice hash that Windows would reject.
/// </summary>
public sealed class DefaultSettingsDriftService : IDefaultSettingsDriftService
{
    private const string HttpChoice =
        @"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\http\UserChoice";
    private const string MailChoice =
        @"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\mailto\UserChoice";
    private const string PdfChoice =
        @"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.pdf\UserChoice";
    private const string ImageChoice =
        @"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.png\UserChoice";
    private const string InternetSettings =
        @"Software\Microsoft\Windows\CurrentVersion\Internet Settings";

    private readonly ISettingsService _settings;
    private readonly IStartupManager _startup;
    private readonly IHostsBlockService _hosts;
    private readonly IAppLogger _logger;

    public DefaultSettingsDriftService(
        ISettingsService settings,
        IStartupManager startup,
        IHostsBlockService hosts,
        IAppLogger logger)
    {
        _settings = settings;
        _startup = startup;
        _hosts = hosts;
        _logger = logger;
    }

    public DefaultSettingsReport Measure()
    {
        DefaultSettingsBaseline baseline = _settings.Current.DefaultSettingsBaseline ?? Capture();
        bool capturedNow = _settings.Current.DefaultSettingsBaseline is null;
        if (capturedNow)
        {
            _settings.Current.DefaultSettingsBaseline = baseline;
            _settings.Save();
        }

        var rows = new List<DefaultSettingDrift>
        {
            AssociationRow(
                "browser",
                "Default browser",
                "Windows controls the http/https association.",
                HttpChoice,
                baseline.BrowserProgId,
                "Open Default apps"),
            AssociationRow(
                "pdf",
                "PDF handler",
                "Windows controls the .pdf association.",
                PdfChoice,
                baseline.PdfProgId,
                "Open Default apps"),
            AssociationRow(
                "image",
                "Image handler",
                "Windows controls the .png association.",
                ImageChoice,
                baseline.ImageProgId,
                "Open Default apps"),
            AssociationRow(
                "mail",
                "Mail handler",
                "Windows controls the mailto association.",
                MailChoice,
                baseline.MailProgId,
                "Open Default apps"),
        };

        bool proxyEnabled = ReadDword(InternetSettings, "ProxyEnable") != 0;
        string proxyServer = ReadString(InternetSettings, "ProxyServer");
        string currentProxy = proxyEnabled
            ? string.IsNullOrWhiteSpace(proxyServer) ? "Enabled (no server recorded)" : $"Enabled · {proxyServer}"
            : "Direct connection";
        string baselineProxy = baseline.ProxyEnabled
            ? string.IsNullOrWhiteSpace(baseline.ProxyServer) ? "Enabled (no server recorded)" : $"Enabled · {baseline.ProxyServer}"
            : "Direct connection";
        rows.Add(new DefaultSettingDrift(
            "proxy",
            "Proxy",
            "The current-user WinINET proxy settings.",
            currentProxy,
            baselineProxy,
            !string.Equals(currentProxy, baselineProxy, StringComparison.Ordinal),
            true,
            string.Empty,
            "Restore proxy"));

        if (TryReadStartupIds(out IReadOnlyList<string> startupIds, out string startupError))
        {
            var newIds = startupIds
                .Where(id => !baseline.StartupIds.Contains(id, StringComparer.Ordinal))
                .ToArray();
            rows.Add(new DefaultSettingDrift(
                "startup",
                "Startup entries",
                "Entries added after the accepted baseline.",
                $"{startupIds.Count} entries · {newIds.Length} new",
                $"{baseline.StartupIds.Count} baseline entries",
                newIds.Length > 0,
                true,
                string.Empty,
                "Open Startup"));
        }
        else
        {
            rows.Add(DefaultSettingDrift.Unavailable(
                "startup",
                "Startup entries",
                "Entries added after the accepted baseline.",
                startupError,
                "Open Startup"));
        }

        try
        {
            HostsBlockState state = _hosts.GetState();
            rows.Add(new DefaultSettingDrift(
                "hosts",
                "Hosts block",
                "Only FPM's marked hosts section is compared.",
                $"{state.BlockedDomains} domain(s) blocked",
                $"{baseline.HostsBlockedDomains} at baseline",
                state.BlockedDomains != baseline.HostsBlockedDomains,
                true,
                string.Empty,
                "Open Protection"));
        }
        catch (Exception ex)
        {
            _logger.Error("Default-settings hosts probe failed.", ex);
            rows.Add(DefaultSettingDrift.Unavailable(
                "hosts",
                "Hosts block",
                "Only FPM's marked hosts section is compared.",
                $"The hosts file could not be read: {ex.Message}",
                "Open Protection"));
        }

        rows.Add(DefaultSettingDrift.Unavailable(
            "explorer",
            "Explorer and taskbar",
            "Changes FPM made through the Debloat journal.",
            "No Explorer/taskbar change is recorded in the FPM debloat journal.",
            "Open Debloat"));

        int changed = rows.Count(row => row.IsChanged);
        string summary = capturedNow
            ? "Baseline captured from this PC. Nothing is marked changed yet."
            : changed == 0
                ? "No default-setting drift from the accepted baseline."
                : $"{changed} setting(s) differ from the accepted baseline.";
        return new DefaultSettingsReport(rows, summary);
    }

    public OperationResult Accept(string settingId)
    {
        DefaultSettingsBaseline baseline = _settings.Current.DefaultSettingsBaseline ?? Capture();
        switch (settingId)
        {
            case "browser":
                baseline.BrowserProgId = ReadProgId(HttpChoice);
                break;
            case "pdf":
                baseline.PdfProgId = ReadProgId(PdfChoice);
                break;
            case "image":
                baseline.ImageProgId = ReadProgId(ImageChoice);
                break;
            case "mail":
                baseline.MailProgId = ReadProgId(MailChoice);
                break;
            case "proxy":
                baseline.ProxyEnabled = ReadDword(InternetSettings, "ProxyEnable") != 0;
                baseline.ProxyServer = ReadString(InternetSettings, "ProxyServer");
                break;
            case "startup":
                if (!TryReadStartupIds(out IReadOnlyList<string> ids, out string error))
                {
                    return OperationResult.Fail(error);
                }
                baseline.StartupIds = ids.ToList();
                baseline.StartupInitialized = true;
                break;
            case "hosts":
                try
                {
                    baseline.HostsBlockedDomains = _hosts.GetState().BlockedDomains;
                }
                catch (Exception ex)
                {
                    return OperationResult.Fail($"The hosts file could not be read: {ex.Message}");
                }
                break;
            case "explorer":
                return OperationResult.Fail("No Explorer/taskbar change is recorded to accept.");
            default:
                return OperationResult.Fail("Unknown default-setting row.");
        }

        baseline.CapturedUtc = DateTime.UtcNow;
        _settings.Current.DefaultSettingsBaseline = baseline;
        _settings.Save();
        return OperationResult.Ok("Current value stored as the baseline.");
    }

    public OperationResult Restore(string settingId)
    {
        DefaultSettingsBaseline? baseline = _settings.Current.DefaultSettingsBaseline;
        if (baseline is null)
        {
            return OperationResult.Fail("No accepted baseline exists yet.");
        }

        if (settingId != "proxy")
        {
            return OperationResult.Fail("This row is restored through its Windows or FPM page.");
        }

        try
        {
            using RegistryKey key = Registry.CurrentUser.CreateSubKey(InternetSettings, writable: true)
                ?? throw new InvalidOperationException("The Internet Settings key could not be opened.");
            key.SetValue("ProxyEnable", baseline.ProxyEnabled ? 1 : 0, RegistryValueKind.DWord);
            if (string.IsNullOrWhiteSpace(baseline.ProxyServer))
            {
                key.DeleteValue("ProxyServer", throwOnMissingValue: false);
            }
            else
            {
                key.SetValue("ProxyServer", baseline.ProxyServer, RegistryValueKind.String);
            }

            return OperationResult.Ok("Proxy settings restored to the accepted baseline.");
        }
        catch (Exception ex)
        {
            return OperationResult.Fail($"Could not restore the proxy setting: {ex.Message}");
        }
    }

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
