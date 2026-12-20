// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Restore;

namespace PCManager.Core.Models;

/// <summary>An entry in the Toolbox grid.</summary>
public sealed class ToolboxTool
{
    public string Id { get; set; } = string.Empty;
    public string Title { get; set; } = string.Empty;
    public string Description { get; set; } = string.Empty;
    public string Icon3DKey { get; set; } = string.Empty;
    public AiToolCategory Category { get; set; } = AiToolCategory.System;
    public AiToolLaunchKind LaunchKind { get; set; } = AiToolLaunchKind.External;
    public string Target { get; set; } = string.Empty;
    public bool RequiresProvider { get; set; }
}

public sealed class ToolboxLayoutEntry
{
    public string Id { get; set; } = string.Empty;
    public string Title { get; set; } = string.Empty;
    public string Icon3DKey { get; set; } = string.Empty;
    public bool Enabled { get; set; } = true;
    public ToolboxLayoutKind Kind { get; set; } = ToolboxLayoutKind.Tool;
    public string Status { get; set; } = string.Empty;
}

public enum ToolboxLayoutKind
{
    Metric,
    Action,
    Tool,
}

public sealed class ToolboxLayoutFile
{
    public int Version { get; set; } = 1;
    public List<ToolboxLayoutEntry> Entries { get; set; } = new();
}

/// <summary>The browser Windows currently uses for http/https links.</summary>
public sealed class DefaultBrowserSetting
{
    public string Name { get; set; } = string.Empty;
    public string ExecutablePath { get; set; } = string.Empty;
}

/// <summary>Persistent, user-editable application settings.</summary>
public sealed class AppSettings
{
    /// <summary>
    /// Shape of the settings file (card V9-74). A file written before v9 has no field and is read as
    /// version 1; a file from a newer FPM is never rewritten.
    /// </summary>
    public int SchemaVersion { get; set; } = Persistence.SchemaMigrations.CurrentVersion;

    public ThemeOption Theme { get; set; } = ThemeOption.System;
    public bool AutoRefreshProcessList { get; set; } = true;
    public long LargeFileThresholdBytes { get; set; } = 100L * 1024 * 1024;

    /// <summary>Mirrors the HKCU Run value so the Settings toggle survives restarts.</summary>
    public bool StartWithWindows { get; set; }

    /// <summary>"Smart Boost" trims memory automatically when load passes the threshold.</summary>
    public bool SmartBoostEnabled { get; set; } = true;

    /// <summary>§4: how Boost treats temporary files after the first inline answer.</summary>
    public Boost.TempConsentChoice BoostTempConsent { get; set; } = Boost.TempConsentChoice.Ask;

    /// <summary>Memory load percentage that triggers a Smart Boost.</summary>
    public int SmartBoostThresholdPercent { get; set; } = 75;

    /// <summary>Shows the always-on-top floating toolbar pill.</summary>
    public bool ShowFloatingToolbar { get; set; }

    /// <summary>Persisted X coordinate of the floating toolbar (null for default placement).</summary>
    public double? FloatingToolbarLeft { get; set; }

    /// <summary>Persisted Y coordinate of the floating toolbar (null for default placement).</summary>
    public double? FloatingToolbarTop { get; set; }

    /// <summary>Persisted width of the main window (v8.2 §4: 460 DIP default).</summary>
    public double MainWindowWidth { get; set; } = Layout.ResponsiveLayout.DefaultWidth;

    /// <summary>Persisted height of the main window (v8.2 §4: 680 DIP default).</summary>
    public double MainWindowHeight { get; set; } = Layout.ResponsiveLayout.DefaultHeight;

    /// <summary>Persisted X coordinate of the main window.</summary>
    public double? MainWindowLeft { get; set; }

    /// <summary>Persisted Y coordinate of the main window.</summary>
    public double? MainWindowTop { get; set; }

    /// <summary>Whether the main window was maximized when last closed.</summary>
    public bool MainWindowMaximized { get; set; }

    /// <summary>HM-01: show the tip card on Home; the card's close button clears this.</summary>
    public bool ShowHomeTips { get; set; } = true;

    /// <summary>HM-07: the Home notice about Microsoft PC Manager was dismissed for good.</summary>
    public bool CoexistenceNoticeDismissed { get; set; }

    /// <summary>SH-07: reopen the page that was open when the app last closed.</summary>
    public bool RememberLastPage { get; set; } = true;

    /// <summary>SH-07: navigation key of the last open page.</summary>
    public string LastPageKey { get; set; } = Navigation.LastPage.Home;

    /// <summary>§7.6: saved placement per feature surface, then per monitor and DPI.</summary>
    public Dictionary<string, Dictionary<string, WindowBounds>> FeatureWindowBounds { get; set; } =
        new(StringComparer.Ordinal);

    /// <summary>
    /// W1: placement per monitor device and DPI, keyed by <see cref="WindowBoundsTable.Key"/>.
    /// The legacy MainWindow* fields above remain for files written by earlier builds.
    /// </summary>
    public Dictionary<string, WindowBounds> WindowBoundsByMonitor { get; set; } = new(StringComparer.OrdinalIgnoreCase);

    /// <summary>W4: edge the floating toolbar is docked to.</summary>
    public DockEdge ToolbarDock { get; set; }

    /// <summary>W4: keep the docked drawer expanded after the pointer leaves.</summary>
    public bool ToolbarPinned { get; set; }

    /// <summary>W4: toolbar opacity, 0.6–1.0.</summary>
    public double ToolbarOpacity { get; set; } = 1.0;

    /// <summary>W4: always-on-top toggle.</summary>
    public bool ToolbarTopmost { get; set; } = true;

    /// <summary>W4: floating toolbar position per monitor and DPI.</summary>
    public Dictionary<string, WindowBounds> ToolbarBoundsByMonitor { get; set; } = new(StringComparer.OrdinalIgnoreCase);

    /// <summary>W3: closing the main window hides it to the tray while the toolbar runs (default on).</summary>
    public bool CloseToTray { get; set; } = true;

    /// <summary>W3: remembered answer to the tray Exit question.</summary>
    public ExitPreference ExitPreference { get; set; } = ExitPreference.Ask;

    /// <summary>W3: start at sign-in in toolbar-only mode when the toolbar was left running.</summary>
    public bool RestoreToolbarAtSignIn { get; set; } = true;

    /// <summary>Follow the main window to whichever virtual desktop is active (W2, off by default).</summary>
    public bool MainWindowFollowDesktops { get; set; }

    /// <summary>Keep the floating toolbar on the active virtual desktop (W2, on by default).</summary>
    public bool ToolbarFollowDesktops { get; set; } = true;

    /// <summary>Days a file may stay in the quarantine before the retention pass removes it.</summary>
    public int QuarantineRetentionDays { get; set; } = 7;

    /// <summary>§7.3 confirm sheet (V8-08b): keep a restorable copy instead of deleting outright.</summary>
    public bool CleanupQuarantineByDefault { get; set; } = true;

    /// <summary>§7.3 confirm sheet (V8-08b): ask the helper for a System Restore point before cleaning.</summary>
    public bool CleanupCreateRestorePoint { get; set; } = true;

    /// <summary>V8-15: default-setting drift rows accepted by the user.</summary>
    public List<string> RestoredDefaultSettingAcceptedIds { get; set; } = new();

    /// <summary>V8-15: last restore point requested through FPM, when the helper reported success.</summary>
    public DateTime? LastRestorePointUtc { get; set; }

    /// <summary>V8-15: default-setting values the user accepted as the current baseline.</summary>
    public DefaultSettingsBaseline? DefaultSettingsBaseline { get; set; }

    /// <summary>V8-09: startup IDs seen when the New baseline was established.</summary>
    public List<string> StartupBaselineIds { get; set; } = new();

    /// <summary>V8-09: false until the first startup list establishes its baseline.</summary>
    public bool StartupBaselineInitialized { get; set; }

    /// <summary>V8-16: recommendation-only alert threshold for measured AI agent cache bytes.</summary>
    public long AgentCacheBudgetBytes { get; set; } = 2L * 1024 * 1024 * 1024;

    /// <summary>V9-10: Audio Guard is off by default; when off there are no timers or COM objects.</summary>
    public bool AudioGuardEnabled { get; set; }

    /// <summary>V9-11: whole-system or per-app audio actions.</summary>
    public PCManager.Core.Audio.AudioGuardMode AudioGuardMode { get; set; } = PCManager.Core.Audio.AudioGuardMode.WholeSystem;

    /// <summary>V9-11: safe speaker cap percent used by the opt-in cap rule.</summary>
    public float AudioGuardSafeVolumeCapPercent { get; set; } = 40f;

    /// <summary>V9-11: opt-in media pause on earphone disconnect (off by default).</summary>
    public bool AudioGuardPauseMediaOnDisconnect { get; set; }

    /// <summary>V9-11: opt-in per-device volume memory (off by default).</summary>
    public bool AudioGuardRememberVolumePerDevice { get; set; }

    /// <summary>V9-11: opt-in quiet-hours schedule (off by default).</summary>
    public bool AudioGuardQuietHoursEnabled { get; set; }

    /// <summary>V9-11: quiet-hours start in minutes after midnight (default 22:00).</summary>
    public int AudioGuardQuietStartMinutes { get; set; } = 22 * 60;

    /// <summary>V9-11: quiet-hours end in minutes after midnight (default 07:00).</summary>
    public int AudioGuardQuietEndMinutes { get; set; } = 7 * 60;

    /// <summary>V9-11: weekday numbers (0 = Sunday) the quiet-hours range covers.</summary>
    public List<int> AudioGuardQuietDays { get; set; } = new() { 1, 2, 3, 4, 5 };

    /// <summary>V9-11: apps muted in per-app mode.</summary>
    public List<string> AudioGuardPerAppProcesses { get; set; } = new();

    /// <summary>V9-12: opt-in sign-in entry (HKCU Run FPM-AudioGuard), off by default.</summary>
    public bool AudioGuardAutoStart { get; set; }

    /// <summary>V9-12: tray notifications for Audio Guard, off by default.</summary>
    public bool AudioGuardNotificationsEnabled { get; set; }

    /// <summary>V9-12: one-time Audio Guard explainer was accepted in Settings -> Features.</summary>
    public bool AudioGuardExplainerSeen { get; set; }

    /// <summary>V9-12: restore sound when earphones reconnect (default on once the feature is enabled).</summary>
    public bool AudioGuardRestoreOnReconnect { get; set; } = true;

    /// <summary>V9-12: optional delay in seconds before the reconnect restore runs (0 = immediately).</summary>
    public int AudioGuardRestoreDelaySeconds { get; set; }

    /// <summary>V9-12: rebindable system-wide mute/unmute chord (default Ctrl+Alt+M).</summary>
    public string AudioGuardHotkey { get; set; } = "Ctrl+Alt+M";

    /// <summary>V9-12: whether the Audio Guard hotkey is registered while the feature is on.</summary>
    public bool AudioGuardHotkeyEnabled { get; set; } = true;

    /// <summary>V8-17: Windows debloat is off and hidden until enabled in Settings → Features.</summary>
    public bool WindowsDebloatEnabled { get; set; }

    /// <summary>V8-17: the one-time Windows debloat explainer was accepted.</summary>
    public bool WindowsDebloatExplainerSeen { get; set; }

    /// <summary>V8-17: Android debloat is off and hidden until enabled in Settings → Features.</summary>
    public bool AndroidDebloatEnabled { get; set; }

    /// <summary>V8-17: the one-time Android debloat explainer was accepted.</summary>
    public bool AndroidDebloatExplainerSeen { get; set; }

    /// <summary>V9-84: Videos via yt-dlp + ffmpeg is off until enabled in Settings → Features → Downloads.</summary>
    public bool DownloadsVideosEnabled { get; set; }

    /// <summary>V9-84: the one-time Videos explainer was accepted.</summary>
    public bool DownloadsVideosExplainerSeen { get; set; }

    /// <summary>V9-84: Torrents is off until enabled in Settings → Features → Downloads.</summary>
    public bool DownloadsTorrentsEnabled { get; set; }

    /// <summary>V9-84: the one-time Torrents explainer was accepted.</summary>
    public bool DownloadsTorrentsExplainerSeen { get; set; }

    /// <summary>V9-84: Local API is off until enabled in Settings → Features → Downloads.</summary>
    public bool DownloadsLocalApiEnabled { get; set; }

    /// <summary>V9-84: the one-time Local API explainer was accepted.</summary>
    public bool DownloadsLocalApiExplainerSeen { get; set; }

    /// <summary>V9-84: MCP server is off until enabled in Settings → Features → Downloads.</summary>
    public bool DownloadsMcpEnabled { get; set; }

    /// <summary>V9-84: the one-time MCP explainer was accepted.</summary>
    public bool DownloadsMcpExplainerSeen { get; set; }

    /// <summary>Active application language code ("en" or "ur").</summary>
    public string Language { get; set; } = "en";

    /// <summary>Whether local usage tracking is enabled for stale app discovery.</summary>
    public bool UsageTrackingEnabled { get; set; } = true;

    /// <summary>Upper bound for the whole quarantine, evicting the oldest entries first.</summary>
    public long QuarantineMaxBytes { get; set; } = 2L * 1024 * 1024 * 1024;

    /// <summary>User-chosen http(s) endpoint for the download speed test.</summary>
    public string SpeedTestEndpoint { get; set; } = "https://speed.cloudflare.com/__down?bytes=10000000";

    /// <summary>App-level reduce motion: keep fades, drop slides, scales, springs and pulses.</summary>
    public bool ReduceMotion { get; set; }

    /// <summary>V8-21c3: UI spacing density (Standard or Compact).</summary>
    public UiDensity Density { get; set; } = UiDensity.Standard;

    /// <summary>V8-21c9: register Ctrl+Alt+Shift+H system-wide to open Health check (on by default).</summary>
    public bool GlobalHotkeyEnabled { get; set; } = true;

    /// <summary>§7.1 result state: when the last finished or cancelled check ended, for the Home card.</summary>
    public DateTime? LastHealthCheckUtc { get; set; }

    /// <summary>The FPM-worded verdict of that check, e.g. "Your PC is in good shape".</summary>
    public string LastHealthCheckTitle { get; set; } = string.Empty;

    /// <summary>The short status word, e.g. "Good shape" or "Incomplete".</summary>
    public string LastHealthCheckStatus { get; set; } = string.Empty;

    /// <summary>T2: temperature display unit; the stored value is always Celsius.</summary>
    public TemperatureUnit TemperatureUnit { get; set; }

    /// <summary>Low Resource Mode, reserved for the battery-friendly profile; downgrades motion.</summary>
    public bool LowResourceModeEnabled { get; set; }

    /// <summary>Shows the startup splash unless the app was launched with --no-splash.</summary>
    public bool ShowSplash { get; set; } = true;

    /// <summary>A1: optional user-configured adb.exe (or its folder). Empty means search FPM/SDK/PATH.</summary>
    public string AdbPath { get; set; } = string.Empty;

    /// <summary>A3: devices that refuse uninstall use disable-user instead; reviewed by the user first.</summary>
    public bool AndroidDisableInsteadOfUninstall { get; set; }

    /// <summary>A4: Android debloat safety warning was acknowledged.</summary>
    public bool AndroidSafetyAcknowledged { get; set; }

    /// <summary>v7 §16.15: local cleanup schedule preview; never creates a Windows task.</summary>
    public CleanupScheduleSettings CleanupSchedule { get; set; } = new();

    /// <summary>v7 §16.3: quiet hours and the full-screen preference; no Windows state is written.</summary>
    public QuietModeSettings QuietMode { get; set; } = new();

    /// <summary>V8-20 UX-06: per-type switches for the tray alerts FPM actually raises.</summary>
    public NotificationTypeSettings Notifications { get; set; } = new();

    /// <summary>V8-21c1: notification-centre history and read state, newest first.</summary>
    public List<NotificationEntry> NotificationHistory { get; set; } = new();

    /// <summary>v7 §16.2: first-run onboarding was completed or deliberately skipped.</summary>
    public bool OnboardingCompleted { get; set; } = true;

    /// <summary>V8-19: the build whose What's New sheet was already shown once.</summary>
    public string LastWhatsNewVersion { get; set; } = string.Empty;

    /// <summary>O11: recorded Capture & Act shortcut; registration happens with V8-21c.</summary>
    public string CircleToActShortcut { get; set; } = AiShortcut.Default;

    /// <summary>O11: the text-selection toolbar is off until the user asks for it.</summary>
    public bool TextSelectionToolbarEnabled { get; set; }

    /// <summary>O11: AI tool ids pinned to the desktop toolbar.</summary>
    public List<string> PinnedAiToolIds { get; set; } = new();

    /// <summary>O11: AI tool ids hidden from the All tools grid.</summary>
    public List<string> HiddenAiToolIds { get; set; } = new();
}

public enum ThemeOption
{
    Default = 0,
    Light = 1,
    Dark = 2,
    System = 3
}

public enum UiDensity
{
    Standard = 0,
    Compact = 1
}
