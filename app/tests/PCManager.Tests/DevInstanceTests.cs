// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

public sealed class DevInstanceTests
{
    private const string DefaultRoot = @"C:\Users\owner\AppData\Local\FPM";

    [Fact]
    public void Without_the_switch_every_value_is_the_production_one()
    {
        DevInstanceOptions options = DevInstanceOptions.Parse(new[] { "--no-splash" }, DefaultRoot);

        Assert.False(options.IsDev);
        Assert.Equal(DefaultRoot, options.DataRoot);
        Assert.Equal(@"Global\FPM_SingleInstance_8A4F2C1E", options.MutexName);
        Assert.Equal(string.Empty, options.PipeSuffix);
        Assert.Equal("FPM.Desktop.8A4F2C1E", options.AppUserModelId);
        Assert.Equal("FPM", options.ProductName);
        Assert.Null(options.ThemeOverride);
    }

    [Fact]
    public void The_dev_instance_gets_its_own_data_root()
    {
        DevInstanceOptions options = DevInstanceOptions.Parse(new[] { "--dev" }, DefaultRoot);

        Assert.True(options.IsDev);
        Assert.Equal(DefaultRoot + "-dev", options.DataRoot);
        Assert.NotEqual(DefaultRoot, options.DataRoot);
    }

    [Fact]
    public void The_dev_instance_never_shares_the_mutex_pipe_or_aumid()
    {
        DevInstanceOptions production = DevInstanceOptions.Parse(Array.Empty<string>(), DefaultRoot);
        DevInstanceOptions dev = DevInstanceOptions.Parse(new[] { "--dev" }, DefaultRoot);

        Assert.NotEqual(production.MutexName, dev.MutexName);
        Assert.NotEqual(production.AppUserModelId, dev.AppUserModelId);
        Assert.Equal(".Dev", dev.PipeSuffix);
        Assert.True(dev.PipeSuffix.Length > 0);
    }

    [Fact]
    public void The_dev_product_name_carries_the_badge()
    {
        DevInstanceOptions dev = DevInstanceOptions.Parse(new[] { "--dev" }, DefaultRoot);

        Assert.Equal("FPM DEV", dev.ProductName);
        Assert.Contains("DEV", dev.ProductName, StringComparison.Ordinal);
    }

    [Theory]
    [InlineData("--DEV")]
    [InlineData("--Dev")]
    public void The_switch_is_case_insensitive(string argument)
    {
        Assert.True(DevInstanceOptions.Parse(new[] { argument }, DefaultRoot).IsDev);
    }

    [Theory]
    [InlineData("light", ThemeOption.Light)]
    [InlineData("LIGHT", ThemeOption.Light)]
    [InlineData("dark", ThemeOption.Dark)]
    public void A_dev_instance_can_force_a_theme_without_saving_settings(
        string value, ThemeOption expected)
    {
        DevInstanceOptions options = DevInstanceOptions.Parse(
            new[] { "--dev", "--theme", value }, DefaultRoot);

        Assert.Equal(expected, options.ThemeOverride);
    }

    [Fact]
    public void The_theme_switch_is_ignored_without_dev()
    {
        DevInstanceOptions options = DevInstanceOptions.Parse(
            new[] { "--theme", "dark" }, DefaultRoot);

        Assert.False(options.IsDev);
        Assert.Null(options.ThemeOverride);
        Assert.Equal("FPM", options.ProductName);
    }

    [Fact]
    public void An_unknown_theme_value_does_not_guess()
    {
        DevInstanceOptions options = DevInstanceOptions.Parse(
            new[] { "--dev", "--theme", "sepia" }, DefaultRoot);

        Assert.True(options.IsDev);
        Assert.Null(options.ThemeOverride);
    }

    [Fact]
    public void A_trailing_theme_switch_without_a_value_is_ignored()
    {
        DevInstanceOptions options = DevInstanceOptions.Parse(
            new[] { "--dev", "--theme" }, DefaultRoot);

        Assert.True(options.IsDev);
        Assert.Null(options.ThemeOverride);
    }

    [Fact]
    public void The_dev_root_handles_a_trailing_separator()
    {
        DevInstanceOptions options = DevInstanceOptions.Parse(
            new[] { "--dev" }, DefaultRoot + "\\");

        Assert.Equal(DefaultRoot + "-dev", options.DataRoot);
        Assert.DoesNotContain(@"-dev\", options.DataRoot, StringComparison.Ordinal);
    }

    [Fact]
    public void Production_identity_is_restored_when_the_flag_is_applied_and_cleared()
    {
        try
        {
            AppInfo.UseDevIdentity(true);
            Assert.True(AppInfo.IsDevInstance);
            Assert.Equal("FPM DEV", AppInfo.ProductName);
            Assert.Equal("FPM.Dev.Desktop.8A4F2C1E", AppInfo.AppUserModelId);
            Assert.Equal("FPM_SingleInstance_DEV_8A4F2C1E", AppInfo.SingleInstanceMutexName);
        }
        finally
        {
            AppInfo.UseDevIdentity(false);
        }

        Assert.False(AppInfo.IsDevInstance);
        Assert.Equal("FPM", AppInfo.ProductName);
        Assert.Equal(@"Global\FPM_SingleInstance_8A4F2C1E", AppInfo.SingleInstanceMutexName);
    }
}
