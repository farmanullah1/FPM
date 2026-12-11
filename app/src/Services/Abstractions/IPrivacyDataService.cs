// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

/// <summary>
/// v7 §18 Privacy &amp; Data: reports where FPM writes, what each area keeps, and clears FPM's own
/// local records on request. It never touches user documents or Windows folders.
/// </summary>
public interface IPrivacyDataService
{
    PrivacyReport Inspect();

    OperationResult ClearLogs();

    OperationResult ClearGrowthSnapshots();

    OperationResult ClearCleanupHistory();
}
