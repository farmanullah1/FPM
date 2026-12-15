// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Apps;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class AppUpdateTests
{
    // Captured from `winget upgrade --include-unknown --disable-interactivity` on this PC.
    private const string WingetOutput =
        "Name                                             Id                                 Version        Available       Source\r\n" +
        "-------------------------------------------------------------------------------------------------------------------------\r\n" +
        "Amazon Corretto JRE 8 (x86)                      Amazon.Corretto.8.JRE              1.8.0.492      1.8.0.514       winget\r\n" +
        "Antigravity 2.33.0                               Google.Antigravity                 2.33.0         2.38.0          winget\r\n" +
        "Eclipse Temurin JDK with Hotspot 21.0.13+9 (x64) EclipseAdoptium.Temurin.21.JDK     21.0.13.9      21.0.13.102     winget\r\n" +
        "19 upgrades available.\r\n";

    [Fact]
    public void Parser_reads_real_winget_table_with_spaces_and_dotted_ids()
    {
        IReadOnlyList<AppUpdateInfo>? updates = WingetOutputParser.Parse(WingetOutput);

        Assert.NotNull(updates);
        Assert.Equal(3, updates!.Count);
        Assert.Equal("Amazon Corretto JRE 8 (x86)", updates[0].Name);
        Assert.Equal("Amazon.Corretto.8.JRE", updates[0].Id);
        Assert.Equal("1.8.0.492", updates[0].InstalledVersion);
        Assert.Equal("1.8.0.514", updates[0].AvailableVersion);
        Assert.Equal("winget", updates[0].Source);
        Assert.Equal("EclipseAdoptium.Temurin.21.JDK", updates[2].Id);
        Assert.Equal("21.0.13.102", updates[2].AvailableVersion);
    }

    [Fact]
    public void Parser_refuses_output_without_a_winget_header()
    {
        Assert.Null(WingetOutputParser.Parse("Installing package...\r\nSuccessfully installed\r\n"));
        Assert.Null(WingetOutputParser.Parse(string.Empty));
    }

    [Fact]
    public void Upgrade_arguments_are_typed_and_keep_the_package_id_exact()
    {
        IReadOnlyList<string> arguments = WingetArguments.Upgrade("Vendor.App & Tool");

        Assert.Equal(new[] { "upgrade", "--id", "Vendor.App & Tool", "--exact", "--disable-interactivity" }, arguments);
    }

    [Fact]
    public async Task View_model_does_not_update_anything_until_the_user_confirms()
    {
        var service = new FakeUpdateService(AppUpdateScanResult.Available(new[]
        {
            new AppUpdateInfo("First app", "Vendor.First", "1.0", "2.0", "winget"),
            new AppUpdateInfo("Second app", "Vendor.Second", "1.0", "1.1", "winget"),
        }));
        var confirmation = new RecordingConfirmation();
        var viewModel = new AppUpdatesViewModel(service, confirmation, new TestLogger());

        await viewModel.LoadAsync();

        Assert.Equal(2, viewModel.Updates.Count);
        Assert.Empty(service.UpdatedIds);

        viewModel.Updates[0].IsSelected = true;
        await viewModel.UpdateSelectedCommand.ExecuteAsync(null);

        Assert.False(confirmation.Answer);
        Assert.Empty(service.UpdatedIds);

        confirmation.Answer = true;
        await viewModel.UpdateSelectedCommand.ExecuteAsync(null);

        Assert.Equal(new[] { "Vendor.First" }, service.UpdatedIds);
        Assert.True(service.Scans >= 2);
    }

    [Fact]
    public async Task Service_reports_real_winget_updates_or_an_honest_unavailable_reason()
    {
        AppUpdateScanResult result = await new WingetAppUpdateService().GetUpdatesAsync();

        if (result.IsAvailable)
        {
            Assert.NotEmpty(result.Updates);
        }
        else
        {
            Assert.StartsWith("Unavailable", result.Message);
            Assert.Empty(result.Updates);
        }
    }

    private sealed class FakeUpdateService : IAppUpdateService
    {
        private readonly AppUpdateScanResult _result;

        public FakeUpdateService(AppUpdateScanResult result) => _result = result;

        public int Scans { get; private set; }

        public List<string> UpdatedIds { get; } = new();

        public Task<AppUpdateScanResult> GetUpdatesAsync(CancellationToken cancellationToken = default)
        {
            Scans++;
            return Task.FromResult(_result);
        }

        public Task<OperationResult> UpdateAsync(
            AppUpdateInfo update,
            CancellationToken cancellationToken = default)
        {
            UpdatedIds.Add(update.Id);
            return Task.FromResult(OperationResult.Ok("updated"));
        }
    }

    private sealed class RecordingConfirmation : IUserConfirmationService
    {
        public bool Answer { get; set; }

        public bool Confirm(string title, string message) => Answer;
    }
}
