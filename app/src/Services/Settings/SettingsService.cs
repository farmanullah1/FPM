// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Core.Persistence;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Settings;

/// <summary>
/// JSON settings store at %LOCALAPPDATA%\FarmanullahPCManager\settings.json.
/// The folder is created on first use; corrupt or missing files fall back to defaults
/// instead of failing start-up. Nothing is ever written under a Microsoft folder.
/// </summary>
public sealed class SettingsService : ISettingsService
{
    private static readonly JsonSerializerOptions SerializerOptions = new() { WriteIndented = true };

    private readonly string _path;

    public SettingsService()
    {
        Directory.CreateDirectory(AppInfo.DataFolder);
        _path = AppInfo.SettingsFile;
        IsFirstRun = !File.Exists(_path);
        Current = Load();

        // Existing profiles are not interrupted by a newly introduced onboarding screen.
        if (IsFirstRun)
        {
            Current.OnboardingCompleted = false;
        }
    }

    public AppSettings Current { get; private set; }

    public bool IsFirstRun { get; }

    /// <summary>
    /// Set when the file could not be used as written — a newer schema, or a failed upgrade. The
    /// Settings page shows it instead of pretending the values are the user's own (V9-74).
    /// </summary>
    public string? LoadNotice { get; private set; }

    public void Save()
    {
        try
        {
            Directory.CreateDirectory(AppInfo.DataFolder);
            File.WriteAllText(_path, JsonSerializer.Serialize(Current, SerializerOptions));
        }
        catch (Exception)
        {
            // A read-only profile must not crash the app.
        }
    }

    private AppSettings Load()
    {
        try
        {
            if (!File.Exists(_path))
            {
                return new AppSettings();
            }

            string json = File.ReadAllText(_path);
            int version = SchemaMigrations.ReadVersion(json);

            if (version > SchemaMigrations.CurrentVersion)
            {
                LoadNotice =
                    $"settings.json was written by a newer FPM (schema {version}). Defaults are in use and the file was left untouched.";
                return new AppSettings();
            }

            AppSettings settings = JsonSerializer.Deserialize<AppSettings>(json) ?? new AppSettings();
            settings.SchemaVersion = SchemaMigrations.CurrentVersion;

            if (version < SchemaMigrations.CurrentVersion)
            {
                // 1.0 → 1 changed no property, so the upgrade only stamps the version. If it cannot
                // be written (read-only profile) the values that were read are still used.
                bool upgraded = SchemaMigrations.TryUpgrade(
                    _path,
                    version,
                    path => File.WriteAllText(path, JsonSerializer.Serialize(settings, SerializerOptions)),
                    out _);

                if (!upgraded)
                {
                    LoadNotice =
                        "settings.json could not be upgraded to the current schema; the values were read as they are.";
                }
            }

            return settings;
        }
        catch (Exception)
        {
            LoadNotice = "settings.json could not be read; defaults are in use and the file was left untouched.";
        }

        return new AppSettings();
    }
}
