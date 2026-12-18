// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Core.Downloads;

/// <summary>
/// V9-84: Videos, Torrents, Local API and MCP server are off by default.
/// Each is enabled only via Settings → Features → Downloads after reading its one-time explainer.
/// </summary>
public static class DownloadsFeatureGate
{
    public const string DisabledMessage =
        "Downloads features are turned off in Settings → Features → Downloads.";

    public const int DisabledExitCode = 3;

    public static bool IsVideosEnabled(AppSettings settings) =>
        settings.DownloadsVideosEnabled;

    public static bool IsTorrentsEnabled(AppSettings settings) =>
        settings.DownloadsTorrentsEnabled;

    public static bool IsLocalApiEnabled(AppSettings settings) =>
        settings.DownloadsLocalApiEnabled;

    public static bool IsMcpEnabled(AppSettings settings) =>
        settings.DownloadsMcpEnabled;

    public static bool IsAnyDownloadsFeatureEnabled(AppSettings settings) =>
        settings.DownloadsVideosEnabled ||
        settings.DownloadsTorrentsEnabled ||
        settings.DownloadsLocalApiEnabled ||
        settings.DownloadsMcpEnabled;
}
