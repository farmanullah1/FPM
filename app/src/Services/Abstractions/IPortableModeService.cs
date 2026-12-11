// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>v7 §19: exposes the data root chosen at startup and what portable mode forbids.</summary>
public interface IPortableModeService
{
    PortableModeStatus Status { get; }

    bool IsPortable { get; }

    bool AllowsStartupRegistration { get; }

    string StartupBlockedReason { get; }
}
