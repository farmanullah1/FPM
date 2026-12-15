// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Infrastructure;
using PCManager.Services.Startup;
using Xunit;

namespace PCManager.Tests;

public sealed class PortableModeTests
{
    private const string InstalledRoot = @"C:\Users\someone\AppData\Local\FPM";

    [Fact]
    public void Without_a_flag_FPM_keeps_the_installed_data_folder()
    {
        string directory = NewTempDirectory();
        try
        {
            PortableModeStatus status = PortableModeResolver.Resolve(
                directory, InstalledRoot, Array.Empty<string>(), _ => true);

            Assert.False(status.IsPortable);
            Assert.Equal(InstalledRoot, status.DataRoot);
            Assert.Equal(PortableModeStatus.NoFlag, status.FlagSource);
            Assert.Contains("keeps its per-user data folder", status.Reason);
            Assert.Equal("Installed mode", status.ModeText);
        }
        finally
        {
            Directory.Delete(directory, recursive: true);
        }
    }

    [Fact]
    public void A_portable_flag_next_to_the_exe_chooses_Data_under_it()
    {
        string directory = NewTempDirectory();
        try
        {
            File.WriteAllText(Path.Combine(directory, PortableModeResolver.FlagFileName), string.Empty);

            PortableModeStatus status = PortableModeResolver.Resolve(
                directory, InstalledRoot, Array.Empty<string>(), _ => true);

            Assert.True(status.IsPortable);
            Assert.Equal(
                Path.Combine(Path.GetFullPath(directory), PortableModeResolver.DataFolderName),
                status.DataRoot);
            Assert.Equal(PortableModeStatus.FileFlag, status.FlagSource);
            Assert.Contains("no Run value or scheduled task", status.Reason);
            Assert.Equal("Portable mode", status.ModeText);
        }
        finally
        {
            Directory.Delete(directory, recursive: true);
        }
    }

    [Theory]
    [InlineData("--portable")]
    [InlineData("--PORTABLE")]
    public void The_portable_argument_also_chooses_portable_mode(string argument)
    {
        string directory = NewTempDirectory();
        try
        {
            PortableModeStatus status = PortableModeResolver.Resolve(
                directory, InstalledRoot, new[] { argument }, _ => true);

            Assert.True(status.IsPortable);
            Assert.Equal(PortableModeStatus.ArgumentFlag, status.FlagSource);
        }
        finally
        {
            Directory.Delete(directory, recursive: true);
        }
    }

    [Fact]
    public void An_unwritable_portable_folder_falls_back_instead_of_failing()
    {
        string directory = NewTempDirectory();
        try
        {
            File.WriteAllText(Path.Combine(directory, PortableModeResolver.FlagFileName), string.Empty);

            PortableModeStatus status = PortableModeResolver.Resolve(
                directory, InstalledRoot, Array.Empty<string>(), _ => false);

            Assert.False(status.IsPortable);
            Assert.Equal(InstalledRoot, status.DataRoot);
            Assert.Contains("is not writable", status.Reason);
            Assert.Equal(PortableModeStatus.FileFlag, status.FlagSource);
        }
        finally
        {
            Directory.Delete(directory, recursive: true);
        }
    }

    [Fact]
    public void A_requested_portable_mode_without_an_application_folder_is_refused()
    {
        PortableModeStatus status = PortableModeResolver.Resolve(
            null, InstalledRoot, new[] { "--portable" }, _ => true);

        Assert.False(status.IsPortable);
        Assert.Equal(InstalledRoot, status.DataRoot);
        Assert.Contains("could not be determined", status.Reason);
        Assert.Equal(PortableModeStatus.ArgumentFlag, status.FlagSource);
    }

    [Fact]
    public void An_invalid_application_folder_is_refused_rather_than_thrown()
    {
        PortableModeStatus status = PortableModeResolver.Resolve(
            "bad\0path", InstalledRoot, new[] { "--portable" }, _ => true);

        Assert.False(status.IsPortable);
        Assert.Equal(InstalledRoot, status.DataRoot);
        Assert.Contains("not a valid path", status.Reason);
    }

    [Fact]
    public void The_write_probe_accepts_a_writable_folder_and_says_no_to_a_file()
    {
        string directory = NewTempDirectory();
        string file = Path.Combine(directory, "not-a-folder");
        try
        {
            File.WriteAllText(file, "x");

            Assert.True(PortableModeResolver.ProbeWritable(directory));
            Assert.False(PortableModeResolver.ProbeWritable(file));
        }
        finally
        {
            Directory.Delete(directory, recursive: true);
        }
    }

    [Fact]
    public void The_service_reports_what_portable_mode_forbids()
    {
        var portable = new PortableModeService(
            new PortableModeStatus(true, @"C:\FPM\Data", "Portable.", PortableModeStatus.FileFlag));
        var installed = new PortableModeService(
            new PortableModeStatus(false, InstalledRoot, "Installed.", PortableModeStatus.NoFlag));

        Assert.True(portable.IsPortable);
        Assert.False(portable.AllowsStartupRegistration);
        Assert.Contains("registry", portable.StartupBlockedReason);
        Assert.True(installed.AllowsStartupRegistration);
        Assert.Equal(string.Empty, installed.StartupBlockedReason);
    }

    [Fact]
    public void Startup_registration_is_refused_in_portable_mode_without_touching_the_registry()
    {
        var startup = new AppStartupService(
            new PortableModeService(
                new PortableModeStatus(true, @"C:\FPM\Data", "Portable.", PortableModeStatus.ArgumentFlag)));

        Assert.False(startup.IsEnabled());

        var result = startup.SetEnabled(true);

        Assert.False(result.Success);
        Assert.Contains("registry", result.Message);
    }

    private static string NewTempDirectory()
    {
        string directory = Path.Combine(
            Path.GetTempPath(),
            "fpm-portable-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(directory);
        return directory;
    }
}
