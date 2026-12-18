// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Raw Core Audio implementation of <see cref="IEndpointController"/> using
/// <c>IAudioEndpointVolume</c> through <c>IMMDeviceEnumerator.GetDevice</c>. Each call creates and
/// releases its own COM objects, so nothing is held while Audio Guard is off.
/// </summary>
public sealed class ComAudioEndpointController : IEndpointController
{
    public AudioEndpointState? GetState(string endpointId)
    {
        if (string.IsNullOrWhiteSpace(endpointId))
        {
            return null;
        }

        IMMDeviceEnumerator? enumerator = ComAudio.TryCreateEnumerator();
        IMMDevice? device = null;
        IAudioEndpointVolume? volume = null;
        try
        {
            if (enumerator is null || enumerator.GetDevice(endpointId, out device) != 0 || device is null)
            {
                return null;
            }

            volume = ComAudio.Activate<IAudioEndpointVolume>(device, ComAudioConstants.IidAudioEndpointVolume);
            if (volume is null)
            {
                return null;
            }

            if (volume.GetMute(out int mute) != 0 || volume.GetMasterVolumeLevelScalar(out float scalar) != 0)
            {
                return null;
            }

            return new AudioEndpointState(
                endpointId,
                mute != 0,
                Math.Clamp(scalar * 100f, 0f, 100f));
        }
        catch (Exception ex) when (ex is System.Runtime.InteropServices.COMException or InvalidCastException)
        {
            return null;
        }
        finally
        {
            ComAudio.Release(volume);
            ComAudio.Release(device);
            ComAudio.Release(enumerator);
        }
    }

    public bool Mute(string endpointId)
    {
        if (string.IsNullOrWhiteSpace(endpointId))
        {
            return false;
        }

        IMMDeviceEnumerator? enumerator = ComAudio.TryCreateEnumerator();
        IMMDevice? device = null;
        IAudioEndpointVolume? volume = null;
        try
        {
            if (enumerator is null || enumerator.GetDevice(endpointId, out device) != 0 || device is null)
            {
                return false;
            }

            volume = ComAudio.Activate<IAudioEndpointVolume>(device, ComAudioConstants.IidAudioEndpointVolume);
            return volume is not null && volume.SetMute(1, IntPtr.Zero) == 0;
        }
        catch (Exception ex) when (ex is System.Runtime.InteropServices.COMException or InvalidCastException)
        {
            return false;
        }
        finally
        {
            ComAudio.Release(volume);
            ComAudio.Release(device);
            ComAudio.Release(enumerator);
        }
    }

    public bool Restore(string endpointId, bool wasMuted, float previousVolumePercent)
    {
        if (string.IsNullOrWhiteSpace(endpointId))
        {
            return false;
        }

        IMMDeviceEnumerator? enumerator = ComAudio.TryCreateEnumerator();
        IMMDevice? device = null;
        IAudioEndpointVolume? volume = null;
        try
        {
            if (enumerator is null || enumerator.GetDevice(endpointId, out device) != 0 || device is null)
            {
                return false;
            }

            volume = ComAudio.Activate<IAudioEndpointVolume>(device, ComAudioConstants.IidAudioEndpointVolume);
            if (volume is null)
            {
                return false;
            }

            float scalar = Math.Clamp(previousVolumePercent, 0f, 100f) / 100f;
            int muteResult = volume.SetMute(wasMuted ? 1 : 0, IntPtr.Zero);
            int volumeResult = volume.SetMasterVolumeLevelScalar(scalar, IntPtr.Zero);
            return muteResult == 0 && volumeResult == 0;
        }
        catch (Exception ex) when (ex is System.Runtime.InteropServices.COMException or InvalidCastException)
        {
            return false;
        }
        finally
        {
            ComAudio.Release(volume);
            ComAudio.Release(device);
            ComAudio.Release(enumerator);
        }
    }

    public bool SetVolume(string endpointId, float volumePercent)
    {
        if (string.IsNullOrWhiteSpace(endpointId))
        {
            return false;
        }

        IMMDeviceEnumerator? enumerator = ComAudio.TryCreateEnumerator();
        IMMDevice? device = null;
        IAudioEndpointVolume? volume = null;
        try
        {
            if (enumerator is null || enumerator.GetDevice(endpointId, out device) != 0 || device is null)
            {
                return false;
            }

            volume = ComAudio.Activate<IAudioEndpointVolume>(device, ComAudioConstants.IidAudioEndpointVolume);
            if (volume is null)
            {
                return false;
            }

            float scalar = Math.Clamp(volumePercent, 0f, 100f) / 100f;
            return volume.SetMasterVolumeLevelScalar(scalar, IntPtr.Zero) == 0;
        }
        catch (Exception ex) when (ex is System.Runtime.InteropServices.COMException or InvalidCastException)
        {
            return false;
        }
        finally
        {
            ComAudio.Release(volume);
            ComAudio.Release(device);
            ComAudio.Release(enumerator);
        }
    }
}
