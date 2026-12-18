// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Raw Core Audio implementation of <see cref="ISessionController"/> using
/// <c>IAudioSessionManager2</c>, <c>IAudioSessionControl2</c> and <c>ISimpleAudioVolume</c>.
/// No COM object is created until a call while started; <see cref="Stop"/> ends all access.
/// </summary>
public sealed class ComAudioSessionController : ISessionController
{
    private volatile bool _started;

    public IReadOnlyList<AudioSession> EnumerateSessions()
    {
        if (!_started)
        {
            return Array.Empty<AudioSession>();
        }

        HashSet<uint> captureProcesses = GetActiveCaptureProcessIds();
        return WithDefaultEndpoint<IReadOnlyList<AudioSession>>(
            ComAudioConstants.FlowRender,
            (manager, endpointId) =>
            {
                var sessions = new List<AudioSession>();
                VisitSessions(manager, control =>
                {
                    AudioSession? session = ReadRenderSession(control, endpointId, captureProcesses);
                    if (session is not null)
                    {
                        sessions.Add(session);
                    }
                });
                return sessions;
            },
            Array.Empty<AudioSession>());
    }

    public bool MuteSession(string sessionId) => SetSessionState(sessionId, mute: 1, volumePercent: null);

    public bool RestoreSession(string sessionId, bool wasMuted, float previousVolumePercent) =>
        SetSessionState(sessionId, wasMuted ? 1 : 0, previousVolumePercent);

    public void Start() => _started = true;

    public void Stop() => _started = false;

    public void Dispose() => Stop();

    private static HashSet<uint> GetActiveCaptureProcessIds()
    {
        return WithDefaultEndpoint(
            ComAudioConstants.FlowCapture,
            (manager, _) =>
            {
                var ids = new HashSet<uint>();
                VisitSessions(manager, control =>
                {
                    if (IsActiveCapture(control, out uint processId))
                    {
                        ids.Add(processId);
                    }
                });
                return ids;
            },
            new HashSet<uint>());
    }

    private bool SetSessionState(string sessionId, int mute, float? volumePercent)
    {
        if (!_started || string.IsNullOrWhiteSpace(sessionId))
        {
            return false;
        }

        return WithDefaultEndpoint(
            ComAudioConstants.FlowRender,
            (manager, _) =>
            {
                bool applied = false;
                VisitSessions(manager, control =>
                {
                    if (applied ||
                        control is not IAudioSessionControl2 control2 ||
                        control2.GetSessionInstanceIdentifier(out IntPtr idPointer) != 0)
                    {
                        return;
                    }

                    string? id = ComAudio.ReadCoTaskMemString(idPointer);
                    if (!string.Equals(id, sessionId, StringComparison.Ordinal) ||
                        control is not ISimpleAudioVolume simple)
                    {
                        return;
                    }

                    int volumeResult = 0;
                    if (volumePercent.HasValue)
                    {
                        float scalar = Math.Clamp(volumePercent.Value, 0f, 100f) / 100f;
                        volumeResult = simple.SetMasterVolume(scalar, IntPtr.Zero);
                    }

                    int muteResult = simple.SetMute(mute, IntPtr.Zero);
                    applied = volumeResult == 0 && muteResult == 0;
                });
                return applied;
            },
            false);
    }

    private static void VisitSessions(IAudioSessionManager2 manager, Action<IAudioSessionControl> visit)
    {
        if (manager.GetSessionEnumerator(out IAudioSessionEnumerator enumerator) != 0 ||
            enumerator is null)
        {
            return;
        }

        try
        {
            if (enumerator.GetCount(out int count) != 0)
            {
                return;
            }

            for (int index = 0; index < count; index++)
            {
                if (enumerator.GetSession(index, out IAudioSessionControl control) != 0 ||
                    control is null)
                {
                    continue;
                }

                try
                {
                    visit(control);
                }
                finally
                {
                    ComAudio.Release(control);
                }
            }
        }
        finally
        {
            ComAudio.Release(enumerator);
        }
    }

    private static bool IsActiveCapture(IAudioSessionControl control, out uint processId)
    {
        processId = 0;
        if (control is not IAudioSessionControl2 control2 ||
            control.GetState(out int state) != 0 ||
            state != ComAudioConstants.SessionStateActive ||
            control2.IsSystemSoundsSession() == 0 ||
            control2.GetProcessId(out uint reported) != 0)
        {
            return false;
        }

        processId = reported;
        return processId != 0;
    }

    private static AudioSession? ReadRenderSession(
        IAudioSessionControl control,
        string endpointId,
        HashSet<uint> captureProcesses)
    {
        if (control is not IAudioSessionControl2 control2 ||
            control2.GetSessionInstanceIdentifier(out IntPtr idPointer) != 0)
        {
            return null;
        }

        string? id = ComAudio.ReadCoTaskMemString(idPointer);
        if (string.IsNullOrEmpty(id) ||
            control2.IsSystemSoundsSession() == 0 ||
            control2.GetState(out _) != 0)
        {
            return null;
        }

        uint processId = 0;
        if (control2.GetProcessId(out uint reported) == 0)
        {
            processId = reported;
        }

        bool muted = false;
        float volumePercent = 100f;
        if (control is ISimpleAudioVolume simple)
        {
            if (simple.GetMute(out int muteState) == 0)
            {
                muted = muteState != 0;
            }

            if (simple.GetMasterVolume(out float scalar) == 0)
            {
                volumePercent = Math.Clamp(scalar * 100f, 0f, 100f);
            }
        }

        return new AudioSession(
            id,
            processId,
            GetProcessName(processId),
            endpointId,
            muted,
            volumePercent,
            HasActiveCapture: processId != 0 && captureProcesses.Contains(processId));
    }

    private static string GetProcessName(uint processId)
    {
        if (processId == 0)
        {
            return string.Empty;
        }

        try
        {
            using Process process = Process.GetProcessById((int)processId);
            return process.ProcessName;
        }
        catch (Exception ex) when (ex is ArgumentException or InvalidOperationException)
        {
            return string.Empty;
        }
    }

    private static T WithDefaultEndpoint<T>(
        int flow,
        Func<IAudioSessionManager2, string, T> action,
        T fallback)
    {
        IMMDeviceEnumerator? enumerator = ComAudio.TryCreateEnumerator();
        IMMDevice? device = null;
        IAudioSessionManager2? manager = null;
        try
        {
            if (enumerator is null ||
                enumerator.GetDefaultAudioEndpoint(flow, ComAudioConstants.RoleConsole, out device) != 0 ||
                device is null)
            {
                return fallback;
            }

            string? endpointId = ComAudio.ReadId(device);
            if (string.IsNullOrEmpty(endpointId))
            {
                return fallback;
            }

            manager = ComAudio.Activate<IAudioSessionManager2>(device, ComAudioConstants.IidAudioSessionManager2);
            return manager is null ? fallback : action(manager, endpointId);
        }
        catch (Exception ex) when (ex is System.Runtime.InteropServices.COMException or InvalidCastException)
        {
            return fallback;
        }
        finally
        {
            ComAudio.Release(manager);
            ComAudio.Release(device);
            ComAudio.Release(enumerator);
        }
    }
}
