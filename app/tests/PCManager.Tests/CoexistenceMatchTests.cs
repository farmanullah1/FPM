// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Processes;
using Xunit;

namespace PCManager.Tests;

public sealed class CoexistenceMatchTests
{
    [Theory]
    [InlineData("Microsoft PC Manager", true)]
    [InlineData("Microsoft PC Manager 3.23.3.0", true)]
    [InlineData("Microsoft PC Manager Service", true)]
    [InlineData("PC Manager", false)]
    [InlineData("Acme PC Manager", false)]
    [InlineData("", false)]
    [InlineData(null, false)]
    public void DisplayName_RequiresMicrosoftAndPcManager(string? displayName, bool expected)
        => Assert.Equal(expected, CoexistenceMatch.IsDisplayName(displayName));

    [Theory]
    [InlineData("MSPCManager", true)]
    [InlineData("mspcmanager", true)]
    [InlineData("MSPCManagerService", false)]
    [InlineData("FPM", false)]
    public void UninstallKeyName_MatchesOnlyTheShell(string? keyName, bool expected)
        => Assert.Equal(expected, CoexistenceMatch.IsUninstallKeyName(keyName));

    [Theory]
    [InlineData("MSPCManager", true)]
    [InlineData("MSPCManagerService", true)]
    [InlineData("MPCMDRUN.exe", true)]
    [InlineData("mspcmanagercore", true)]
    [InlineData("explorer", false)]
    [InlineData("FPM", false)]
    [InlineData(null, false)]
    public void ProcessName_MatchesTheShippedExecutables(string? processName, bool expected)
        => Assert.Equal(expected, CoexistenceMatch.IsProcessName(processName));
}
