// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// v7 §17 Diagnostics: FPM's own process only, sampled on demand. The heap and GC counters come from
/// .NET; scan-worker and timer queues are not instrumented yet, so they are not shown.
/// </summary>
public sealed partial class SettingsViewModel
{
    private readonly IAppDiagnosticsService _diagnostics;

    private RelayCommand? _refreshDiagnostics;

    [ObservableProperty]
    private string _diagnosticsCpuText = "Not sampled yet.";

    [ObservableProperty]
    private string _diagnosticsWorkingSetText = "--";

    [ObservableProperty]
    private string _diagnosticsPrivateText = "--";

    [ObservableProperty]
    private string _diagnosticsThreadsText = "--";

    [ObservableProperty]
    private string _diagnosticsHandlesText = "--";

    [ObservableProperty]
    private string _diagnosticsHeapText = "--";

    [ObservableProperty]
    private string _diagnosticsUptimeText = "--";

    [ObservableProperty]
    private string _diagnosticsCollectionsText = "--";

    [ObservableProperty]
    private string _diagnosticsSampledText = "Press Refresh to sample FPM's own counters.";

    [ObservableProperty]
    private string _diagnosticsStatusText = "FPM's own counters have not been sampled yet.";

    public RelayCommand RefreshDiagnosticsCommand =>
        _refreshDiagnostics ??= new RelayCommand(SampleDiagnostics);

    private void SampleDiagnostics()
    {
        DiagnosticsReport report = _diagnostics.Sample();

        if (!report.IsAvailable)
        {
            DiagnosticsStatusText = $"Unavailable: {report.UnavailableReason}";
            DiagnosticsSampledText = "FPM could not read its own counters.";
            return;
        }

        DiagnosticsCpuText = report.CpuText;
        DiagnosticsWorkingSetText = report.WorkingSetText;
        DiagnosticsPrivateText = report.PrivateText;
        DiagnosticsThreadsText = report.ThreadsText;
        DiagnosticsHandlesText = report.HandlesText;
        DiagnosticsHeapText = report.HeapText;
        DiagnosticsUptimeText = report.UptimeText;
        DiagnosticsCollectionsText = report.CollectionsText;
        DiagnosticsSampledText = report.SampledText;
        DiagnosticsStatusText = "FPM's own counters are shown; nothing else is measured.";
    }
}
