// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using System.Text.Json.Serialization;
using PCManager.Core.Downloads;
using PCManager.Services.Downloads;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Deserializes every golden JSON file in <c>contracts/v1/</c> shared with
/// <c>rust/crates/ipc/tests/contract_golden.rs</c>, using strict unmapped-member checks so any
/// field rename, addition, or removal fails both test suites.
/// </summary>
public sealed class DownloadsContractGoldenTests
{
    private static readonly JsonSerializerOptions StrictJsonOptions = new()
    {
        PropertyNameCaseInsensitive = false,
        UnmappedMemberHandling = JsonUnmappedMemberHandling.Disallow,
    };

    private static string ContractsV1Directory()
    {
        var dir = new DirectoryInfo(AppContext.BaseDirectory);
        while (dir is not null)
        {
            string candidate = Path.Combine(dir.FullName, "contracts", "v1");
            if (Directory.Exists(candidate))
            {
                return candidate;
            }

            dir = dir.Parent;
        }

        throw new DirectoryNotFoundException("Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }

    private static IReadOnlyDictionary<string, string> ReadGoldenFiles(string subdir)
    {
        string path = Path.Combine(ContractsV1Directory(), subdir);
        string[] files = Directory.GetFiles(path, "*.json");
        Array.Sort(files, StringComparer.Ordinal);
        return files.ToDictionary(
            f => Path.GetFileName(f),
            f => File.ReadAllText(f).Trim(),
            StringComparer.Ordinal);
    }

    private static T DeserializeStrict<T>(string json) =>
        JsonSerializer.Deserialize<T>(json, StrictJsonOptions)
        ?? throw new InvalidOperationException($"Deserializing {typeof(T).Name} returned null.");

    [Fact]
    public async Task AllClientGoldenFilesMatchStrictContract()
    {
        IReadOnlyDictionary<string, string> files = ReadGoldenFiles("client");
        Assert.Equal(8, files.Count);

        DeserializeStrict<InitCommand>(files["init.json"]);
        DeserializeStrict<AddCommand>(files["add.json"]);
        DeserializeStrict<IdCommand>(files["pause.json"]);
        DeserializeStrict<IdCommand>(files["resume.json"]);
        DeserializeStrict<IdCommand>(files["cancel.json"]);
        DeserializeStrict<TypeOnlyCommand>(files["list.json"]);
        DeserializeStrict<LimitsCommand>(files["limits.json"]);
        DeserializeStrict<TypeOnlyCommand>(files["shutdown.json"]);

        // Verify DownloadsClient can also drive its commands against golden server replies.
        IReadOnlyDictionary<string, string> server = ReadGoldenFiles("server");
        var listClient = new DownloadsClient(new GoldenSession(server["items.json"]));
        DownloadsListResult listResult = await listClient.ListAsync();
        Assert.True(listResult.Succeeded);
        Assert.Single(listResult.Items);
    }

    [Fact]
    public async Task AllServerGoldenFilesMatchStrictContract()
    {
        IReadOnlyDictionary<string, string> files = ReadGoldenFiles("server");
        Assert.Equal(11, files.Count);

        var hello = DeserializeStrict<HelloMessage>(files["hello.json"]);
        Assert.Equal(DownloadsDiscovery.SupportedProtocol, hello.Protocol);

        var ready = DeserializeStrict<ReadyMessage>(files["ready.json"]);
        Assert.Equal(DownloadsDiscovery.SupportedProtocol, ready.Protocol);

        DeserializeStrict<IdMessage>(files["added.json"]);
        DeserializeStrict<ItemsMessage>(files["items.json"]);
        DeserializeStrict<StateMessage>(files["state.json"]);
        DeserializeStrict<LimitsMessage>(files["limits.json"]);
        DeserializeStrict<ProgressMessage>(files["progress.json"]);
        DeserializeStrict<CompletedMessage>(files["completed.json"]);
        DeserializeStrict<FailedMessage>(files["failed.json"]);
        DeserializeStrict<ErrorMessage>(files["error.json"]);
        DeserializeStrict<TypeOnlyCommand>(files["bye.json"]);

        // Verify SidecarHandshake accepts the golden hello + ready sequence.
        using var reader = new StringReader($"{files["hello.json"]}\n{files["ready.json"]}\n");
        using var writer = new StringWriter();
        SidecarHandshakeResult handshake = await SidecarHandshake.RunAsync(
            "test-token-placeholder",
            DownloadsDiscovery.SupportedProtocol,
            reader,
            writer,
            CancellationToken.None);
        Assert.True(handshake.Succeeded, handshake.Message);
    }

    [Fact]
    public void DiscoveryGoldenFileMatchesStrictContractAndDownloadsDiscovery()
    {
        IReadOnlyDictionary<string, string> files = ReadGoldenFiles("discovery");
        Assert.Single(files);

        string json = files["ipc.json"];
        var strict = DeserializeStrict<DiscoveryContract>(json);
        Assert.Equal(DownloadsDiscovery.SupportedProtocol, strict.Protocol);

        Assert.True(DownloadsDiscovery.TryParse(json, out DownloadsDiscovery? parsed));
        Assert.NotNull(parsed);
        Assert.Equal(strict.Pipe, parsed.Pipe);
        Assert.Equal(strict.Token, parsed.Token);
        Assert.Equal(strict.Pid, parsed.ProcessId);
        Assert.Equal(strict.Protocol, parsed.Protocol);
    }

    [Fact]
    public void StrictContractRejectsUnknownOrRenamedFields()
    {
        const string mutatedClient = """{"type":"pause","downloadId":"dl-001"}""";
        Assert.Throws<JsonException>(() => DeserializeStrict<IdCommand>(mutatedClient));

        const string mutatedServer = """{"type":"ready","protocol":1,"unexpectedField":true}""";
        Assert.Throws<JsonException>(() => DeserializeStrict<ReadyMessage>(mutatedServer));

        const string mutatedDiscovery = """{"pipe":"\\\\.\\pipe\\x","token":"t","pid":1,"protocol":1,"extra":1}""";
        Assert.Throws<JsonException>(() => DeserializeStrict<DiscoveryContract>(mutatedDiscovery));
    }

    private sealed class GoldenSession(params string[] replies) : ISidecarSession
    {
        private readonly Queue<string> _replies = new(replies);

        public Task SendLineAsync(string line, CancellationToken cancellationToken) => Task.CompletedTask;

        public Task<string?> ReadLineAsync(CancellationToken cancellationToken) =>
            Task.FromResult(_replies.Count > 0 ? _replies.Dequeue() : null);

        public ValueTask DisposeAsync() => ValueTask.CompletedTask;

        public void Dispose() { }
    }

    private sealed record TypeOnlyCommand([property: JsonPropertyName("type"), JsonRequired] string Type);

    private sealed record InitCommand(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("protocol"), JsonRequired] int Protocol,
        [property: JsonPropertyName("token"), JsonRequired] string Token);

    private sealed record AddCommand(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("url"), JsonRequired] string Url,
        [property: JsonPropertyName("dir"), JsonRequired] string Dir,
        [property: JsonPropertyName("name")] string? Name,
        [property: JsonPropertyName("checksum")] string? Checksum,
        [property: JsonPropertyName("kind"), JsonRequired] string Kind,
        [property: JsonPropertyName("connections")] int? Connections);

    private sealed record IdCommand(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("id"), JsonRequired] string Id);

    private sealed record LimitsCommand(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("maxConnections")] int? MaxConnections,
        [property: JsonPropertyName("maxBytesPerSecond")] long? MaxBytesPerSecond);

    private sealed record HelloMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("protocol"), JsonRequired] int Protocol,
        [property: JsonPropertyName("version"), JsonRequired] string Version);

    private sealed record ReadyMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("protocol"), JsonRequired] int Protocol);

    private sealed record IdMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("id"), JsonRequired] string Id);

    private sealed record DownloadItemContract(
        [property: JsonPropertyName("id"), JsonRequired] string Id,
        [property: JsonPropertyName("url"), JsonRequired] string Url,
        [property: JsonPropertyName("dir"), JsonRequired] string Dir,
        [property: JsonPropertyName("name")] string? Name,
        [property: JsonPropertyName("kind"), JsonRequired] string Kind,
        [property: JsonPropertyName("state"), JsonRequired] string State,
        [property: JsonPropertyName("received"), JsonRequired] long Received,
        [property: JsonPropertyName("total")] long? Total);

    private sealed record ItemsMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("items"), JsonRequired] IReadOnlyList<DownloadItemContract> Items);

    private sealed record StateMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("id"), JsonRequired] string Id,
        [property: JsonPropertyName("state"), JsonRequired] string State);

    private sealed record LimitsMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("maxConnections"), JsonRequired] int MaxConnections,
        [property: JsonPropertyName("maxBytesPerSecond"), JsonRequired] long MaxBytesPerSecond);

    private sealed record ProgressMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("id"), JsonRequired] string Id,
        [property: JsonPropertyName("received"), JsonRequired] long Received,
        [property: JsonPropertyName("total")] long? Total,
        [property: JsonPropertyName("bytesPerSecond"), JsonRequired] long BytesPerSecond,
        [property: JsonPropertyName("connections"), JsonRequired] int Connections,
        [property: JsonPropertyName("state"), JsonRequired] string State);

    private sealed record CompletedMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("id"), JsonRequired] string Id,
        [property: JsonPropertyName("path"), JsonRequired] string Path,
        [property: JsonPropertyName("bytes"), JsonRequired] long Bytes,
        [property: JsonPropertyName("sha256"), JsonRequired] string Sha256);

    private sealed record FailedMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("id"), JsonRequired] string Id,
        [property: JsonPropertyName("code"), JsonRequired] string Code,
        [property: JsonPropertyName("message"), JsonRequired] string Message);

    private sealed record ErrorMessage(
        [property: JsonPropertyName("type"), JsonRequired] string Type,
        [property: JsonPropertyName("code"), JsonRequired] string Code,
        [property: JsonPropertyName("message"), JsonRequired] string Message);

    private sealed record DiscoveryContract(
        [property: JsonPropertyName("pipe"), JsonRequired] string Pipe,
        [property: JsonPropertyName("token"), JsonRequired] string Token,
        [property: JsonPropertyName("pid"), JsonRequired] int Pid,
        [property: JsonPropertyName("protocol"), JsonRequired] int Protocol);
}
