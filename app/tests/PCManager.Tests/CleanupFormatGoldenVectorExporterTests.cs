// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using PCManager.Core.Formatting;
using Xunit;

namespace PCManager.Tests;

/// <summary>Card V10-R2-02: byte formatter golden vectors from the C# oracle.</summary>
public sealed class CleanupFormatGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;

    [Fact]
    public void ByteFormatter_vectors_match_committed_golden_file()
    {
        long[] values =
        [
            0, 1, 512, 1023, 1024, 1536, 10_240, 10_485, 1_048_576, 1_500_000,
            1_073_741_824, 1_099_511_627_776, 1_125_899_906_842_624,
            -1, -1023, -1024, -1536, -1_048_576, -1_500_000
        ];
        var vector = new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "format-and-delta-values",
            ["input"] = new JsonObject
            {
                ["values"] = new JsonArray(values.Select(value => (JsonNode)value).ToArray())
            },
            ["expected"] = new JsonObject
            {
                ["format"] = CleanupGoldenSupport.StringArray(values.Select(ByteFormatter.Format)),
                ["delta"] = CleanupGoldenSupport.StringArray(values.Select(ByteFormatter.FormatDelta))
            },
            ["source"] = "CleanupByteFormatterTests.Format_uses_binary_units_and_delta_signs"
        };
        CleanupGoldenSupport.ExportOrCompare(
            "byte-formatter.json",
            CleanupGoldenSupport.Serialize(new JsonArray(vector)));
    }
}
