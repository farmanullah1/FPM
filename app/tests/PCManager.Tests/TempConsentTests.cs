// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Boost;
using PCManager.Core.Models;
using Xunit;

namespace PCManager.Tests;

/// <summary>V8-05 §4: ask once, honour and persist the answer, and keep declining valid.</summary>
public sealed class TempConsentTests
{
    [Fact]
    public void First_boost_asks_and_a_fresh_profile_starts_by_asking()
    {
        Assert.True(TempConsentPolicy.ShouldAsk(new AppSettings().BoostTempConsent));
        Assert.False(TempConsentPolicy.AllowsTemp(TempConsentChoice.Ask));
    }

    [Fact]
    public void Remembering_allow_switches_to_safe_only_and_declining_to_never()
    {
        Assert.Equal(
            TempConsentChoice.SafeOnly,
            TempConsentPolicy.Remember(TempConsentChoice.Ask, allowed: true, remember: true));
        Assert.Equal(
            TempConsentChoice.Never,
            TempConsentPolicy.Remember(TempConsentChoice.Ask, allowed: false, remember: true));
    }

    [Fact]
    public void An_unremembered_choice_keeps_asking_next_time()
    {
        Assert.Equal(
            TempConsentChoice.Ask,
            TempConsentPolicy.Remember(TempConsentChoice.Ask, allowed: true, remember: false));
        Assert.True(TempConsentPolicy.ShouldAsk(TempConsentChoice.Ask));
    }

    [Fact]
    public void Only_safe_only_permits_file_cleanup()
    {
        Assert.True(TempConsentPolicy.AllowsTemp(TempConsentChoice.SafeOnly));
        Assert.False(TempConsentPolicy.AllowsTemp(TempConsentChoice.Never));
    }

    [Fact]
    public void An_undecided_choice_with_files_to_release_asks()
    {
        TempConsentDecision plan = TempConsentPolicy.Plan(TempConsentChoice.Ask, reclaimableBytes: 4096);

        Assert.True(plan.Ask);
        Assert.False(plan.AllowTemp);
    }

    [Fact]
    public void An_undecided_choice_with_nothing_to_release_runs_without_asking()
    {
        TempConsentDecision plan = TempConsentPolicy.Plan(TempConsentChoice.Ask, reclaimableBytes: 0);

        Assert.False(plan.Ask);
        Assert.False(plan.AllowTemp);
    }

    [Fact]
    public void A_standing_answer_never_asks()
    {
        TempConsentDecision allow = TempConsentPolicy.Plan(TempConsentChoice.SafeOnly, reclaimableBytes: 4096);
        TempConsentDecision never = TempConsentPolicy.Plan(TempConsentChoice.Never, reclaimableBytes: 4096);

        Assert.False(allow.Ask);
        Assert.True(allow.AllowTemp);
        Assert.False(never.Ask);
        Assert.False(never.AllowTemp);
    }

    [Fact]
    public void The_choice_survives_a_settings_round_trip()
    {
        var settings = new AppSettings { BoostTempConsent = TempConsentChoice.Never };

        string json = JsonSerializer.Serialize(settings);
        AppSettings back = JsonSerializer.Deserialize<AppSettings>(json)!;

        Assert.Equal(TempConsentChoice.Never, back.BoostTempConsent);
    }
}
