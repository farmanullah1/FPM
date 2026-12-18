// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using PCManager.Services.Interop;

namespace PCManager.Services.Audio;

/// <summary>Small helpers around the raw Core Audio COM calls; no COM object is created at rest.</summary>
internal static class ComAudio
{
    public static IMMDeviceEnumerator? TryCreateEnumerator()
    {
        try
        {
            Type? type = Type.GetTypeFromCLSID(new Guid(ComAudioConstants.MmDeviceEnumeratorClsid));
            if (type is null)
            {
                return null;
            }

            return Activator.CreateInstance(type) as IMMDeviceEnumerator;
        }
        catch (Exception ex) when (ex is COMException or InvalidCastException or UnauthorizedAccessException)
        {
            return null;
        }
    }

    public static T? Activate<T>(IMMDevice device, string iid)
        where T : class
    {
        Guid interfaceId = new(iid);
        IntPtr pointer = IntPtr.Zero;
        try
        {
            int hr = device.Activate(ref interfaceId, ComAudioConstants.ClsCtxAll, IntPtr.Zero, out pointer);
            if (hr != 0 || pointer == IntPtr.Zero)
            {
                return null;
            }

            object instance = Marshal.GetObjectForIUnknown(pointer);
            try
            {
                return (T)instance;
            }
            catch (InvalidCastException)
            {
                Marshal.ReleaseComObject(instance);
                return null;
            }
        }
        catch (COMException)
        {
            return null;
        }
        finally
        {
            if (pointer != IntPtr.Zero)
            {
                Marshal.Release(pointer);
            }
        }
    }

    public static string? ReadId(IMMDevice device)
    {
        try
        {
            if (device.GetId(out IntPtr pointer) != 0 || pointer == IntPtr.Zero)
            {
                return null;
            }

            try
            {
                return Marshal.PtrToStringUni(pointer);
            }
            finally
            {
                Marshal.FreeCoTaskMem(pointer);
            }
        }
        catch (COMException)
        {
            return null;
        }
    }

    public static string? ReadCoTaskMemString(IntPtr pointer)
    {
        if (pointer == IntPtr.Zero)
        {
            return null;
        }

        try
        {
            return Marshal.PtrToStringUni(pointer);
        }
        finally
        {
            Marshal.FreeCoTaskMem(pointer);
        }
    }

    public static void Release(object? comObject)
    {
        if (comObject is not null && Marshal.IsComObject(comObject))
        {
            try
            {
                Marshal.ReleaseComObject(comObject);
            }
            catch (InvalidOperationException)
            {
                // Already released.
            }
        }
    }

    public static string? ReadProperty(IPropertyStore store, uint propertyId)
    {
        var key = new PROPERTYKEY
        {
            fmtid = ComAudioConstants.DevicePropertyFmtid,
            pid = propertyId,
        };

        PROPVARIANT value = default;
        try
        {
            if (store.GetValue(ref key, out value) != 0)
            {
                return null;
            }

            if (NativeMethods.PropVariantToStringAlloc(ref value, out IntPtr text) != 0 || text == IntPtr.Zero)
            {
                return null;
            }

            try
            {
                return Marshal.PtrToStringUni(text);
            }
            finally
            {
                Marshal.FreeCoTaskMem(text);
            }
        }
        catch (COMException)
        {
            return null;
        }
        finally
        {
            NativeMethods.PropVariantClear(ref value);
        }
    }

    public static void ReadDeviceProperties(
        IMMDevice device,
        out string? friendlyName,
        out string? enumeratorName)
    {
        friendlyName = null;
        enumeratorName = null;

        try
        {
            if (device.OpenPropertyStore(ComAudioConstants.StgmRead, out IPropertyStore store) != 0 ||
                store is null)
            {
                return;
            }

            try
            {
                friendlyName = ReadProperty(store, ComAudioConstants.PidDeviceFriendlyName);
                enumeratorName = ReadProperty(store, ComAudioConstants.PidDeviceEnumeratorName);
            }
            finally
            {
                Release(store);
            }
        }
        catch (COMException)
        {
            // Unavailable metadata stays null; callers never invent a name or Bluetooth flag.
        }
    }

    public static bool IsBluetoothEndpointName(string? enumeratorName) =>
        enumeratorName is not null &&
        enumeratorName.StartsWith("BTHENUM", StringComparison.OrdinalIgnoreCase);
}
