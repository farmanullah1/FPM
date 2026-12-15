// SPDX-License-Identifier: GPL-3.0-or-later
using System.Security.Cryptography;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Toolbox;

/// <summary>Reads a file once and reports SHA-256, SHA-1 and MD5 side by side.</summary>
public sealed class FileHashService : IFileHashService
{
    public async Task<FileHashResult> ComputeAsync(
        string path,
        string? expected,
        CancellationToken cancellationToken = default)
    {
        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return new FileHashResult(false, "Choose an existing file first.", string.Empty, string.Empty, string.Empty, null);
        }

        try
        {
            await using var stream = new FileStream(
                path,
                FileMode.Open,
                FileAccess.Read,
                FileShare.Read,
                bufferSize: 1024 * 128,
                useAsync: true);

            using var sha256 = SHA256.Create();
            using var sha1 = SHA1.Create();
            using var md5 = MD5.Create();

            byte[] sha256Hash = await sha256.ComputeHashAsync(stream, cancellationToken);
            stream.Position = 0;
            byte[] sha1Hash = await sha1.ComputeHashAsync(stream, cancellationToken);
            stream.Position = 0;
            byte[] md5Hash = await md5.ComputeHashAsync(stream, cancellationToken);

            string sha256Text = Convert.ToHexString(sha256Hash);
            string sha1Text = Convert.ToHexString(sha1Hash);
            string md5Text = Convert.ToHexString(md5Hash);
            string normalizedExpected = Normalize(expected);
            bool? matches = normalizedExpected.Length == 0
                ? null
                : string.Equals(normalizedExpected, sha256Text, StringComparison.OrdinalIgnoreCase)
                    || string.Equals(normalizedExpected, sha1Text, StringComparison.OrdinalIgnoreCase)
                    || string.Equals(normalizedExpected, md5Text, StringComparison.OrdinalIgnoreCase);

            return new FileHashResult(
                true,
                matches is null
                    ? "Hashes calculated. Paste a value to compare."
                    : matches.Value ? "The pasted hash matches this file." : "The pasted hash does not match this file.",
                sha256Text,
                sha1Text,
                md5Text,
                matches);
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or CryptographicException)
        {
            return new FileHashResult(false, "The file could not be read: " + ex.Message, string.Empty, string.Empty, string.Empty, null);
        }
    }

    private static string Normalize(string? value) =>
        (value ?? string.Empty)
            .Trim()
            .Replace(" ", string.Empty, StringComparison.Ordinal)
            .Replace("\t", string.Empty, StringComparison.Ordinal)
            .Replace("0x", string.Empty, StringComparison.OrdinalIgnoreCase);
}