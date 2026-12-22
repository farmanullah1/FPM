// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using System.Runtime.InteropServices;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core;

namespace PCManager.ViewModels;

/// <summary>V8-18 About page: real assembly version, SDK commit and the local data routes.</summary>
public sealed partial class SettingsViewModel
{
    [ObservableProperty]
    private bool _isAboutOpen;

    public RelayCommand OpenAboutCommand { get; private set; } = null!;
    public RelayCommand CloseAboutCommand { get; private set; } = null!;
    public RelayCommand OpenRepositoryCommand { get; private set; } = null!;
    public RelayCommand OpenLicenceCommand { get; private set; } = null!;
    public RelayCommand OpenThirdPartyNoticesCommand { get; private set; } = null!;
    public RelayCommand OpenReleasesCommand { get; private set; } = null!;
    public RelayCommand OpenIssuesCommand { get; private set; } = null!;

    public string AboutVersionText => $"Version {AppInfo.Version}";
    public string AboutCommitText => AppInfo.Commit == "Unavailable"
        ? "Commit not available in this build"
        : $"Commit {AppInfo.CommitShort}";
    public string AboutCommitFullText => AppInfo.Commit;
    public string AboutRuntimeText =>
        $".NET {Environment.Version} · {RuntimeInformation.OSArchitecture} · {RuntimeInformation.ProcessArchitecture}";
    public string AboutLicenceText => "GPL-3.0-or-later";
    public string AboutRepositoryText => "github.com/farmanullah1/FPM";
    public string AboutBuildDateText => File
        .GetLastWriteTime(typeof(AppInfo).Assembly.Location)
        .ToString("yyyy-MM-dd HH:mm", System.Globalization.CultureInfo.InvariantCulture);
    public string AboutChannelText => _portable.IsPortable
        ? "Portable"
#if DEBUG
        : "Debug";
#else
        : "Release";
#endif

    public string AboutEmailText => AuthorInfo.Email ?? string.Empty;
    public bool AboutEmailVisible => AuthorInfo.IsEmailVisible(AuthorInfo.Email);

    public string VersionText => $"Version {AppInfo.Version} · commit {AppInfo.CommitShort}";

    private void InitializeAbout()
    {
        OpenAboutCommand = new RelayCommand(() => IsAboutOpen = true);
        CloseAboutCommand = new RelayCommand(() => IsAboutOpen = false);
        OpenRepositoryCommand = new RelayCommand(() => OpenUri("https://github.com/farmanullah1/FPM"));
        OpenLicenceCommand = new RelayCommand(
            () => OpenUri("https://github.com/farmanullah1/FPM/blob/main/LICENSE"));
        OpenThirdPartyNoticesCommand = new RelayCommand(
            () => OpenUri("https://github.com/farmanullah1/FPM/blob/main/THIRD_PARTY_NOTICES.md"));
        OpenReleasesCommand = new RelayCommand(() => OpenUri("https://github.com/farmanullah1/FPM/releases"));
        OpenIssuesCommand = new RelayCommand(() => OpenUri("https://github.com/farmanullah1/FPM/issues"));
    }

    private void OpenUri(string uri)
    {
        try
        {
            _launcher.OpenUri(uri);
        }
        catch (Exception ex)
        {
            StatusMessage = "That link could not be opened: " + ex.Message;
            _logger.Error("About link failed: " + uri, ex);
        }
    }
}
