// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Elevation;
using PCManager.Core.Models;
using PCManager.Services.Cleanup;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-02: emits the cleanup rule-catalog golden vectors from the C# oracle and fails
/// when the committed files differ. One behaviour file per scenario keeps every golden file
/// under 400 lines. The catalog runs against a synthetic environment whose folders are written
/// as environment tokens (<c>{LOCAL_APPDATA}</c>, <c>{WINDOWS}</c>, ...), so no personal
/// machine path is stored and the Rust replay rebuilds the same tree under a temp directory.
/// </summary>
public sealed class CleanupCatalogGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void CleanupCatalog_vectors_match_committed_golden_file()
    {
        foreach ((string fileName, string generated) in BuildFiles())
        {
            string path = Path.Combine(ContractsGoldenDirectory(), "fpm-cleanup", fileName);
            if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
            {
                Directory.CreateDirectory(Path.GetDirectoryName(path)!);
                File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
                Assert.True(File.Exists(path));
                continue;
            }

            Assert.True(File.Exists(path), $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
            Assert.Equal(generated, Normalize(File.ReadAllText(path)));
        }
    }

    [Fact]
    public void Production_catalog_elevated_roots_match_the_elevated_helper_targets()
    {
        var catalog = new CleanupRuleCatalog();
        foreach (string id in new[] { "windows.system-temp", "windows.update-cache", "windows.logs", "windows.prefetch", "windows.patchcache" })
        {
            ElevatedCleanTarget target = ElevatedCleanTargets.Get(id);
            CleanupRule rule = catalog.GetRules().Single(candidate => candidate.Id == id);
            Assert.Equal(target.Roots, rule.Roots);
            Assert.Equal(target.MinimumAge, rule.MinimumAge);
        }
    }

    private static IEnumerable<(string FileName, string Content)> BuildFiles()
    {
        yield return ("rule-catalog-empty.json", FileFor(
            "empty-environment-keeps-static-rules-only",
            directories: [],
            files: [],
            debugAttached: false,
            source: "CleanupCatalogTests.Empty_environment_keeps_static_rules_only"));
        yield return ("rule-catalog-browsers-ai.json", FileFor(
            "browsers-and-ai-discover-rules-and-notes",
            directories:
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
            files:
            [
                @"{ROAMING_APPDATA}\Cursor\Preferences"
            ],
            debugAttached: true,
            source: "CleanupCatalogTests.Browsers_and_ai_discover_rules_and_notes"));
        yield return ("rule-catalog-dev-probable.json", FileFor(
            "probable-dev-and-ai-rows-keep-discovery-order",
            directories:
            [
                @"{ROAMING_APPDATA}\npm-cache",
                @"{LOCAL_APPDATA}\Yarn\Cache",
                @"{LOCAL_APPDATA}\pnpm\store",
                @"{ROAMING_APPDATA}\Windsurf\GPUCache",
                @"{USER_PROFILE}\.windsurf",
                @"{ROAMING_APPDATA}\Omnirush\Cache"
            ],
            files: [],
            debugAttached: false,
            source: "CleanupCatalogTests.Probable_dev_and_ai_rows_keep_discovery_order"));
    }

    private static string FileFor(
        string name,
        string[] directories,
        string[] files,
        bool debugAttached,
        string source)
    {
        var vectors = new JsonArray { Vector(name, directories, files, debugAttached, source) };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject Vector(
        string name,
        string[] directories,
        string[] files,
        bool debugAttached,
        string source)
    {
        var environment = BuildEnvironment(directories, files, debugAttached);
        var catalog = new CleanupRuleCatalog(environment);
        IReadOnlyList<CleanupRule> rules = catalog.GetRules();
        IReadOnlyList<string> notes = catalog.GetDiscoveryNotes();

        var expectedRules = new JsonArray();
        foreach (CleanupRule rule in rules)
        {
            expectedRules.Add(RuleJson(rule));
        }

        var expectedNotes = new JsonArray();
        foreach (string note in notes)
        {
            expectedNotes.Add(Tokenize(note));
        }

        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = name,
            ["input"] = new JsonObject
            {
                ["directories"] = StringArray(directories),
                ["files"] = StringArray(files),
                ["debugAttached"] = debugAttached
            },
            ["expected"] = new JsonObject
            {
                ["rules"] = expectedRules,
                ["notes"] = expectedNotes
            },
            ["source"] = $"CleanupCatalogGoldenVectorExporterTests.{source}"
        };
    }

    private static CleanupCatalogEnvironment BuildEnvironment(string[] directories, string[] files, bool debugAttached)
    {
        var directorySet = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        var fileSet = new HashSet<string>(files.Select(Tokenize), StringComparer.OrdinalIgnoreCase);
        foreach (string entry in directories.Concat(files).Select(Tokenize))
        {
            string[] parts = entry.Split('\\');
            for (int index = 1; index < parts.Length; index++)
            {
                directorySet.Add(string.Join('\\', parts[..index]));
            }
            if (!entry.EndsWith(".Preferences", StringComparison.Ordinal))
            {
                directorySet.Add(entry);
            }
        }

        bool DirectoryExists(string path) => directorySet.Contains(Tokenize(path));
        bool FileExists(string path) => fileSet.Contains(Tokenize(path));

        string[] GetDirectories(string parent)
        {
            string prefix = Tokenize(parent).TrimEnd('\\') + "\\";
            return directorySet
                .Where(directory => directory.StartsWith(prefix, StringComparison.OrdinalIgnoreCase) &&
                    !directory[prefix.Length..].Contains('\\'))
                .OrderBy(directory => directory, StringComparer.OrdinalIgnoreCase)
                .ToArray();
        }

        ElevatedCleanTarget ElevatedTarget(string ruleId) => ruleId switch
        {
            "windows.system-temp" => new ElevatedCleanTarget(ruleId, "Windows temporary files",
                [@"{WINDOWS}\Temp"], TimeSpan.FromHours(24)),
            "windows.update-cache" => new ElevatedCleanTarget(ruleId, "Windows Update downloads",
                [@"{WINDOWS}\SoftwareDistribution\Download"], TimeSpan.Zero, StopUpdateServices: true),
            "windows.logs" => new ElevatedCleanTarget(ruleId, "Windows log files",
                [@"{WINDOWS}\Logs"], TimeSpan.Zero),
            "windows.prefetch" => new ElevatedCleanTarget(ruleId, "Prefetch data",
                [@"{WINDOWS}\Prefetch"], TimeSpan.Zero),
            "windows.patchcache" => new ElevatedCleanTarget(ruleId, "Installer patch cache ($PatchCache$)",
                [@"{WINDOWS}\Installer\$PatchCache$"], TimeSpan.Zero),
            _ => throw new ArgumentOutOfRangeException(nameof(ruleId), ruleId, "Unknown elevated cleanup rule.")
        };

        return new CleanupCatalogEnvironment(
            LocalAppData: "{LOCAL_APPDATA}",
            RoamingAppData: "{ROAMING_APPDATA}",
            UserProfile: "{USER_PROFILE}",
            ProgramData: "{PROGRAM_DATA}",
            WindowsFolder: "{WINDOWS}",
            TempPath: "{TEMP}\\",
            DirectoryExists,
            FileExists,
            GetDirectories,
            ElevatedTarget,
            debugAttached);
    }

    private static JsonObject RuleJson(CleanupRule rule) => new()
    {
        ["id"] = rule.Id,
        ["category"] = Tokenize(rule.Category),
        ["application"] = Tokenize(rule.Application),
        ["name"] = Tokenize(rule.Name),
        ["description"] = Tokenize(rule.Description),
        ["safetyNote"] = Tokenize(rule.SafetyNote),
        ["rebuildImpact"] = Tokenize(rule.RebuildImpact),
        ["tier"] = rule.Tier.ToString(),
        ["confidence"] = rule.Confidence.ToString(),
        ["evidence"] = Tokenize(rule.Evidence),
        ["action"] = rule.Action.ToString(),
        ["roots"] = StringArray(rule.Roots.Select(Tokenize)),
        ["extensions"] = StringArray(rule.Extensions),
        ["minimumAgeMinutes"] = (long)rule.MinimumAge.TotalMinutes,
        ["requiresElevation"] = rule.RequiresElevation,
        ["requiresAppClosed"] = rule.RequiresAppClosed,
        ["processName"] = rule.ProcessName
    };

    private static JsonArray StringArray(IEnumerable<string> values)
    {
        var array = new JsonArray();
        foreach (string value in values)
        {
            array.Add(value);
        }
        return array;
    }

    /// <summary>Normalises a path so the synthetic temp root token has no extra separator.</summary>
    private static string Tokenize(string value) => value.Replace("{TEMP}\\", "{TEMP}", StringComparison.Ordinal);

    private static string Normalize(string text) => text.Replace("\r\n", "\n", StringComparison.Ordinal);

    private static string ContractsGoldenDirectory()
    {
        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            if (Directory.Exists(Path.Combine(directory.FullName, "contracts", "v1")))
            {
                return Path.Combine(directory.FullName, "contracts", "golden");
            }
            directory = directory.Parent;
        }
        throw new DirectoryNotFoundException("Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }
}
