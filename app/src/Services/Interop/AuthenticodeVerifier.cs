// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;

namespace PCManager.Services.Interop;

/// <summary>
/// Answers "does Windows trust this file's signature?" through WinVerifyTrust, the same check
/// Explorer uses. <see cref="AuthenticodeSigner"/> only proves a signature is embedded; this proves
/// the file hash matches it and the chain reaches a trusted root. Revocation is not checked, because
/// that needs the network and FPM's rules must work offline (law L26).
/// </summary>
internal static class AuthenticodeVerifier
{
    private static readonly Guid GenericVerifyV2 =
        new("00AAC56B-CD44-11d0-8CC2-00C04FC295EE");

    /// <summary>True only when the signature is present, matches the file and chains to a trusted root.</summary>
    internal static bool IsTrusted(string path)
    {
        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return false;
        }

        var file = new NativeMethods.WINTRUST_FILE_INFO
        {
            cbStruct = (uint)Marshal.SizeOf<NativeMethods.WINTRUST_FILE_INFO>(),
            pcwszFilePath = path,
        };

        IntPtr fileInfo = Marshal.AllocHGlobal(Marshal.SizeOf<NativeMethods.WINTRUST_FILE_INFO>());

        try
        {
            Marshal.StructureToPtr(file, fileInfo, fDeleteOld: false);

            var data = new NativeMethods.WINTRUST_DATA
            {
                cbStruct = (uint)Marshal.SizeOf<NativeMethods.WINTRUST_DATA>(),
                dwUIChoice = NativeMethods.WTD_UI_NONE,
                fdwRevocationChecks = NativeMethods.WTD_REVOKE_NONE,
                dwUnionChoice = NativeMethods.WTD_CHOICE_FILE,
                pFile = fileInfo,
                dwStateAction = NativeMethods.WTD_STATEACTION_VERIFY,
            };

            Guid action = GenericVerifyV2;
            int result = NativeMethods.WinVerifyTrust(
                NativeMethods.INVALID_HANDLE_VALUE,
                ref action,
                ref data);

            data.dwStateAction = NativeMethods.WTD_STATEACTION_CLOSE;
            NativeMethods.WinVerifyTrust(NativeMethods.INVALID_HANDLE_VALUE, ref action, ref data);

            return result == 0;
        }
        finally
        {
            // The struct holds a marshalled string, so it must be destroyed before the block is freed.
            Marshal.DestroyStructure<NativeMethods.WINTRUST_FILE_INFO>(fileInfo);
            Marshal.FreeHGlobal(fileInfo);
        }
    }
}
