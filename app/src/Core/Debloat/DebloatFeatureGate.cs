// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Core.Debloat;

/// <summary>
/// V8-17: Windows debloat is off until the owner enables it in Settings → Features. The CLI
/// refuses with its documented exit code instead of opening or applying anything.
/// </summary>
public static class DebloatFeatureGate
{
    public const string DisabledMessage =
        "Windows debloat is turned off in Settings → Features.";

    public const int DisabledExitCode = 3;

    public static bool IsEnabled(AppSettings settings) =>
        settings.WindowsDebloatEnabled;

    public static bool IsAnyEnabled(AppSettings settings) =>
        settings.WindowsDebloatEnabled || settings.AndroidDebloatEnabled;
}
