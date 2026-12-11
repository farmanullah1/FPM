// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Core;

/// <summary>
/// v8.2 V8-00b: <c>--dev</c> runs a second FPM beside the owner's copy. Everything that could
/// collide — data root, mutex, pipe, AUMID and product label — changes only when the switch is
/// present; without it these values are exactly the production ones.
/// </summary>
public sealed record DevInstanceOptions(
    bool IsDev,
    string DataRoot,
    string MutexName,
    string PipeSuffix,
    string AppUserModelId,
    string ProductName,
    ThemeOption? ThemeOverride)
{
    public const string Switch = "--dev";
    public const string ThemeSwitch = "--theme";
    public const string DataFolderSuffix = "-dev";
    public const string DevMutexName = "FPM_SingleInstance_DEV_8A4F2C1E";
    public const string DevPipeSuffix = ".Dev";
    public const string DevAppUserModelId = "FPM.Dev.Desktop.8A4F2C1E";
    public const string DevProductName = "FPM DEV";

    /// <summary>Parses the command line. <c>--theme</c> is honoured only together with <c>--dev</c>.</summary>
    public static DevInstanceOptions Parse(IReadOnlyList<string> args, string defaultDataRoot)
    {
        bool isDev = args.Any(argument =>
            string.Equals(argument, Switch, StringComparison.OrdinalIgnoreCase));

        if (!isDev)
        {
            return new DevInstanceOptions(
                false,
                defaultDataRoot,
                AppInfo.SingleInstanceMutexName,
                string.Empty,
                AppInfo.AppUserModelId,
                "FPM",
                null);
        }

        return new DevInstanceOptions(
            true,
            Path.Combine(defaultDataRoot.TrimEnd('\\', '/') + DataFolderSuffix, string.Empty)
                .TrimEnd('\\', '/'),
            DevMutexName,
            DevPipeSuffix,
            DevAppUserModelId,
            DevProductName,
            ParseTheme(args));
    }

    private static ThemeOption? ParseTheme(IReadOnlyList<string> args)
    {
        for (int index = 0; index < args.Count - 1; index++)
        {
            if (!string.Equals(args[index], ThemeSwitch, StringComparison.OrdinalIgnoreCase))
            {
                continue;
            }

            return args[index + 1].ToLowerInvariant() switch
            {
                "light" => ThemeOption.Light,
                "dark" => ThemeOption.Dark,
                _ => null,
            };
        }

        return null;
    }
}
