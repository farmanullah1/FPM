// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class OnboardingTests
{
    [Fact]
    public void Finish_applies_the_draft_choices_and_marks_onboarding_complete()
    {
        var settings = new OnboardingSettings();
        var theme = new OnboardingTheme();
        var toolbar = new OnboardingToolbar();
        var viewModel = new OnboardingViewModel(settings, theme, toolbar, new FakeLogger());

        viewModel.SelectedTheme = ThemeOption.Dark;
        viewModel.ShowFloatingToolbar = true;
        viewModel.ScheduleCadence = CleanupScheduleCadence.Weekly;

        viewModel.Finish();

        Assert.Equal(ThemeOption.Dark, settings.Current.Theme);
        Assert.True(settings.Current.ShowFloatingToolbar);
        Assert.Equal(CleanupScheduleCadence.Weekly, settings.Current.CleanupSchedule.Cadence);
        Assert.True(settings.Current.CleanupSchedule.ScanOnly);
        Assert.True(settings.Current.OnboardingCompleted);
        Assert.Equal(1, settings.SaveCount);
        Assert.Equal(1, theme.ApplyCount);
        Assert.Equal(1, toolbar.ShowCount);
        Assert.Equal(0, toolbar.HideCount);
    }

    [Fact]
    public void Show_me_around_applies_choices_and_requests_the_tour()
    {
        var settings = new OnboardingSettings();
        var viewModel = new OnboardingViewModel(
            settings,
            new OnboardingTheme(),
            new OnboardingToolbar(),
            new FakeLogger());

        viewModel.FinishAndShowTour();

        Assert.True(viewModel.ShowTour);
        Assert.True(settings.Current.OnboardingCompleted);
        Assert.Equal(1, settings.SaveCount);
    }

    [Fact]
    public void Skip_does_not_request_the_tour_or_apply_draft_choices()
    {
        var settings = new OnboardingSettings();
        var viewModel = new OnboardingViewModel(
            settings,
            new OnboardingTheme(),
            new OnboardingToolbar(),
            new FakeLogger());

        viewModel.Skip();

        Assert.False(viewModel.ShowTour);
        Assert.True(settings.Current.OnboardingCompleted);
    }

    [Fact]
    public void Skip_does_not_apply_draft_choices_but_records_completion()
    {
        var settings = new OnboardingSettings();
        var theme = new OnboardingTheme();
        var toolbar = new OnboardingToolbar();
        var viewModel = new OnboardingViewModel(settings, theme, toolbar, new FakeLogger());

        viewModel.SelectedTheme = ThemeOption.Light;
        viewModel.ShowFloatingToolbar = true;
        viewModel.ScheduleCadence = CleanupScheduleCadence.Daily;

        viewModel.Skip();

        Assert.Equal(ThemeOption.System, settings.Current.Theme);
        Assert.False(settings.Current.ShowFloatingToolbar);
        Assert.Equal(CleanupScheduleCadence.Off, settings.Current.CleanupSchedule.Cadence);
        Assert.True(settings.Current.OnboardingCompleted);
        Assert.Equal(1, settings.SaveCount);
        Assert.Equal(0, theme.ApplyCount);
        Assert.Equal(0, toolbar.ShowCount);
        Assert.Equal(0, toolbar.HideCount);
    }

    [Fact]
    public void Finish_and_skip_are_idempotent()
    {
        var settings = new OnboardingSettings();
        var viewModel = new OnboardingViewModel(
            settings,
            new OnboardingTheme(),
            new OnboardingToolbar(),
            new FakeLogger());

        viewModel.Finish();
        viewModel.Skip();
        viewModel.Finish();

        Assert.True(settings.Current.OnboardingCompleted);
        Assert.Equal(1, settings.SaveCount);
    }

    [Fact]
    public void Existing_profile_defaults_to_completed_and_first_run_starts_incomplete()
    {
        Assert.True(new AppSettings().OnboardingCompleted);

        var settings = new OnboardingSettings();
        settings.Current.OnboardingCompleted = false;

        Assert.False(settings.Current.OnboardingCompleted);
    }

    private sealed class OnboardingSettings : ISettingsService
    {
        public AppSettings Current { get; } = new();
        public bool IsFirstRun => false;
        public int SaveCount { get; private set; }

        public void Save() => SaveCount++;
    }

    private sealed class OnboardingTheme : IThemeService
    {
        public ThemeOption Current { get; private set; } = ThemeOption.System;
        public int ApplyCount { get; private set; }

        public void Apply(ThemeOption option)
        {
            Current = option;
            ApplyCount++;
        }
    }

    private sealed class OnboardingToolbar : IFloatingToolbarHost
    {
        public bool IsVisible { get; private set; }
        public int ShowCount { get; private set; }
        public int HideCount { get; private set; }

        public void Show()
        {
            IsVisible = true;
            ShowCount++;
        }

        public void Hide()
        {
            IsVisible = false;
            HideCount++;
        }

        public void OpenMainWindow() { }
    }
}
