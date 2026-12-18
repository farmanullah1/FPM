// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Cleanup;
using PCManager.Core.Models;
using PCManager.Core.Organizer;
using PCManager.Core.Rules;
using PCManager.Services.Abstractions;
using PCManager.Services.Activity;
using PCManager.Services.Cleanup;
using PCManager.Services.Documents;
using Xunit;

namespace PCManager.Tests;

/// <summary>Tests for V9-85 Downloads integrations.</summary>
public sealed class V9_85_DownloadsIntegrationsTests
{
    [Fact]
    public void CleanupRule_has_Extensions_property()
    {
        var rule = new CleanupRule
        {
            Id = "test",
            Category = "Test",
            Application = "Test",
            Name = "Test",
            Description = "Test",
            SafetyNote = "Test",
            RebuildImpact = "Test",
            Extensions = new[] { ".part", ".mdm" }
        };

        Assert.Equal(2, rule.Extensions.Count);
        Assert.Contains(".part", rule.Extensions);
        Assert.Contains(".mdm", rule.Extensions);
    }

    [Fact]
    public void RuleFactCatalog_contains_downloads_facts()
    {
        Assert.True(RuleFactCatalog.Contains("downloads.active.count"));
        Assert.True(RuleFactCatalog.Contains("downloads.bandwidth.bps"));

        RuleFactCatalog.TryGet("downloads.active.count", out var def1);
        Assert.Equal("number of active (running or queued) downloads", def1.Unit);

        RuleFactCatalog.TryGet("downloads.bandwidth.bps", out var def2);
        Assert.Equal("total download bandwidth in bytes per second", def2.Unit);
    }

    [Fact]
    public void ActivityLog_writes_and_reads_entries()
    {
        var log = new ActivityLog { IncludeUrls = true };
        var entry = new ActivityEntry(
            DateTimeOffset.UtcNow,
            ActivityKind.Added,
            "dl-001",
            "test.exe",
            "https://example.com/test.exe",
            1024,
            "Test download");

        log.Write(entry);

        var entries = log.Read(10);
        Assert.Single(entries);
        Assert.Equal(ActivityKind.Added, entries[0].Kind);
        Assert.Equal("dl-001", entries[0].ItemId);
        Assert.Equal("test.exe", entries[0].Name);
        Assert.Equal("https://example.com/test.exe", entries[0].Url);
        Assert.Equal(1024, entries[0].Bytes);
        Assert.Equal("Test download", entries[0].Detail);
    }

    [Fact]
    public void ActivityLog_excludes_urls_when_includeUrls_false()
    {
        var log = new ActivityLog { IncludeUrls = false };
        var entry = new ActivityEntry(
            DateTimeOffset.UtcNow,
            ActivityKind.Added,
            "dl-001",
            "test.exe",
            "https://example.com/test.exe",
            1024,
            "Test download");

        log.Write(entry);

        var entries = log.Read(10);
        Assert.Single(entries);
        Assert.Null(entries[0].Url);
    }

    [Fact]
    public void ActivityLog_includes_urls_when_includeUrls_true()
    {
        var log = new ActivityLog { IncludeUrls = true };
        var entry = new ActivityEntry(
            DateTimeOffset.UtcNow,
            ActivityKind.Added,
            "dl-001",
            "test.exe",
            "https://example.com/test.exe",
            1024,
            "Test download");

        log.Write(entry);

        var entries = log.Read(10);
        Assert.Single(entries);
        Assert.Equal("https://example.com/test.exe", entries[0].Url);
    }

    [Fact]
    public void OrganizerRules_DownloadsOrganizer_exists_with_correct_categories()
    {
        var rule = OrganizerRules.DownloadsOrganizer;

        Assert.Equal("OR1", rule.Id);
        Assert.Equal("Downloads organizer", rule.Name);
        Assert.True(rule.DryRunByDefault);
        Assert.Equal(6, rule.Categories.Count);

        var categoryNames = rule.Categories.Select(c => c.Name).ToList();
        Assert.Contains("Documents", categoryNames);
        Assert.Contains("Images", categoryNames);
        Assert.Contains("Archives", categoryNames);
        Assert.Contains("Installers", categoryNames);
        Assert.Contains("Video", categoryNames);
        Assert.Contains("Audio", categoryNames);

        var installersCategory = rule.Categories.First(c => c.Name == "Installers");
        Assert.Contains(".exe", installersCategory.Extensions);
        Assert.Contains(".msi", installersCategory.Extensions);
    }

    [Fact]
    public void DocumentsService_returns_false_for_nonexistent_file()
    {
        var service = new DocumentsService();

        Assert.False(service.OpenFile(@"C:\nonexistent\file.pdf"));
        Assert.False(service.OpenContainingFolder(@"C:\nonexistent\file.pdf"));
    }
}