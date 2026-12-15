// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Abstractions;

/// <summary>
/// Isolated cleaner: temporary files older than 48 hours in the user and Windows
/// temp folders. Used by both the Health Check module and PC Boost.
/// </summary>
public interface ITempFileCleaner
{
    /// <summary>Bytes that <see cref="Clean"/> could release right now.</summary>
    long GetReclaimableBytes();

    /// <summary>Deletes the files and returns the bytes actually freed.</summary>
    long Clean();

    /// <summary>
    /// Deletes only the Safe tier (§4): this user's own temp folder, never the machine-wide temp.
    /// Used by Boost, which must not touch files that need elevation or belong to other accounts.
    /// </summary>
    long CleanSafeUserTemp();
}
