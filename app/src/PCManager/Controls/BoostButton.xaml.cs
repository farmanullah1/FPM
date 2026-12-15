// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;
using PCManager.Core;
using PCManager.Core.Boost;
using PCManager.Core.Models;

namespace PCManager.Controls;

/// <summary>
/// §7.2 rocket-in-button: every stage stays inside the button's bounds. The mapping lives in
/// <see cref="BoostVisualPolicy"/>; this class only paints it, honours Reduced/None, and exposes the
/// current stage as the button's automation name so a UI Automation run can read the state.
/// </summary>
public partial class BoostButton : UserControl
{
    private const double CompactWidth = 240;

    private readonly TranslateTransform _labelShift = new();
    private readonly TranslateTransform _flightShift = new();

    public BoostButton()
    {
        InitializeComponent();

        LabelRow.RenderTransform = _labelShift;
        FlightGroup.RenderTransform = _flightShift;

        Loaded += (_, _) => Apply();
        SizeChanged += (_, _) => Apply();
    }

    public static readonly DependencyProperty PhaseProperty = DependencyProperty.Register(
        nameof(Phase), typeof(BoostPhase), typeof(BoostButton),
        new PropertyMetadata(BoostPhase.Idle, OnVisualInputChanged));

    public static readonly DependencyProperty ProgressProperty = DependencyProperty.Register(
        nameof(Progress), typeof(double), typeof(BoostButton),
        new PropertyMetadata(double.NaN, OnVisualInputChanged));

    public static readonly DependencyProperty MotionLevelProperty = DependencyProperty.Register(
        nameof(MotionLevel), typeof(MotionLevel), typeof(BoostButton),
        new PropertyMetadata(MotionLevel.Full, OnVisualInputChanged));

    public static readonly DependencyProperty WasCancelledProperty = DependencyProperty.Register(
        nameof(WasCancelled), typeof(bool), typeof(BoostButton),
        new PropertyMetadata(false, OnVisualInputChanged));

    public static readonly DependencyProperty CommandProperty = DependencyProperty.Register(
        nameof(Command), typeof(ICommand), typeof(BoostButton), new PropertyMetadata(null));

    public static readonly DependencyProperty AutomationNameProperty = DependencyProperty.Register(
        nameof(AutomationName), typeof(string), typeof(BoostButton), new PropertyMetadata("Boost"));

    public BoostPhase Phase
    {
        get => (BoostPhase)GetValue(PhaseProperty);
        set => SetValue(PhaseProperty, value);
    }

    /// <summary>0–1 with a real denominator, NaN when the run cannot report one.</summary>
    public double Progress
    {
        get => (double)GetValue(ProgressProperty);
        set => SetValue(ProgressProperty, value);
    }

    public MotionLevel MotionLevel
    {
        get => (MotionLevel)GetValue(MotionLevelProperty);
        set => SetValue(MotionLevelProperty, value);
    }

    public bool WasCancelled
    {
        get => (bool)GetValue(WasCancelledProperty);
        set => SetValue(WasCancelledProperty, value);
    }

    public ICommand? Command
    {
        get => (ICommand?)GetValue(CommandProperty);
        set => SetValue(CommandProperty, value);
    }

    /// <summary>The stage label, also the button's accessible name ("Boost", "Optimizing…", "Boosted").</summary>
    public string AutomationName
    {
        get => (string)GetValue(AutomationNameProperty);
        private set => SetValue(AutomationNameProperty, value);
    }

    private static void OnVisualInputChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
    {
        if (d is BoostButton button)
        {
            button.Apply();
        }
    }

    private void Apply()
    {
        BoostVisual visual = BoostVisualPolicy.For(Phase, Progress, MotionLevel, WasCancelled);
        bool full = MotionLevel == MotionLevel.Full;

        // The tick rides in the label so the completed state can never hide it behind the text.
        bool compact = ActualWidth > 0 && ActualWidth < CompactWidth;
        string label = compact ? visual.CompactLabel : visual.Label;
        LabelText.FontSize = compact ? 10.5 : 12;
        LabelText.Text = visual.ShowCheck ? "✓  " + label : label;
        AutomationName = visual.Label;
        HostButton.ToolTip = visual.ShowCancel
            ? "Press again to cancel this boost"
            : "Trim process working sets and release safe temporary files when allowed";

        StopFill();
        switch (visual.Fill)
        {
            case BoostFillMode.Determinate:
                Animate(FillScale, ScaleTransform.ScaleXProperty, visual.Progress, 300, repeat: false);
                break;
            case BoostFillMode.Indeterminate:
                Animate(FillScale, ScaleTransform.ScaleXProperty, 1, 900, repeat: true);
                break;
            case BoostFillMode.Complete:
                FillScale.ScaleX = 1;
                break;
            default:
                FillScale.ScaleX = 0;
                break;
        }

        // The label row hands over to the flying rocket while the run is in flight; at 360 px the
        // rocket would sit on the label, so the compact layout drops it and keeps the tide only.
        bool showFlight = (visual.ShowRocket || visual.IsBusy) && !compact;
        RocketIcon.Visibility = showFlight || visual.IsBusy ? Visibility.Collapsed : Visibility.Visible;
        FlightGroup.Opacity = showFlight ? 1 : 0;
        ApplyFlight(visual, full);
        ApplyShake(visual, full);
    }

    private void ApplyFlight(BoostVisual visual, bool full)
    {
        StopFlight();

        if (visual.IsBusy && full)
        {
            _flightShift.Y = 0;
            var hover = new DoubleAnimation(0, -3, new Duration(TimeSpan.FromMilliseconds(700)))
            {
                AutoReverse = true,
                RepeatBehavior = RepeatBehavior.Forever,
                EasingFunction = new SineEase { EasingMode = EasingMode.EaseInOut },
            };
            _flightShift.BeginAnimation(TranslateTransform.YProperty, hover);

            var flicker = new DoubleAnimation(0.35, 0.9, new Duration(TimeSpan.FromMilliseconds(160)))
            {
                AutoReverse = true,
                RepeatBehavior = RepeatBehavior.Forever,
            };
            Flame.BeginAnimation(OpacityProperty, flicker);
            return;
        }

        if (visual.RocketLeaving && full)
        {
            _flightShift.Y = 0;
            var leave = new DoubleAnimation(0, -26, new Duration(TimeSpan.FromMilliseconds(220)))
            {
                EasingFunction = new QuadraticEase { EasingMode = EasingMode.EaseIn },
            };
            var fade = new DoubleAnimation(1, 0, new Duration(TimeSpan.FromMilliseconds(220)));
            _flightShift.BeginAnimation(TranslateTransform.YProperty, leave);
            FlightGroup.BeginAnimation(OpacityProperty, fade);
            return;
        }

        // Cancelled or idle: the rocket lands back inside the button.
        if (MotionLevel == MotionLevel.None)
        {
            return;
        }

        var land = new DoubleAnimation(-10, 0, new Duration(TimeSpan.FromMilliseconds(180)))
        {
            EasingFunction = new CubicEase { EasingMode = EasingMode.EaseOut },
        };
        _flightShift.BeginAnimation(TranslateTransform.YProperty, land);
    }

    private void ApplyShake(BoostVisual visual, bool full)
    {
        _labelShift.BeginAnimation(TranslateTransform.XProperty, null);

        if (!visual.Shake || !full)
        {
            _labelShift.X = 0;
            return;
        }

        var shake = new DoubleAnimationUsingKeyFrames { Duration = TimeSpan.FromMilliseconds(260) };
        shake.KeyFrames.Add(new EasingDoubleKeyFrame(0, KeyTime.FromPercent(0)));
        shake.KeyFrames.Add(new EasingDoubleKeyFrame(-4, KeyTime.FromPercent(0.2)));
        shake.KeyFrames.Add(new EasingDoubleKeyFrame(4, KeyTime.FromPercent(0.45)));
        shake.KeyFrames.Add(new EasingDoubleKeyFrame(-3, KeyTime.FromPercent(0.7)));
        shake.KeyFrames.Add(new EasingDoubleKeyFrame(0, KeyTime.FromPercent(1)));
        _labelShift.BeginAnimation(TranslateTransform.XProperty, shake);
    }

    private void StopFill()
    {
        FillScale.BeginAnimation(ScaleTransform.ScaleXProperty, null);
    }

    private void StopFlight()
    {
        _flightShift.BeginAnimation(TranslateTransform.YProperty, null);
        FlightGroup.BeginAnimation(OpacityProperty, null);
        Flame.BeginAnimation(OpacityProperty, null);
    }

    private static void Animate(
        ScaleTransform transform,
        DependencyProperty property,
        double to,
        int milliseconds,
        bool repeat)
    {
        var animation = new DoubleAnimation(0, to, new Duration(TimeSpan.FromMilliseconds(milliseconds)))
        {
            EasingFunction = new CubicEase { EasingMode = EasingMode.EaseOut },
        };

        if (repeat)
        {
            animation.AutoReverse = true;
            animation.RepeatBehavior = RepeatBehavior.Forever;
        }

        transform.BeginAnimation(property, animation);
    }
}
