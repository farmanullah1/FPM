// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Restore;

/// <summary>
/// The values FPM observed when the user accepted them as the current baseline. It is stored in
/// settings so a later page or app start can compare without inventing a second history file.
/// </summary>
public sealed class DefaultSettingsBaseline
{
    public string BrowserProgId { get; set; } = string.Empty;
    public string PdfProgId { get; set; } = string.Empty;
    public string ImageProgId { get; set; } = string.Empty;
    public string MailProgId { get; set; } = string.Empty;
    public bool ProxyEnabled { get; set; }
    public string ProxyServer { get; set; } = string.Empty;
    public bool StartupInitialized { get; set; }
    public List<string> StartupIds { get; set; } = new();
    public List<string> ExplorerTweakIds { get; set; } = new();
    public int HostsBlockedDomains { get; set; }
    public DateTime CapturedUtc { get; set; }
}

/// <summary>One measured default-setting row. Unavailable rows carry the reason, never a guessed value.</summary>
public sealed record DefaultSettingDrift(
    string Id,
    string Title,
    string Description,
    string CurrentValue,
    string BaselineValue,
    bool IsChanged,
    bool IsAvailable,
    string UnavailableReason,
    string ActionText)
{
    public static DefaultSettingDrift Unavailable(
        string id,
        string title,
        string description,
        string reason,
        string actionText) =>
        new(id, title, description, "Unavailable", "Unavailable", false, false, reason, actionText);
}

public sealed record DefaultSettingsReport(
    IReadOnlyList<DefaultSettingDrift> Rows,
    string Summary)
{
    public int ChangedCount => Rows.Count(row => row.IsAvailable && row.IsChanged);
}
