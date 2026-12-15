// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Abstractions;

/// <summary>
/// HM-07: answers whether Microsoft PC Manager is installed or running on this PC, so Home can
/// show its coexistence notice. Read-only: nothing is stopped, edited or removed.
/// </summary>
public interface ICoexistenceProbe
{
    /// <summary>
    /// True only when an Uninstall entry or a running process positively identifies Microsoft PC
    /// Manager. A failed read returns false, so the notice stays hidden rather than guessing.
    /// </summary>
    Task<bool> IsMicrosoftPcManagerPresentAsync(CancellationToken cancellationToken = default);
}
