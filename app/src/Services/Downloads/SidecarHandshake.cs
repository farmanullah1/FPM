// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;

namespace PCManager.Services.Downloads;

/// <summary>What came out of the three-line handshake in <c>docs/dev/DOWNLOADS_IPC.md</c>.</summary>
public enum SidecarHandshakeState
{
    /// <summary>The engine said <c>ready</c> to this build's protocol and token.</summary>
    Ready,

    /// <summary>The two sides speak different protocol numbers; never retried silently.</summary>
    ProtocolMismatch,

    /// <summary>The engine refused the token from <c>ipc.json</c>.</summary>
    Unauthorized,

    /// <summary>Nobody answered in time, or the connection closed before the handshake ended.</summary>
    NotRunning,

    /// <summary>The other side sent something the contract does not define.</summary>
    Unexpected,
}

/// <summary>
/// The handshake's outcome and the sentence the user is shown. The message never carries the token:
/// it can be logged and displayed, and a secret in a log is a secret leaked.
/// </summary>
public sealed record SidecarHandshakeResult(SidecarHandshakeState State, string Message)
{
    /// <summary>True only for <see cref="SidecarHandshakeState.Ready"/>.</summary>
    public bool Succeeded => State == SidecarHandshakeState.Ready;

    /// <summary>The sentence for a conversation that finished correctly.</summary>
    public static SidecarHandshakeResult Ready { get; } =
        new(SidecarHandshakeState.Ready, "The download engine is running.");

    /// <summary>
    /// The sentence for two builds that do not agree on the protocol, naming both numbers so the
    /// log shows which side is stale.
    /// </summary>
    public static SidecarHandshakeResult Mismatch(int expected, int actual) =>
        new(
            SidecarHandshakeState.ProtocolMismatch,
            $"FPM speaks protocol {expected} and the download engine speaks protocol {actual}. " +
            "FPM and its download engine are different versions — update FPM.");

    /// <summary>The sentence for an engine that refused the token.</summary>
    public static SidecarHandshakeResult Unauthorized { get; } =
        new(SidecarHandshakeState.Unauthorized, "The download engine refused this session's token.");

    /// <summary>The sentence for an engine that never answered.</summary>
    public static SidecarHandshakeResult NotRunning { get; } =
        new(SidecarHandshakeState.NotRunning, "The download engine did not answer. It is not running.");

    /// <summary>The sentence for a reply outside the contract.</summary>
    public static SidecarHandshakeResult Unexpected { get; } =
        new(SidecarHandshakeState.Unexpected, "The download engine answered outside the protocol.");
}

/// <summary>
/// The client half of the handshake: read <c>hello</c>, answer <c>init</c> with the token, expect
/// <c>ready</c>. It works over a reader and a writer rather than a pipe, so the exact lines can be
/// tested without a Windows pipe — <see cref="NamedPipeSidecarConnector"/> supplies the real ones.
/// </summary>
public static class SidecarHandshake
{
    /// <summary>The contract's 1 MiB ceiling; a longer line is not buffered.</summary>
    public const int MaximumMessageChars = 1024 * 1024;

    /// <summary>
    /// Runs the handshake. Returns the first thing that went wrong instead of throwing, because
    /// every failure here is one the page must show as a sentence.
    /// </summary>
    /// <param name="token">The token read from <c>ipc.json</c>; never logged.</param>
    /// <param name="expectedProtocol">This build's protocol number.</param>
    /// <param name="reader">The engine's lines.</param>
    /// <param name="writer">The engine's input; <c>init</c> goes out here.</param>
    /// <param name="cancellationToken">Ends the wait; the caller owns the timeout.</param>
    public static async Task<SidecarHandshakeResult> RunAsync(
        string token,
        int expectedProtocol,
        TextReader reader,
        TextWriter writer,
        CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(reader);
        ArgumentNullException.ThrowIfNull(writer);

        if (string.IsNullOrEmpty(token))
        {
            return SidecarHandshakeResult.Unauthorized;
        }

        string? hello = await ReadLineAsync(reader, cancellationToken).ConfigureAwait(false);
        if (hello is null)
        {
            return SidecarHandshakeResult.NotRunning;
        }

        if (!TryReadMessage(hello, out JsonElement greeting)
            || !TryReadType(greeting, out string greetType)
            || !string.Equals(greetType, "hello", StringComparison.Ordinal))
        {
            return SidecarHandshakeResult.Unexpected;
        }

        int engineProtocol = ReadProtocol(greeting);

        // The engine announcing another number means the files on disk are from another build;
        // saying so now is better than a command answered `error/protocol` later.
        if (engineProtocol != expectedProtocol)
        {
            return SidecarHandshakeResult.Mismatch(expectedProtocol, engineProtocol);
        }

        string init = JsonSerializer.Serialize(new
        {
            type = "init",
            protocol = expectedProtocol,
            token,
        });

        await writer.WriteLineAsync(init).ConfigureAwait(false);
        await writer.FlushAsync(cancellationToken).ConfigureAwait(false);

        string? answer = await ReadLineAsync(reader, cancellationToken).ConfigureAwait(false);
        if (answer is null)
        {
            return SidecarHandshakeResult.NotRunning;
        }

        if (!TryReadMessage(answer, out JsonElement reply) || !TryReadType(reply, out string replyType))
        {
            return SidecarHandshakeResult.Unexpected;
        }

        if (string.Equals(replyType, "error", StringComparison.Ordinal))
        {
            return ReadError(reply);
        }

        if (!string.Equals(replyType, "ready", StringComparison.Ordinal))
        {
            return SidecarHandshakeResult.Unexpected;
        }

        int answerProtocol = ReadProtocol(reply);

        return answerProtocol == expectedProtocol
            ? SidecarHandshakeResult.Ready
            : SidecarHandshakeResult.Mismatch(expectedProtocol, answerProtocol);
    }

    private static SidecarHandshakeResult ReadError(JsonElement reply)
    {
        string code = reply.TryGetProperty("code", out JsonElement element)
            && element.ValueKind == JsonValueKind.String
                ? element.GetString() ?? string.Empty
                : string.Empty;

        return code switch
        {
            "unauthorized" => SidecarHandshakeResult.Unauthorized,
            "protocol" => new SidecarHandshakeResult(
                SidecarHandshakeState.ProtocolMismatch,
                "FPM and its download engine are different versions — update FPM."),
            _ => SidecarHandshakeResult.Unexpected,
        };
    }

    private static async Task<string?> ReadLineAsync(TextReader reader, CancellationToken cancellationToken)
    {
        string? line = await reader.ReadLineAsync(cancellationToken).ConfigureAwait(false);

        // The engine can only end a line with its own newline; an empty one is not a message, and an
        // unbounded one is refused rather than buffered.
        return string.IsNullOrWhiteSpace(line) || line.Length > MaximumMessageChars ? null : line;
    }

    private static bool TryReadMessage(string line, out JsonElement message)
    {
        message = default;

        try
        {
            using JsonDocument document = JsonDocument.Parse(line);
            if (document.RootElement.ValueKind != JsonValueKind.Object)
            {
                return false;
            }

            // The element outlives the document only through a clone; keep a copy of the root.
            message = document.RootElement.Clone();
            return true;
        }
        catch (JsonException)
        {
            return false;
        }
    }

    private static bool TryReadType(JsonElement message, out string type)
    {
        type = string.Empty;

        if (!message.TryGetProperty("type", out JsonElement element)
            || element.ValueKind != JsonValueKind.String)
        {
            return false;
        }

        type = element.GetString() ?? string.Empty;
        return type.Length > 0;
    }

    private static int ReadProtocol(JsonElement message) =>
        message.TryGetProperty("protocol", out JsonElement element)
        && element.ValueKind == JsonValueKind.Number
        && element.TryGetInt32(out int protocol)
            ? protocol
            // A missing number is not any build's protocol, so it can never equal this one.
            : -1;
}
