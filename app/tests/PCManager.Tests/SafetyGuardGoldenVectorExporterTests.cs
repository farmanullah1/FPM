// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Services.Abstractions;
using PCManager.Services.Cleanup;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-01: emits the SafetyGuard golden vectors from the C# oracle and fails when
/// <c>contracts/golden/fpm-cleanup/safety-guard.json</c> differs. Paths use environment tokens
/// (<c>{LOCAL_APPDATA}</c>, <c>{WINDOWS}</c>, ...) so no personal machine path enters the
/// committed vectors; the exporter and the Rust replay resolve the same tokens.
/// </summary>
public sealed class SafetyGuardGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void SafetyGuard_vectors_match_committed_golden_file()
    {
        string generated = BuildVectors();
        string path = Path.Combine(ContractsGoldenDirectory(), "fpm-cleanup", "safety-guard.json");
        if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
        {
            Directory.CreateDirectory(Path.GetDirectoryName(path)!);
            File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            Assert.True(File.Exists(path));
            return;
        }

        Assert.True(File.Exists(path), $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
        Assert.Equal(generated, Normalize(File.ReadAllText(path)));
    }

    private static string BuildVectors()
    {
        const string npmCache = @"{LOCAL_APPDATA}\npm-cache";

        var vectors = new JsonArray
        {
            Vector(
                "allows-a-path-inside-the-rule-root",
                "evaluate",
                @"{LOCAL_APPDATA}\npm-cache\_cacache\content-v2\sha512\abcd",
                [npmCache],
                [],
                nameof(SafetyGuardTests.Allows_a_path_inside_the_rule_root)),
            Vector(
                "refuses-a-path-outside-the-rule-root",
                "evaluate",
                @"{WINDOWS}\System32\kernel32.dll",
                [npmCache],
                [],
                nameof(SafetyGuardTests.Refuses_a_path_outside_the_rule_root)),
            Vector(
                "refuses-traversal-that-resolves-outside-the-root",
                "evaluate",
                @"{LOCAL_APPDATA}\npm-cache\..\..\..\Windows\System32\kernel32.dll",
                [npmCache],
                [],
                nameof(SafetyGuardTests.Refuses_traversal_that_resolves_outside_the_root)),
            Vector(
                "refuses-a-drive-root",
                "evaluateRoot",
                "{SYSTEM_DRIVE}",
                ["{SYSTEM_DRIVE}"],
                [],
                nameof(SafetyGuardTests.Refuses_a_drive_root)),
            Vector(
                "refuses-the-windows-folder",
                "evaluateRoot",
                "{WINDOWS}",
                ["{WINDOWS}"],
                [],
                nameof(SafetyGuardTests.Refuses_the_windows_folder_but_allows_named_temp_subtree)),
            Vector(
                "allows-named-windows-temp-subtree",
                "evaluateRoot",
                @"{WINDOWS}\Temp",
                [@"{WINDOWS}\Temp"],
                [],
                nameof(SafetyGuardTests.Refuses_the_windows_folder_but_allows_named_temp_subtree)),
            Vector(
                "refuses-credential-like-file",
                "evaluate",
                @"{LOCAL_APPDATA}\npm-cache\auth-token.json",
                [npmCache],
                [],
                nameof(SafetyGuardTests.Refuses_files_that_look_like_credentials_or_databases)),
            Vector(
                "refuses-database-like-file",
                "evaluate",
                @"{LOCAL_APPDATA}\npm-cache\state.sqlite",
                [npmCache],
                [],
                nameof(SafetyGuardTests.Refuses_files_that_look_like_credentials_or_databases)),
            Vector(
                "whitelist-wins-even-inside-an-allowed-root",
                "evaluate",
                @"{LOCAL_APPDATA}\npm-cache\item",
                [npmCache],
                [npmCache],
                nameof(SafetyGuardTests.Whitelist_wins_even_inside_an_allowed_root)),
            Vector(
                "refuses-microsoft-state",
                "evaluate",
                @"{LOCAL_APPDATA}\Microsoft\Windows\INetCache\x",
                [@"{LOCAL_APPDATA}\Microsoft\Windows\INetCache"],
                [],
                nameof(SafetyGuardTests.Refuses_microsoft_state_but_allows_the_named_edge_cache_tree)),
            Vector(
                "allows-named-edge-cache-tree",
                "evaluate",
                @"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Default\Cache\x",
                [@"{LOCAL_APPDATA}\Microsoft\Edge\User Data\Default\Cache"],
                [],
                nameof(SafetyGuardTests.Refuses_microsoft_state_but_allows_the_named_edge_cache_tree)),
            Vector(
                "refuses-rule-root-as-deletion-target",
                "evaluate",
                npmCache,
                [npmCache],
                [],
                nameof(SafetyGuardTests.Refuses_a_rule_root_as_a_deletion_target_but_accepts_it_for_enumeration)),
            Vector(
                "accepts-rule-root-for-enumeration",
                "evaluateRoot",
                npmCache,
                [npmCache],
                [],
                nameof(SafetyGuardTests.Refuses_a_rule_root_as_a_deletion_target_but_accepts_it_for_enumeration)),
            Vector(
                "refuses-fpm-own-data-folder",
                "evaluate",
                @"{LOCAL_APPDATA}\FPM\quarantine\item.bin",
                [@"{LOCAL_APPDATA}\FPM"],
                [],
                nameof(SafetyGuardTests.Refuses_the_apps_own_data_and_legacy_folders)),
            Vector(
                "refuses-legacy-fpm-data-folder",
                "evaluate",
                @"{LOCAL_APPDATA}\FarmanullahPCManager\cleanup_history.json",
                [@"{LOCAL_APPDATA}\FarmanullahPCManager"],
                [],
                nameof(SafetyGuardTests.Refuses_the_apps_own_data_and_legacy_folders)),
        };

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject Vector(
        string name,
        string operation,
        string pathTemplate,
        string[] allowedRootTemplates,
        string[] whitelistTemplates,
        string sourceMethod)
    {
        string[] roots = allowedRootTemplates.Select(Resolve).ToArray();
        var whitelist = new TestWhitelist(whitelistTemplates.Select(Resolve));
        var guard = new SafetyGuard(whitelist);
        string path = Resolve(pathTemplate);
        SafetyVerdict verdict = operation switch
        {
            "evaluate" => guard.Evaluate(path, roots),
            "evaluateRoot" => guard.EvaluateRoot(path, roots),
            _ => throw new InvalidOperationException($"Unknown operation {operation}."),
        };

        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = name,
            ["input"] = new JsonObject
            {
                ["operation"] = operation,
                ["path"] = pathTemplate,
                ["allowedRoots"] = StringArray(allowedRootTemplates),
                ["whitelist"] = StringArray(whitelistTemplates),
            },
            ["expected"] = new JsonObject
            {
                ["allowed"] = verdict.Allowed,
                ["reason"] = verdict.Reason,
            },
            ["source"] = $"{nameof(SafetyGuardTests)}.{sourceMethod}",
        };
    }

    private static JsonArray StringArray(IEnumerable<string> values)
    {
        var array = new JsonArray();
        foreach (string value in values)
        {
            array.Add(value);
        }
        return array;
    }

    private static string Resolve(string template)
    {
        foreach ((string token, string value) in EnvironmentTokens())
        {
            template = template.Replace(token, value, StringComparison.Ordinal);
        }
        return template;
    }

    private static IEnumerable<(string Token, string Value)> EnvironmentTokens()
    {
        string windows = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
        yield return ("{USER_PROFILE}", Environment.GetFolderPath(Environment.SpecialFolder.UserProfile));
        yield return ("{LOCAL_APPDATA}", Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData));
        yield return ("{ROAMING_APPDATA}", Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData));
        yield return ("{PROGRAM_DATA}", Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData));
        yield return ("{WINDOWS}", windows);
        yield return ("{PROGRAM_FILES}", Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles));
        yield return ("{PROGRAM_FILES_X86}", Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86));
        yield return ("{SYSTEM_DRIVE}", Path.GetPathRoot(windows) ?? @"C:\");
    }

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

    private sealed class TestWhitelist : IWhitelistService
    {
        public TestWhitelist(IEnumerable<string> entries)
        {
            Entries = entries.ToList();
        }

        public List<string> Entries { get; }

        public string FilePath => "test-whitelist.json";

        public IReadOnlyList<string> GetEntries() => Entries;

        public bool IsWhitelisted(string path) => Entries.Any(entry => path.StartsWith(
            Path.TrimEndingDirectorySeparator(entry) + Path.DirectorySeparatorChar,
            StringComparison.OrdinalIgnoreCase));

        public void Reload()
        {
        }

        public void Add(string path) => Entries.Add(path);

        public bool Remove(string path) => Entries.Remove(path);
    }
}
