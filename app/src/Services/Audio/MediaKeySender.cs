// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Interop;

namespace PCManager.Services.Audio;

/// <summary>Sends the Windows media play/pause key for the opt-in pause-media-on-disconnect option.</summary>
public sealed class MediaKeySender : IMediaKeySender
{
    public void SendPlayPause()
    {
        NativeMethods.keybd_event(NativeMethods.VkMediaPlayPause, 0, 0, UIntPtr.Zero);
        NativeMethods.keybd_event(NativeMethods.VkMediaPlayPause, 0, NativeMethods.KeyEventKeyUp, UIntPtr.Zero);
    }
}
