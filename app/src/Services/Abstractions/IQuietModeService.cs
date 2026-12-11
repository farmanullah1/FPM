// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>
/// Reads the shell's user-notification state (<c>SHQueryUserNotificationState</c>). Documented and
/// read-only: it never changes the state it reports.
/// </summary>
public interface IUserNotificationStateProbe
{
    /// <summary>QUNS_* value, or 0 when the query failed.</summary>
    int QueryState();
}

/// <summary>v7 §16.3: decides when FPM is quiet, and therefore when notifications are held.</summary>
public interface IQuietModeService
{
    /// <summary>Evaluates quiet hours and the full-screen state for the given local time.</summary>
    QuietModeEvaluation Evaluate(DateTime localNow);

    /// <summary>True when a notification raised now must be held instead of shown.</summary>
    bool ShouldSuppressNotification(DateTime localNow);
}
