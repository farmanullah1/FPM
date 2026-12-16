// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Services.Downloads;

namespace PCManager.ViewModels;

/// <summary>
/// V9-83: the browser integration card. It shows the six per-user keys and the two manifests before
/// anything is written, installs only on an explicit click, reads every value back, and removes
/// exactly what it wrote. A missing host binary is a sentence, never a button that fails later.
/// </summary>
public sealed partial class DownloadsViewModel
{
    /// <summary>The six browsers and the key each one reads.</summary>
    public ObservableCollection<BrowserIntegrationEntry> Browsers { get; } = new();

    /// <summary>The last install or removal, step by step.</summary>
    public ObservableCollection<string> IntegrationActions { get; } = new();

    /// <summary>True while the card is open.</summary>
    [ObservableProperty]
    private bool _isIntegrationOpen;

    /// <summary>The Chromium extension id the manifest locks itself to.</summary>
    [ObservableProperty]
    private string _extensionId = string.Empty;

    /// <summary>One line: what is registered now, or what the last action did.</summary>
    [ObservableProperty]
    private string _integrationStatus = "The browser integration has not been read yet.";

    /// <summary>How many browsers point at the manifest FPM writes.</summary>
    [ObservableProperty]
    private string _integrationSummary = string.Empty;

    /// <summary>False when <c>fpm-nmhost.exe</c> is not beside <c>FPM.exe</c>; the card says why.</summary>
    [ObservableProperty]
    private bool _isIntegrationAvailable;

    /// <summary>The reason the integration cannot be installed, in the supervisor's own words.</summary>
    [ObservableProperty]
    private string _integrationUnavailableMessage = string.Empty;

    /// <summary>Where the two manifests live, shown verbatim.</summary>
    [ObservableProperty]
    private string _manifestFolderText = string.Empty;

    /// <summary>Reads the registry and the manifests; safe to call before the engine is up.</summary>
    public void RefreshIntegration()
    {
        try
        {
            BrowserIntegrationStatus status = _integration.Read();

            Browsers.Clear();
            foreach (BrowserIntegrationEntry entry in status.Browsers)
            {
                Browsers.Add(entry);
            }

            IsIntegrationAvailable = status.HostPresent;
            IntegrationUnavailableMessage = status.HostPresent
                ? string.Empty
                : "fpm-nmhost.exe is not in the application folder, so a browser could not reach FPM. " +
                  "Reinstall FPM to restore it.";
            ManifestFolderText = status.ManifestFolder;

            if (string.IsNullOrWhiteSpace(ExtensionId) && status.ChromiumExtensionId is { } id)
            {
                // The id already written is the one that works; asking for it again invites a typo.
                ExtensionId = id;
            }

            int registered = Browsers.Count(entry => entry.IsRegistered);
            IntegrationSummary = registered == 0
                ? "Not registered with any browser."
                : $"Registered with {registered} of {Browsers.Count} browsers.";
        }
        catch (Exception ex) when (ex is not OperationCanceledException)
        {
            IsIntegrationAvailable = false;
            IntegrationUnavailableMessage = $"The browser integration could not be read: {ex.Message}";
        }
    }

    /// <summary>Writes both manifests and the six keys, then re-reads what the registry kept.</summary>
    public void InstallIntegration() => RunIntegration(() => _integration.Install(ExtensionId));

    /// <summary>Deletes the six keys and the two manifests, then re-reads what is left.</summary>
    public void RemoveIntegration() => RunIntegration(() => _integration.Remove());

    private void RunIntegration(Func<BrowserIntegrationResult> action)
    {
        try
        {
            BrowserIntegrationResult result = action();

            IntegrationStatus = result.Message;
            IntegrationActions.Clear();
            foreach (string line in result.Actions)
            {
                IntegrationActions.Add(line);
            }
        }
        catch (Exception ex) when (ex is not OperationCanceledException)
        {
            IntegrationStatus = $"The browser integration failed: {ex.Message}";
        }

        RefreshIntegration();
    }
}
