// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Feedback;

/// <summary>FB-01: the reference form's problem types, worded for FPM.</summary>
public static class FeedbackCatalog
{
    public static IReadOnlyList<string> ProblemTypes { get; } = new[]
    {
        "Bug or crash",
        "Wrong or confusing result",
        "Performance or responsiveness",
        "Feature request",
        "Other",
    };

    public const string Repository = "https://github.com/farmanullah1/FPM";
    public const string NewIssueUrl = Repository + "/issues/new";
}
