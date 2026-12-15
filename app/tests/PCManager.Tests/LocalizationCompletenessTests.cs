// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.RegularExpressions;
using System.Xml.Linq;
using Xunit;

namespace PCManager.Tests;

[Collection("Localization")]
public sealed class LocalizationCompletenessTests
{
    private static readonly string[] UserFacingAttributes =
    {
        "Text", "Content", "Header", "ToolTip", "Title",
        "AutomationProperties.Name", "AutomationProperties.HelpText",
    };

    private static readonly HashSet<string> Glyphs = new(StringComparer.Ordinal)
    {
        "•", "·", "›", "←", "→", "×", "✓", "–", "—", "✕", "?",
    };

    [Fact]
    public void Every_static_user_facing_xaml_value_is_localized()
    {
        var literals = new List<string>();

        foreach (string file in XamlFiles())
        {
            string xaml = File.ReadAllText(file);

            foreach (string attribute in UserFacingAttributes)
            {
                string pattern = "\\b" + Regex.Escape(attribute) + "=\"([^\"]*)\"";
                foreach (Match match in Regex.Matches(xaml, pattern))
                {
                    string value = match.Groups[1].Value.Trim();

                    if (value.Length == 0 ||
                        value.StartsWith('{') ||
                        value.StartsWith("&#x", StringComparison.Ordinal) ||
                        Glyphs.Contains(value))
                    {
                        continue;
                    }

                    literals.Add($"{Path.GetFileName(file)}: {attribute}=\"{value}\"");
                }
            }

            string setterPattern =
                "<Setter\\s+Property=\"(?:Text|Content|ToolTip|Header|Title|AutomationProperties\\.Name)\"\\s+Value=\"([^\"{][^\"]*)\"";
            foreach (Match match in Regex.Matches(xaml, setterPattern))
            {
                literals.Add($"{Path.GetFileName(file)}: Setter Value=\"{match.Groups[1].Value}\"");
            }
        }

        Assert.True(
            literals.Count == 0,
            "User-facing XAML literals must use {loc:T Key}:\n" + string.Join("\n", literals));
    }

    [Fact]
    public void Every_loc_key_exists_in_the_neutral_resource_file()
    {
        Dictionary<string, string> neutral = ReadResources("Strings.resx");
        var used = new HashSet<string>(StringComparer.Ordinal);

        foreach (string file in XamlFiles())
        {
            string xaml = File.ReadAllText(file);
            foreach (Match match in Regex.Matches(
                xaml, @"\{loc:(?:T|Bind|Name)\s+([A-Za-z0-9_.]+)\}"))
            {
                used.Add(match.Groups[1].Value);
            }

            foreach (Match match in Regex.Matches(
                xaml, @"Path=\[([A-Za-z0-9_.]+)\]"))
            {
                used.Add(match.Groups[1].Value);
            }
        }

        Assert.NotEmpty(used);

        foreach (string key in used)
        {
            Assert.True(neutral.ContainsKey(key), $"Missing neutral resource key: {key}");
            Assert.False(string.IsNullOrWhiteSpace(neutral[key]), $"Empty neutral resource: {key}");
        }

        foreach (string key in neutral.Keys.Where(key => key.StartsWith("Ui_", StringComparison.Ordinal)))
        {
            Assert.Contains(key, used);
        }
    }

    [Fact]
    public void Urdu_resources_only_override_neutral_keys_and_are_not_empty()
    {
        Dictionary<string, string> neutral = ReadResources("Strings.resx");
        Dictionary<string, string> urdu = ReadResources("Strings.ur.resx");

        Assert.NotEmpty(urdu);

        foreach ((string key, string value) in urdu)
        {
            Assert.True(neutral.ContainsKey(key), $"Urdu key has no neutral fallback: {key}");
            Assert.False(string.IsNullOrWhiteSpace(value), $"Empty Urdu resource: {key}");
        }
    }

    private static IEnumerable<string> XamlFiles() =>
        Directory.EnumerateFiles(
                Path.Combine(RepoRoot(), "app", "src", "PCManager"),
                "*.xaml",
                SearchOption.AllDirectories)
            .Where(path => !path.Split(Path.DirectorySeparatorChar)
                .Any(part => part is "bin" or "obj"));

    private static Dictionary<string, string> ReadResources(string fileName)
    {
        string path = Path.Combine(
            RepoRoot(), "app", "src", "PCManager", "Properties", fileName);
        XDocument document = XDocument.Load(path);
        var values = new Dictionary<string, string>(StringComparer.Ordinal);

        foreach (XElement data in document.Root!.Elements("data"))
        {
            string name = data.Attribute("name")?.Value
                ?? throw new InvalidDataException($"Resource without a name in {fileName}.");
            Assert.True(values.TryAdd(name, data.Element("value")?.Value ?? string.Empty),
                $"Duplicate resource key {name} in {fileName}.");
        }

        return values;
    }

    private static string RepoRoot()
    {
        DirectoryInfo? directory = new(AppContext.BaseDirectory);

        while (directory is not null &&
               !File.Exists(Path.Combine(directory.FullName, "app", "PCManager.sln")))
        {
            directory = directory.Parent;
        }

        return directory?.FullName
            ?? throw new DirectoryNotFoundException("Could not locate the repository root.");
    }
}
