// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;

namespace PCManager.Services.Downloads;

/// <summary>
/// The sidecar's discovery file (`%LOCALAPPDATA%\FPM\downloads\ipc.json`), written by
/// <c>fpm-dl.exe</c> when its pipe is listening and deleted on exit. Reading it is how FPM finds the
/// engine instead of guessing a pipe name, and its absence is how FPM knows the engine is not
/// running — see <c>docs/dev/DOWNLOADS_IPC.md</c>.
/// </summary>
public sealed record DownloadsDiscovery(string Pipe, string Token, int ProcessId, int Protocol)
{
    /// <summary>The protocol number this build of FPM speaks (`fpm-dl-ipc::PROTOCOL_VERSION`).</summary>
    public const int SupportedProtocol = 1;

    /// <summary>
    /// True when the other side speaks this build's protocol number. A mismatch is reported to the
    /// user as "different versions — update FPM" and is never retried silently.
    /// </summary>
    public bool SpeaksSupportedProtocol => Protocol == SupportedProtocol;

    /// <summary>
    /// Reads the file, or explains why it could not be used.
    /// </summary>
    /// <param name="path">Full path of <c>ipc.json</c>.</param>
    /// <param name="discovery">The entry when this returns <c>true</c>.</param>
    /// <returns>
    /// <c>false</c> when the engine is not running (no file), when the file is unreadable, or when
    /// its properties are missing or of the wrong type.
    /// </returns>
    public static bool TryLoad(string path, out DownloadsDiscovery? discovery)
    {
        discovery = null;

        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return false;
        }

        string text;

        try
        {
            text = File.ReadAllText(path);
        }
        catch (IOException)
        {
            return false;
        }
        catch (UnauthorizedAccessException)
        {
            return false;
        }

        return TryParse(text, out discovery);
    }

    /// <summary>
    /// Parses the file's text. Kept separate from <see cref="TryLoad"/> so the format can be tested
    /// without touching a disk.
    /// </summary>
    public static bool TryParse(string text, out DownloadsDiscovery? discovery)
    {
        discovery = null;

        if (string.IsNullOrWhiteSpace(text))
        {
            return false;
        }

        try
        {
            using JsonDocument document = JsonDocument.Parse(text);
            JsonElement root = document.RootElement;

            if (root.ValueKind != JsonValueKind.Object
                || !root.TryGetProperty("pipe", out JsonElement pipe) || pipe.ValueKind != JsonValueKind.String
                || !root.TryGetProperty("token", out JsonElement token) || token.ValueKind != JsonValueKind.String
                // `TryGetInt32` throws on a value that is not a JSON number, so the kind is checked
                // first: a file written by hand or by a different tool must not throw here.
                || !root.TryGetProperty("pid", out JsonElement pid) || pid.ValueKind != JsonValueKind.Number
                || !pid.TryGetInt32(out int processId)
                || !root.TryGetProperty("protocol", out JsonElement protocol) || protocol.ValueKind != JsonValueKind.Number
                || !protocol.TryGetInt32(out int version))
            {
                return false;
            }

            string pipeName = pipe.GetString() ?? string.Empty;
            string secret = token.GetString() ?? string.Empty;

            // An empty pipe name or token would make the handshake meaningless, so it is refused
            // here rather than by the engine, which would have to close the connection it just made.
            if (pipeName.Length == 0 || secret.Length == 0)
            {
                return false;
            }

            discovery = new DownloadsDiscovery(pipeName, secret, processId, version);
            return true;
        }
        catch (JsonException)
        {
            return false;
        }
    }
}
