// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;

namespace PCManager.Core.Models;

/// <summary>
/// Everything the health score may look at. Each value is optional: a source that could not be read
/// passes null plus its reason, and the score never invents a reading to fill the gap.
/// </summary>
public sealed class HealthScoreInputs
{
    public DateTime NowUtc { get; init; } = DateTime.UtcNow;

    public long? DriveFreeBytes { get; init; }
    public long? DriveTotalBytes { get; init; }
    public string DriveName { get; init; } = "the system drive";
    public string? DriveUnavailableReason { get; init; }

    public double? MemoryUsedPercent { get; init; }
    public string? MemoryUnavailableReason { get; init; }

    public long? QuarantineBytes { get; init; }
    public int QuarantineFileCount { get; init; }
    public string? QuarantineUnavailableReason { get; init; }

    public DateTime? LastCleanupUtc { get; init; }
    public int CleanupRunCount { get; init; }
    public string? CleanupUnavailableReason { get; init; }

    public TimeSpan? LastBootDuration { get; init; }
    public string? BootUnavailableReason { get; init; }

    public double? TemperatureCelsius { get; init; }
    public string? TemperatureUnavailableReason { get; init; }
}

/// <summary>One line of the score: what was measured, what it cost, and why.</summary>
public sealed record HealthFactor(
    string Key,
    string Label,
    int MaximumDeduction,
    bool IsAvailable,
    int Deduction,
    string Explanation,
    string? UnavailableReason = null)
{
    public string DeductionText => !IsAvailable
        ? "Unavailable"
        : Deduction == 0
            ? "No deduction"
            : $"-{Deduction} point(s)";
}

public sealed record HealthScoreReport(
    bool IsScored,
    int Score,
    string BandWord,
    IReadOnlyList<HealthFactor> Factors,
    string Message)
{
    public int DeductionTotal => Factors.Sum(factor => factor.Deduction);

    public bool HasDeductions => DeductionTotal > 0;

    public int AvailableCount => Factors.Count(factor => factor.IsAvailable);

    public string ScoreText => IsScored ? Score.ToString() : "--";

    public string SummaryText => IsScored ? $"{Score}/100 · {BandWord}" : BandWord;
}

/// <summary>
/// Deterministic 0–100 score with every deduction explained (v7 §9). Missing readings cost nothing,
/// and a report with no readable source at all is reported as unscored rather than a perfect 100.
/// </summary>
public static class HealthScoreCalculator
{
    public const int DiskDeduction = 25;
    public const int MemoryDeduction = 20;
    public const int QuarantineDeduction = 10;
    public const int CleanupDeduction = 10;
    public const int BootDeduction = 10;
    public const int TemperatureDeduction = 5;

    private const double DiskComfortPercent = 15;
    private const double MemoryComfortPercent = 70;
    private const double QuarantineComfortBytes = 1_073_741_824; // 1 GB
    private const double CleanupComfortDays = 30;
    private const double BootComfortSeconds = 60;
    private const double TemperatureComfortCelsius = 80;

    public static HealthScoreReport Calculate(HealthScoreInputs inputs)
    {
        var factors = new List<HealthFactor>
        {
            Disk(inputs),
            Memory(inputs),
            Quarantine(inputs),
            Cleanup(inputs),
            Boot(inputs),
            Temperature(inputs),
        };

        bool scored = factors.Any(factor => factor.IsAvailable);
        int deduction = factors.Sum(factor => factor.Deduction);
        int score = Math.Clamp(100 - deduction, 0, 100);
        string band = scored ? BandWord(score) : "Not enough readings to score";

        string message = scored
            ? $"{factors.Count(factor => factor.IsAvailable)} of {factors.Count} checks answered; " +
              (deduction == 0 ? "no deductions." : $"{deduction} point(s) deducted.")
            : "None of the checks could read this PC, so FPM shows no score instead of a guess.";

        return new HealthScoreReport(scored, score, band, factors, message);
    }

    public static string BandWord(int score) => score switch
    {
        >= 85 => "Good",
        >= 70 => "Fair",
        >= 50 => "Needs attention",
        _ => "Poor",
    };

    private static HealthFactor Disk(HealthScoreInputs inputs)
    {
        if (inputs.DriveFreeBytes is not long free ||
            inputs.DriveTotalBytes is not long total ||
            total <= 0)
        {
            return Unavailable(
                "disk", "Drive space", DiskDeduction,
                inputs.DriveUnavailableReason ?? "No drive reading was available.");
        }

        double freePercent = Math.Clamp((double)free / total * 100, 0, 100);

        if (freePercent >= DiskComfortPercent)
        {
            return new HealthFactor(
                "disk", "Drive space", DiskDeduction, true, 0,
                $"{freePercent:0.0}% free on {inputs.DriveName}; no deduction at " +
                $"{DiskComfortPercent:0}% or more.");
        }

        int points = DeductionBelow(freePercent, DiskComfortPercent, DiskDeduction);
        return new HealthFactor(
            "disk", "Drive space", DiskDeduction, true, points,
            $"{freePercent:0.0}% free on {inputs.DriveName} is below the " +
            $"{DiskComfortPercent:0}% comfort line.");
    }

    private static HealthFactor Memory(HealthScoreInputs inputs)
    {
        if (inputs.MemoryUsedPercent is not double used)
        {
            return Unavailable(
                "memory", "Memory pressure", MemoryDeduction,
                inputs.MemoryUnavailableReason ?? "No memory reading was available.");
        }

        if (used <= MemoryComfortPercent)
        {
            return new HealthFactor(
                "memory", "Memory pressure", MemoryDeduction, true, 0,
                $"{used:0}% of RAM in use; no deduction at {MemoryComfortPercent:0}% or less.");
        }

        int points = DeductionAbove(used, MemoryComfortPercent, MemoryDeduction);
        return new HealthFactor(
            "memory", "Memory pressure", MemoryDeduction, true, points,
            $"{used:0}% of RAM in use.");
    }

    private static HealthFactor Quarantine(HealthScoreInputs inputs)
    {
        if (inputs.QuarantineBytes is not long bytes)
        {
            return Unavailable(
                "quarantine", "Quarantine backlog", QuarantineDeduction,
                inputs.QuarantineUnavailableReason ?? "The quarantine list could not be read.");
        }

        if (inputs.QuarantineFileCount <= 0)
        {
            return new HealthFactor(
                "quarantine", "Quarantine backlog", QuarantineDeduction, true, 0,
                "Quarantine is empty.");
        }

        int points = (int)Math.Min(
            QuarantineDeduction,
            Math.Max(1, Math.Ceiling(bytes / QuarantineComfortBytes * QuarantineDeduction)));

        return new HealthFactor(
            "quarantine", "Quarantine backlog", QuarantineDeduction, true, points,
            $"{inputs.QuarantineFileCount} file(s), {ByteFormatter.Format(bytes)}, " +
            "waiting to be restored or purged.");
    }

    private static HealthFactor Cleanup(HealthScoreInputs inputs)
    {
        if (inputs.CleanupUnavailableReason is not null)
        {
            return Unavailable("cleanup", "Cleanup recency", CleanupDeduction, inputs.CleanupUnavailableReason);
        }

        if (inputs.CleanupRunCount <= 0 || inputs.LastCleanupUtc is not DateTime last)
        {
            // Nothing has been cleaned yet, so there is no age to judge — say that instead of
            // counting it as a perfect answer or inventing a date.
            return Unavailable(
                "cleanup", "Cleanup recency", CleanupDeduction,
                "No cleanup run recorded yet, so there is nothing to judge.");
        }

        double days = Math.Max(0, (inputs.NowUtc - last).TotalDays);

        if (days <= CleanupComfortDays)
        {
            return new HealthFactor(
                "cleanup", "Cleanup recency", CleanupDeduction, true, 0,
                $"Last cleanup was {days:0} day(s) ago.");
        }

        int points = DeductionAbove(days, CleanupComfortDays, CleanupDeduction);
        return new HealthFactor(
            "cleanup", "Cleanup recency", CleanupDeduction, true, points,
            $"Last cleanup was {days:0} days ago, past the {CleanupComfortDays:0}-day line.");
    }

    private static HealthFactor Boot(HealthScoreInputs inputs)
    {
        if (inputs.LastBootDuration is not TimeSpan duration)
        {
            return Unavailable(
                "boot", "Boot time", BootDeduction,
                inputs.BootUnavailableReason ?? "No boot diagnostics event was readable.");
        }

        double seconds = duration.TotalSeconds;

        if (seconds <= BootComfortSeconds)
        {
            return new HealthFactor(
                "boot", "Boot time", BootDeduction, true, 0,
                $"Last boot took {seconds:0.0} s.");
        }

        int points = DeductionAbove(seconds, BootComfortSeconds, BootDeduction);
        return new HealthFactor(
            "boot", "Boot time", BootDeduction, true, points,
            $"Last boot took {seconds:0.0} s, above the {BootComfortSeconds:0} s line.");
    }

    private static HealthFactor Temperature(HealthScoreInputs inputs)
    {
        if (inputs.TemperatureCelsius is not double celsius)
        {
            return Unavailable(
                "temperature", "Thermal zone", TemperatureDeduction,
                inputs.TemperatureUnavailableReason ?? "No temperature sensor exposed a reading.");
        }

        if (celsius < TemperatureComfortCelsius)
        {
            return new HealthFactor(
                "temperature", "Thermal zone", TemperatureDeduction, true, 0,
                $"{celsius:0.0} °C reported.");
        }

        int points = DeductionAbove(celsius, TemperatureComfortCelsius, TemperatureDeduction);
        return new HealthFactor(
            "temperature", "Thermal zone", TemperatureDeduction, true, points,
            $"{celsius:0.0} °C reported, at or above the {TemperatureComfortCelsius:0} °C line.");
    }

    /// <summary>Rounds any shortfall up so a real problem never costs zero points.</summary>
    private static int DeductionBelow(double value, double comfort, int maximum)
    {
        double shortfall = Math.Max(0, comfort - value);
        int points = (int)Math.Ceiling(shortfall / Math.Max(1, comfort) * maximum);
        return Math.Clamp(points, 0, maximum);
    }

    /// <summary>Rounds any excess up so a real problem never costs zero points.</summary>
    private static int DeductionAbove(double value, double comfort, int maximum)
    {
        double excess = Math.Max(0, value - comfort);
        int points = (int)Math.Ceiling(excess / Math.Max(1, 100 - comfort) * maximum);
        return Math.Clamp(points, 0, maximum);
    }

    private static HealthFactor Unavailable(string key, string label, int maximum, string reason) =>
        new(key, label, maximum, IsAvailable: false, Deduction: 0,
            Explanation: "Unavailable: " + reason, UnavailableReason: reason);
}
