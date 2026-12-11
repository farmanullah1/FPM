// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

/// <summary>AP-02 sort choices. Last used stays honest until the local usage tracker exists.</summary>
public enum InstalledAppSort
{
    Size,
    LastUsed,
    InstallDate,
    Name
}

/// <summary>Testable ordering shared by the page and its tests.</summary>
public static class InstalledAppOrdering
{
    public static IReadOnlyList<InstalledApp> Sort(
        IEnumerable<InstalledApp> apps,
        InstalledAppSort sort,
        Func<InstalledApp, DateTime?>? lastUsed = null) => sort switch
    {
        InstalledAppSort.LastUsed => apps
            .OrderByDescending(app => lastUsed?.Invoke(app) ?? DateTime.MinValue)
            .ThenBy(app => app.Name, StringComparer.CurrentCultureIgnoreCase)
            .ToList(),
        InstalledAppSort.InstallDate => apps
            .OrderByDescending(app => app.InstallDate ?? DateTime.MinValue)
            .ThenBy(app => app.Name, StringComparer.CurrentCultureIgnoreCase)
            .ToList(),
        InstalledAppSort.Name => apps
            .OrderBy(app => app.Name, StringComparer.CurrentCultureIgnoreCase)
            .ToList(),
        _ => apps
            .OrderByDescending(app => app.SizeBytes)
            .ThenBy(app => app.Name, StringComparer.CurrentCultureIgnoreCase)
            .ToList()
    };
}

/// <summary>One installed desktop application on the Deep uninstall page.</summary>
public sealed class InstalledAppViewModel : ObservableObject
{
    private readonly Func<InstalledAppViewModel, Task> _uninstall;
    private readonly Func<InstalledAppViewModel, Task>? _scanLeftovers;
    private readonly Action<InstalledAppViewModel>? _showDetails;

    public InstalledAppViewModel(
        InstalledApp app,
        Func<InstalledAppViewModel, Task> uninstall,
        Func<InstalledAppViewModel, Task>? scanLeftovers = null,
        Action<InstalledAppViewModel>? showDetails = null,
        DateTime? lastUsedUtc = null,
        bool isRarelyUsed = false,
        string? rarelyUsedReason = null,
        bool hasUsageTracker = false)
    {
        App = app;
        _uninstall = uninstall;
        _scanLeftovers = scanLeftovers;
        _showDetails = showDetails;
        LastUsedUtc = lastUsedUtc;
        IsRarelyUsed = isRarelyUsed;
        RarelyUsedReason = !string.IsNullOrWhiteSpace(rarelyUsedReason)
            ? rarelyUsedReason
            : "Local usage tracking is not available in this build.";
        LastUsedText = lastUsedUtc is not null
            ? $"Last observed {lastUsedUtc.Value:yyyy-MM-dd}"
            : (hasUsageTracker ? "Not observed yet" : "Last used unavailable");
        UninstallCommand = new AsyncRelayCommand(() => _uninstall(this));
        ScanLeftoversCommand = new AsyncRelayCommand(() => _scanLeftovers?.Invoke(this) ?? Task.CompletedTask);
        OpenDetailsCommand = new RelayCommand(() => _showDetails?.Invoke(this));
    }

    public InstalledApp App { get; }
    public string Name => App.Name;
    public string Subtitle => App.Subtitle;
    public string VersionText => string.IsNullOrWhiteSpace(App.Version) ? string.Empty : $"v{App.Version}";
    public string SizeText => App.SizeText;
    public long SizeBytes => App.SizeBytes;
    public string InstallDateText => App.InstallDateText;
    public string InstallLocation => string.IsNullOrWhiteSpace(App.InstallLocation)
        ? "Install path unavailable"
        : App.InstallLocation;

    public DateTime? LastUsedUtc { get; }
    public string LastUsedText { get; }
    public bool IsRarelyUsed { get; }
    public string RarelyUsedReason { get; }

    public AsyncRelayCommand UninstallCommand { get; }
    public AsyncRelayCommand ScanLeftoversCommand { get; }
    public IRelayCommand OpenDetailsCommand { get; }
}

/// <summary>One Store/MSIX package on the Deep uninstall page.</summary>
public sealed class StoreAppViewModel
{
    private readonly Func<StoreAppViewModel, Task> _uninstall;

    public StoreAppViewModel(AppxPackage package, Func<StoreAppViewModel, Task> uninstall)
    {
        Package = package;
        _uninstall = uninstall;
        UninstallCommand = new AsyncRelayCommand(() => _uninstall(this));
    }

    public AppxPackage Package { get; }
    public string Name => Package.Name;
    public string Subtitle => Package.Subtitle;
    public string PackageFullName => Package.PackageFullName;
    public AsyncRelayCommand UninstallCommand { get; }
}

/// <summary>One winget row. Selection is the only thing that enables an update.</summary>
public sealed partial class AppUpdateRowViewModel : ObservableObject
{
    public AppUpdateRowViewModel(AppUpdateInfo update)
    {
        Update = update;
    }

    public AppUpdateInfo Update { get; }
    public string Name => Update.Name;
    public string Id => Update.Id;
    public string InstalledVersion => Update.InstalledVersion;
    public string AvailableVersion => Update.AvailableVersion;
    public string Source => Update.Source;

    [ObservableProperty]
    private bool _isSelected;
}
