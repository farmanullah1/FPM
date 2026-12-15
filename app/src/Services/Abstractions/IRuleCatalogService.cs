// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Rules;

namespace PCManager.Services.Abstractions;

/// <summary>
/// The shipped rules with the user's overrides applied (card V9-05). Saving an override rewrites
/// <c>rules/overrides.json</c> and re-applies it, so the page and the engine never disagree.
/// </summary>
public interface IRuleCatalogService
{
    RuleDocument Document { get; }

    /// <summary>The shipped file before overrides; the page's "reset to default" baseline.</summary>
    RuleDocument Shipped { get; }

    /// <summary>Why an override was ignored, if one was; empty when the file was clean.</summary>
    IReadOnlyList<string> Warnings { get; }

    string OverridesPath { get; }

    void Reload();

    bool SaveOverrides(IEnumerable<RuleOverrideEntry> entries, out string? error);

    void ResetOverrides();
}
