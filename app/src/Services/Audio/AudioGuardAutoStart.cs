// SPDX-License-Identifier: GPL-3.0-or-later
using Microsoft.Win32;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Audio;

/// <summary>Raw HKCU Run value access behind an interface, so tests never touch the real registry.</summary>
public interface IRunValueStore
{
    string? Get(string name);

    bool Set(string name, string value);

    bool Delete(string name);
}

/// <summary>Production store for the signed-in user's <c>Run</c> key.</summary>
public sealed class RegistryRunValueStore : IRunValueStore
{
    public string? Get(string name)
    {
        try
        {
            using RegistryKey? key = Registry.CurrentUser.OpenSubKey(AppInfo.RunKeyPath, writable: false);
            return key?.GetValue(name) as string;
        }
        catch (Exception)
        {
            return null;
        }
    }

    public bool Set(string name, string value)
    {
        try
        {
            using RegistryKey key = Registry.CurrentUser.CreateSubKey(AppInfo.RunKeyPath, writable: true);
            key.SetValue(name, value, RegistryValueKind.String);
            return true;
        }
        catch (Exception)
        {
            return false;
        }
    }

    public bool Delete(string name)
    {
        try
        {
            using RegistryKey? key = Registry.CurrentUser.OpenSubKey(AppInfo.RunKeyPath, writable: true);
            key?.DeleteValue(name, throwOnMissingValue: false);
            return true;
        }
        catch (Exception)
        {
            return false;
        }
    }
}

/// <summary>
/// Opt-in sign-in entry for Audio Guard (card V9-12): <c>HKCU\...\Run</c> value
/// <c>FPM-AudioGuard</c> running <c>FPM.exe --background</c>. Written only when the user ticks the
/// option, removed when unticked or when the feature is turned off.
/// </summary>
public interface IAudioGuardAutoStart
{
    bool IsRegistered();

    OperationResult Sync(bool enabled);
}

public sealed class AudioGuardAutoStart : IAudioGuardAutoStart
{
    public const string RunValueName = "FPM-AudioGuard";

    private readonly IRunValueStore _store;
    private readonly IPortableModeService _portable;
    private readonly Func<string?> _executablePath;

    public AudioGuardAutoStart(
        IRunValueStore store,
        IPortableModeService portable,
        Func<string?>? executablePath = null)
    {
        _store = store ?? throw new ArgumentNullException(nameof(store));
        _portable = portable ?? throw new ArgumentNullException(nameof(portable));
        _executablePath = executablePath ?? (() => Environment.ProcessPath);
    }

    public bool IsRegistered() => !string.IsNullOrWhiteSpace(_store.Get(RunValueName));

    public OperationResult Sync(bool enabled)
    {
        if (!enabled)
        {
            return _store.Delete(RunValueName)
                ? OperationResult.Ok("Audio Guard will not start at sign-in.")
                : OperationResult.Fail("The Audio Guard sign-in entry could not be removed.");
        }

        if (!_portable.AllowsStartupRegistration)
        {
            return OperationResult.Fail(_portable.StartupBlockedReason);
        }

        string? executable = _executablePath();

        if (string.IsNullOrWhiteSpace(executable))
        {
            return OperationResult.Fail("The executable path could not be resolved.");
        }

        string command = $"\"{executable}\" --background";
        return _store.Set(RunValueName, command)
            ? OperationResult.Ok("Audio Guard will start in the background at sign-in.")
            : OperationResult.Fail("The Audio Guard sign-in entry could not be written.");
    }
}
