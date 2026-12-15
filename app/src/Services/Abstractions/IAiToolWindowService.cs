// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Abstractions;

/// <summary>Opens the single local-tool window from a page or the floating toolbar.</summary>
public interface IAiToolWindowService
{
    void Open(string toolId);
}