// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>Reads FPM's own process counters. Implementations may throw; the caller reports it.</summary>
public interface IProcessMetricsReader
{
    ProcessMetricsSnapshot Read();
}

/// <summary>
/// v7 §17 Diagnostics: samples FPM's own resource use and turns it into whatever fraction this PC's
/// circumstances genuinely support.
/// </summary>
public interface IAppDiagnosticsService
{
    DiagnosticsReport Sample();
}
