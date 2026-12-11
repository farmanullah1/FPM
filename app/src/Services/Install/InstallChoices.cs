// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Install;

/// <summary>
/// The Start-menu tasks chosen in the installer, applied once by the first launch for the
/// signed-in user (v8.2 §17.4). An elevated all-users setup must not write HKCU itself: it may be
/// a different account, so the setup only records the choices next to the executable and this
/// service writes the real per-user state.
/// </summary>
public sealed record InstallChoices(bool StartWithWindows, bool ShowToolbar)
{
    /// <summary>Written by <c>installer.iss</c> into the application folder.</summary>
    public const string FileName = "install-choices.json";

    private const string AppliedFileName = "install-choices.applied";

    /// <summary>
    /// Reads the choices file. Returns null when it is absent, unreadable or malformed, so a corrupt
    /// file can never stop the application from starting.
    /// </summary>
    public static InstallChoices? Read(string path)
    {
        try
        {
            if (!File.Exists(path))
            {
                return null;
            }

            using JsonDocument document = JsonDocument.Parse(File.ReadAllText(path));
            JsonElement root = document.RootElement;
            if (root.ValueKind != JsonValueKind.Object)
            {
                return null;
            }

            return new InstallChoices(
                ReadFlag(root, "startup"),
                ReadFlag(root, "toolbar"));
        }
        catch (Exception exception) when (exception is IOException or UnauthorizedAccessException
            or JsonException or ArgumentException or NotSupportedException)
        {
            return null;
        }
    }

    /// <summary>
    /// Applies the installer's choices once and records that they were applied, so a later start does
    /// not re-enable something the user turned off. Returns the applied choices, or null when there
    /// was nothing (new) to apply.
    /// </summary>
    public static InstallChoices? ApplyOnce(
        string applicationDirectory,
        ISettingsService settings,
        IAppStartupService startup)
    {
        string appliedPath = Path.Combine(applicationDirectory, AppliedFileName);
        if (File.Exists(appliedPath))
        {
            return null;
        }

        InstallChoices? choices = Read(Path.Combine(applicationDirectory, FileName));
        if (choices is null)
        {
            return null;
        }

        if (choices.StartWithWindows)
        {
            OperationResult result = startup.SetEnabled(true, choices.ShowToolbar);
            if (result.Success)
            {
                settings.Current.StartWithWindows = true;
            }
        }

        if (choices.ShowToolbar)
        {
            settings.Current.ShowFloatingToolbar = true;
        }

        settings.Save();

        try
        {
            File.WriteAllText(appliedPath, choices.ToString());
        }
        catch (Exception exception) when (exception is IOException or UnauthorizedAccessException)
        {
            // A read-only install folder only means the choices are applied again next start.
        }

        return choices;
    }

    private static bool ReadFlag(JsonElement root, string name)
        => root.TryGetProperty(name, out JsonElement value)
            && value.ValueKind == JsonValueKind.True;
}
