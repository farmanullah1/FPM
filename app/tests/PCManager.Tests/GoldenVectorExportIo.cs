// SPDX-License-Identifier: GPL-3.0-or-later
using System.Globalization;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Shared JSON golden-vector export/compare helpers for the Files page exporter
/// (card V10-R3-04). Keeps each exporter test file under the 400-line limit.
/// </summary>
internal static class GoldenVectorExportIo
{
    internal static string ArrayJson(JsonObject vector)
    {
        var vectors = new JsonArray { vector };
        return Normalize(vectors.ToJsonString(new JsonSerializerOptions { WriteIndented = true })) + "\n";
    }

    internal static void ExportOrCompare(string fileName, string generated, string component = "fpm-system")
    {
        string directory = GoldenDirectory(component);
        string path = Path.Combine(directory, fileName);
        if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
        {
            Directory.CreateDirectory(directory);
            File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            Assert.True(File.Exists(path));
            return;
        }
        Assert.True(File.Exists(path), $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
        Assert.Equal(generated, Normalize(File.ReadAllText(path)));
    }

    private static string Normalize(string text) => text.Replace("\r\n", "\n", StringComparison.Ordinal);

    private static string GoldenDirectory(string component)
    {
        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            if (Directory.Exists(Path.Combine(directory.FullName, "contracts", "v1")))
            {
                return Path.Combine(directory.FullName, "contracts", "golden", component);
            }
            directory = directory.Parent;
        }
        throw new DirectoryNotFoundException("Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }
}
