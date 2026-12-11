// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Debloat;
using PCManager.Core.Elevation;
using PCManager.Core.Models;
using PCManager.Core.Troubleshoot;
using PCManager.Services.Abstractions;
using PCManager.Services.Troubleshoot;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class TroubleshootServiceTests
{
    [Fact]
    public void Catalog_has_typed_preview_and_no_free_form_fix()
    {
        Assert.Contains(TroubleshootCatalog.All, fix => fix.Id == "sfc-verify");
        Assert.Contains(TroubleshootCatalog.All, fix => fix.Id == "dism-restore");
        Assert.Contains(TroubleshootCatalog.All, fix => fix.Id == "disk-chkdsk");
        Assert.DoesNotContain(TroubleshootCatalog.All, fix =>
            fix.Preview.Contains("cmd /c", StringComparison.OrdinalIgnoreCase));
        Assert.All(TroubleshootCatalog.All.Where(fix => fix.RequiresElevation),
            fix =>
            {
                Assert.NotNull(fix.HelperCommand);
                Assert.NotNull(fix.Request);
            });
    }

    [Fact]
    public async Task Elevated_fix_sends_the_typed_request_and_records_decline()
    {
        var elevation = new FakeElevation();
        elevation.Outcome = ElevationOutcome.Declined();
        var service = new TroubleshootService(
            elevation,
            new TestLogger());
        TroubleshootFix fix = TroubleshootCatalog.Find("sfc-verify")!;

        ElevationOutcome outcome = await service.RunAsync(fix);

        Assert.True(outcome.Cancelled);
        Assert.Equal(HelperCommand.RunSfc, elevation.LastCommand);
        Assert.Equal("VerifyOnly", elevation.LastRequest?.Action);
    }

    [Fact]
    public async Task View_model_requires_confirmation_before_running()
    {
        var elevation = new FakeElevation();
        elevation.Outcome = new ElevationOutcome(true, false, 0, 0, 0, "verified");
        var service = new TroubleshootService(elevation, new TestLogger());
        var vm = new TroubleshootViewModel(service, new TestLogger());

        TroubleshootFix fix = TroubleshootCatalog.Find("sfc-verify")!;
        vm.SelectFixCommand.Execute(fix);

        Assert.True(vm.IsConfirmVisible);
        Assert.Equal(fix.Title, vm.SelectedTitle);
        Assert.Equal(0, elevation.CallCount);

        await vm.ConfirmCommand.ExecuteAsync(null);

        Assert.Equal(1, elevation.CallCount);
        Assert.False(vm.IsConfirmVisible);
        Assert.Contains("Verified", vm.RunResult);
    }

    private sealed class FakeElevation : IElevationService
    {
        public bool IsHelperAvailable => true;
        public HelperCommand? LastCommand { get; private set; }
        public TroubleshootRequest? LastRequest { get; private set; }
        public int CallCount { get; private set; }
        public ElevationOutcome Outcome { get; set; } =
            new(true, false, 0, 0, 0, "ok");

        public Task<ElevationOutcome> RunAsync(
            HelperCommand command,
            string? ruleId = null,
            IReadOnlyList<string>? domains = null,
            CancellationToken cancellationToken = default) =>
            Task.FromResult(Outcome);

        public Task<DebloatHelperOutcome> RunDebloatAsync(
            HelperCommand command,
            string tweakId,
            IReadOnlyList<RegistryValueState>? restore = null,
            string targetUser = "",
            CancellationToken cancellationToken = default) =>
            Task.FromResult(new DebloatHelperOutcome { Success = true });

        public Task<ElevationOutcome> RunTroubleshootAsync(
            HelperCommand command,
            TroubleshootRequest request,
            CancellationToken cancellationToken = default)
        {
            CallCount++;
            LastCommand = command;
            LastRequest = request;
            return Task.FromResult(Outcome);
        }
    }
}
