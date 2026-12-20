// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using System.Text;
using PCManager.Services.Audio;

namespace PCManager.Services.Interop;

/// <summary>
/// Every P/Invoke used by the app lives here so the native surface stays auditable.
/// </summary>
internal static partial class NativeMethods
{
    // ---------------------------------------------------------------------
    // kernel32: physical memory
    // ---------------------------------------------------------------------

    /// <summary>Mirror of the Win32 MEMORYSTATUSEX structure.</summary>
    [StructLayout(LayoutKind.Sequential)]
    internal struct MEMORYSTATUSEX
    {
        public uint dwLength;
        public uint dwMemoryLoad;
        public ulong ullTotalPhys;
        public ulong ullAvailPhys;
        public ulong ullTotalPageFile;
        public ulong ullAvailPageFile;
        public ulong ullTotalVirtual;
        public ulong ullAvailVirtual;
        public ulong ullAvailExtendedVirtual;
    }

    /// <summary>
    /// Fills MEMORYSTATUSEX with physical/commit memory figures. dwLength must be set
    /// to sizeof(MEMORYSTATUSEX) before the call or it fails with ERROR_INVALID_PARAMETER.
    /// </summary>
    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool GlobalMemoryStatusEx(ref MEMORYSTATUSEX lpBuffer);

    // ---------------------------------------------------------------------
    // kernel32: process working-set trimming
    // ---------------------------------------------------------------------

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern IntPtr OpenProcess(uint dwDesiredAccess, [MarshalAs(UnmanagedType.Bool)] bool bInheritHandle, int dwProcessId);

    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool CloseHandle(IntPtr hObject);

    /// <summary>
    /// Passing (SIZE_T)-1 for both sizes tells Windows to trim the working set down to
    /// the minimum it can. Requires PROCESS_SET_QUOTA and PROCESS_QUERY_INFORMATION.
    /// </summary>
    [DllImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool SetProcessWorkingSetSizeEx(IntPtr hProcess, IntPtr dwMinimumWorkingSetSize, IntPtr dwMaximumWorkingSetSize, uint flags);

    internal const uint PROCESS_QUERY_INFORMATION = 0x0400;
    internal const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;
    internal const uint PROCESS_SET_QUOTA = 0x0100;

    // ---------------------------------------------------------------------
    // shell32: recycle bin
    // ---------------------------------------------------------------------

    [StructLayout(LayoutKind.Sequential)]
    internal struct SHQUERYRBINFO
    {
        public int cbSize;
        public long i64Size;
        public long i64NumItems;
    }

    /// <summary>Returns S_OK (0) and the total size/item count of the recycle bin.</summary>
    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    internal static extern int SHQueryRecycleBin(string? pszRootPath, ref SHQUERYRBINFO pSHQueryRBInfo);

    /// <summary>Empties the recycle bin. Flags below suppress the confirmation dialog and sound.</summary>
    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    internal static extern int SHEmptyRecycleBin(IntPtr hwnd, string? pszRootPath, uint dwFlags);

    internal const uint SHERB_NOCONFIRMATION = 0x00000001;
    internal const uint SHERB_NOPROGRESSUI = 0x00000002;
    internal const uint SHERB_NOSOUND = 0x00000004;

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    internal struct SHFILEOPSTRUCT
    {
        public IntPtr hwnd;
        public uint wFunc;

        /// <summary>Double-null-terminated list of source paths.</summary>
        public string pFrom;

        [MarshalAs(UnmanagedType.LPWStr)]
        public string? pTo;

        public ushort fFlags;

        [MarshalAs(UnmanagedType.Bool)]
        public bool fAnyOperationsAborted;

        public IntPtr hNameMappings;

        [MarshalAs(UnmanagedType.LPWStr)]
        public string? lpszProgressTitle;
    }

    /// <summary>FO_DELETE with FOF_ALLOWUNDO moves the given files to the Recycle Bin.</summary>
    [DllImport("shell32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    internal static extern int SHFileOperation(ref SHFILEOPSTRUCT lpFileOp);

    internal const uint FO_DELETE = 0x0003;
    internal const ushort FOF_SILENT = 0x0004;
    internal const ushort FOF_NOCONFIRMATION = 0x0010;
    internal const ushort FOF_ALLOWUNDO = 0x0040;
    internal const ushort FOF_NOERRORUI = 0x0400;

    // ---------------------------------------------------------------------
    // user32: virtual screen bounds (multi-monitor aware)
    // ---------------------------------------------------------------------

    [DllImport("user32.dll")]
    internal static extern int GetSystemMetrics(int nIndex);

    internal const int SM_XVIRTUALSCREEN = 76;
    internal const int SM_YVIRTUALSCREEN = 77;
    internal const int SM_CXVIRTUALSCREEN = 78;
    internal const int SM_CYVIRTUALSCREEN = 79;

    // ---------------------------------------------------------------------
    // user32: top-level windows (pop-up source monitor)
    // ---------------------------------------------------------------------

    internal delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool IsWindowVisible(IntPtr hWnd);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    internal static extern int GetWindowText(IntPtr hWnd, StringBuilder lpString, int nMaxCount);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    internal static extern int GetWindowTextLength(IntPtr hWnd);

    [DllImport("user32.dll", SetLastError = true)]
    internal static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);

    [DllImport("user32.dll", SetLastError = true)]
    internal static extern int GetWindowLong(IntPtr hWnd, int nIndex);

    internal const int GWL_EXSTYLE = -20;
    internal const int WS_EX_TOOLWINDOW = 0x00000080;

    // ---------------------------------------------------------------------
    // crypt32: Authenticode signer of a PE file
    //
    // X509Certificate.CreateFromSignedFile is obsolete since .NET 9 and the replacement
    // (X509CertificateLoader) only loads plain certificate files, not Authenticode content.
    // The documented replacement for reading a signer is CryptQueryObject; the certificate
    // is then read as DER and loaded through X509CertificateLoader.
    // ---------------------------------------------------------------------

    [StructLayout(LayoutKind.Sequential)]
    internal struct CRYPTOAPI_BLOB
    {
        public uint cbData;
        public IntPtr pbData;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct CRYPT_ALGORITHM_IDENTIFIER
    {
        public IntPtr pszObjId;
        public CRYPTOAPI_BLOB Parameters;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct CRYPT_BIT_BLOB
    {
        public uint cbData;
        public IntPtr pbData;
        public uint cUnusedBits;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct CERT_PUBLIC_KEY_INFO
    {
        public CRYPT_ALGORITHM_IDENTIFIER Algorithm;
        public CRYPT_BIT_BLOB PublicKey;
    }

    /// <summary>Mirror of CERT_INFO. Only Issuer and SerialNumber are needed and read.</summary>
    [StructLayout(LayoutKind.Sequential)]
    internal struct CERT_INFO
    {
        public uint dwVersion;
        public CRYPTOAPI_BLOB SerialNumber;
        public CRYPT_ALGORITHM_IDENTIFIER SignatureAlgorithm;
        public CRYPTOAPI_BLOB Issuer;
        public long NotBefore;
        public long NotAfter;
        public CRYPTOAPI_BLOB Subject;
        public CERT_PUBLIC_KEY_INFO SubjectPublicKeyInfo;
        public CRYPT_BIT_BLOB IssuerUniqueId;
        public CRYPT_BIT_BLOB SubjectUniqueId;
        public uint cExtension;
        public IntPtr rgExtension;
    }

    /// <summary>Mirror of CMSG_SIGNER_INFO. Only Issuer and SerialNumber are read.</summary>
    [StructLayout(LayoutKind.Sequential)]
    internal struct CMSG_SIGNER_INFO
    {
        public uint dwVersion;
        public CRYPTOAPI_BLOB Issuer;
        public CRYPTOAPI_BLOB SerialNumber;
        public CRYPT_ALGORITHM_IDENTIFIER HashAlgorithm;
        public CRYPT_ALGORITHM_IDENTIFIER HashEncryptionAlgorithm;
        public CRYPTOAPI_BLOB EncryptedHash;
        public CRYPT_ATTRIBUTES AuthAttrs;
        public CRYPT_ATTRIBUTES UnauthAttrs;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct CRYPT_ATTRIBUTES
    {
        public uint cAttr;
        public IntPtr rgAttr;
    }

    /// <summary>Mirror of CERT_CONTEXT. Only the encoded certificate bytes are read.</summary>
    [StructLayout(LayoutKind.Sequential)]
    internal struct CERT_CONTEXT
    {
        public uint dwCertEncodingType;
        public IntPtr pbCertEncoded;
        public uint cbCertEncoded;
        public IntPtr pCertInfo;
        public IntPtr hCertStore;
    }

    [DllImport("crypt32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool CryptQueryObject(
        uint dwObjectType,
        string pvObject,
        uint dwExpectedContentTypeFlags,
        uint dwExpectedFormatTypeFlags,
        uint dwFlags,
        out uint pdwMsgAndCertEncodingType,
        out uint pdwContentType,
        out uint pdwFormatType,
        out IntPtr phCertStore,
        out IntPtr phMsg,
        out IntPtr ppvContext);

    [DllImport("crypt32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool CryptMsgGetParam(
        IntPtr hCryptMsg,
        uint dwParamType,
        uint dwIndex,
        IntPtr pvData,
        ref uint pcbData);

    [DllImport("crypt32.dll", SetLastError = true)]
    internal static extern IntPtr CertFindCertificateInStore(
        IntPtr hCertStore,
        uint dwCertEncodingType,
        uint dwFindFlags,
        uint dwFindType,
        ref CERT_INFO pvFindPara,
        IntPtr pPrevCertContext);

    [DllImport("crypt32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool CertFreeCertificateContext(IntPtr pCertContext);

    [DllImport("crypt32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool CertCloseStore(IntPtr hCertStore, uint dwFlags);

    [DllImport("crypt32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    internal static extern bool CryptMsgClose(IntPtr hCryptMsg);

    internal const uint CERT_QUERY_OBJECT_FILE = 0x00000001;
    internal const uint CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED = 0x00000400;
    internal const uint CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED = 0x00000200;
    internal const uint CERT_QUERY_FORMAT_FLAG_BINARY = 0x00000002;
    internal const uint CMSG_SIGNER_INFO_PARAM = 6;
    internal const uint CERT_FIND_SUBJECT_CERT = 0x000B0000;
    internal const uint FPM_ASN_ENCODING = 0x00010001; // X509_ASN_ENCODING | PKCS_7_ASN_ENCODING

    // --- WinVerifyTrust (card V9-05: is a running executable's signature trusted?) ---

    [DllImport("wintrust.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    internal static extern int WinVerifyTrust(IntPtr hwnd, ref Guid actionId, ref WINTRUST_DATA data);

    internal static readonly IntPtr INVALID_HANDLE_VALUE = new(-1);

    internal const uint WTD_UI_NONE = 2;
    internal const uint WTD_REVOKE_NONE = 0;
    internal const uint WTD_CHOICE_FILE = 1;
    internal const uint WTD_STATEACTION_VERIFY = 1;
    internal const uint WTD_STATEACTION_CLOSE = 2;

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    internal struct WINTRUST_FILE_INFO
    {
        public uint cbStruct;
        public string pcwszFilePath;
        public IntPtr hFile;
        public IntPtr pgKnownSubject;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct WINTRUST_DATA
    {
        public uint cbStruct;
        public IntPtr pPolicyCallbackData;
        public IntPtr pSIPClientData;
        public uint dwUIChoice;
        public uint fdwRevocationChecks;
        public uint dwUnionChoice;
        public IntPtr pFile;
        public uint dwStateAction;
        public IntPtr hWVTStateData;
        public IntPtr pwszURLReference;
        public uint dwProvFlags;
        public uint dwUIContext;
        public IntPtr pSignatureSettings;
    }

    // ---------------------------------------------------------------------
    // ole32 / propsys: Core Audio property-store values
    // ---------------------------------------------------------------------

    [DllImport("ole32.dll")]
    internal static extern int PropVariantClear(ref PROPVARIANT pvar);

    [DllImport("propsys.dll")]
    internal static extern int PropVariantToStringAlloc(ref PROPVARIANT propvar, out IntPtr ppszOut);
}
