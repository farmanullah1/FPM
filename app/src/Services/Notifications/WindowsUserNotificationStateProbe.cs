// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Notifications;

/// <summary>
/// The same documented shell query Windows uses for full-screen and presentation detection.
/// Read-only; a failed or unavailable call reports 0 (no full-screen state known).
/// </summary>
public sealed class WindowsUserNotificationStateProbe : IUserNotificationStateProbe
{
    public int QueryState()
    {
        try
        {
            return SHQueryUserNotificationState(out int state) == 0 ? state : 0;
        }
        catch (Exception)
        {
            // A missing export or a locked-down shell is not an error the user can act on:
            // fall back to "no full-screen state known".
            return 0;
        }
    }

    [DllImport("shell32.dll")]
    private static extern int SHQueryUserNotificationState(out int state);
}
