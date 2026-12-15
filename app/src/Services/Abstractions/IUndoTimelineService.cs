// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Restore;
using PCManager.Core.Models;

namespace PCManager.Services.Abstractions;

public interface IUndoTimelineService
{
    IReadOnlyList<UndoEntry> Load();
    Task<OperationResult> UndoAsync(string entryId);
}
