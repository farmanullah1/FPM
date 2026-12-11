// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.RegularExpressions;

namespace PCManager.Core.Tools;

public enum TextCaseChange
{
    Keep,
    Lower,
    Upper,
    Title,
}

/// <summary>Pure text transformations used by the offline Text cleaner tool.</summary>
public static class TextCleaner
{
    public static string Clean(
        string? input,
        bool removeLineBreaks,
        bool collapseSpaces,
        TextCaseChange caseChange)
    {
        string text = input ?? string.Empty;

        if (removeLineBreaks)
        {
            text = text.Replace("\r\n", " ").Replace('\n', ' ').Replace('\r', ' ');
        }

        if (collapseSpaces)
        {
            text = Regex.Replace(text, "[ \t]+", " ");
            text = Regex.Replace(text, " *\n *", "\n");
            text = text.Trim();
        }

        return caseChange switch
        {
            TextCaseChange.Lower => text.ToLowerInvariant(),
            TextCaseChange.Upper => text.ToUpperInvariant(),
            TextCaseChange.Title => ToTitleCase(text),
            _ => text,
        };
    }

    private static string ToTitleCase(string text)
    {
        var builder = new StringBuilder(text.Length);
        bool startOfWord = true;

        foreach (char character in text)
        {
            if (char.IsWhiteSpace(character))
            {
                startOfWord = true;
                builder.Append(character);
                continue;
            }

            builder.Append(startOfWord ? char.ToUpperInvariant(character) : char.ToLowerInvariant(character));
            startOfWord = false;
        }

        return builder.ToString();
    }
}