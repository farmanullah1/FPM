// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Sensors;
using PCManager.Services.Toolbox;
using Xunit;

namespace PCManager.Tests;

/// <summary>V8-21c9b: the Windows battery report tool and its honest no-battery state.</summary>
public sealed class BatteryReportToolTests
{
    [Fact]
    public void The_toolbox_lists_the_battery_report_under_system()
    {
        var service = new ToolboxService(new FakeLauncher(), new FakeLogger());

        ToolboxTool tool = Assert.Single(
            service.GetTools(),
            item => item.Id == "battery-report");

        Assert.Equal("Battery report", tool.Title);
        Assert.Equal(AiToolCategory.System, tool.Category);
    }

    [Fact]
    public async Task A_desktop_without_a_battery_says_so_and_opens_nothing()
    {
        var launcher = new FakeLauncher();
        var service = new ToolboxService(
            launcher,
            new FakeLogger(),
            new FakeBattery(hasBattery: false));

        OperationResult result = await service.LaunchAsync("battery-report");

        Assert.False(result.Success);
        Assert.Contains("No battery detected", result.Message);
        Assert.Empty(launcher.Started);
    }

    private sealed class FakeBattery : IBatteryProbe
    {
        private readonly bool _hasBattery;

        public FakeBattery(bool hasBattery) => _hasBattery = hasBattery;

        public BatteryProbeResult Read() => new() { HasBattery = _hasBattery };
    }

    private sealed class FakeLauncher : IToolLauncher
    {
        public List<string> Started { get; } = new();

        public void Start(string fileName, string? arguments = null) => Started.Add(fileName);

        public void OpenUri(string uri)
        {
        }

        public void OpenFolder(string path)
        {
        }
    }
}
