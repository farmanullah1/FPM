// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;

namespace PCManager.Core.Downloads;

/// <summary>Which manifest shape a browser reads (V9-83).</summary>
public enum BrowserFamily
{
    /// <summary>Chrome, Edge, Brave, Opera and Vivaldi: one manifest with <c>allowed_origins</c>.</summary>
    Chromium,

    /// <summary>Firefox: its own manifest with <c>allowed_extensions</c>.</summary>
    Firefox,
}

/// <summary>One browser FPM can register the Downloads host with, and the exact key it uses.</summary>
public sealed record BrowserIntegrationTarget(string Browser, BrowserFamily Family, string RegistryKeyPath);

/// <summary>
/// V9-83: the browser integration catalog. Everything here is data and text — the host name, the six
/// per-user keys, the two manifest paths and the manifest bodies — so the registration is reviewable
/// and testable without a registry, a browser or a running app. The service writes exactly these
/// values under <c>HKCU</c> and nowhere else; no manifest ever carries a second origin or extension.
/// </summary>
public static class BrowserIntegration
{
    /// <summary>The native messaging host name every browser looks up.</summary>
    public const string HostName = "com.farmanullah.fpm.downloads";

    /// <summary>The one Firefox add-on id allowed to talk to the host.</summary>
    public const string FirefoxExtensionId = "fpm-downloads@farmanullah.local";

    /// <summary>A Chromium id is exactly 32 letters from a to p, as the browser derives it.</summary>
    public const int ChromiumExtensionIdLength = 32;

    /// <summary>The executable the manifests point at; it must sit beside <c>FPM.exe</c>.</summary>
    public const string HostExecutableName = "fpm-nmhost.exe";

    private const string ChromiumPrefix = "chrome-extension://";

    /// <summary>The six browsers, in the order the page lists them.</summary>
    public static IReadOnlyList<BrowserIntegrationTarget> Targets { get; } =
    [
        new("Google Chrome", BrowserFamily.Chromium, $@"HKCU\Software\Google\Chrome\NativeMessagingHosts\{HostName}"),
        new("Microsoft Edge", BrowserFamily.Chromium, $@"HKCU\Software\Microsoft\Edge\NativeMessagingHosts\{HostName}"),
        new("Brave", BrowserFamily.Chromium, $@"HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\{HostName}"),
        new("Opera", BrowserFamily.Chromium, $@"HKCU\Software\Opera Software\NativeMessagingHosts\{HostName}"),
        new("Vivaldi", BrowserFamily.Chromium, $@"HKCU\Software\Vivaldi\NativeMessagingHosts\{HostName}"),
        new("Firefox", BrowserFamily.Firefox, $@"HKCU\Software\Mozilla\NativeMessagingHosts\{HostName}"),
    ];

    /// <summary>Where both manifests live: <c>%LOCALAPPDATA%\FPM\nmhost</c>.</summary>
    public static string ManifestFolder(string localApplicationData) =>
        Path.Combine(localApplicationData, "FPM", "nmhost");

    /// <summary>The manifest file a browser family reads.</summary>
    public static string ManifestPath(string localApplicationData, BrowserFamily family) =>
        Path.Combine(
            ManifestFolder(localApplicationData),
            family == BrowserFamily.Firefox
                ? $"{HostName}.firefox.json"
                : $"{HostName}.chromium.json");

    /// <summary>True for an id the Chromium browsers would accept: 32 characters, a to p.</summary>
    public static bool IsChromiumExtensionId(string? value) =>
        value is { Length: ChromiumExtensionIdLength }
        && value.All(character => character >= 'a' && character <= 'p');

    /// <summary>The Chromium manifest body; <c>allowed_origins</c> holds exactly one origin.</summary>
    public static string BuildChromiumManifest(string hostPath, string extensionId)
    {
        if (!IsChromiumExtensionId(extensionId))
        {
            throw new ArgumentException(
                "A Chromium extension id is 32 letters from a to p.", nameof(extensionId));
        }

        return JsonSerializer.Serialize(
            new
            {
                name = HostName,
                description = "Farmanullah PC Manager Downloads native messaging host",
                path = hostPath,
                type = "stdio",
                allowed_origins = new[] { $"{ChromiumPrefix}{extensionId}/" },
            },
            ManifestJson) + "\n";
    }

    /// <summary>The Firefox manifest body; <c>allowed_extensions</c> holds exactly the one add-on.</summary>
    public static string BuildFirefoxManifest(string hostPath) =>
        JsonSerializer.Serialize(
            new
            {
                name = HostName,
                description = "Farmanullah PC Manager Downloads native messaging host",
                path = hostPath,
                type = "stdio",
                allowed_extensions = new[] { FirefoxExtensionId },
            },
            ManifestJson) + "\n";

    /// <summary>
    /// Reads the Chromium id back out of a manifest FPM wrote, so the page can show what is
    /// registered instead of asking for the same id again. Anything unexpected reads as null.
    /// </summary>
    public static string? ReadChromiumExtensionId(string? manifest)
    {
        if (string.IsNullOrWhiteSpace(manifest))
        {
            return null;
        }

        try
        {
            using JsonDocument document = JsonDocument.Parse(manifest);

            if (!document.RootElement.TryGetProperty("allowed_origins", out JsonElement origins)
                || origins.ValueKind != JsonValueKind.Array
                || origins.GetArrayLength() != 1)
            {
                return null;
            }

            string? origin = origins[0].GetString();

            if (origin is null
                || !origin.StartsWith(ChromiumPrefix, StringComparison.Ordinal)
                || !origin.EndsWith('/'))
            {
                return null;
            }

            string id = origin[ChromiumPrefix.Length..^1];
            return IsChromiumExtensionId(id) ? id : null;
        }
        catch (JsonException)
        {
            return null;
        }
    }

    private static readonly JsonSerializerOptions ManifestJson = new()
    {
        WriteIndented = true,
    };
}
