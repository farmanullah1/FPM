// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Microsoft.Win32;
using PCManager.Core.Android;
using PCManager.Services.Android;

namespace PCManager.ViewModels;

/// <summary>
/// Android package list surface: loads the built-in FPM starter list and supports importing
/// user-provided community lists. No automatic network fetches.
/// </summary>
public sealed partial class PackageListViewModel : ObservableObject
{
    private readonly IPackageListProvider _provider;
    private bool _loading;

    public PackageListViewModel(IPackageListProvider provider)
    {
        _provider = provider;
        ImportListCommand = new AsyncRelayCommand<string>(ImportListAsync, _ => !IsLoading);
        PickImportListCommand = new AsyncRelayCommand(PickImportListAsync, () => !IsLoading);
    }

    public string ChineseOemNote =>
        "Chinese OEM note: Xiaomi, Huawei and some other manufacturers can reuse AOSP package " +
        "names for modified apps. Treat an AOSP recommendation as a hint to verify on the device, " +
        "not as permission to remove it.";

    public AsyncRelayCommand<string> ImportListCommand { get; }

    public AsyncRelayCommand PickImportListCommand { get; }

    [ObservableProperty]
    private string _statusText = "FPM package list: not loaded.";

    [ObservableProperty]
    private string _infoText = "The built-in first-party list loads automatically. Import a UAD list file you obtained yourself; FPM never bundles or downloads it.";

    [ObservableProperty]
    private string _diffText = "No list imported. FPM does not contact any network endpoint automatically.";

    [ObservableProperty]
    private bool _isLoading;

    partial void OnIsLoadingChanged(bool value)
    {
        ImportListCommand.NotifyCanExecuteChanged();
        PickImportListCommand.NotifyCanExecuteChanged();
    }

    public async Task LoadAsync()
    {
        if (_loading || _provider.Current is not null)
        {
            if (_provider.Current is not null)
            {
                Apply(_provider.Current);
            }

            return;
        }

        _loading = true;
        IsLoading = true;
        StatusText = "FPM package list: loading…";

        try
        {
            var result = await _provider.LoadBuiltInAsync();
            if (result.Status == FpmPackageLoadStatus.Ready && result.Catalog is not null)
            {
                Apply(result.Catalog);
            }
            else
            {
                StatusText = "FPM package list: unavailable.";
                InfoText = result.Message;
            }
        }
        catch (Exception ex)
        {
            StatusText = "FPM package list: unavailable.";
            InfoText = ex.Message;
        }
        finally
        {
            _loading = false;
            IsLoading = false;
        }
    }

    private async Task PickImportListAsync()
    {
        var dialog = new OpenFileDialog
        {
            Title = "Import a UAD list file",
            Filter = "JSON package list (*.json)|*.json|All files (*.*)|*.*",
            CheckFileExists = true,
        };

        if (dialog.ShowDialog() == true)
        {
            await ImportListAsync(dialog.FileName);
        }
    }

    public async Task ImportListAsync(string? filePath)
    {
        if (string.IsNullOrWhiteSpace(filePath) || IsLoading)
        {
            return;
        }

        IsLoading = true;
        StatusText = "FPM package list: importing…";

        try
        {
            var result = await _provider.LoadFromFileAsync(filePath);
            if (result.Status == FpmPackageLoadStatus.Ready && result.Catalog is not null)
            {
                Apply(result.Catalog);
                DiffText = result.Message;
            }
            else
            {
                StatusText = "FPM package list: import failed.";
                DiffText = result.Message;
            }
        }
        catch (Exception ex)
        {
            StatusText = "FPM package list: import failed.";
            DiffText = ex.Message;
        }
        finally
        {
            IsLoading = false;
        }
    }

    private void Apply(FpmPackageCatalog catalog)
    {
        StatusText = $"FPM package list: {catalog.Packages.Count:N0} package entries ready.";
        InfoText =
            $"{catalog.Count(FpmPackageListSource.BuiltIn)} built-in, " +
            $"{catalog.Count(FpmPackageListSource.Imported)} imported, " +
            $"{catalog.Count(FpmPackageListSource.Device)} from device · " +
            $"SHA-256 {catalog.Sha256[..Math.Min(12, catalog.Sha256.Length)]}…";
    }
}
