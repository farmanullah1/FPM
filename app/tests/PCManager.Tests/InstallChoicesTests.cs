// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Install;
using Xunit;

namespace PCManager.Tests;

public sealed class InstallChoicesTests : IDisposable
{
    private readonly string _dir = Path.Combine(
        Path.GetTempPath(), "fpm-install-choices-" + Guid.NewGuid().ToString("N"));

    public InstallChoicesTests() => Directory.CreateDirectory(_dir);

    public void Dispose()
    {
        try
        {
            Directory.Delete(_dir, recursive: true);
        }
        catch (IOException)
        {
            // A leftover temp folder is harmless.
        }
    }

    [Fact]
    public void Missing_file_applies_nothing()
    {
        var settings = new FakeSettings();
        var startup = new FakeStartup();

        Assert.Null(InstallChoices.Read(Path.Combine(_dir, InstallChoices.FileName)));
        Assert.Null(InstallChoices.ApplyOnce(_dir, settings, startup));
        Assert.Empty(startup.Calls);
    }

    [Fact]
    public void Malformed_file_applies_nothing_instead_of_throwing()
    {
        File.WriteAllText(Path.Combine(_dir, InstallChoices.FileName), "{ not json");

        Assert.Null(InstallChoices.Read(Path.Combine(_dir, InstallChoices.FileName)));
    }

    [Fact]
    public void Ticked_choices_are_applied_for_this_user_and_never_twice()
    {
        File.WriteAllText(
            Path.Combine(_dir, InstallChoices.FileName),
            "{\"startup\": true, \"toolbar\": true}");
        var settings = new FakeSettings();
        var startup = new FakeStartup();

        InstallChoices? applied = InstallChoices.ApplyOnce(_dir, settings, startup);

        Assert.NotNull(applied);
        Assert.True(applied!.StartWithWindows);
        Assert.Equal(new[] { "enable:True" }, startup.Calls);
        Assert.True(settings.Current.StartWithWindows);
        Assert.True(settings.Current.ShowFloatingToolbar);
        Assert.Equal(1, settings.Saves);

        // A second start must not re-enable what the user may have turned off since.
        Assert.Null(InstallChoices.ApplyOnce(_dir, settings, startup));
        Assert.Single(startup.Calls);
    }

    [Fact]
    public void Unticked_choices_change_nothing()
    {
        File.WriteAllText(
            Path.Combine(_dir, InstallChoices.FileName),
            "{\"startup\": false, \"toolbar\": false}");
        var settings = new FakeSettings();
        var startup = new FakeStartup();

        InstallChoices? applied = InstallChoices.ApplyOnce(_dir, settings, startup);

        Assert.NotNull(applied);
        Assert.Empty(startup.Calls);
        Assert.False(settings.Current.ShowFloatingToolbar);
    }

    private sealed class FakeSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();

        public bool IsFirstRun => false;

        public int Saves { get; private set; }

        public void Save() => Saves++;
    }

    private sealed class FakeStartup : IAppStartupService
    {
        public List<string> Calls { get; } = new();

        public bool IsEnabled() => Calls.Count > 0;

        public OperationResult SetEnabled(bool enabled) => SetEnabled(enabled, toolbarOnly: false);

        public OperationResult SetEnabled(bool enabled, bool toolbarOnly)
        {
            Calls.Add($"enable:{toolbarOnly}");
            return OperationResult.Ok("ok");
        }
    }
}
