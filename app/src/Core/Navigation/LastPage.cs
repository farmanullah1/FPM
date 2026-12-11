// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Navigation;

/// <summary>
/// SH-07: restore the last page on launch when the setting is on, but never restore a key that no
/// longer exists (a page can be removed or hidden by a feature switch).
/// </summary>
public static class LastPage
{
    public const string Home = "home";

    public static string? Resolve(bool remember, string? lastKey, IEnumerable<string> availableKeys)
    {
        if (!remember || string.IsNullOrWhiteSpace(lastKey))
        {
            return null;
        }

        foreach (string key in availableKeys)
        {
            if (string.Equals(key, lastKey, StringComparison.Ordinal))
            {
                return key;
            }
        }

        return null;
    }
}
