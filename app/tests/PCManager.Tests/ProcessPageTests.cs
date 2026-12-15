// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Core.Processes;
using PCManager.Services.Abstractions;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// V8-07 §7.4: the Process page splits apps from background processes, and End only ends a task
/// after the app ignored a graceful close and the owner confirmed a second time.
/// </summary>
public sealed class ProcessPageTests
{
    [Fact]
    public void Apps_are_non_system_windowed_processes_and_background_ones_have_no_window()
    {
        ProcessInfo[] all =
        {
            App(1, "chrome", 900, hasWindow: true),
            App(2, "svchost", 700, hasWindow: false, isSystem: true),
            App(3, "teams", 400, hasWindow: true),
            App(4, "OneDrive", 300, hasWindow: false),
        };

        Assert.Equal(new[] { "chrome", "teams" }, ProcessList.Foreground(all).Select(process => process.Name));
        Assert.Equal(new[] { "OneDrive" }, ProcessList.Background(all).Select(process => process.Name));
        Assert.DoesNotContain(ProcessList.Foreground(all), process => process.IsSystem);
    }

    [Fact]
    public void The_suggested_list_is_the_heaviest_eight_in_the_all_apps_order()
    {
        ProcessInfo[] apps = Enumerable.Range(1, 12)
            .Select(index => App(index, $"app{index:00}", index * 100, hasWindow: true))
            .ToArray();

        IReadOnlyList<ProcessInfo> foreground = ProcessList.Foreground(apps);

        Assert.Equal(12, foreground.Count);
        Assert.Equal(8, ProcessList.Suggested(foreground).Count);
        Assert.Equal(
            foreground.Take(8).Select(process => process.Name),
            ProcessList.Suggested(foreground).Select(process => process.Name));
        Assert.Equal("app12", foreground[0].Name);
    }

    [Fact]
    public void Search_and_sort_apply_to_the_measured_rows()
    {
        ProcessInfo[] apps =
        {
            App(1, "chrome", 900, hasWindow: true, cpu: 2),
            App(2, "code", 1200, hasWindow: true, cpu: 30),
            App(3, "chromedriver", 100, hasWindow: true, cpu: 1),
        };

        Assert.Equal(2, ProcessList.FilterAndSort(apps, "chrom", "Memory").Count);
        Assert.Equal("code", ProcessList.FilterAndSort(apps, null, "CPU")[0].Name);
        Assert.Equal(new[] { "chrome", "chromedriver", "code" },
            ProcessList.FilterAndSort(apps, null, "Name").Select(process => process.Name));
    }

    [Fact]
    public void Footprint_counts_the_apps_and_their_measured_memory()
    {
        ProcessInfo[] apps =
        {
            App(1, "chrome", 1024 * 1024, hasWindow: true),
            App(2, "code", 1024 * 1024, hasWindow: true),
        };

        Assert.Equal("2 apps · 2 MB in use", ProcessList.FootprintText(apps));
        Assert.Equal("1 app · 1 MB in use", ProcessList.FootprintText(new[] { apps[0] }));
    }

    [Fact]
    public async Task An_app_that_ignores_the_close_asks_once_before_the_task_ends()
    {
        var service = new FakeProcessService(
            new[] { App(7, "editor", 1_000_000, hasWindow: true) },
            closeExits: false);

        ProcessViewModel viewModel = Create(service);
        await viewModel.RefreshAsync();

        ProcessRowViewModel row = viewModel.EndTheseApps.Single();
        await row.EndCommand.ExecuteAsync(null);

        Assert.Equal(1, service.CloseRequests);
        Assert.Equal(0, service.EndRequests);
        Assert.True(viewModel.NeedsEndTaskConfirm);
        Assert.Contains("editor is still running", viewModel.EndPrompt);
        Assert.Contains("still running", viewModel.StatusMessage);

        await viewModel.ConfirmEndTaskCommand.ExecuteAsync(null);

        Assert.Equal(1, service.EndRequests);
        Assert.False(viewModel.NeedsEndTaskConfirm);
        Assert.Contains("ended", viewModel.StatusMessage);
        Assert.Empty(viewModel.EndTheseApps);
    }

    [Fact]
    public async Task A_graceful_close_never_offers_the_second_confirm()
    {
        var service = new FakeProcessService(
            new[] { App(7, "editor", 1_000_000, hasWindow: true) },
            closeExits: true);

        ProcessViewModel viewModel = Create(service);
        await viewModel.RefreshAsync();
        await viewModel.EndTheseApps.Single().EndCommand.ExecuteAsync(null);

        Assert.Equal(1, service.CloseRequests);
        Assert.Equal(0, service.EndRequests);
        Assert.False(viewModel.NeedsEndTaskConfirm);
        Assert.Contains("closed itself", viewModel.StatusMessage);
    }

    [Fact]
    public async Task Keeping_the_app_running_clears_the_confirm_and_never_ends_it()
    {
        var service = new FakeProcessService(
            new[] { App(7, "editor", 1_000_000, hasWindow: true) },
            closeExits: false);

        ProcessViewModel viewModel = Create(service);
        await viewModel.RefreshAsync();
        await viewModel.EndTheseApps.Single().EndCommand.ExecuteAsync(null);

        viewModel.CancelEndTaskCommand.Execute(null);

        Assert.False(viewModel.NeedsEndTaskConfirm);
        Assert.Equal(0, service.EndRequests);
        Assert.Contains("left running", viewModel.StatusMessage);
    }

    [Fact]
    public void The_memory_tab_is_reachable_from_the_old_memory_route()
    {
        ProcessViewModel viewModel = Create(new FakeProcessService(Array.Empty<ProcessInfo>()));

        Assert.True(viewModel.IsAppsTab);

        viewModel.ShowMemoryTab();

        Assert.True(viewModel.IsMemoryTab);
        Assert.False(viewModel.IsAppsTab);
        Assert.False(viewModel.IsBackgroundTab);
    }

    private static ProcessViewModel Create(FakeProcessService service) =>
        new(service, new TestLogger());

    private static ProcessInfo App(
        int id,
        string name,
        long memory,
        bool hasWindow,
        bool isSystem = false,
        double cpu = 0) =>
        new()
        {
            ProcessId = id,
            Name = name,
            MemoryBytes = memory,
            CpuPercent = cpu,
            IsSystem = isSystem,
            HasMainWindow = hasWindow,
        };

    private sealed class FakeProcessService : IProcessService
    {
        private readonly ProcessInfo[] _processes;
        private readonly bool _closeExits;

        public FakeProcessService(ProcessInfo[] processes, bool closeExits = true)
        {
            _processes = processes;
            _closeExits = closeExits;
        }

        public int CloseRequests { get; private set; }

        public int EndRequests { get; private set; }

        public Task<IReadOnlyList<ProcessInfo>> GetProcessesAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<ProcessInfo>>(
                EndRequests > 0 ? Array.Empty<ProcessInfo>() : _processes);

        public Task<OperationResult> EndProcessAsync(int processId, CancellationToken cancellationToken = default)
        {
            EndRequests++;
            return Task.FromResult(OperationResult.Ok($"{_processes[0].Name} (PID {processId}) was ended."));
        }

        public Task<OperationResult> RequestCloseAsync(
            int processId,
            TimeSpan wait,
            CancellationToken cancellationToken = default)
        {
            CloseRequests++;
            return Task.FromResult(_closeExits
                ? OperationResult.Ok($"{_processes[0].Name} closed itself.")
                : OperationResult.Fail($"{_processes[0].Name} is still running after the close request."));
        }

        public Task<IReadOnlyList<StartupApp>> GetStartupAppsAsync(CancellationToken cancellationToken = default) =>
            Task.FromResult<IReadOnlyList<StartupApp>>(Array.Empty<StartupApp>());

        public Task<OperationResult> SetStartupAppEnabledAsync(
            StartupApp app,
            bool enabled,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(OperationResult.Ok("unchanged"));
    }
}
