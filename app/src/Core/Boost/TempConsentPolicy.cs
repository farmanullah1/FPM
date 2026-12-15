// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Boost;

/// <summary>How Boost treats temporary files after the first explicit choice (§4).</summary>
public enum TempConsentChoice
{
    /// <summary>Ask inline on the next Boost that could release files.</summary>
    Ask,

    /// <summary>Release Safe-tier user temp files without asking any more.</summary>
    SafeOnly,

    /// <summary>Never release temporary files from Boost.</summary>
    Never,
}

/// <summary>
/// §4: the first Boost asks inline with "Don't ask again for Safe temp files". Remembering the
/// answer is a reversible setting, and declining is a valid standing choice rather than a
/// one-off dismissal.
/// The per-request plan: whether to ask first, and whether a run may touch files.
/// </summary>
public readonly record struct TempConsentDecision(bool Ask, bool AllowTemp);

public static class TempConsentPolicy
{
    /// <summary>
    /// The single rule both Boost surfaces use: ask only when the answer is unknown *and* there is
    /// something to release; otherwise run with the standing answer.
    /// </summary>
    public static TempConsentDecision Plan(TempConsentChoice choice, long reclaimableBytes) =>
        choice == TempConsentChoice.Ask && reclaimableBytes > 0
            ? new TempConsentDecision(Ask: true, AllowTemp: false)
            : new TempConsentDecision(Ask: false, AllowTemp: choice == TempConsentChoice.SafeOnly);

    public static bool ShouldAsk(TempConsentChoice choice) => choice == TempConsentChoice.Ask;

    public static bool AllowsTemp(TempConsentChoice choice) => choice == TempConsentChoice.SafeOnly;

    /// <summary>The choice a remembered inline answer produces; unchanged when not remembered.</summary>
    public static TempConsentChoice Remember(TempConsentChoice current, bool allowed, bool remember)
    {
        if (!remember)
        {
            return current;
        }

        return allowed ? TempConsentChoice.SafeOnly : TempConsentChoice.Never;
    }

    public static string Label(TempConsentChoice choice) => choice switch
    {
        TempConsentChoice.SafeOnly => "Release safe temp files without asking",
        TempConsentChoice.Never => "Never release temp files",
        _ => "Ask each time",
    };
}
