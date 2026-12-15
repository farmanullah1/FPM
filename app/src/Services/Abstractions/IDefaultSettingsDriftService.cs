// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Core.Restore;

namespace PCManager.Services.Abstractions;

/// <summary>Measures real default-setting drift against the baseline the user accepted.</summary>
public interface IDefaultSettingsDriftService
{
    DefaultSettingsReport Measure();

    /// <summary>Stores the current value of one row as the new baseline.</summary>
    OperationResult Accept(string settingId);

    /// <summary>Restores a value FPM can write itself; UI-owned rows return the route to use.</summary>
    OperationResult Restore(string settingId);
}
