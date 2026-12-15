// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Core.Restore;
using PCManager.Services.Abstractions;
using PCManager.Services.Restore;
using Xunit;

namespace PCManager.Tests;

public sealed class DefaultSettingsDriftTests
{
    [Fact]
    public void Baseline_captured_during_measurement_is_persisted()
    {
        var settings = new FakeSettings();
        var service = new DefaultSettingsDriftService(
            settings,
            new FakeStartup(),
            new FakeHosts(),
            new TestLogger());

        DefaultSettingsReport report = service.Measure();

        Assert.NotNull(settings.Current.DefaultSettingsBaseline);
        Assert.Contains("Baseline captured", report.Summary, StringComparison.OrdinalIgnoreCase);
        Assert.Equal(1, settings.SaveCount);
    }

    [Fact]
    public void Changed_browser_row_can_be_accepted_as_the_new_baseline()
    {
        var settings = new FakeSettings
        {
            Current = new AppSettings
            {
                DefaultSettingsBaseline = new DefaultSettingsBaseline
                {
                    BrowserProgId = "NotTheCurrentBrowser",
                    StartupInitialized = true,
                }
            }
        };
        var service = new DefaultSettingsDriftService(
            settings,
            new FakeStartup(),
            new FakeHosts(),
            new TestLogger());

        DefaultSettingDrift browser = Assert.Single(
            service.Measure().Rows,
            row => row.Id == "browser");
        Assert.True(browser.IsChanged);

        OperationResult accepted = service.Accept("browser");
        Assert.True(accepted.Success);
        Assert.NotEqual("NotTheCurrentBrowser", settings.Current.DefaultSettingsBaseline!.BrowserProgId);

        DefaultSettingDrift after = Assert.Single(
            service.Measure().Rows,
            row => row.Id == "browser");
        Assert.False(after.IsChanged);
    }

    private sealed class FakeSettings : ISettingsService
    {
        public AppSettings Current { get; set; } = new();
        public bool IsFirstRun => false;
        public int SaveCount { get; private set; }
        public void Save() => SaveCount++;
    }

    private sealed class FakeStartup : IStartupManager
    {
        public IReadOnlyList<StartupApp> GetStartupApps() => Array.Empty<StartupApp>();
        public OperationResult SetEnabled(StartupApp app, bool enabled) => OperationResult.Ok("Changed");
    }

    private sealed class FakeHosts : IHostsBlockService
    {
        public HostsBlockState GetState() => new(0, "none");
        public Task<OperationResult> ApplyAsync(string domainsText, CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("Applied"));
        public Task<OperationResult> RemoveAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("Removed"));
    }
}
