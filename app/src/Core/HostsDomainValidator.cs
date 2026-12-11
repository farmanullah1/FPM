// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core;

/// <summary>
/// Validates a domain before it is written into the hosts block. The rule is deliberately narrow —
/// letters, digits, hyphens and dots, at least two labels, an alphabetic top-level label of two or
/// more characters — so a path, wildcard, URL or traversal trick cannot reach the elevated helper's
/// hosts writer (card V9-73). Uppercase is accepted; the helper lowercases before writing.
/// </summary>
public static class HostsDomainValidator
{
    /// <summary>Most domains the helper will write in one request.</summary>
    public const int MaxDomainsPerRequest = 100;

    public static bool IsValid(string? domain)
    {
        if (domain is null || domain.Length is < 4 or > 253 || !domain.Contains('.', StringComparison.Ordinal))
        {
            return false;
        }

        string[] labels = domain.Split('.');

        if (labels.Length < 2 || labels[^1].Length < 2)
        {
            return false;
        }

        foreach (string label in labels)
        {
            if (label.Length is 0 or > 63 || label[0] == '-' || label[^1] == '-')
            {
                return false;
            }

            if (label.Any(c => !char.IsAsciiLetterOrDigit(c) && c != '-'))
            {
                return false;
            }
        }

        return true;
    }
}
