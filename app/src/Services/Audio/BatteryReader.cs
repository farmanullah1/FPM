// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Services.Interop;

namespace PCManager.Services.Audio;

/// <summary>One Bluetooth device as Windows exposes it. Null percent/status means not reported.</summary>
public sealed record BluetoothBatteryDevice(
    string DeviceId,
    string? Name,
    int? Percent,
    int? Status);

/// <summary>Seam for tests: the real source queries cfgmgr32, the fake returns fixed devices.</summary>
public interface IBluetoothBatteryDeviceSource
{
    IReadOnlyList<BluetoothBatteryDevice> Enumerate();
}

/// <summary>Reads the phone/earphone battery for Audio Guard rules.</summary>
public interface IEarphoneBatteryReader
{
    AudioBatteryReading Read();
}

/// <summary>
/// Turns Windows Bluetooth battery properties into an <see cref="AudioBatteryReading"/>. Ported
/// from the owner's MIT-licensed Audio Guardian Python app (<c>battery/query.py</c>); see
/// <c>THIRD_PARTY_NOTICES.md</c>. Unknown battery is "Unavailable" with a reason, never 0 %.
/// </summary>
public sealed class BatteryReader : IEarphoneBatteryReader
{
    public const string NoDeviceReason = "No Bluetooth earphone is connected.";
    public const string NotReportedReason = "Windows does not report earphone battery for this headset.";

    private static readonly string[] LeftTokens = { "left", "(l)", "- l", "_l_" };
    private static readonly string[] RightTokens = { "right", "(r)", "- r", "_r_" };
    private static readonly string[] CaseTokens = { "case", "charging case", "box" };

    private readonly IBluetoothBatteryDeviceSource _source;

    public BatteryReader(IBluetoothBatteryDeviceSource source)
    {
        _source = source ?? throw new ArgumentNullException(nameof(source));
    }

    public AudioBatteryReading Read()
    {
        IReadOnlyList<BluetoothBatteryDevice> devices;
        try
        {
            devices = _source.Enumerate();
        }
        catch (Exception)
        {
            return AudioBatteryReading.Unavailable("The Bluetooth battery could not be read.");
        }

        if (devices.Count == 0)
        {
            return AudioBatteryReading.Unavailable(NoDeviceReason);
        }

        int? overall = null;
        int? left = null;
        int? right = null;
        int? casePercent = null;
        bool? charging = null;
        string deviceName = string.Empty;
        bool anyReported = false;
        bool anyCharging = false;
        bool anyNotCharging = false;

        foreach (BluetoothBatteryDevice device in devices)
        {
            if (device.Percent is not { } value || value < 0 || value > 100)
            {
                continue;
            }

            anyReported = true;
            if (string.IsNullOrWhiteSpace(deviceName))
            {
                deviceName = device.Name ?? string.Empty;
            }

            if (device.Status == 3)
            {
                anyCharging = true;
            }
            else if (device.Status is 1 or 2)
            {
                anyNotCharging = true;
            }

            string name = (device.Name ?? string.Empty).ToLowerInvariant();
            string id = (device.DeviceId ?? string.Empty).ToLowerInvariant();
            if (Matches(name, id, LeftTokens))
            {
                left = value;
            }
            else if (Matches(name, id, RightTokens))
            {
                right = value;
            }
            else if (Matches(name, id, CaseTokens))
            {
                casePercent = value;
            }
            else
            {
                overall = value;
            }
        }

        if (!anyReported)
        {
            return AudioBatteryReading.Unavailable(NotReportedReason);
        }

        if (anyCharging)
        {
            charging = true;
        }
        else if (anyNotCharging)
        {
            charging = false;
        }

        return new AudioBatteryReading(
            Available: true,
            OverallPercent: overall,
            LeftPercent: left,
            RightPercent: right,
            CasePercent: casePercent,
            Charging: charging,
            DeviceName: string.IsNullOrWhiteSpace(deviceName) ? "Bluetooth earphone" : deviceName,
            UnavailableReason: null);
    }

    private static bool Matches(string name, string id, string[] tokens) =>
        tokens.Any(token => name.Contains(token, StringComparison.Ordinal) ||
                            id.Contains(token, StringComparison.Ordinal));
}

/// <summary>
/// Real source: reads Bluetooth device properties through cfgmgr32 (standard-user rights,
/// read-only). Only earphone-like devices are returned.
/// </summary>
public sealed class Cfgmgr32BluetoothBatteryDeviceSource : IBluetoothBatteryDeviceSource
{
    private static readonly string[] DeviceIdPrefixes = { "BTHENUM\\", "BTHLE\\", "BTH\\" };
    private static readonly string[] EarphoneKeywords =
    {
        "earphone", "headphone", "headset", "earbud", "buds", "airpods", "freebuds", "tws",
    };

    public IReadOnlyList<BluetoothBatteryDevice> Enumerate()
    {
        var devices = new List<BluetoothBatteryDevice>();
        foreach (string deviceId in EnumerateBluetoothIds())
        {
            if (NativeMethods.CM_Locate_DevNodeW(out uint devNode, deviceId, 0) != 0)
            {
                continue;
            }

            string name = ReadStringProperty(devNode, NativeMethods.DevPropName);
            if (string.IsNullOrWhiteSpace(name))
            {
                name = ReadStringProperty(devNode, NativeMethods.DevPropFriendlyName);
            }

            string lowerName = name.ToLowerInvariant();
            string lowerId = deviceId.ToLowerInvariant();
            if (!EarphoneKeywords.Any(keyword =>
                    lowerName.Contains(keyword, StringComparison.Ordinal) ||
                    lowerId.Contains(keyword, StringComparison.Ordinal)))
            {
                continue;
            }

            int? percent = ReadByteProperty(devNode, NativeMethods.DevPropBatteryLifePercent);
            int? status = ReadByteProperty(devNode, NativeMethods.DevPropBatteryStatus);
            devices.Add(new BluetoothBatteryDevice(deviceId, name, percent, status));
        }

        return devices;
    }

    private static List<string> EnumerateBluetoothIds()
    {
        var ids = new List<string>();
        if (NativeMethods.CM_Get_Device_ID_List_SizeW(out uint length, null, 0) != 0 || length <= 1)
        {
            return ids;
        }

        var buffer = new char[length];
        if (NativeMethods.CM_Get_Device_ID_ListW(null, buffer, length, 0) != 0)
        {
            return ids;
        }

        int start = 0;
        for (int i = 0; i < buffer.Length; i++)
        {
            if (buffer[i] != '\0')
            {
                continue;
            }

            if (i > start)
            {
                string id = new string(buffer, start, i - start);
                if (DeviceIdPrefixes.Any(prefix => id.StartsWith(prefix, StringComparison.OrdinalIgnoreCase)))
                {
                    ids.Add(id);
                }
            }

            start = i + 1;
            if (start >= buffer.Length || buffer[start] == '\0')
            {
                break;
            }
        }

        return ids;
    }

    private static string ReadStringProperty(uint devNode, NativeMethods.DEVPROPKEY key)
    {
        var buffer = new byte[1024];
        uint size = (uint)buffer.Length;
        uint result = NativeMethods.CM_Get_DevNode_PropertyW(devNode, in key, out _, buffer, ref size, 0);
        if (result != 0 || size == 0)
        {
            return string.Empty;
        }

        int length = (int)Math.Min(size, (uint)buffer.Length);
        string text = System.Text.Encoding.Unicode.GetString(buffer, 0, length);
        int terminator = text.IndexOf('\0');
        return terminator >= 0 ? text[..terminator] : text;
    }

    private static int? ReadByteProperty(uint devNode, NativeMethods.DEVPROPKEY key)
    {
        var buffer = new byte[16];
        uint size = (uint)buffer.Length;
        uint result = NativeMethods.CM_Get_DevNode_PropertyW(devNode, in key, out _, buffer, ref size, 0);
        return result == 0 && size >= 1 ? buffer[0] : null;
    }
}
