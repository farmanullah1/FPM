// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;

namespace PCManager.Services.Interop;

/// <summary>
/// Reads the signer certificate embedded in a PE file's Authenticode signature.
/// <see cref="X509Certificate.CreateFromSignedFile"/> is obsolete since .NET 9 and
/// <see cref="X509CertificateLoader"/> only loads plain certificate files, so the signer is
/// read from the file's PKCS#7 signature through CryptQueryObject and the certificate DER is
/// then loaded with the current API. No certificate means the file is unsigned or
/// catalog-signed; that is reported as null, never guessed.
/// </summary>
internal static class AuthenticodeSigner
{
    /// <summary>Returns the embedded signer certificate, or null when the file has none.</summary>
    internal static X509Certificate2? TryRead(string path)
    {
        if (!NativeMethods.CryptQueryObject(
                NativeMethods.CERT_QUERY_OBJECT_FILE,
                path,
                NativeMethods.CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED
                    | NativeMethods.CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED,
                NativeMethods.CERT_QUERY_FORMAT_FLAG_BINARY,
                0,
                out _,
                out _,
                out _,
                out IntPtr store,
                out IntPtr message,
                out _))
        {
            return null;
        }

        try
        {
            if (message == IntPtr.Zero || store == IntPtr.Zero)
            {
                return null;
            }

            return ReadSigner(store, message);
        }
        finally
        {
            if (message != IntPtr.Zero)
            {
                NativeMethods.CryptMsgClose(message);
            }

            if (store != IntPtr.Zero)
            {
                NativeMethods.CertCloseStore(store, 0);
            }
        }
    }

    private static X509Certificate2? ReadSigner(IntPtr store, IntPtr message)
    {
        uint size = 0;

        if (!NativeMethods.CryptMsgGetParam(
                message, NativeMethods.CMSG_SIGNER_INFO_PARAM, 0, IntPtr.Zero, ref size)
            || size == 0)
        {
            return null;
        }

        IntPtr buffer = Marshal.AllocHGlobal((int)size);

        try
        {
            if (!NativeMethods.CryptMsgGetParam(
                    message, NativeMethods.CMSG_SIGNER_INFO_PARAM, 0, buffer, ref size))
            {
                return null;
            }

            NativeMethods.CMSG_SIGNER_INFO signer =
                Marshal.PtrToStructure<NativeMethods.CMSG_SIGNER_INFO>(buffer);

            var find = new NativeMethods.CERT_INFO
            {
                Issuer = signer.Issuer,
                SerialNumber = signer.SerialNumber,
            };

            IntPtr context = NativeMethods.CertFindCertificateInStore(
                store,
                NativeMethods.FPM_ASN_ENCODING,
                0,
                NativeMethods.CERT_FIND_SUBJECT_CERT,
                ref find,
                IntPtr.Zero);

            if (context == IntPtr.Zero)
            {
                return null;
            }

            try
            {
                NativeMethods.CERT_CONTEXT certificate =
                    Marshal.PtrToStructure<NativeMethods.CERT_CONTEXT>(context);

                if (certificate.cbCertEncoded == 0 || certificate.pbCertEncoded == IntPtr.Zero)
                {
                    return null;
                }

                var der = new byte[certificate.cbCertEncoded];
                Marshal.Copy(certificate.pbCertEncoded, der, 0, der.Length);

                return X509CertificateLoader.LoadCertificate(der);
            }
            finally
            {
                NativeMethods.CertFreeCertificateContext(context);
            }
        }
        finally
        {
            Marshal.FreeHGlobal(buffer);
        }
    }
}
