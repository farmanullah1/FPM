// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Cleanup;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-02: source facts behind the cleanup rule-catalog golden vectors. The catalog is
/// driven by synthetic folder sets so discovery never depends on installed applications.
/// </summary>
public sealed class CleanupCatalogTests
{
    [Fact]
    public void Empty_environment_keeps_static_rules_only()
    {
        var catalog = new CleanupRuleCatalog(CleanupGoldenSupport.CatalogEnvironment([], [], false));

        IReadOnlyList<CleanupRule> rules = catalog.GetRules();

        Assert.Equal(11, rules.Count);
        Assert.Equal("windows.user-temp", rules[0].Id);
        Assert.Equal("downloads.old-installers", rules[^1].Id);
        Assert.Empty(catalog.GetDiscoveryNotes());
    }

    [Fact]
    public void Browser_discovery_keeps_profile_order_and_firefox_caches()
    {
        var catalog = new CleanupRuleCatalog(CleanupGoldenSupport.CatalogEnvironment(
        [
            @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Default\Cache",
            @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Default\Code Cache",
            @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Profile 1\GPUCache",
            @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Guest Profile",
            @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Not A Profile\Cache",
            @"{LOCAL_APPDATA}\Mozilla\Firefox\Profiles\abcd.default\cache2",
            @"{LOCAL_APPDATA}\Mozilla\Firefox\Profiles\efgh.dev-edition-default\cache2"
        ], [], false));

        CleanupRule edge = catalog.GetRules().Single(rule => rule.Id == "browser.edge");
        CleanupRule firefox = catalog.GetRules().Single(rule => rule.Id == "browser.firefox");

        Assert.Equal(
            [
                @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Default\Cache",
                @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Default\Code Cache",
                @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Profile 1\GPUCache"
            ], edge.Roots);
        Assert.Equal("3 profile(s), 3 cache folder(s)", edge.Evidence);
        Assert.Equal(DetectionConfidence.Verified, edge.Confidence);
        Assert.Equal(2, firefox.Roots.Count);
        Assert.Equal("2 profile cache folder(s)", firefox.Evidence);
    }

    [Fact]
    public void Browsers_and_ai_discover_rules_and_notes()
    {
        var catalog = new CleanupRuleCatalog(CleanupGoldenSupport.CatalogEnvironment(
        [
            @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Default\Cache",
            @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Default\Code Cache",
            @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Profile 1\GPUCache",
            @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Guest Profile",
            @"{LOCAL_APPDATA}\Mozilla\Firefox\Profiles\abcd.default\cache2",
            @"{ROAMING_APPDATA}\Cursor\Cache",
            @"{ROAMING_APPDATA}\Cursor\GPUCache",
            @"{USER_PROFILE}\.windsurf\logs",
            @"{ROAMING_APPDATA}\Omnirush"
        ],
        [
            @"{ROAMING_APPDATA}\Cursor\Preferences"
        ], true));

        IReadOnlyList<CleanupRule> rules = catalog.GetRules();
        CleanupRule edge = rules.Single(rule => rule.Id == "browser.edge");
        CleanupRule firefox = rules.Single(rule => rule.Id == "browser.firefox");
        CleanupRule cursor = rules.Single(rule => rule.Id == "ai.cursor");
        CleanupRule windsurf = rules.Single(rule => rule.Id == "ai.windsurf");

        Assert.Equal(3, edge.Roots.Count);
        Assert.Equal("3 profile(s), 3 cache folder(s)", edge.Evidence);
        Assert.Single(firefox.Roots);
        Assert.Equal(DetectionConfidence.Verified, cursor.Confidence);
        Assert.Equal(DetectionConfidence.Probable, windsurf.Confidence);
        Assert.Equal(
            [
                "Omnirush: no supported cleanup target found. Its state folders were left untouched.",
                "Debug build: cleanup log is %LOCALAPPDATA%\\FarmanullahPCManager\\logs\\cleanup_log.txt."
            ], catalog.GetDiscoveryNotes());
    }

    [Fact]
    public void Developer_caches_require_existing_roots_and_marker()
    {
        var catalog = new CleanupRuleCatalog(CleanupGoldenSupport.CatalogEnvironment(
        [
            @"{LOCAL_APPDATA}\npm-cache",
            @"{LOCAL_APPDATA}\npm-cache\_cacache",
            @"{LOCAL_APPDATA}\NuGet\v3-cache",
            @"{LOCAL_APPDATA}\NuGet\plugins-cache",
            @"{TEMP}\NuGetScratch",
            @"{LOCAL_APPDATA}\pip\Cache",
            @"{LOCAL_APPDATA}\pip\Cache\http-v2"
        ], [], false));

        IReadOnlyList<CleanupRule> rules = catalog.GetRules();
        CleanupRule npm = rules.Single(rule => rule.Id == "dev.npm");
        CleanupRule nuget = rules.Single(rule => rule.Id == "dev.nuget");
        CleanupRule pip = rules.Single(rule => rule.Id == "dev.pip");

        Assert.Equal(DetectionConfidence.Verified, npm.Confidence);
        Assert.Equal([@"{LOCAL_APPDATA}\npm-cache"], npm.Roots);
        Assert.Equal(
            [@"{LOCAL_APPDATA}\NuGet\v3-cache", @"{LOCAL_APPDATA}\NuGet\plugins-cache", @"{TEMP}\NuGetScratch"],
            nuget.Roots);
        Assert.Equal(DetectionConfidence.Probable, nuget.Confidence);
        Assert.Equal(DetectionConfidence.Verified, pip.Confidence);
        Assert.DoesNotContain(rules, rule => rule.Id == "dev.yarn" || rule.Id == "dev.pnpm");
    }

    [Fact]
    public void Ai_apps_need_junk_cache_and_report_profile_marker()
    {
        var catalog = new CleanupRuleCatalog(CleanupGoldenSupport.CatalogEnvironment(
        [
            @"{ROAMING_APPDATA}\Cursor\Cache",
            @"{ROAMING_APPDATA}\Cursor\GPUCache",
            @"{ROAMING_APPDATA}\Cursor\logs",
            @"{USER_PROFILE}\.windsurf\logs",
            @"{ROAMING_APPDATA}\Code\Cache",
            @"{ROAMING_APPDATA}\Antigravity"
        ],
        [
            @"{ROAMING_APPDATA}\Cursor\Preferences",
            @"{ROAMING_APPDATA}\Code\Local State"
        ], false));

        IReadOnlyList<CleanupRule> rules = catalog.GetRules();
        CleanupRule cursor = rules.Single(rule => rule.Id == "ai.cursor");
        CleanupRule windsurf = rules.Single(rule => rule.Id == "ai.windsurf");

        Assert.Equal(3, cursor.Roots.Count);
        Assert.Equal(DetectionConfidence.Verified, cursor.Confidence);
        Assert.Equal(@"profile marker in {ROAMING_APPDATA}\Cursor", cursor.Evidence);
        Assert.Equal([@"{USER_PROFILE}\.windsurf\logs"], windsurf.Roots);
        Assert.Equal(DetectionConfidence.Probable, windsurf.Confidence);
        Assert.Equal(@"known application data folder {USER_PROFILE}\.windsurf", windsurf.Evidence);
        Assert.DoesNotContain(rules, rule => rule.Id == "ai.antigravity");
    }

    [Fact]
    public void Probable_dev_and_ai_rows_keep_discovery_order()
    {
        var catalog = new CleanupRuleCatalog(CleanupGoldenSupport.CatalogEnvironment(
        [
            @"{ROAMING_APPDATA}\npm-cache",
            @"{LOCAL_APPDATA}\Yarn\Cache",
            @"{ROAMING_APPDATA}\Windsurf\GPUCache",
            @"{ROAMING_APPDATA}\Omnirush\Cache"
        ], [], false));

        IReadOnlyList<CleanupRule> rules = catalog.GetRules();
        int npmIndex = rules.ToList().FindIndex(rule => rule.Id == "dev.npm");
        int yarnIndex = rules.ToList().FindIndex(rule => rule.Id == "dev.yarn");
        int windsurfIndex = rules.ToList().FindIndex(rule => rule.Id == "ai.windsurf");

        Assert.True(npmIndex < yarnIndex && yarnIndex < windsurfIndex);
        Assert.Equal(DetectionConfidence.Probable, rules[npmIndex].Confidence);
        Assert.Equal([@"{ROAMING_APPDATA}\npm-cache"], rules[npmIndex].Roots);
        Assert.Equal(DetectionConfidence.Probable, rules[windsurfIndex].Confidence);
        Assert.Equal(@"known application data folder {ROAMING_APPDATA}\Windsurf", rules[windsurfIndex].Evidence);
        Assert.Empty(catalog.GetDiscoveryNotes());
    }

    [Fact]
    public void Omnirush_without_supported_cache_and_debug_flag_add_notes()
    {
        var catalog = new CleanupRuleCatalog(CleanupGoldenSupport.CatalogEnvironment(
        [
            @"{ROAMING_APPDATA}\Omnirush",
            @"{USER_PROFILE}\.omnirush"
        ], [], true));

        Assert.Equal(
            [
                "Omnirush: no supported cleanup target found. Its state folders were left untouched.",
                "Debug build: cleanup log is %LOCALAPPDATA%\\FarmanullahPCManager\\logs\\cleanup_log.txt."
            ], catalog.GetDiscoveryNotes());

        var withCache = new CleanupRuleCatalog(CleanupGoldenSupport.CatalogEnvironment(
            [@"{ROAMING_APPDATA}\Omnirush\Cache"], [], false));
        Assert.Empty(withCache.GetDiscoveryNotes());
    }
}
