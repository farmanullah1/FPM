// SPDX-License-Identifier: GPL-3.0-or-later
using Xunit;

namespace PCManager.Tests;

public sealed class AudioGuardInstallerScriptTests
{
    [Fact]
    public void Installer_removes_the_audio_guard_run_value_and_never_launches_by_default()
    {
        string? root = FindRepoRoot();
        Assert.NotNull(root);
        string script = File.ReadAllText(Path.Combine(root!, "installer.iss"));

        Assert.Contains("FPM-AudioGuard", script);
        Assert.Contains("RemoveAudioGuardRun", script);
        Assert.Contains("runasoriginaluser", script);
        Assert.Contains("unchecked", script);
    }

    private static string? FindRepoRoot()
    {
        DirectoryInfo? directory = new(AppContext.BaseDirectory);
        for (int depth = 0; depth < 10 && directory is not null; depth++, directory = directory.Parent)
        {
            if (File.Exists(Path.Combine(directory.FullName, "installer.iss")))
            {
                return directory.FullName;
            }
        }

        return null;
    }
}
