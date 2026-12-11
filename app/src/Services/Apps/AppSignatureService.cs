// SPDX-License-Identifier: GPL-3.0-or-later
using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using PCManager.Services.Abstractions;
using PCManager.Services.Interop;

namespace PCManager.Services.Apps;

/// <summary>
/// Reads the signer certificate Windows exposes for an executable. A missing certificate is
/// reported as Unsigned; a missing file or unreadable certificate says why instead of guessing.
/// </summary>
public sealed class AppSignatureService : IAppSignatureService
{
    public string Inspect(string? executablePath)
    {
        if (string.IsNullOrWhiteSpace(executablePath))
        {
            return "Signature unavailable — no executable path was reported.";
        }

        string path = NormalizePath(executablePath);

        if (!File.Exists(path))
        {
            return "Signature unavailable — the executable was not found.";
        }

        try
        {
            using X509Certificate2? certificate = AuthenticodeSigner.TryRead(path);

            if (certificate is null)
            {
                return "Unsigned";
            }

            string publisher = certificate.GetNameInfo(X509NameType.SimpleName, forIssuer: false);

            return string.IsNullOrWhiteSpace(publisher)
                ? "Signed (publisher name unavailable)"
                : $"Signed by {publisher}";
        }
        catch (CryptographicException)
        {
            return "Unsigned";
        }
        catch (Exception)
        {
            return "Signature unavailable — the certificate could not be read.";
        }
    }

    /// <summary>Registry DisplayIcon values commonly end in a resource index such as “,0”.</summary>
    private static string NormalizePath(string displayIcon)
    {
        string path = displayIcon.Trim().Trim('"');
        int comma = path.LastIndexOf(',');

        if (comma > 0 && int.TryParse(path[(comma + 1)..].Trim(), out _))
        {
            path = path[..comma].Trim().Trim('"');
        }

        return path;
    }
}
