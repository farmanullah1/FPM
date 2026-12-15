// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Downloads;

/// <summary>
/// The client's own checks before an `add` is sent: the contract's security rule 3 says the client
/// validates and the sidecar re-checks, so a typo in the add dialog is answered here with a sentence
/// instead of a round trip.
/// </summary>
public static class DownloadsRequest
{
    /// <summary>The only schemes the engine accepts; `file:` and `ftp:` are refused by design.</summary>
    public static IReadOnlyList<string> AllowedSchemes { get; } = ["http", "https", "magnet"];

    /// <summary>
    /// Returns the sentence to show when this request cannot be sent, or <c>null</c> when it can.
    /// </summary>
    /// <param name="url">What the user typed or pasted.</param>
    /// <param name="dir">The folder the file is written to.</param>
    public static string? Check(string? url, string? dir)
    {
        if (string.IsNullOrWhiteSpace(url))
        {
            return "Enter the address of the file to download.";
        }

        string trimmed = url.Trim();

        // A control character would split the JSON line or smuggle a second command into it.
        if (trimmed.Any(char.IsControl))
        {
            return "That address contains a character a link cannot contain.";
        }

        if (!Uri.TryCreate(trimmed, UriKind.Absolute, out Uri? uri))
        {
            return "That address is not a complete link. It starts with http://, https:// or magnet:.";
        }

        if (!AllowedSchemes.Contains(uri.Scheme, StringComparer.OrdinalIgnoreCase))
        {
            return $"{uri.Scheme}: links are not downloaded. Use http, https or magnet.";
        }

        if (string.IsNullOrWhiteSpace(dir))
        {
            return "Choose the folder to save into.";
        }

        if (!Path.IsPathFullyQualified(dir.Trim()))
        {
            return "The save folder must be a full path.";
        }

        return null;
    }
}
