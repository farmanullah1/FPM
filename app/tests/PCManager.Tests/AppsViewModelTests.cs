// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class AppsViewModelTests
{
    [Fact]
    public void Process_filter_is_case_insensitive_and_name_sort_is_stable()
    {
        RunningAppViewModel[] apps =
        {
            App("Code", 100, 20),
            App("Chrome", 500, 10),
            App("Calendar", 200, 5),
        };

        IReadOnlyList<RunningAppViewModel> filtered =
            AppsViewModel.FilterAndSortProcesses(apps, "c", "Name");

        Assert.Equal(new[] { "Calendar", "Chrome", "Code" }, filtered.Select(app => app.Name));
    }

    [Fact]
    public void Process_sort_supports_memory_and_cpu()
    {
        RunningAppViewModel[] apps =
        {
            App("Small", 100, 30),
            App("Large", 900, 10),
            App("Busy", 200, 80),
        };

        Assert.Equal("Large",
            AppsViewModel.FilterAndSortProcesses(apps, null, "Memory").First().Name);
        Assert.Equal("Busy",
            AppsViewModel.FilterAndSortProcesses(apps, null, "CPU").First().Name);
    }

    [Fact]
    public void Process_filter_can_hide_every_matching_row_without_fake_results()
    {
        RunningAppViewModel[] apps =
        {
            App("Code", 100, 20),
            App("Chrome", 500, 10),
        };

        Assert.Empty(
            AppsViewModel.FilterAndSortProcesses(apps, "missing", "Memory"));
    }

    [Fact]
    public void Startup_filter_uses_real_enabled_state()
    {
        StartupAppViewModel[] apps =
        {
            Startup("Enabled app", true),
            Startup("Disabled app", false),
        };

        Assert.Equal(2, AppsViewModel.FilterStartupApps(apps, "All").Count);
        Assert.Equal("Enabled app",
            Assert.Single(AppsViewModel.FilterStartupApps(apps, "Enabled")).Name);
        Assert.Equal("Disabled app",
            Assert.Single(AppsViewModel.FilterStartupApps(apps, "Disabled")).Name);
    }

    [Fact]
    public void Startup_filter_unknown_value_returns_all_rows()
    {
        StartupAppViewModel[] apps =
        {
            Startup("Enabled app", true),
            Startup("Disabled app", false),
        };

        Assert.Equal(2, AppsViewModel.FilterStartupApps(apps, "missing").Count);
    }

    [Fact]
    public void Dedicated_startup_New_filter_marks_only_entries_outside_the_baseline()
    {
        StartupAppViewModel[] apps =
        {
            Startup("Existing", true),
            Startup("Added", false),
        };

        IReadOnlySet<string> baseline = new HashSet<string> { "Existing" };
        IReadOnlyList<StartupAppViewModel> filtered =
            StartupPageViewModel.FilterApps(apps, "New", baseline);

        Assert.Equal("Added", Assert.Single(filtered).Name);
    }

    [Fact]
    public void Dedicated_startup_filters_enabled_disabled_and_all_by_real_state()
    {
        StartupAppViewModel[] apps =
        {
            Startup("Enabled app", true),
            Startup("Disabled app", false),
        };

        Assert.Equal(2, StartupPageViewModel.FilterApps(apps, "All", null).Count);
        Assert.Equal("Enabled app",
            Assert.Single(StartupPageViewModel.FilterApps(apps, "Enabled", null)).Name);
        Assert.Equal("Disabled app",
            Assert.Single(StartupPageViewModel.FilterApps(apps, "Disabled", null)).Name);
    }

    private static StartupAppViewModel Startup(string name, bool enabled) =>
        new(
            new StartupApp
            {
                Id = name,
                Name = name,
                IsEnabled = enabled,
            },
            null!,
            _ => { });

    private static RunningAppViewModel App(string name, long memory, double cpu) =>
        new(
            new ProcessInfo
            {
                ProcessId = name.GetHashCode(),
                Name = name,
                MemoryBytes = memory,
                CpuPercent = cpu,
            },
            _ => Task.CompletedTask);
}
