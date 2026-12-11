// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Infrastructure;

public sealed class PortableModeService : IPortableModeService
{
    public PortableModeService(PortableModeStatus status)
    {
        Status = status;
    }

    public PortableModeStatus Status { get; }

    public bool IsPortable => Status.IsPortable;

    public bool AllowsStartupRegistration => !Status.IsPortable;

    public string StartupBlockedReason => Status.IsPortable
        ? "Portable mode leaves the registry alone, so Start with Windows is unavailable. " +
          "Create a shortcut in your Startup folder instead."
        : string.Empty;
}
