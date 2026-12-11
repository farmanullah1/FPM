// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Notifications;

/// <summary>
/// v7 §16.3: quiet hours plus the shell's full-screen/presentation state decide whether FPM should
/// hold its notifications. The quiet decision is evaluated on demand, so there is no background
/// polling and no timer to leak.
/// </summary>
public sealed class QuietModeService(
    ISettingsService settings,
    IUserNotificationStateProbe probe) : IQuietModeService
{
    // QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN and QUNS_PRESENTATION_MODE.
    private static readonly int[] FullscreenStates = [2, 3, 4];

    public QuietModeEvaluation Evaluate(DateTime localNow)
    {
        QuietModeSettings quiet = settings.Current.QuietMode;
        if (!quiet.IsEnabled || !quiet.IsValid)
        {
            return new QuietModeEvaluation(false, QuietModeTrigger.None);
        }

        if (quiet.QuietDuringFullscreen && Array.IndexOf(FullscreenStates, probe.QueryState()) >= 0)
        {
            return new QuietModeEvaluation(true, QuietModeTrigger.FullscreenApp);
        }

        return QuietModeCalculator.IsWithinQuietHours(quiet, localNow.TimeOfDay)
            ? new QuietModeEvaluation(true, QuietModeTrigger.QuietHours)
            : new QuietModeEvaluation(false, QuietModeTrigger.None);
    }

    public bool ShouldSuppressNotification(DateTime localNow) => Evaluate(localNow).IsQuiet;
}
