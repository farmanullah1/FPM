// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Elevation;

/// <summary>One read-only System Restore point returned by Windows.</summary>
public sealed record RestorePointInfo(
    uint SequenceNumber,
    string Description,
    DateTime CreatedLocal)
{
    public string DisplayText =>
        $"{CreatedLocal:yyyy-MM-dd HH:mm} · {Description}";
}
