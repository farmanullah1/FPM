// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Abstractions;

/// <summary>
/// Reads a drive's currently available free space. The cleanup executor calls it before and after
/// a run; tests inject a deterministic sequence to prove the report comes from that re-measurement
/// rather than from the scan estimate or the sum of deleted file lengths.
/// </summary>
public interface IFreeSpaceProbe
{
    /// <summary>Free bytes on <paramref name="drive"/>, or null when the drive is not ready.</summary>
    long? GetAvailableFreeSpace(string drive);
}
