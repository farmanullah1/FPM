using System.Windows;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Shell;
using System.Windows.Interop;
using PCManager.Core.Windows;
using PCManager.Services;
using PCManager.Services.Abstractions;

namespace PCManager.Views;

/// <summary>
/// §7.6 feature window: portable/landscape presets, the surface frame, a 140 ms entrance and
/// Esc = cancel when the hosted surface can close safely. Placement and single-instance rules live
/// in <see cref="FeatureWindowPlacement"/> and <c>FeatureWindowRegistry</c>; this class only renders.
/// </summary>
public partial class FeatureWindow : FpmWindow
{
    private readonly bool _reduceMotion;
    private readonly TaskbarItemInfo _taskbar = new();
    private DesktopFollowLoop? _desktopFollower;
    private readonly ISettingsService? _settings;
    private readonly IAppLogger? _logger;

    public FeatureWindow(
        FeatureSurface surface,
        object body,
        bool reduceMotion,
        ISettingsService? settings = null,
        IAppLogger? logger = null)
    {
        InitializeComponent();

        Surface = surface;
        _reduceMotion = reduceMotion;
        _settings = settings;
        _logger = logger;

        Title = surface.WindowTitle;
        Width = surface.Width;
        Height = surface.Height;
        MinWidth = surface.MinWidth;
        MinHeight = surface.MinHeight;
        TaskbarItemInfo = _taskbar;

        // The body belongs to the page's view model; the window only frames it. Surfaces with
        // their own rail and header (the health check window) are hosted directly.
        BodyHost.Content = surface.OwnChrome
            ? body
            : new FeatureWindowHost { Surface = surface, Body = body };

        Loaded += OnLoaded;
        PreviewKeyDown += OnPreviewKeyDown;
        SourceInitialized += OnDesktopSourceInitialized;
        Closed += OnDesktopClosed;
    }

    public FeatureSurface Surface { get; }

    private void OnDesktopSourceInitialized(object? sender, EventArgs e)
    {
        if (_settings is null || _logger is null)
        {
            return;
        }

        IntPtr handle = new WindowInteropHelper(this).Handle;
        FollowDesktops = _settings.Current.MainWindowFollowDesktops;
        _desktopFollower = DesktopFollowLoop.Start(
            () => handle,
            () =>
                _settings!.Current.MainWindowFollowDesktops &&
                IsVisible &&
                WindowState != WindowState.Minimized,
            _logger);
    }

    private void OnDesktopClosed(object? sender, EventArgs e)
    {
        _desktopFollower?.Dispose();
        _desktopFollower = null;
        SourceInitialized -= OnDesktopSourceInitialized;
        Closed -= OnDesktopClosed;
    }

    /// <summary>Esc closes the window when nothing destructive is in flight (the surface owns that guard).</summary>
    public bool CanCancelOnEscape { get; set; } = true;

    /// <summary>Long work reports progress on the taskbar instead of inventing another bar.</summary>
    public void SetProgress(double? percent)
    {
        if (percent is null)
        {
            _taskbar.ProgressState = TaskbarItemProgressState.None;
            _taskbar.ProgressValue = 0;
            return;
        }

        _taskbar.ProgressState = TaskbarItemProgressState.Normal;
        _taskbar.ProgressValue = Math.Clamp(percent.Value, 0, 1);
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        Loaded -= OnLoaded;

        if (_reduceMotion)
        {
            ContentRoot.Opacity = 1;
            EntranceScale.ScaleX = 1;
            EntranceScale.ScaleY = 1;
            return;
        }

        var fade = new DoubleAnimation(0, 1, new Duration(TimeSpan.FromMilliseconds(140)))
        {
            EasingFunction = new CubicEase { EasingMode = EasingMode.EaseOut },
        };
        var grow = new DoubleAnimation(0.96, 1, new Duration(TimeSpan.FromMilliseconds(140)))
        {
            EasingFunction = new CubicEase { EasingMode = EasingMode.EaseOut },
        };

        ContentRoot.BeginAnimation(OpacityProperty, fade);
        EntranceScale.BeginAnimation(ScaleTransform.ScaleXProperty, grow);
        EntranceScale.BeginAnimation(ScaleTransform.ScaleYProperty, grow);
    }

    private void OnPreviewKeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key != Key.Escape || !CanCancelOnEscape)
        {
            return;
        }

        e.Handled = true;
        Close();
    }
}
