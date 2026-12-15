// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Core.Health;

namespace PCManager.ViewModels;

/// <summary>
/// One of the seven health-check stages as the window shows it: a checklist row plus the fixed
/// position of its chip on the Level-1 ring. Positions never animate, so reduced motion changes
/// only the pulse, not the layout.
/// </summary>
public sealed class HealthCheckStageItem : ObservableObject
{
    private HealthCheckOutcome _outcome;
    private string _detail;
    private bool _isSelected;

    public HealthCheckStageItem(int index, HealthStage stage, string checkText, bool pulseEnabled)
    {
        Index = index;
        Stage = stage;
        Title = HealthCheckStages.Title(stage);
        ShortTitle = HealthCheckRing.ShortTitle(stage);
        CheckText = checkText;
        PulseEnabled = pulseEnabled;
        _detail = "Not checked yet.";

        ChipLeft = HealthCheckRing.ChipLeft(index);
        ChipTop = HealthCheckRing.ChipTop(index);
    }

    public int Index { get; }

    public HealthStage Stage { get; }

    public string Title { get; }

    /// <summary>Compact chip label; the checklist keeps the full title.</summary>
    public string ShortTitle { get; }

    /// <summary>What this stage reads, in one line.</summary>
    public string CheckText { get; }

    /// <summary>False when Windows asks for reduced motion: the chip holds still.</summary>
    public bool PulseEnabled { get; }

    public double ChipLeft { get; }

    public double ChipTop { get; }

    public HealthCheckOutcome Outcome
    {
        get => _outcome;
        private set
        {
            if (SetProperty(ref _outcome, value))
            {
                OnPropertyChanged(nameof(IsPending));
                OnPropertyChanged(nameof(IsRunning));
                OnPropertyChanged(nameof(IsDone));
                OnPropertyChanged(nameof(IsUnavailable));
                OnPropertyChanged(nameof(IsStopped));
                OnPropertyChanged(nameof(IsAnswered));
                OnPropertyChanged(nameof(StatusWord));
                OnPropertyChanged(nameof(OutcomeWord));
            }
        }
    }

    /// <summary>The measured sentence, or the reason a stage is unavailable.</summary>
    public string Detail
    {
        get => _detail;
        private set => SetProperty(ref _detail, value);
    }

    /// <summary>The rail selects a stage to highlight its row; the chip ring stays fixed.</summary>
    public bool IsSelected
    {
        get => _isSelected;
        set => SetProperty(ref _isSelected, value);
    }

    public bool IsPending => Outcome == HealthCheckOutcome.Pending;

    public bool IsRunning => Outcome == HealthCheckOutcome.Running;

    public bool IsDone => Outcome == HealthCheckOutcome.Done;

    public bool IsUnavailable => Outcome == HealthCheckOutcome.Unavailable;

    public bool IsStopped => Outcome is HealthCheckOutcome.Cancelled or HealthCheckOutcome.NotRun;

    public bool IsAnswered => Outcome is HealthCheckOutcome.Done or HealthCheckOutcome.Unavailable;

    /// <summary>Never colour alone: every visual state also carries a word.</summary>
    public string StatusWord => Outcome switch
    {
        HealthCheckOutcome.Pending => "Waiting",
        HealthCheckOutcome.Running => "Scanning…",
        HealthCheckOutcome.Done => "Normal",
        HealthCheckOutcome.Unavailable => "Unavailable",
        HealthCheckOutcome.Cancelled => "Stopped",
        HealthCheckOutcome.NotRun => "Not run",
        _ => string.Empty,
    };

    public string OutcomeWord => Outcome switch
    {
        HealthCheckOutcome.Pending => "•",
        HealthCheckOutcome.Running => "…",
        HealthCheckOutcome.Done => "✓",
        HealthCheckOutcome.Unavailable => "!",
        HealthCheckOutcome.Cancelled => "–",
        HealthCheckOutcome.NotRun => "–",
        _ => string.Empty,
    };

    public string DetailOrCheck => string.IsNullOrWhiteSpace(Detail) ? CheckText : Detail;

    public void Apply(HealthCheckStageResult result)
    {
        Outcome = result.Outcome;
        Detail = result.Detail;
    }

    public void Reset()
    {
        Outcome = HealthCheckOutcome.Pending;
        Detail = "Not checked yet.";
        IsSelected = false;
    }
}

/// <summary>
/// Fixed chip positions around the 96 DIP health icon: seven evenly spaced points on a wide
/// ellipse, one per stage, in canonical order. Geometry is constant so no layout animation runs.
/// </summary>
public static class HealthCheckRing
{
    public const double CanvasWidth = 440;
    public const double CanvasHeight = 196;
    public const double CentreX = 220;
    public const double CentreY = 100;

    private const double RadiusX = 172;
    private const double RadiusY = 78;

    /// <summary>Start at the top and go clockwise; positive cosine moves right.</summary>
    private static readonly double[] Angles =
    {
        90,
        38.57,
        -12.86,
        -64.29,
        -115.71,
        -167.14,
        141.43,
    };

    /// <summary>Seven fixed connector spokes, drawn once behind the icon disc.</summary>
    public static IReadOnlyList<(double X1, double Y1, double X2, double Y2)> Connectors { get; } =
        BuildConnectors();

    public static string ShortTitle(HealthStage stage) => stage switch
    {
        HealthStage.PcInformation => "PC info",
        HealthStage.Network => "Network",
        HealthStage.Space => "Space",
        HealthStage.Apps => "Apps",
        HealthStage.UsageTraces => "Traces",
        HealthStage.Defaults => "Defaults",
        HealthStage.Startup => "Startup",
        _ => stage.ToString(),
    };

    public static double ChipLeft(int index) => X(index) - 48;

    public static double ChipTop(int index) => Y(index) - 13;

    private static IReadOnlyList<(double X1, double Y1, double X2, double Y2)> BuildConnectors()
    {
        var connectors = new List<(double, double, double, double)>(Angles.Length);

        for (int index = 0; index < Angles.Length; index++)
        {
            double radians = Angles[index] * Math.PI / 180.0;
            double startX = CentreX + (62 * Math.Cos(radians));
            double startY = CentreY - (62 * Math.Sin(radians));
            connectors.Add((startX, startY, X(index), Y(index)));
        }

        return connectors;
    }

    private static double X(int index) =>
        CentreX + (RadiusX * Math.Cos(Angles[Math.Clamp(index, 0, Angles.Length - 1)] * Math.PI / 180.0));

    private static double Y(int index) =>
        CentreY - (RadiusY * Math.Sin(Angles[Math.Clamp(index, 0, Angles.Length - 1)] * Math.PI / 180.0));
}
