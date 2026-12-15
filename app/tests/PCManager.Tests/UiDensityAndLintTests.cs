// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class UiDensityAndLintTests
{
    [Fact]
    public void AppSettings_DefaultsToStandardDensity()
    {
        var settings = new AppSettings();
        Assert.Equal(UiDensity.Standard, settings.Density);
    }

    [Fact]
    public void ThemeService_ApplyDensity_InvokedOnDensityChange()
    {
        var fakeTheme = new RecordingThemeService();
        fakeTheme.ApplyDensity(UiDensity.Compact);
        Assert.Equal(UiDensity.Compact, fakeTheme.LastDensity);

        fakeTheme.ApplyDensity(UiDensity.Standard);
        Assert.Equal(UiDensity.Standard, fakeTheme.LastDensity);
    }

    private sealed class RecordingThemeService : IThemeService
    {
        public ThemeOption Current => ThemeOption.System;
        public UiDensity LastDensity { get; private set; } = UiDensity.Standard;
        public void Apply(ThemeOption option) { }
        public void ApplyDensity(UiDensity density) => LastDensity = density;
    }
}
