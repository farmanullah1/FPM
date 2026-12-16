// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;

namespace PCManager.Core.Downloads;

/// <summary>A command-line download: the link, an optional folder and an optional file name.</summary>
public sealed record DownloadCliRequest(string Url, string? Folder, string? FileName);

/// <summary>
/// V9-83: the IDM-style switches (`--download &lt;link&gt;`, `--save-to &lt;folder&gt;`, `--name &lt;file&gt;`)
/// and the one-line message a second process sends to the running one, so a browser hand-off adds a
/// download without starting a second FPM. Parsing is pure and every refusal is a sentence the user
/// can act on; nothing here opens a socket, touches the registry or writes a file.
/// </summary>
public static class DownloadCli
{
    /// <summary>The switch that starts a download from the command line.</summary>
    public const string DownloadSwitch = "--download";

    /// <summary>Where the file is written; absent means the page's own default.</summary>
    public const string FolderSwitch = "--save-to";

    /// <summary>The name to save under; absent means the address's own name.</summary>
    public const string NameSwitch = "--name";

    /// <summary>First word of the hand-off line a second process writes to the single-instance pipe.</summary>
    public const string HandoffPrefix = "DOWNLOAD";

    /// <summary>Longest hand-off line accepted, so a hostile sender cannot make the reader work.</summary>
    public const int MaxHandoffLength = 4096;

    private static readonly JsonSerializerOptions HandoffJson = new()
    {
        PropertyNameCaseInsensitive = true,
    };

    /// <summary>
    /// Reads the download switches. False with a null <paramref name="problem"/> means "this command
    /// line does not ask for a download"; false with a problem means it does and cannot be honoured.
    /// </summary>
    public static bool TryParse(
        IReadOnlyList<string> args,
        out DownloadCliRequest? request,
        out string? problem)
    {
        request = null;
        problem = null;

        string? url = null;
        string? folder = null;
        string? name = null;

        for (int index = 0; index < args.Count; index++)
        {
            string argument = args[index];

            if (IsSwitch(argument, DownloadSwitch))
            {
                if (!HasValue(args, index + 1))
                {
                    problem = $"The {DownloadSwitch} switch needs a link after it.";
                    return false;
                }

                url = args[++index];
                continue;
            }

            if (IsSwitch(argument, FolderSwitch))
            {
                if (!HasValue(args, index + 1))
                {
                    problem = $"The {FolderSwitch} switch needs an absolute folder after it.";
                    return false;
                }

                folder = args[++index];
                continue;
            }

            if (IsSwitch(argument, NameSwitch))
            {
                if (!HasValue(args, index + 1))
                {
                    problem = $"The {NameSwitch} switch needs a file name after it.";
                    return false;
                }

                name = args[++index];
            }
        }

        if (url is null)
        {
            // Nothing asked for a download: false, but not a refusal.
            return false;
        }

        return TryValidate(url, folder, name, out request, out problem);
    }

    /// <summary>Applies the same rules to a link that arrived over the pipe as to one typed in a shell.</summary>
    public static bool TryValidate(
        string url,
        string? folder,
        string? name,
        out DownloadCliRequest? request,
        out string? problem)
    {
        request = null;
        problem = null;

        string link = url.Trim();
        string? target = folder?.Trim();
        string? fileName = name?.Trim();

        if (link.Length == 0
            || !Uri.TryCreate(link, UriKind.Absolute, out Uri? parsed)
            || parsed is null)
        {
            problem = "That download link is not an absolute address.";
            return false;
        }

        if (!string.Equals(parsed.Scheme, Uri.UriSchemeHttp, StringComparison.OrdinalIgnoreCase)
            && !string.Equals(parsed.Scheme, Uri.UriSchemeHttps, StringComparison.OrdinalIgnoreCase))
        {
            problem = $"Only http and https links are accepted here; {parsed.Scheme}: is not.";
            return false;
        }

        if (HasControlCharacter(link) || HasControlCharacter(target) || HasControlCharacter(fileName))
        {
            problem = "A download switch contains a control character or a quotation mark.";
            return false;
        }

        if (target is { Length: > 0 } && !Path.IsPathFullyQualified(target))
        {
            problem = $"The {FolderSwitch} folder must be an absolute path.";
            return false;
        }

        if (fileName is { Length: > 0 } && !IsPlainFileName(fileName, out string? nameProblem))
        {
            problem = nameProblem;
            return false;
        }

        request = new DownloadCliRequest(
            link,
            target is { Length: > 0 } ? target : null,
            fileName is { Length: > 0 } ? fileName : null);
        return true;
    }

    /// <summary>The line a second process sends: <c>DOWNLOAD {"url":…,"folder":…,"name":…}</c>.</summary>
    public static string BuildHandoffMessage(DownloadCliRequest request) =>
        $"{HandoffPrefix} {JsonSerializer.Serialize(new HandoffPayload(request.Url, request.Folder, request.FileName))}";

    /// <summary>
    /// The switches that reproduce this request on a new process, quoted so a link with spaces or an
    /// ampersand survives Windows argument parsing. Values are validated to contain no quotation mark.
    /// </summary>
    public static string BuildArguments(DownloadCliRequest request)
    {
        var arguments = new List<string> { DownloadSwitch, Quote(request.Url) };

        if (request.Folder is { Length: > 0 } folder)
        {
            arguments.Add(FolderSwitch);
            arguments.Add(Quote(folder));
        }

        if (request.FileName is { Length: > 0 } name)
        {
            arguments.Add(NameSwitch);
            arguments.Add(Quote(name));
        }

        return string.Join(' ', arguments);
    }

    /// <summary>Reads a hand-off line; anything that is not a valid one is refused, never repaired.</summary>
    public static bool TryParseHandoffMessage(string? message, out DownloadCliRequest? request)
    {
        request = null;

        if (message is null
            || message.Length > MaxHandoffLength
            || !message.StartsWith($"{HandoffPrefix} ", StringComparison.Ordinal))
        {
            return false;
        }

        HandoffPayload? payload;
        try
        {
            payload = JsonSerializer.Deserialize<HandoffPayload>(message[(HandoffPrefix.Length + 1)..], HandoffJson);
        }
        catch (JsonException)
        {
            return false;
        }

        return payload?.Url is { Length: > 0 } url
            && TryValidate(url, payload.Folder, payload.Name, out request, out _);
    }

    private static bool IsSwitch(string argument, string name) =>
        string.Equals(argument, name, StringComparison.OrdinalIgnoreCase);

    private static bool HasValue(IReadOnlyList<string> args, int index) =>
        index < args.Count
        && !string.IsNullOrWhiteSpace(args[index])
        && !args[index].StartsWith("--", StringComparison.Ordinal);

    private static bool HasControlCharacter(string? value)
    {
        if (value is null)
        {
            return false;
        }

        foreach (char character in value)
        {
            // A quotation mark would break the argument line a hand-off process is started with.
            if (character < ' ' || character == '"')
            {
                return true;
            }
        }

        return false;
    }

    /// <summary>Wraps a validated value in quotes; values never contain a quotation mark.</summary>
    private static string Quote(string value) => $"\"{value}\"";

    private static bool IsPlainFileName(string name, out string? problem)
    {
        problem = null;

        if (name is "." or "..")
        {
            problem = $"The {NameSwitch} value must be a file name, not a folder.";
            return false;
        }

        foreach (char character in name)
        {
            if (character < ' ' || character is '/' or '\\' || Path.GetInvalidFileNameChars().Contains(character))
            {
                problem = $"The {NameSwitch} value must be a file name, not a path.";
                return false;
            }
        }

        if (!string.Equals(name.TrimEnd(), name, StringComparison.Ordinal) || name.EndsWith('.'))
        {
            problem = $"The {NameSwitch} value must not end with a space or a dot.";
            return false;
        }

        return true;
    }

    private sealed record HandoffPayload(string? Url, string? Folder, string? Name);
}
