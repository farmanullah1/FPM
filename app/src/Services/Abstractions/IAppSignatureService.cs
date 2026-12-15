// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Abstractions;

/// <summary>Reads Authenticode information for one executable without changing it.</summary>
public interface IAppSignatureService
{
    /// <summary>
    /// Returns "Signed by …", "Unsigned", or an honest unavailable reason. It never claims a
    /// signature is verified when no file was inspected.
    /// </summary>
    string Inspect(string? executablePath);
}
