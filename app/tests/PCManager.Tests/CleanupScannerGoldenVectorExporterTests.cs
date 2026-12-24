// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Services.Cleanup;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R2-02: emits golden vectors for the read-only cleanup scanner measurement
/// (<see cref="CleanupScanner.Measure"/>) and fails when
/// <c>contracts/golden/fpm-cleanup/scanner-measure.json</c> differs. Vectors describe synthetic
/// files by size and age in minutes relative to "now", so both the C# oracle and the Rust
/// replay create the same tree in a temp folder without machine paths or wall-clock drift.
/// </summary>
public sealed class CleanupScannerGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void CleanupScanner_vectors_match_committed_golden_file()
    {
        string generated = BuildVectors();
        string path = Path.Combine(ContractsGoldenDirectory(), "fpm-cleanup", "scanner-measure.json");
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
        var vectors = new JsonArray
        {
            Vector(
                "minimum-age-and-recursion",
                files:
                [
                    ("old.bin", 100, 120),
                    ("fresh.bin", 50, 5),
                    ("sub/older.log", 300, 200)
                ],
                minimumAgeMinutes: 60,
                extensions: [],
                source: "CleanupScannerTests.Minimum_age_and_recursion"),
            Vector(
                "extension-filter-keeps-only-matching-old-files",
                files:
                [
                    ("a.part", 10, 100),
                    ("b.exe", 20, 100),
                    ("c.part", 40, 10),
                    ("sub/d.mdm", 7, 200)
                ],
                minimumAgeMinutes: 30,
                extensions: [".part", ".mdm"],
                source: "CleanupScannerTests.Extension_filter_keeps_only_matching_old_files"),
            Vector(
                "empty-root-measures-nothing",
                files: [],
                minimumAgeMinutes: 0,
                extensions: [],
                source: "CleanupScannerTests.Empty_root_measures_nothing")
        };

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject Vector(
        string name,
        (string Path, int Bytes, int AgeMinutes)[] files,
        int minimumAgeMinutes,
        string[] extensions,
        string source)
    {
        string root = Path.Combine(Path.GetTempPath(), "fpm-golden-measure-" + Guid.NewGuid().ToString("N"));
        try
        {
            Directory.CreateDirectory(root);
            var fileJson = new JsonArray();
            DateTime now = DateTime.UtcNow;
            foreach ((string relative, int bytes, int ageMinutes) in files)
            {
                string full = Path.Combine(root, relative.Replace('/', Path.DirectorySeparatorChar));
                Directory.CreateDirectory(Path.GetDirectoryName(full)!);
                File.WriteAllBytes(full, new byte[bytes]);
                File.SetLastWriteTimeUtc(full, now.AddMinutes(-ageMinutes));
                fileJson.Add(new JsonObject
                {
                    ["path"] = relative,
                    ["bytes"] = bytes,
                    ["ageMinutes"] = ageMinutes
                });
            }

            CleanupScanner.Measurement measurement = CleanupScanner.Measure(
                [root],
                TimeSpan.FromMinutes(minimumAgeMinutes),
                extensions,
                CancellationToken.None);

            return new JsonObject
            {
                ["schema"] = SchemaVersion,
                ["name"] = name,
                ["input"] = new JsonObject
                {
                    ["files"] = fileJson,
                    ["minimumAgeMinutes"] = minimumAgeMinutes,
                    ["extensions"] = StringArray(extensions)
                },
                ["expected"] = new JsonObject
                {
                    ["bytes"] = measurement.Bytes,
                    ["fileCount"] = measurement.FileCount,
                    ["folderCount"] = measurement.FolderCount,
                    ["hasOldest"] = measurement.Oldest is not null,
                    ["hasNewest"] = measurement.Newest is not null
                },
                ["source"] = $"{nameof(CleanupScannerGoldenVectorExporterTests)}.{source}"
            };
        }
        finally
        {
            try { Directory.Delete(root, recursive: true); } catch { }
        }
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
