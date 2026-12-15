// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;
using PCManager.Core.Health;
using PCManager.Core.Models;

namespace PCManager.Core.Cleanup;

/// <summary>
/// V8-06c2: the cards ticked in the health check, handed to the Deep cleanup window as a selection
/// instead of a profile preset. Space is the only stage whose measured rows this build's executor may
/// remove; the apps, startup and usage-history cards stay links to their own surfaces.
/// </summary>
public sealed record HealthCleanupRequest(IReadOnlyList<HealthStage> Stages, int Cards, long Bytes)
{
    public static HealthCleanupRequest Empty { get; } = new(Array.Empty<HealthStage>(), 0, 0);

    public bool IsEmpty => Cards == 0;

    public bool Includes(HealthStage stage) => Stages.Contains(stage);

    /// <summary>§7.1: the primary button is disabled at zero and spells the selection out.</summary>
    public string ButtonText => Cards == 0
        ? "Optimize now"
        : $"Optimize now · {Cards} · {ByteFormatter.Format(Bytes)}";
}

/// <summary>The mapping between a ticked card and the cleanup rows one approved plan may contain.</summary>
public static class HealthCleanupSelection
{
    /// <summary>The Space card is the only one backed by cleanup candidates in this build.</summary>
    public static bool IsActionable(HealthStage stage) => stage == HealthStage.Space;

    /// <summary>
    /// The Space card reports safe and caution bytes together, so both tiers are ticked; an opt-in
    /// row is never selected by a card, exactly as a preset never ticks one.
    /// </summary>
    public static bool Includes(HealthCleanupRequest request, CleanupCandidate row)
    {
        ArgumentNullException.ThrowIfNull(request);
        ArgumentNullException.ThrowIfNull(row);

        return request.Includes(HealthStage.Space) && row.Bytes > 0 && row.Tier != CleanupTier.OptIn;
    }

    /// <summary>Ticks exactly the rows the request owns and clears the rest; returns the ticked count.</summary>
    public static int Apply(HealthCleanupRequest request, IEnumerable<CleanupCandidate> rows)
    {
        ArgumentNullException.ThrowIfNull(request);
        ArgumentNullException.ThrowIfNull(rows);

        int ticked = 0;

        foreach (CleanupCandidate row in rows)
        {
            row.IsSelected = Includes(request, row);

            if (row.IsSelected)
            {
                ticked++;
            }
        }

        return ticked;
    }
}
