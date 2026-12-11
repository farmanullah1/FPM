// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows.Media;
using CommunityToolkit.Mvvm.ComponentModel;

namespace PCManager.ViewModels;

public sealed partial class DeepUninstallViewModel
{
    public InstalledAppViewModel? DetailsApp { get; private set; }

    [ObservableProperty]
    private bool _isDetailsOpen;

    [ObservableProperty]
    private string _detailsName = string.Empty;

    [ObservableProperty]
    private string _detailsPublisher = string.Empty;

    [ObservableProperty]
    private string _detailsVersion = string.Empty;

    [ObservableProperty]
    private string _detailsSignature = string.Empty;

    [ObservableProperty]
    private string _detailsInstallPath = string.Empty;

    [ObservableProperty]
    private string _detailsSize = string.Empty;

    [ObservableProperty]
    private string _detailsInstallDate = string.Empty;

    [ObservableProperty]
    private string _detailsLastUsed = string.Empty;

    [ObservableProperty]
    private string _detailsStartup = string.Empty;

    [ObservableProperty]
    private ImageSource? _detailsIcon;
}
