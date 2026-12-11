// SPDX-License-Identifier: GPL-3.0-or-later
using System.Reflection;
using PCManager.Core.Feedback;
using PCManager.Core.Models;
using PCManager.Core.Windows;
using PCManager.Services.Abstractions;
using PCManager.Services.Feedback;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class NotificationAndTrayTests
{
    [Fact]
    public void Every_notification_kind_has_a_real_catalog_row()
    {
        foreach (NotificationKind kind in Enum.GetValues<NotificationKind>())
        {
            NotificationTypeDefinition definition = NotificationCatalog.Get(kind);
            Assert.Equal(kind, definition.Kind);
            Assert.False(string.IsNullOrWhiteSpace(definition.Label));
            Assert.False(string.IsNullOrWhiteSpace(definition.Description));
        }
    }

    [Fact]
    public void Disabled_type_is_held_even_outside_quiet_mode()
    {
        var settings = new NotificationTypeSettings { CleanupEnabled = false };

        NotificationDecision decision = NotificationPolicy.Decide(
            NotificationKind.Cleanup,
            settings,
            new QuietModeEvaluation(false, QuietModeTrigger.None));

        Assert.False(decision.ShouldShow);
        Assert.Contains("turned off", decision.Reason);
    }

    [Fact]
    public void Quiet_mode_holds_an_enabled_type_and_names_the_trigger()
    {
        var settings = new NotificationTypeSettings();

        NotificationDecision hours = NotificationPolicy.Decide(
            NotificationKind.Boost,
            settings,
            new QuietModeEvaluation(true, QuietModeTrigger.QuietHours));
        NotificationDecision fullscreen = NotificationPolicy.Decide(
            NotificationKind.HealthCheck,
            settings,
            new QuietModeEvaluation(true, QuietModeTrigger.FullscreenApp));

        Assert.False(hours.ShouldShow);
        Assert.Contains("quiet hours", hours.Reason);
        Assert.False(fullscreen.ShouldShow);
        Assert.Contains("full-screen", fullscreen.Reason);
    }

    [Fact]
    public void Enabled_type_shows_when_quiet_mode_is_inactive()
    {
        NotificationDecision decision = NotificationPolicy.Decide(
            NotificationKind.HealthCheck,
            new NotificationTypeSettings(),
            new QuietModeEvaluation(false, QuietModeTrigger.None));

        Assert.True(decision.ShouldShow);
    }

    [Fact]
    public void Reset_restores_every_notification_type()
    {
        var settings = new NotificationTypeSettings
        {
            BoostEnabled = false,
            HealthCheckEnabled = false,
            CleanupEnabled = false,
        };

        settings.Reset();

        Assert.True(settings.BoostEnabled);
        Assert.True(settings.HealthCheckEnabled);
        Assert.True(settings.CleanupEnabled);
    }

    [Fact]
    public void Tray_catalog_reaches_every_page_and_every_feature_window()
    {
        string[] pageKeys = typeof(PageKeys)
            .GetFields(BindingFlags.Public | BindingFlags.Static)
            .Where(field => field.IsLiteral && field.FieldType == typeof(string))
            .Select(field => (string)field.GetRawConstantValue()!)
            .ToArray();

        Assert.All(pageKeys, key => Assert.Contains(
            TrayRoutes.Pages,
            route => route.Kind == TrayRouteKind.Page && route.Key == key));
        Assert.All(FeatureSurfaces.All, surface => Assert.Contains(
            TrayRoutes.Windows,
            route => route.Kind == TrayRouteKind.Window && route.Key == surface.Key));
    }

    [Fact]
    public void Feedback_diagnostics_are_redacted_and_issue_url_is_prefilled()
    {
        DiagnosticsReport report = DiagnosticsReport.Unavailable("test reason");
        string summary = FeedbackComposer.BuildDiagnosticSummary(
            report, "1.0.0", "abc123", "Debug");
        var draft = new FeedbackDraft(
            "Bug or crash",
            "Deep cleanup result",
            "The report named a folder I did not select.",
            IncludeDiagnostics: true,
            ScreenshotPath: null);

        Assert.Contains("FPM version: 1.0.0", summary);
        Assert.Contains("test reason", summary);
        Assert.DoesNotContain(Environment.UserName, summary);
        Assert.DoesNotContain("C:\\Users", summary);
        Assert.Equal("[Bug or crash] Deep cleanup result", FeedbackComposer.BuildIssueTitle(draft));

        string body = FeedbackComposer.BuildIssueBody(draft, summary, null);
        string url = FeedbackComposer.BuildIssueUrl(FeedbackComposer.BuildIssueTitle(draft), body);
        Assert.StartsWith(FeedbackCatalog.NewIssueUrl, url);
        Assert.Contains("title=", url);
        Assert.Contains("body=", url);
        Assert.Contains("Nothing was uploaded automatically", body);
    }

    [Fact]
    public void Feedback_bundle_omits_diagnostics_when_the_user_does_not_attach_them()
    {
        var draft = new FeedbackDraft(
            "Other", "Summary", "Description", IncludeDiagnostics: false, ScreenshotPath: null);
        string markdown = FeedbackComposer.BuildBundleMarkdown(
            draft, "SECRET DIAGNOSTICS", null, DateTimeOffset.UtcNow);

        Assert.Contains("Description", markdown);
        Assert.DoesNotContain("SECRET DIAGNOSTICS", markdown);
    }

    [Fact]
    public void Feedback_bundle_is_written_locally_with_the_chosen_screenshot()
    {
        string root = Path.Combine(Path.GetTempPath(), "fpm-feedback-" + Guid.NewGuid());
        string image = Path.Combine(root, "shot.png");
        Directory.CreateDirectory(root);
        File.WriteAllBytes(image, new byte[] { 1, 2, 3 });

        try
        {
            var draft = new FeedbackDraft(
                "Bug or crash", "A summary", "A description", IncludeDiagnostics: true, image);
            FeedbackBundleResult result = new FeedbackBundleService(root).Save(draft, "REDACTED");

            Assert.True(File.Exists(result.FilePath));
            Assert.True(result.ScreenshotCopied);
            Assert.NotNull(result.ScreenshotFileName);
            Assert.True(File.Exists(Path.Combine(result.FolderPath, result.ScreenshotFileName!)));
            Assert.Contains("REDACTED", File.ReadAllText(result.FilePath));
            Assert.Contains("Nothing in this folder was uploaded", File.ReadAllText(result.FilePath));
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    [Fact]
    public void Feedback_view_model_passes_the_previewed_diagnostics_to_the_bundle()
    {
        var bundles = new CapturingBundleService();
        var viewModel = new FeedbackViewModel(
            new FixedDiagnostics(),
            bundles,
            new NoopLauncher(),
            new TestLogger())
        {
            Summary = "A summary",
            Description = "A description",
        };

        viewModel.CreateBundleCommand.Execute(null);

        Assert.Equal(viewModel.DiagnosticPreview, bundles.Summary);
        Assert.Contains("Fake counter reason", bundles.Summary);
    }

    [Fact]
    public void Feedback_screenshot_validation_accepts_only_supported_small_images()
    {
        string root = Path.Combine(Path.GetTempPath(), "fpm-feedback-" + Guid.NewGuid());
        Directory.CreateDirectory(root);

        try
        {
            string image = Path.Combine(root, "shot.png");
            string text = Path.Combine(root, "notes.txt");
            File.WriteAllBytes(image, new byte[] { 1, 2, 3 });
            File.WriteAllText(text, "not an image");

            Assert.True(FeedbackComposer.IsSupportedScreenshot(image));
            Assert.False(FeedbackComposer.IsSupportedScreenshot(text));
            Assert.False(FeedbackComposer.IsSupportedScreenshot(
                Path.Combine(root, "missing.png")));
        }
        finally
        {
            Directory.Delete(root, recursive: true);
        }
    }

    private sealed class FixedDiagnostics : IAppDiagnosticsService
    {
        public DiagnosticsReport Sample() => DiagnosticsReport.Unavailable("Fake counter reason");
    }

    private sealed class CapturingBundleService : IFeedbackBundleService
    {
        public string Summary { get; private set; } = string.Empty;

        public FeedbackBundleResult Save(FeedbackDraft draft, string diagnosticSummary)
        {
            Summary = diagnosticSummary;
            return new FeedbackBundleResult(
                "folder", "folder\\feedback.md", false, null, "Saved.");
        }
    }

    private sealed class NoopLauncher : IToolLauncher
    {
        public void Start(string fileName, string? arguments = null)
        {
        }

        public void OpenUri(string uri)
        {
        }

        public void OpenFolder(string path)
        {
        }
    }
}
