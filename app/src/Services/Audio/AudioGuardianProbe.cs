// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using System.Diagnostics;

namespace PCManager.Services.Audio;

/// <summary>Read-only coexistence probe for the owner's separate Audio Guardian app.</summary>
public interface IAudioGuardianProbe
{
    bool IsRunning();
}

/// <summary>
/// Detects <c>audio-guardian.exe</c> (or a process named Audio Guardian) by process name only.
/// Never kills, changes or shares files with it; an unreadable process list means "not detected".
/// </summary>
public sealed class AudioGuardianProbe : IAudioGuardianProbe
{
    public bool IsRunning()
    {
        try
        {
            Process[] processes = Process.GetProcesses();
            try
            {
                foreach (Process process in processes)
                {
                    if (IsGuardianName(process.ProcessName))
                    {
                        return true;
                    }
                }
            }
            finally
            {
                foreach (Process process in processes)
                {
                    process.Dispose();
                }
            }
        }
        catch (Exception ex) when (ex is InvalidOperationException or Win32Exception)
        {
            return false;
        }

        return false;
    }

    /// <summary>Matches Process.ProcessName values such as "Audio Guardian" or "audio-guardian".</summary>
    public static bool IsGuardianName(string? processName)
    {
        if (string.IsNullOrWhiteSpace(processName))
        {
            return false;
        }

        string trimmed = processName.EndsWith(".exe", StringComparison.OrdinalIgnoreCase)
            ? processName[..^4]
            : processName;
        Span<char> normalized = stackalloc char[trimmed.Length];
        int length = 0;
        foreach (char character in trimmed)
        {
            if (character is ' ' or '-' or '_' or '.')
            {
                continue;
            }

            normalized[length++] = char.ToLowerInvariant(character);
        }

        return normalized[..length].SequenceEqual("audioguardian");
    }
}
