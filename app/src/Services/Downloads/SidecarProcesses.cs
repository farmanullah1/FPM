// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using System.Diagnostics;

namespace PCManager.Services.Downloads;

/// <summary>How a request to have the engine running ended.</summary>
public enum SidecarStatus
{
    /// <summary>Started, or already running, with a passed handshake.</summary>
    Running,

    /// <summary>No usable engine: the binary is missing, it did not publish its file, or it died.</summary>
    Unavailable,

    /// <summary>Both sides are installed but built against different protocol numbers.</summary>
    ProtocolMismatch,

    /// <summary>It started but could not be talked to, or it stopped too many times in a row.</summary>
    Failed,
}

/// <summary>The supervisor's answer: a status, the sentence the page shows, and the discovery entry.</summary>
public sealed record SidecarOutcome(SidecarStatus Status, string Message, DownloadsDiscovery? Discovery = null)
{
    /// <summary>True only when the engine is running and the handshake passed.</summary>
    public bool Running => Status == SidecarStatus.Running;

    /// <summary>Turns a failed handshake into the sentence the page shows.</summary>
    public static SidecarOutcome FromHandshake(SidecarHandshakeResult handshake, DownloadsDiscovery discovery)
    {
        SidecarStatus status = handshake.State switch
        {
            SidecarHandshakeState.ProtocolMismatch => SidecarStatus.ProtocolMismatch,
            SidecarHandshakeState.NotRunning => SidecarStatus.Unavailable,
            _ => SidecarStatus.Failed,
        };

        return new SidecarOutcome(status, handshake.Message, discovery);
    }
}

/// <summary>The sidecar process as the supervisor sees it; a seam so restart rules are testable.</summary>
public interface ISidecarProcess : IDisposable
{
    /// <summary>The Windows process id of the sidecar.</summary>
    int Id { get; }

    /// <summary>True once the engine has stopped, whether it asked to or crashed.</summary>
    bool HasExited { get; }

    /// <summary>The code the process ended with; only meaningful once <see cref="HasExited"/>.</summary>
    int ExitCode { get; }

    /// <summary>Waits for it to stop; <c>false</c> when the timeout passed first.</summary>
    bool WaitForExit(TimeSpan timeout);

    /// <summary>Ends the process; used only after a graceful stop has already failed.</summary>
    void Kill();
}

/// <summary>Starts <c>fpm-downloads.exe</c>. The one implementation is <see cref="WindowsSidecarLauncher"/>.</summary>
public interface ISidecarProcessLauncher
{
    /// <summary>Starts the sidecar executable and returns the handle that watches it.</summary>
    ISidecarProcess Start(string executablePath, string workingDirectory);
}

/// <summary>Starts the sidecar without a console window and without a shell.</summary>
public sealed class WindowsSidecarLauncher : ISidecarProcessLauncher
{
    /// <inheritdoc />
    public ISidecarProcess Start(string executablePath, string workingDirectory)
    {
        var startInfo = new ProcessStartInfo
        {
            FileName = executablePath,
            WorkingDirectory = workingDirectory,
            UseShellExecute = false,
            CreateNoWindow = true,
        };

        Process? process = Process.Start(startInfo);

        return process is null
            ? throw new InvalidOperationException("Windows did not start the download engine.")
            : new WindowsSidecarProcess(process);
    }

    private sealed class WindowsSidecarProcess(Process process) : ISidecarProcess
    {
        public int Id => process.Id;

        public bool HasExited => process.HasExited;

        public int ExitCode => process.ExitCode;

        public bool WaitForExit(TimeSpan timeout) => process.WaitForExit(timeout);

        public void Kill()
        {
            if (!process.HasExited)
            {
                process.Kill(entireProcessTree: true);
            }
        }

        public void Dispose() => process.Dispose();
    }
}
