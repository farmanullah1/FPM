// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Shell;
using PCManager.Core.Navigation;

namespace PCManager.Services;

/// <summary>Registers FPM's typed taskbar Jump List tasks.</summary>
internal static class AppJumpList
{
    public static void Apply(string? applicationPath)
    {
        if (string.IsNullOrWhiteSpace(applicationPath) || Application.Current is null)
        {
            return;
        }

        try
        {
            var list = new JumpList();
            foreach (JumpListTaskSpec spec in JumpListCatalog.Tasks)
            {
                list.JumpItems.Add(new JumpTask
                {
                    Title = spec.Title,
                    Arguments = spec.Arguments,
                    Description = spec.Description,
                    ApplicationPath = applicationPath
                });
            }

            JumpList.SetJumpList(Application.Current, list);
            list.Apply();
        }
        catch
        {
            // Jump List registration is best-effort; shell policy may disable recent/task items.
        }
    }
}
