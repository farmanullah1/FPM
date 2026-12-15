// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Windows;

namespace PCManager.Core.Navigation;

/// <summary>One Windows taskbar Jump List task entry.</summary>
public sealed record JumpListTaskSpec(string Title, string Arguments, string Description);

/// <summary>Typed Jump List tasks and startup surface flag mapping (V8-21c4).</summary>
public static class JumpListCatalog
{
    public static IReadOnlyList<JumpListTaskSpec> Tasks { get; } =
    [
        new("Health check", "--health-check --no-splash", "Run a read-only PC health check"),
        new("Deep cleanup", "--deep-cleanup --no-splash", "Open Deep cleanup scan and review"),
        new("Files", "--files --no-splash", "Review Downloads, large files, and duplicates"),
        new("Tips", "--tips --no-splash", "Read the twelve local tips"),
        new("Desktop toolbar only", "--toolbar-only", "Start only the floating desktop toolbar")
    ];

    public static string? ResolveStartupSurface(string[] args)
    {
        foreach (string arg in args)
        {
            if (string.Equals(arg, "--health-check", StringComparison.OrdinalIgnoreCase))
                return FeatureSurfaces.HealthCheck;
            if (string.Equals(arg, "--deep-cleanup", StringComparison.OrdinalIgnoreCase))
                return FeatureSurfaces.DeepCleanup;
            if (string.Equals(arg, "--files", StringComparison.OrdinalIgnoreCase))
                return FeatureSurfaces.Files;
            if (string.Equals(arg, "--tips", StringComparison.OrdinalIgnoreCase))
                return FeatureSurfaces.Tips;
        }

        return null;
    }

    public static string? ResolveCliFlag(string? surfaceKey)
    {
        if (string.Equals(surfaceKey, FeatureSurfaces.HealthCheck, StringComparison.Ordinal))
            return "--health-check";
        if (string.Equals(surfaceKey, FeatureSurfaces.DeepCleanup, StringComparison.Ordinal))
            return "--deep-cleanup";
        if (string.Equals(surfaceKey, FeatureSurfaces.Files, StringComparison.Ordinal))
            return "--files";
        if (string.Equals(surfaceKey, FeatureSurfaces.Tips, StringComparison.Ordinal))
            return "--tips";

        return null;
    }

    public static string BuildShowPipeMessage(string? surfaceKey) =>
        ResolveCliFlag(surfaceKey) is not null
            ? $"SHOW:{surfaceKey}"
            : "SHOW";

    public static bool TryParseShowPipeMessage(string? message, out string? surfaceKey)
    {
        surfaceKey = null;

        if (string.Equals(message, "SHOW", StringComparison.Ordinal))
        {
            return true;
        }

        if (message is not null && message.StartsWith("SHOW:", StringComparison.Ordinal))
        {
            string candidate = message["SHOW:".Length..];
            if (ResolveCliFlag(candidate) is not null)
            {
                surfaceKey = candidate;
                return true;
            }
        }

        return false;
    }
}
