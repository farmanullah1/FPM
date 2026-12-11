// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using System.Text.Json.Serialization;

namespace PCManager.Core.Models;

/// <summary>
/// Portable, non-secret settings file. Machine-specific paths, startup registration,
/// window placement, whitelist entries and safety acknowledgements are intentionally excluded.
/// </summary>
public sealed class SettingsExportDocument
{
    public const int CurrentVersion = 1;

    public int Version { get; set; } = CurrentVersion;
    public string Product { get; set; } = AppInfo.ProductName;
    public DateTimeOffset ExportedAtUtc { get; set; } = DateTimeOffset.UtcNow;

    public ThemeOption Theme { get; set; } = ThemeOption.System;
    public bool SmartBoostEnabled { get; set; } = true;
    public int SmartBoostThresholdPercent { get; set; } = 75;
    public bool ShowSplash { get; set; } = true;
    public bool CloseToTray { get; set; } = true;
    public bool ReduceMotion { get; set; }
    public bool GlobalHotkeyEnabled { get; set; } = true;
    public bool ToolbarFollowDesktops { get; set; } = true;
    public bool MainWindowFollowDesktops { get; set; }
    public int QuarantineRetentionDays { get; set; } = 7;
    public long QuarantineMaxBytes { get; set; } = 2L * 1024 * 1024 * 1024;
    public TemperatureUnit TemperatureUnit { get; set; }
    public bool UsageTrackingEnabled { get; set; } = true;
    public bool AndroidDisableInsteadOfUninstall { get; set; }
    public string CircleToActShortcut { get; set; } = AiShortcut.Default;
    public bool TextSelectionToolbarEnabled { get; set; }
    public List<string> PinnedAiToolIds { get; set; } = new();
    public List<string> HiddenAiToolIds { get; set; } = new();
    public NotificationTypeSettings Notifications { get; set; } = new();

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        WriteIndented = true,
        PropertyNameCaseInsensitive = true,
        AllowTrailingCommas = true,
        ReadCommentHandling = JsonCommentHandling.Skip,
        Converters = { new JsonStringEnumConverter() },
    };

    public static SettingsExportDocument FromSettings(AppSettings settings) =>
        new()
        {
            Theme = settings.Theme,
            SmartBoostEnabled = settings.SmartBoostEnabled,
            SmartBoostThresholdPercent = settings.SmartBoostThresholdPercent,
            ShowSplash = settings.ShowSplash,
            CloseToTray = settings.CloseToTray,
            ReduceMotion = settings.ReduceMotion,
            GlobalHotkeyEnabled = settings.GlobalHotkeyEnabled,
            ToolbarFollowDesktops = settings.ToolbarFollowDesktops,
            MainWindowFollowDesktops = settings.MainWindowFollowDesktops,
            QuarantineRetentionDays = settings.QuarantineRetentionDays,
            QuarantineMaxBytes = settings.QuarantineMaxBytes,
            TemperatureUnit = settings.TemperatureUnit,
            UsageTrackingEnabled = settings.UsageTrackingEnabled,
            AndroidDisableInsteadOfUninstall = settings.AndroidDisableInsteadOfUninstall,
            CircleToActShortcut = settings.CircleToActShortcut,
            TextSelectionToolbarEnabled = settings.TextSelectionToolbarEnabled,
            PinnedAiToolIds = new List<string>(settings.PinnedAiToolIds),
            HiddenAiToolIds = new List<string>(settings.HiddenAiToolIds),
            Notifications = settings.Notifications.Copy(),
        };

    public string Serialize() => JsonSerializer.Serialize(this, JsonOptions);

    public static bool TryParse(
        string json,
        out SettingsExportDocument? document,
        out string error)
    {
        document = null;
        error = string.Empty;

        if (string.IsNullOrWhiteSpace(json))
        {
            error = "The settings file is empty.";
            return false;
        }

        try
        {
            document = JsonSerializer.Deserialize<SettingsExportDocument>(json, JsonOptions);
        }
        catch (JsonException ex)
        {
            error = "The settings file is not valid JSON: " + ex.Message;
            return false;
        }
        catch (NotSupportedException ex)
        {
            error = "The settings file uses an unsupported value: " + ex.Message;
            return false;
        }

        if (document is null)
        {
            error = "The settings file does not contain a settings object.";
            return false;
        }

        if (document.Version != CurrentVersion)
        {
            error = $"Unsupported settings version {document.Version}; expected {CurrentVersion}.";
            return false;
        }

        if (!Enum.IsDefined(document.Theme))
        {
            error = "The theme value is not recognized.";
            return false;
        }

        if (document.SmartBoostThresholdPercent is < 50 or > 95)
        {
            error = "The Smart Boost threshold must be between 50 and 95 percent.";
            return false;
        }

        if (document.QuarantineRetentionDays is < 1 or > 365)
        {
            error = "Quarantine retention must be between 1 and 365 days.";
            return false;
        }

        const long oneGigabyte = 1024L * 1024 * 1024;
        if (document.QuarantineMaxBytes < oneGigabyte ||
            document.QuarantineMaxBytes > 100L * oneGigabyte)
        {
            error = "The quarantine size must be between 1 GB and 100 GB.";
            return false;
        }

        if (!Enum.IsDefined(document.TemperatureUnit))
        {
            error = "The temperature unit is not recognized.";
            return false;
        }

        return true;
    }

    public void ApplyTo(AppSettings settings)
    {
        settings.Theme = Theme;
        settings.SmartBoostEnabled = SmartBoostEnabled;
        settings.SmartBoostThresholdPercent = SmartBoostThresholdPercent;
        settings.ShowSplash = ShowSplash;
        settings.CloseToTray = CloseToTray;
        settings.ReduceMotion = ReduceMotion;
        settings.GlobalHotkeyEnabled = GlobalHotkeyEnabled;
        settings.ToolbarFollowDesktops = ToolbarFollowDesktops;
        settings.MainWindowFollowDesktops = MainWindowFollowDesktops;
        settings.QuarantineRetentionDays = QuarantineRetentionDays;
        settings.QuarantineMaxBytes = QuarantineMaxBytes;
        settings.TemperatureUnit = TemperatureUnit;
        settings.UsageTrackingEnabled = UsageTrackingEnabled;
        settings.AndroidDisableInsteadOfUninstall = AndroidDisableInsteadOfUninstall;
        settings.CircleToActShortcut = AiShortcut.TryValidate(CircleToActShortcut, out _)
            ? CircleToActShortcut
            : AiShortcut.Default;
        settings.TextSelectionToolbarEnabled = TextSelectionToolbarEnabled;
        settings.PinnedAiToolIds = new List<string>(PinnedAiToolIds);
        settings.HiddenAiToolIds = new List<string>(HiddenAiToolIds);
        settings.Notifications = (Notifications ?? new NotificationTypeSettings()).Copy();
    }
}
