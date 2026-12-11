// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>Process enumeration with CPU deltas, plus End Task.</summary>
public interface IProcessManager
{
    IReadOnlyList<ProcessInfo> GetProcesses();
    OperationResult EndProcess(int processId);

    /// <summary>§7.4 graceful step: asks the window to close and waits; never terminates.</summary>
    OperationResult RequestClose(int processId, TimeSpan wait);
}
