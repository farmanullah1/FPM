// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;

namespace PCManager.Core.Help;

public sealed record WhatsNewEntry(string Title, string Details);

/// <summary>
/// Reads the current release notes from the shipped CHANGELOG.md. Only the first Unreleased
/// <c>### Added</c> block is used, so the sheet cannot show an old release as new.
/// </summary>
public static class WhatsNewReader
{
    public const int MaximumEntries = 6;

    public static IReadOnlyList<WhatsNewEntry> ReadFile(string path)
    {
        try
        {
            return File.Exists(path) ? Read(File.ReadAllText(path)) : Array.Empty<WhatsNewEntry>();
        }
        catch (IOException)
        {
            return Array.Empty<WhatsNewEntry>();
        }
        catch (UnauthorizedAccessException)
        {
            return Array.Empty<WhatsNewEntry>();
        }
    }

    public static IReadOnlyList<WhatsNewEntry> Read(string markdown)
    {
        if (string.IsNullOrWhiteSpace(markdown))
        {
            return Array.Empty<WhatsNewEntry>();
        }

        string[] lines = markdown.Replace("\r\n", "\n", StringComparison.Ordinal).Split('\n');
        bool inUnreleased = false;
        bool inAdded = false;
        List<WhatsNewEntry> entries = new();
        string? title = null;
        StringBuilder details = new();

        void Flush()
        {
            if (title is null || entries.Count >= MaximumEntries)
            {
                title = null;
                details.Clear();
                return;
            }

            string text = details.ToString().Trim();

            // The sheet is a summary, not a second changelog. Keep the first 300 characters so
            // one long card cannot fill the whole surface; the full note stays in CHANGELOG.md.
            if (text.Length > 300)
            {
                text = text[..297].TrimEnd() + "...";
            }

            entries.Add(new WhatsNewEntry(title, text));
            title = null;
            details.Clear();
        }

        foreach (string raw in lines)
        {
            string line = raw.TrimEnd();

            if (line.StartsWith("## ", StringComparison.Ordinal))
            {
                Flush();

                if (inAdded)
                {
                    break;
                }

                inUnreleased = line.StartsWith("## [Unreleased]", StringComparison.OrdinalIgnoreCase);
                inAdded = false;
                continue;
            }

            if (!inUnreleased)
            {
                continue;
            }

            if (line.StartsWith("### ", StringComparison.Ordinal))
            {
                Flush();
                inAdded = line.StartsWith("### Added", StringComparison.OrdinalIgnoreCase);
                continue;
            }

            if (!inAdded)
            {
                continue;
            }

            if (line.StartsWith("- ", StringComparison.Ordinal))
            {
                Flush();

                if (entries.Count >= MaximumEntries)
                {
                    break;
                }

                string bullet = Clean(line[2..]);
                int colon = bullet.IndexOf(':');

                if (colon > 0)
                {
                    title = bullet[..colon].Trim();
                    details.Append(bullet[(colon + 1)..].Trim());
                }
                else
                {
                    title = bullet;
                }

                continue;
            }

            if (title is not null && !string.IsNullOrWhiteSpace(line))
            {
                if (details.Length > 0)
                {
                    details.Append(' ');
                }

                details.Append(Clean(line));
            }
        }

        if (entries.Count < MaximumEntries)
        {
            Flush();
        }

        return entries;
    }

    private static string Clean(string text) =>
        text.Replace("**", string.Empty, StringComparison.Ordinal)
            .Replace("`", string.Empty, StringComparison.Ordinal)
            .Trim();
}
