// SPDX-License-Identifier: GPL-3.0-or-later
using System.Reflection;
using PCManager.Core;
using PCManager.Core.Rules;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Rules;

/// <summary>
/// The shipped rules plus the user's overrides, as one document (card V9-05). The shipped file is
/// embedded, so a missing or edited copy on disk cannot change what FPM evaluates; the overrides
/// live in <c>%LOCALAPPDATA%\FPM\rules\overrides.json</c> and are re-applied on every save.
/// </summary>
public sealed class RuleCatalogService : IRuleCatalogService
{
    public const string ResourceName = "PCManager.Core.Assets.rules.starter.rules.json";

    private readonly IAppLogger _logger;

    public RuleCatalogService(IAppLogger logger, string? overridesPath = null)
    {
        _logger = logger;
        OverridesPath = overridesPath ?? RuleOverridesFile.PathFor(AppInfo.DataFolder);
        Reload();
    }

    public RuleDocument Document { get; private set; } = new(1, Array.Empty<Rule>());

    /// <summary>What the shipped file says, before any override — the Rules page's reset baseline.</summary>
    public RuleDocument Shipped { get; private set; } = new(1, Array.Empty<Rule>());

    public IReadOnlyList<string> Warnings { get; private set; } = Array.Empty<string>();

    public string OverridesPath { get; }

    public void Reload()
    {
        try
        {
            string shipped = ReadShipped();
            RuleDocument parsed = RuleFileLoader.Parse(shipped);
            Shipped = parsed;
            string? overrides = File.Exists(OverridesPath)
                ? File.ReadAllText(OverridesPath)
                : null;

            Document = RuleOverrides.Apply(parsed, overrides, out IReadOnlyList<string> warnings);
            Warnings = warnings;
        }
        catch (Exception ex)
        {
            _logger.Error("The shipped rule file could not be read; no rules are active.", ex);
            Document = new RuleDocument(1, Array.Empty<Rule>());
            Warnings = new[] { "The shipped rule file could not be read, so no rules are active." };
        }
    }

    public bool SaveOverrides(IEnumerable<RuleOverrideEntry> entries, out string? error)
    {
        try
        {
            string? directory = Path.GetDirectoryName(OverridesPath);

            if (!string.IsNullOrWhiteSpace(directory))
            {
                Directory.CreateDirectory(directory);
            }

            File.WriteAllText(OverridesPath, RuleOverridesFile.Save(entries));
            Reload();
            error = null;
            return true;
        }
        catch (Exception ex)
        {
            _logger.Error("The rule overrides could not be saved.", ex);
            error = ex.Message;
            return false;
        }
    }

    public void ResetOverrides()
    {
        try
        {
            if (File.Exists(OverridesPath))
            {
                File.Delete(OverridesPath);
            }
        }
        catch (Exception ex)
        {
            _logger.Error("The rule overrides could not be removed.", ex);
        }

        Reload();
    }

    private static string ReadShipped()
    {
        Assembly assembly = typeof(RuleFileLoader).Assembly;
        using Stream? stream = assembly.GetManifestResourceStream(ResourceName)
            ?? throw new InvalidOperationException($"The embedded rule file {ResourceName} is missing.");
        using var reader = new StreamReader(stream);
        return reader.ReadToEnd();
    }
}
