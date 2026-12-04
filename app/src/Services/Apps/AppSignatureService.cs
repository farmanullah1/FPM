using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using PCManager.Services.Abstractions;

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

        if (!File.Exists(executablePath))
        {
            return "Signature unavailable — the executable was not found.";
        }

        try
        {
            using X509Certificate certificate = X509Certificate.CreateFromSignedFile(executablePath);
            using var certificate2 = new X509Certificate2(certificate);
            string publisher = certificate2.GetNameInfo(X509NameType.SimpleName, forIssuer: false);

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
}
