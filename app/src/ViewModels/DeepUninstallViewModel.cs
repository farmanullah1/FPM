// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.IO;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Models;
using PCManager.Core.Services;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// AP-01/AP-02: the Deep uninstall page over the real installed-app registry inventory,
/// Store/MSIX package service, and the existing leftover scanner. It owns no scan logic of
/// its own; every result comes from those services.
/// </summary>
public sealed partial class DeepUninstallViewModel : ViewModelBase
{
    private readonly IInstalledAppService _installedApps;
    private readonly IAppxPackageService _appxPackages;
    private readonly IAppLeftoverScanner? _leftoverScanner;
    private readonly IAppUsageTracker? _usageTracker;
    private readonly IProcessService _processes;
    private readonly IAppSignatureService _signatures;
    private readonly IUserConfirmationService _confirmation;
    private readonly IToolLauncher _launcher;
    private readonly IAppLogger _logger;

    private IReadOnlyList<InstalledApp> _allInstalled = Array.Empty<InstalledApp>();
    private IReadOnlyList<AppxPackage> _allStore = Array.Empty<AppxPackage>();
    private IReadOnlyList<StartupApp> _startupApps = Array.Empty<StartupApp>();

    public DeepUninstallViewModel(
        IInstalledAppService installedApps,
        IAppxPackageService appxPackages,
        IProcessService processes,
        IAppSignatureService signatures,
        IUserConfirmationService confirmation,
        IToolLauncher launcher,
        IAppLogger logger,
        IAppLeftoverScanner? leftoverScanner = null,
        IAppUsageTracker? usageTracker = null)
    {
        _installedApps = installedApps;
        _appxPackages = appxPackages;
        _processes = processes;
        _signatures = signatures;
        _confirmation = confirmation;
        _launcher = launcher;
        _logger = logger;
        _leftoverScanner = leftoverScanner;
        _usageTracker = usageTracker;

        RefreshCommand = new AsyncRelayCommand(LoadAsync, () => !IsBusy);
        ScanLeftoversCommand = new AsyncRelayCommand(
            () => ScanLeftoversAsync(LeftoverTargetApp),
            () => !IsBusy && !IsScanningLeftovers);
        CleanLeftoversCommand = new AsyncRelayCommand(
            CleanLeftoversAsync,
            () => !IsBusy && HasLeftoverItems && !IsScanningLeftovers);
        ExportRegBackupCommand = new AsyncRelayCommand(
            ExportRegBackupAsync,
            () => !IsBusy && HasLeftoverItems && !IsScanningLeftovers);
        CloseDetailsCommand = new RelayCommand(CloseDetails);
        OpenDetailsFolderCommand = new RelayCommand(OpenDetailsFolder);
        UninstallDetailsCommand = new AsyncRelayCommand(UninstallDetailsAsync, () => DetailsApp is not null && !IsBusy);
        ScanDetailsLeftoversCommand = new AsyncRelayCommand(ScanDetailsLeftoversAsync, () => DetailsApp is not null && !IsBusy);
    }

    public ObservableCollection<InstalledAppViewModel> VisibleApps { get; } = new();
    public ObservableCollection<StoreAppViewModel> StoreApps { get; } = new();
    public ObservableCollection<AppLeftoverItem> LeftoverItems { get; } = new();

    public IReadOnlyList<string> SortOptions { get; } = new[] { "Size", "Install date", "Last used" };

    public AsyncRelayCommand RefreshCommand { get; }
    public AsyncRelayCommand ScanLeftoversCommand { get; }
    public AsyncRelayCommand CleanLeftoversCommand { get; }
    public AsyncRelayCommand ExportRegBackupCommand { get; }
    public RelayCommand CloseDetailsCommand { get; }
    public RelayCommand OpenDetailsFolderCommand { get; }
    public AsyncRelayCommand UninstallDetailsCommand { get; }
    public AsyncRelayCommand ScanDetailsLeftoversCommand { get; }

    [ObservableProperty]
    private string _appSearch = string.Empty;

    [ObservableProperty]
    private string _selectedSort = "Size";

    [ObservableProperty]
    private bool _rarelyUsedOnly;

    [ObservableProperty]
    private string _installedSummary = "Reading installed applications…";

    [ObservableProperty]
    private string _storeSummary = "Reading Store/MSIX packages…";

    [ObservableProperty]
    private string _leftoverTargetApp = string.Empty;

    [ObservableProperty]
    private string _leftoverSummary = "Scan for orphaned folders and registry remnants of uninstalled applications.";

    [ObservableProperty]
    private bool _hasLeftoverItems;

    [ObservableProperty]
    private bool _isScanningLeftovers;

    /// <summary>True when a local usage tracker is wired; never invents dates for unobserved apps.</summary>
    public bool HasUsageData => _usageTracker is not null;

    public string UsageHint => _usageTracker is not null
        ? $"Local usage tracking observes running apps (started {_usageTracker.TrackingStartedUtc:yyyy-MM-dd}); apps unseen for 30+ days are marked rarely used."
        : "Rarely used is unavailable until local usage tracking ships.";

    partial void OnAppSearchChanged(string value) => ApplyFilter();

    partial void OnSelectedSortChanged(string value) => ApplyFilter();

    partial void OnRarelyUsedOnlyChanged(bool value) => ApplyFilter();

    public override async Task LoadAsync()
    {
        IsBusy = true;

        try
        {
            await LoadInstalledAsync();
            await LoadStoreAppsAsync();
            await LoadStartupAppsAsync();
        }
        finally
        {
            IsBusy = false;
        }
    }

    protected override void OnBusyChanged()
    {
        RefreshCommand.NotifyCanExecuteChanged();
        ScanLeftoversCommand.NotifyCanExecuteChanged();
        CleanLeftoversCommand.NotifyCanExecuteChanged();
        ExportRegBackupCommand.NotifyCanExecuteChanged();
        UninstallDetailsCommand.NotifyCanExecuteChanged();
        ScanDetailsLeftoversCommand.NotifyCanExecuteChanged();
    }

    private async Task LoadInstalledAsync()
    {
        try
        {
            _allInstalled = await _installedApps.GetInstalledAppsAsync();
            if (_usageTracker is not null)
            {
                try
                {
                    IReadOnlyList<ProcessInfo> running = await _processes.GetProcessesAsync();
                    _usageTracker.RecordObservedRunning(
                        _allInstalled,
                        running.Where(p => !p.IsSystem).Select(p => p.Name),
                        DateTime.UtcNow);
                }
                catch (Exception ex)
                {
                    _logger.Error("Local app usage observation failed.", ex);
                }
            }

            ApplyFilter();
        }
        catch (Exception ex)
        {
            InstalledSummary = $"Could not read installed apps: {ex.Message}";
            _logger.Error("Installed apps refresh failed.", ex);
        }
    }

    private async Task LoadStoreAppsAsync()
    {
        try
        {
            _allStore = await _appxPackages.GetPackagesAsync();

            StoreApps.Clear();
            foreach (AppxPackage package in _allStore
                         .Where(MatchesSearch)
                         .Take(200))
            {
                StoreApps.Add(new StoreAppViewModel(package, UninstallStoreAsync));
            }

            StoreSummary = $"{_allStore.Count} Store/MSIX package(s) · showing {StoreApps.Count}";
        }
        catch (Exception ex)
        {
            StoreSummary = $"Could not read Store/MSIX packages: {ex.Message}";
            _logger.Error("Store/MSIX package refresh failed.", ex);
        }
    }

    private async Task LoadStartupAppsAsync()
    {
        try
        {
            _startupApps = await _processes.GetStartupAppsAsync();
        }
        catch (Exception ex)
        {
            _startupApps = Array.Empty<StartupApp>();
            _logger.Error("Startup read for app details failed.", ex);
        }
    }

    private void ApplyFilter()
    {
        IEnumerable<InstalledApp> filtered = _allInstalled;

        if (AppSearch.Trim().Length > 0)
        {
            filtered = filtered.Where(MatchesSearch);
        }

        DateTime utcNow = DateTime.UtcNow;
        if (RarelyUsedOnly)
        {
            filtered = _usageTracker is null
                ? filtered.Where(_ => false)
                : filtered.Where(app => _usageTracker.IsRarelyUsed(app, utcNow, out _));
        }

        InstalledAppSort sort = SelectedSort switch
        {
            "Install date" => InstalledAppSort.InstallDate,
            "Last used" => InstalledAppSort.LastUsed,
            "Name" => InstalledAppSort.Name,
            _ => InstalledAppSort.Size
        };

        VisibleApps.Clear();
        Func<InstalledApp, DateTime?>? lastUsedLookup = _usageTracker is null
            ? null
            : app => _usageTracker.GetLastUsed(app);

        foreach (InstalledApp app in InstalledAppOrdering.Sort(filtered, sort, lastUsedLookup).Take(200))
        {
            DateTime? lastUsed = _usageTracker?.GetLastUsed(app);
            bool isRarelyUsed = false;
            string? reason = null;
            if (_usageTracker is not null)
            {
                isRarelyUsed = _usageTracker.IsRarelyUsed(app, utcNow, out reason);
            }

            VisibleApps.Add(new InstalledAppViewModel(
                app,
                UninstallAsync,
                ScanLeftoversForAppAsync,
                ShowDetails,
                lastUsed,
                isRarelyUsed,
                reason,
                _usageTracker is not null));
        }

        InstalledSummary = $"{_allInstalled.Count} installed · showing {VisibleApps.Count}" +
                           (HasUsageData ? string.Empty : " · last used unavailable");
    }

    private bool MatchesSearch(InstalledApp app) =>
        app.Name.Contains(AppSearch.Trim(), StringComparison.OrdinalIgnoreCase) ||
        app.Publisher.Contains(AppSearch.Trim(), StringComparison.OrdinalIgnoreCase) ||
        app.InstallLocation.Contains(AppSearch.Trim(), StringComparison.OrdinalIgnoreCase);

    private bool MatchesSearch(AppxPackage package) =>
        AppSearch.Trim().Length == 0 ||
        package.Name.Contains(AppSearch.Trim(), StringComparison.OrdinalIgnoreCase) ||
        package.Publisher.Contains(AppSearch.Trim(), StringComparison.OrdinalIgnoreCase) ||
        package.Version.Contains(AppSearch.Trim(), StringComparison.OrdinalIgnoreCase);

    private async Task UninstallAsync(InstalledAppViewModel app)
    {
        if (!_confirmation.Confirm(
                "Uninstall application",
                $"Start the uninstaller for {app.Name}?\n\nThe installer controls the rest of the process. " +
                "The app waits for it, then scans for leftovers without deleting them automatically."))
        {
            return;
        }

        StatusMessage = $"The uninstaller for {app.Name} is starting. Waiting for it to finish…";

        OperationResult result = await _installedApps.UninstallAsync(app.App);
        StatusMessage = result.Message;

        await LoadInstalledAsync();

        if (result.Success)
        {
            await ScanLeftoversAsync(app.Name, app.App.Publisher);
        }
    }

    private async Task UninstallStoreAsync(StoreAppViewModel app)
    {
        if (!app.Package.CanUninstall)
        {
            StatusMessage = "That package is protected or is not removable by this app. Use Windows Settings.";
            return;
        }

        if (!_confirmation.Confirm(
                "Uninstall Store app",
                $"Remove {app.Name} for your current Windows account?\n\n{app.PackageFullName}\n\n" +
                "The package must be reinstalled from the Store or its installer."))
        {
            return;
        }

        OperationResult result = await _appxPackages.UninstallAsync(app.Package);
        StatusMessage = result.Message;

        if (result.Success)
        {
            await LoadInstalledAsync();
            await LoadStoreAppsAsync();
        }
    }

    private void ShowDetails(InstalledAppViewModel app)
    {
        DetailsApp = app;
        DetailsName = app.Name;
        DetailsPublisher = string.IsNullOrWhiteSpace(app.App.Publisher)
            ? "Publisher unavailable"
            : app.App.Publisher;
        DetailsVersion = string.IsNullOrWhiteSpace(app.App.Version) ? "Version unavailable" : app.VersionText;
        DetailsInstallPath = app.InstallLocation;
        DetailsSize = app.SizeText;
        DetailsInstallDate = app.InstallDateText;
        DetailsLastUsed = app.LastUsedText + " — " + app.RarelyUsedReason;
        DetailsSignature = _signatures.Inspect(app.App.DisplayIcon);
        DetailsIcon = AppIconLoader.Load(app.App.DisplayIcon);
        DetailsStartup = FormatStartupMatches(app.App);
        IsDetailsOpen = true;
        UninstallDetailsCommand.NotifyCanExecuteChanged();
        ScanDetailsLeftoversCommand.NotifyCanExecuteChanged();
    }

    private string FormatStartupMatches(InstalledApp app)
    {
        string installPath = app.InstallLocation.TrimEnd('\\');
        string executable = Path.GetFileName(AppIconLoader.ResolveExecutable(app.DisplayIcon) ?? string.Empty);
        string appToken = Path.GetFileNameWithoutExtension(executable);

        List<StartupApp> matches = _startupApps.Where(startup =>
            (!string.IsNullOrWhiteSpace(appToken) &&
             startup.Command.Contains(appToken, StringComparison.OrdinalIgnoreCase)) ||
            (!string.IsNullOrWhiteSpace(installPath) &&
             startup.Command.Contains(installPath, StringComparison.OrdinalIgnoreCase)) ||
            (!string.IsNullOrWhiteSpace(app.Name) &&
             startup.Name.Contains(app.Name, StringComparison.OrdinalIgnoreCase)))
            .ToList();

        return matches.Count == 0
            ? "No matching startup entries."
            : string.Join(" · ", matches.Select(match => $"{match.Name} ({(match.IsEnabled ? "enabled" : "disabled")})"));
    }

    private void CloseDetails()
    {
        IsDetailsOpen = false;
        DetailsApp = null;
        DetailsIcon = null;
    }

    private void OpenDetailsFolder()
    {
        if (DetailsApp is null)
        {
            return;
        }

        if (!Directory.Exists(DetailsApp.App.InstallLocation))
        {
            StatusMessage = "The install folder is unavailable for this app.";
            return;
        }

        _launcher.OpenFolder(DetailsApp.App.InstallLocation);
    }

    private async Task UninstallDetailsAsync()
    {
        if (DetailsApp is null)
        {
            return;
        }

        InstalledAppViewModel app = DetailsApp;
        CloseDetails();
        await UninstallAsync(app);
    }

    private async Task ScanDetailsLeftoversAsync()
    {
        if (DetailsApp is null)
        {
            return;
        }

        InstalledAppViewModel app = DetailsApp;
        CloseDetails();
        await ScanLeftoversForAppAsync(app);
    }
}
