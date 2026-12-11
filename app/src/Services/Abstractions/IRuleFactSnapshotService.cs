// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Rules;

namespace PCManager.Services.Abstractions;

/// <summary>One measurement pass over the facts the rules use (card V9-05).</summary>
public interface IRuleFactSnapshotService
{
    RuleFactSnapshot Capture();
}
