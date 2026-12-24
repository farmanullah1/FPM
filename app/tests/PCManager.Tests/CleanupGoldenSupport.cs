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
/// Shared helpers for the V10-R2-02 cleanup golden-vector exporters and their source tests.
/// The fixture environment resolves roots to environment tokens so no personal path is stored.
/// </summary>
internal static class CleanupGoldenSupport
{
    internal static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    internal static string Normalize(string text) => text.Replace("\r\n", "\n", StringComparison.Ordinal);

    internal static string Serialize(JsonNode node) => Normalize(node.ToJsonString(JsonOptions)) + "\n";

    internal static void ExportOrCompare(string fileName, string generated)
    {
        string path = Path.Combine(ContractsGoldenDirectory(), "fpm-cleanup", fileName);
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

    internal static JsonArray StringArray(IEnumerable<string> values)
    {
        var array = new JsonArray();
        foreach (string value in values)
        {
            array.Add(value);
        }
        return array;
    }

    internal static JsonObject RuleJson(CleanupRule rule) => new()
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

    internal static CleanupCatalogEnvironment CatalogEnvironment(
        string[] directories,
        string[] files,
        bool debugAttached)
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
            if (!fileSet.Contains(entry))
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

    /// <summary>Normalises a path so the synthetic temp root token has no extra separator.</summary>
    internal static string Tokenize(string value) => value.Replace("{TEMP}\\", "{TEMP}", StringComparison.Ordinal);

    internal static string ContractsGoldenDirectory()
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
