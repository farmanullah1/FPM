// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>What one read of the Windows boot diagnostics produced, including the failure reason.</summary>
public sealed record BootTimeReadResult(IReadOnlyList<BootPerformanceSample> Samples, string? Error);

/// <summary>
/// Read-only boot durations from the Windows diagnostics event log. It never writes an event and
/// reports why it could not read instead of returning a fabricated duration.
/// </summary>
public interface IBootTimeReader
{
    BootTimeReadResult ReadRecent(int maximum);
}
