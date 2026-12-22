// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core.Persistence;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R1-03: emits the schema-version golden vectors from the C# oracle
/// (<see cref="SchemaMigrations.ReadVersion"/>) and fails when
/// <c>contracts/golden/fpm-settings/schema-version.json</c> differs.
/// </summary>
public sealed class SettingsGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void SchemaVersion_vectors_match_committed_golden_file()
    {
        string generated = BuildSchemaVersionVectors();
        string path = Path.Combine(ContractsGoldenDirectory(), "fpm-settings", "schema-version.json");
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

    private static string BuildSchemaVersionVectors()
    {
        (string Name, string Json)[] cases =
        [
            ("empty-object-is-legacy", "{}"),
            ("lowercase-version-one", "{\"schemaVersion\":1}"),
            ("future-version-99", "{\"schemaVersion\":99}"),
            ("pascalcase-version-two", "{\"SchemaVersion\":2}"),
            ("empty-string-is-legacy", ""),
            ("invalid-json-is-unreadable", "not json"),
            ("array-root-is-unreadable", "[1,2]"),
            ("string-version-is-unreadable", "{\"schemaVersion\":\"1\"}"),
            ("float-version-is-unreadable", "{\"schemaVersion\":1.5}"),
        ];

        var vectors = new JsonArray();
        foreach ((string name, string json) in cases)
        {
            vectors.Add(new JsonObject
            {
                ["schema"] = SchemaVersion,
                ["name"] = name,
                ["input"] = new JsonObject { ["json"] = json },
                ["expected"] = new JsonObject { ["version"] = SchemaMigrations.ReadVersion(json) },
                ["source"] = "SchemaMigrationTests.The_version_is_read_or_reported_as_unreadable",
            });
        }

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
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
