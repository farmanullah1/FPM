// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Settings;
using Xunit;

namespace PCManager.Tests;

public sealed class SettingsTransferTests
{
    [Fact]
    public void Export_includes_portable_preferences_and_excludes_machine_state()
    {
        var settings = new RecordingSettings();
        settings.Current.Theme = ThemeOption.Dark;
        settings.Current.SmartBoostThresholdPercent = 81;
        settings.Current.QuarantineRetentionDays = 30;
        settings.Current.TemperatureUnit = TemperatureUnit.Fahrenheit;
        settings.Current.AndroidDisableInsteadOfUninstall = true;
        settings.Current.StartWithWindows = true;
        settings.Current.AdbPath = @"C:\private\adb.exe";
        settings.Current.AndroidSafetyAcknowledged = true;
        settings.Current.MainWindowWidth = 1440;
        settings.Current.SpeedTestEndpoint = "https://private.example.test/file";

        string json = new SettingsTransferService(settings, new TestLogger()).Export();

        Assert.DoesNotContain("StartWithWindows", json, StringComparison.OrdinalIgnoreCase);
        Assert.DoesNotContain("AdbPath", json, StringComparison.OrdinalIgnoreCase);
        Assert.DoesNotContain("AndroidSafetyAcknowledged", json, StringComparison.OrdinalIgnoreCase);
        Assert.DoesNotContain("MainWindowWidth", json, StringComparison.OrdinalIgnoreCase);
        Assert.DoesNotContain("SpeedTestEndpoint", json, StringComparison.OrdinalIgnoreCase);

        Assert.True(SettingsExportDocument.TryParse(json, out SettingsExportDocument? document, out _));
        Assert.NotNull(document);
        Assert.Equal(ThemeOption.Dark, document!.Theme);
        Assert.Equal(81, document.SmartBoostThresholdPercent);
        Assert.Equal(30, document.QuarantineRetentionDays);
        Assert.Equal(TemperatureUnit.Fahrenheit, document.TemperatureUnit);
        Assert.True(document.AndroidDisableInsteadOfUninstall);
    }

    [Fact]
    public void Import_applies_only_the_portable_fields_and_saves_once()
    {
        var source = new RecordingSettings();
        source.Current.Theme = ThemeOption.Dark;
        source.Current.SmartBoostEnabled = false;
        source.Current.SmartBoostThresholdPercent = 88;
        source.Current.ShowSplash = false;
        source.Current.CloseToTray = false;
        source.Current.ReduceMotion = true;
        source.Current.ToolbarFollowDesktops = false;
        source.Current.MainWindowFollowDesktops = true;
        source.Current.QuarantineRetentionDays = 30;
        source.Current.QuarantineMaxBytes = 5L * 1024 * 1024 * 1024;
        source.Current.TemperatureUnit = TemperatureUnit.Fahrenheit;
        source.Current.UsageTrackingEnabled = false;
        source.Current.AndroidDisableInsteadOfUninstall = true;
        source.Current.StartWithWindows = true;
        source.Current.AdbPath = "machine-specific";
        source.Current.AndroidSafetyAcknowledged = true;

        string json = new SettingsTransferService(source, new TestLogger()).Export();
        var target = new RecordingSettings();
        target.Current.Theme = ThemeOption.Light;

        SettingsImportResult result =
            new SettingsTransferService(target, new TestLogger()).Import(json);

        Assert.True(result.Success, result.Message);
        Assert.Equal(1, target.SaveCount);
        Assert.Equal(ThemeOption.Dark, target.Current.Theme);
        Assert.False(target.Current.SmartBoostEnabled);
        Assert.Equal(88, target.Current.SmartBoostThresholdPercent);
        Assert.False(target.Current.ShowSplash);
        Assert.False(target.Current.CloseToTray);
        Assert.True(target.Current.ReduceMotion);
        Assert.False(target.Current.ToolbarFollowDesktops);
        Assert.True(target.Current.MainWindowFollowDesktops);
        Assert.Equal(30, target.Current.QuarantineRetentionDays);
        Assert.Equal(5L * 1024 * 1024 * 1024, target.Current.QuarantineMaxBytes);
        Assert.Equal(TemperatureUnit.Fahrenheit, target.Current.TemperatureUnit);
        Assert.False(target.Current.UsageTrackingEnabled);
        Assert.True(target.Current.AndroidDisableInsteadOfUninstall);
        Assert.False(target.Current.StartWithWindows);
        Assert.Equal(string.Empty, target.Current.AdbPath);
        Assert.False(target.Current.AndroidSafetyAcknowledged);
    }

    [Theory]
    [InlineData(2, 75, 7, 2048)]
    [InlineData(1, 99, 7, 2048)]
    [InlineData(1, 75, 0, 2048)]
    [InlineData(1, 75, 7, 0)]
    public void Invalid_documents_are_refused_without_mutating_settings(
        int version,
        int threshold,
        int retentionDays,
        long maxMegabytes)
    {
        var target = new RecordingSettings();
        target.Current.Theme = ThemeOption.Light;
        target.Current.SmartBoostThresholdPercent = 70;

        var document = new SettingsExportDocument
        {
            Version = version,
            SmartBoostThresholdPercent = threshold,
            QuarantineRetentionDays = retentionDays,
            QuarantineMaxBytes = maxMegabytes * 1024 * 1024,
        };

        SettingsImportResult result =
            new SettingsTransferService(target, new TestLogger()).Import(document.Serialize());

        Assert.False(result.Success);
        Assert.Equal(0, target.SaveCount);
        Assert.Equal(ThemeOption.Light, target.Current.Theme);
        Assert.Equal(70, target.Current.SmartBoostThresholdPercent);
    }

    [Fact]
    public void Malformed_json_is_refused_without_mutating_settings()
    {
        var target = new RecordingSettings();
        SettingsImportResult result =
            new SettingsTransferService(target, new TestLogger()).Import("{not json");

        Assert.False(result.Success);
        Assert.Equal(0, target.SaveCount);
    }

    [Fact]
    public void File_round_trip_reads_and_writes_portable_settings()
    {
        string path = Path.Combine(
            Path.GetTempPath(),
            "fpm-settings-" + Guid.NewGuid().ToString("N") + ".json");
        var source = new RecordingSettings();
        source.Current.Theme = ThemeOption.Dark;
        source.Current.SmartBoostThresholdPercent = 90;

        try
        {
            var exporter = new SettingsTransferService(source, new TestLogger());
            exporter.ExportToFile(path);

            var target = new RecordingSettings();
            SettingsImportResult result =
                new SettingsTransferService(target, new TestLogger()).ImportFromFile(path);

            Assert.True(result.Success, result.Message);
            Assert.Equal(ThemeOption.Dark, target.Current.Theme);
            Assert.Equal(90, target.Current.SmartBoostThresholdPercent);
            Assert.Equal(1, target.SaveCount);
        }
        finally
        {
            File.Delete(path);
        }
    }

    private sealed class RecordingSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();
        public bool IsFirstRun => false;
        public int SaveCount { get; private set; }
        public void Save() => SaveCount++;
    }

    private sealed class TestLogger : IAppLogger
    {
        public string LogFilePath => "test";
        public void Info(string message) { }
        public void Error(string message, Exception? exception = null) { }
    }
}
