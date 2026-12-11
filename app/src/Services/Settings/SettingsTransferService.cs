// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Settings;

public interface ISettingsTransferService
{
    /// <summary>Serializes the current portable settings without secrets or machine paths.</summary>
    string Export();

    /// <summary>Writes the current portable settings to a user-selected JSON file.</summary>
    void ExportToFile(string path);

    /// <summary>Validates and applies a settings JSON document, saving only on success.</summary>
    SettingsImportResult Import(string json);

    /// <summary>Reads, validates and applies a settings JSON file, saving only on success.</summary>
    SettingsImportResult ImportFromFile(string path);
}

public sealed record SettingsImportResult(bool Success, string Message);

/// <summary>
/// Owns the settings file boundary. Parsing and range validation happen before any field is
/// mutated, so a malformed or future-version file cannot partially change the app settings.
/// </summary>
public sealed class SettingsTransferService(
    ISettingsService settings,
    IAppLogger logger) : ISettingsTransferService
{
    public string Export() =>
        SettingsExportDocument.FromSettings(settings.Current).Serialize();

    public void ExportToFile(string path)
    {
        File.WriteAllText(path, Export());
        logger.Info("Portable settings exported.");
    }

    public SettingsImportResult Import(string json)
    {
        if (!SettingsExportDocument.TryParse(
                json,
                out SettingsExportDocument? document,
                out string error))
        {
            logger.Info("Settings import refused: " + error);
            return new SettingsImportResult(false, "Settings import refused: " + error);
        }

        document!.ApplyTo(settings.Current);
        settings.Save();
        logger.Info("Portable settings imported.");
        return new SettingsImportResult(
            true,
            "Settings imported. Theme, Smart Boost, quarantine, motion and desktop-follow preferences were applied.");
    }

    public SettingsImportResult ImportFromFile(string path)
    {
        try
        {
            return Import(File.ReadAllText(path));
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            logger.Error("Settings import file could not be read.", ex);
            return new SettingsImportResult(
                false,
                "Settings import failed: " + ex.Message);
        }
    }
}
