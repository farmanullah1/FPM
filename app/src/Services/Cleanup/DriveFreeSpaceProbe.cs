// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Abstractions;

namespace PCManager.Services.Cleanup;

/// <summary>The production free-space probe: a plain DriveInfo read that never throws.</summary>
internal sealed class DriveFreeSpaceProbe : IFreeSpaceProbe
{
    public long? GetAvailableFreeSpace(string drive)
    {
        try
        {
            var info = new DriveInfo(drive);
            return info.IsReady ? info.AvailableFreeSpace : null;
        }
        catch
        {
            // A disconnected or invalid drive is simply not reported.
            return null;
        }
    }
}
