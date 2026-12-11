// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core;
using PCManager.Core.Feedback;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>
/// FB-01: a local form, a redacted diagnostic preview, a bundle written beside FPM's data, and a
/// pre-filled GitHub issue the user opens deliberately. Nothing is uploaded by this page.
/// </summary>
public sealed partial class FeedbackViewModel : ViewModelBase
{
    private readonly IAppDiagnosticsService _diagnostics;
    private readonly IFeedbackBundleService _bundles;
    private readonly IToolLauncher _launcher;
    private readonly IAppLogger _logger;
    private readonly IImagePickerService? _picker;
    private string _diagnosticSummary = string.Empty;
    private FeedbackBundleResult? _bundle;

    public FeedbackViewModel(
        IAppDiagnosticsService diagnostics,
        IFeedbackBundleService bundles,
        IToolLauncher launcher,
        IAppLogger logger,
        IImagePickerService? picker = null)
    {
        _diagnostics = diagnostics;
        _bundles = bundles;
        _launcher = launcher;
        _logger = logger;
        _picker = picker;

        CreateBundleCommand = new RelayCommand(CreateBundle, () => CanSubmit);
        OpenIssueCommand = new RelayCommand(OpenIssue, () => CanSubmit);
        ChooseScreenshotCommand = new RelayCommand(ChooseScreenshot, () => _picker is not null);
        ClearScreenshotCommand = new RelayCommand(ClearScreenshot, () => HasScreenshot);
        OpenBundleFolderCommand = new RelayCommand(OpenBundleFolder, () => _bundle is not null);
        RefreshDiagnostics();
    }

    public IReadOnlyList<string> ProblemTypes => FeedbackCatalog.ProblemTypes;

    [ObservableProperty]
    private string _selectedProblemType = FeedbackCatalog.ProblemTypes[0];

    [ObservableProperty]
    private string _summary = string.Empty;

    [ObservableProperty]
    private string _description = string.Empty;

    [ObservableProperty]
    private bool _includeDiagnostics = true;

    [ObservableProperty]
    private string? _screenshotPath;

    [ObservableProperty]
    private string _diagnosticPreview = string.Empty;

    [ObservableProperty]
    private string _screenshotText = "No screenshot attached.";

    [ObservableProperty]
    private string _bundleText = "No bundle saved yet.";

    [ObservableProperty]
    private bool _hasSavedBundle;

    public RelayCommand CreateBundleCommand { get; }
    public RelayCommand OpenIssueCommand { get; }
    public RelayCommand ChooseScreenshotCommand { get; }
    public RelayCommand ClearScreenshotCommand { get; }
    public RelayCommand OpenBundleFolderCommand { get; }

    public string ReportIssueHint =>
        "Open GitHub issue prepares the title and body from this form. You review it on GitHub and submit yourself.";

    public string ScreenshotHint =>
        "Optional PNG, JPEG or WebP up to 20 MB. FPM copies it into the local bundle; it is not uploaded.";

    public bool CanSubmit =>
        !string.IsNullOrWhiteSpace(SelectedProblemType) &&
        !string.IsNullOrWhiteSpace(Summary) &&
        !string.IsNullOrWhiteSpace(Description);

    public bool HasScreenshot => !string.IsNullOrWhiteSpace(ScreenshotPath);

    public override Task LoadAsync()
    {
        RefreshDiagnostics();
        return Task.CompletedTask;
    }

    partial void OnSelectedProblemTypeChanged(string value) => RefreshCommands();

    partial void OnSummaryChanged(string value) => RefreshCommands();

    partial void OnDescriptionChanged(string value) => RefreshCommands();

    partial void OnScreenshotPathChanged(string? value)
    {
        string detail = "No screenshot attached.";

        if (!string.IsNullOrWhiteSpace(value))
        {
            detail = Path.GetFileName(value);

            try
            {
                detail += $" · {new FileInfo(value).Length / 1024.0:0.0} KB";
            }
            catch (IOException)
            {
                detail += " · size unavailable";
            }
        }

        ScreenshotText = detail;
        OnPropertyChanged(nameof(HasScreenshot));
        ClearScreenshotCommand.NotifyCanExecuteChanged();
    }

    private void RefreshCommands()
    {
        OnPropertyChanged(nameof(CanSubmit));
        CreateBundleCommand.NotifyCanExecuteChanged();
        OpenIssueCommand.NotifyCanExecuteChanged();
    }

    private string BuildDiagnosticSummary()
    {
        try
        {
            DiagnosticsReport report = _diagnostics.Sample();
            return FeedbackComposer.BuildDiagnosticSummary(
                report,
                AppInfo.Version,
                AppInfo.Commit,
                BuildChannel());
        }
        catch (Exception ex)
        {
            _logger.Error("Feedback diagnostic sample failed.", ex);
            return FeedbackComposer.BuildDiagnosticSummary(
                DiagnosticsReport.Unavailable("FPM could not read its own counters: " + ex.Message),
                AppInfo.Version,
                AppInfo.Commit,
                BuildChannel());
        }
    }

    private static string BuildChannel()
    {
#if DEBUG
        return "Debug";
#else
        return "Release";
#endif
    }

    private void RefreshDiagnostics()
    {
        _diagnosticSummary = BuildDiagnosticSummary();
        DiagnosticPreview = _diagnosticSummary;
    }

    private void ChooseScreenshot()
    {
        if (_picker?.PickScreenshot() is not { } path)
        {
            return;
        }

        if (!FeedbackComposer.IsSupportedScreenshot(path))
        {
            StatusMessage =
                "Choose a PNG, JPEG or WebP image under 20 MB. Nothing was attached.";
            return;
        }

        ScreenshotPath = path;
        StatusMessage = "Screenshot attached to the local bundle.";
    }

    private void ClearScreenshot()
    {
        ScreenshotPath = null;
        StatusMessage = "Screenshot removed.";
    }

    private void CreateBundle()
    {
        FeedbackBundleResult? result = SaveBundle();
        if (result is not null)
        {
            StatusMessage = result.Message;
        }
    }

    private void OpenIssue()
    {
        FeedbackBundleResult? result = SaveBundle();
        if (result is null)
        {
            return;
        }

        string body = FeedbackComposer.BuildIssueBody(
            Draft(),
            IncludeDiagnostics ? _diagnosticSummary : string.Empty,
            result.ScreenshotFileName);
        string url = FeedbackComposer.BuildIssueUrl(
            FeedbackComposer.BuildIssueTitle(Draft()),
            body);

        try
        {
            _launcher.OpenUri(url);
            StatusMessage =
                $"GitHub opened in your browser. Nothing was uploaded. Local bundle: {result.FilePath}";
        }
        catch (Exception ex)
        {
            _logger.Error("Feedback issue page could not be opened.", ex);
            StatusMessage = "The GitHub issue page could not be opened: " + ex.Message;
        }
    }

    private FeedbackBundleResult? SaveBundle()
    {
        try
        {
            _bundle = _bundles.Save(Draft(), _diagnosticSummary);
            HasSavedBundle = true;
            BundleText = _bundle.FilePath;
            OpenBundleFolderCommand.NotifyCanExecuteChanged();
            return _bundle;
        }
        catch (Exception ex)
        {
            _logger.Error("Feedback bundle could not be written.", ex);
            StatusMessage = "The feedback bundle could not be written: " + ex.Message;
            return null;
        }
    }

    private FeedbackDraft Draft() => new(
        SelectedProblemType,
        Summary.Trim(),
        Description.Trim(),
        IncludeDiagnostics,
        ScreenshotPath);

    private void OpenBundleFolder()
    {
        if (_bundle is null)
        {
            return;
        }

        try
        {
            _launcher.OpenFolder(_bundle.FolderPath);
        }
        catch (Exception ex)
        {
            StatusMessage = "The feedback folder could not be opened: " + ex.Message;
        }
    }
}
