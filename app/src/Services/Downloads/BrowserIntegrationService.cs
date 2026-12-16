// SPDX-License-Identifier: GPL-3.0-or-later
using Microsoft.Win32;
using PCManager.Core.Downloads;

namespace PCManager.Services.Downloads;

/// <summary>The one browser-registry row the page shows: where it points, and whether it exists.</summary>
public sealed record BrowserIntegrationEntry(
    string Browser,
    BrowserFamily Family,
    string RegistryKeyPath,
    string ManifestPath,
    string? RegisteredValue)
{
    /// <summary>Registered only when the key points at the manifest FPM just wrote.</summary>
    public bool IsRegistered => string.Equals(RegisteredValue, ManifestPath, StringComparison.OrdinalIgnoreCase);
}

/// <summary>Everything the page needs to say what is registered right now.</summary>
public sealed record BrowserIntegrationStatus(
    IReadOnlyList<BrowserIntegrationEntry> Browsers,
    string ManifestFolder,
    string HostPath,
    bool HostPresent,
    string? ChromiumExtensionId)
{
    /// <summary>True when at least one browser key points at the manifests FPM writes.</summary>
    public bool AnyRegistered => Browsers.Any(browser => browser.IsRegistered);
}

/// <summary>What an install or a removal did, in the order it did it.</summary>
public sealed record BrowserIntegrationResult(
    bool Succeeded,
    string Message,
    IReadOnlyList<string> Actions);

/// <summary>The two writes the integration needs, so a test can prove them without a registry.</summary>
public interface INativeMessagingRegistry
{
    string? Read(string keyPath);

    void Write(string keyPath, string value);

    bool Delete(string keyPath);
}

/// <summary>What the Downloads page asks of the integration; a fake stands in for it in tests.</summary>
public interface IBrowserIntegrationService
{
    /// <summary>What is registered right now: per browser, the key, the manifest and the value.</summary>
    BrowserIntegrationStatus Read();

    /// <summary>Writes both manifests and the six keys, then reads every value back.</summary>
    BrowserIntegrationResult Install(string extensionId);

    /// <summary>Deletes exactly the keys and manifests the install wrote.</summary>
    BrowserIntegrationResult Remove();
}

/// <summary>
/// V9-83: registers the Downloads host in the per-user hive only. It writes the two manifests and
/// the six browser keys, reads every value back before claiming success, and removes exactly what it
/// wrote — never a parent key, never <c>HKLM</c>, never a key it did not create.
/// </summary>
public sealed class BrowserIntegrationService : IBrowserIntegrationService
{
    private readonly INativeMessagingRegistry _registry;
    private readonly string _manifestFolder;
    private readonly string _hostPath;

    public BrowserIntegrationService()
        : this(
            new HkcuNativeMessagingRegistry(),
            BrowserIntegration.ManifestFolder(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData)))
    {
    }

    public BrowserIntegrationService(
        INativeMessagingRegistry registry,
        string manifestFolder,
        string? hostPath = null)
    {
        _registry = registry;
        _manifestFolder = manifestFolder;
        _hostPath = hostPath ?? DefaultHostPath;
    }

    /// <summary>The host beside <c>FPM.exe</c>; the installer stages it there.</summary>
    public static string DefaultHostPath =>
        Path.Combine(AppContext.BaseDirectory, BrowserIntegration.HostExecutableName);

    /// <inheritdoc />
    public BrowserIntegrationStatus Read()
    {
        string chromiumManifest = Path.Combine(_manifestFolder, $"{BrowserIntegration.HostName}.chromium.json");
        string firefoxManifest = Path.Combine(_manifestFolder, $"{BrowserIntegration.HostName}.firefox.json");

        var browsers = new List<BrowserIntegrationEntry>(BrowserIntegration.Targets.Count);

        foreach (BrowserIntegrationTarget target in BrowserIntegration.Targets)
        {
            string manifest = target.Family == BrowserFamily.Firefox ? firefoxManifest : chromiumManifest;
            browsers.Add(new BrowserIntegrationEntry(
                target.Browser,
                target.Family,
                target.RegistryKeyPath,
                manifest,
                _registry.Read(target.RegistryKeyPath)));
        }

        string host = _hostPath;

        return new BrowserIntegrationStatus(
            browsers,
            _manifestFolder,
            host,
            File.Exists(host),
            ReadExtensionId(chromiumManifest));
    }

    /// <inheritdoc />
    public BrowserIntegrationResult Install(string extensionId)
    {
        string host = _hostPath;

        if (!File.Exists(host))
        {
            return Failure(
                "The native messaging host is not in the application folder. " +
                "Reinstall FPM to restore fpm-nmhost.exe, then try again.");
        }

        string id = extensionId.Trim();

        if (!BrowserIntegration.IsChromiumExtensionId(id))
        {
            return Failure(
                "The Chromium extension id is 32 letters from a to p. " +
                "Open chrome://extensions, turn on Developer mode and copy the id of FPM Downloads Bridge.");
        }

        string chromiumManifest = Path.Combine(_manifestFolder, $"{BrowserIntegration.HostName}.chromium.json");
        string firefoxManifest = Path.Combine(_manifestFolder, $"{BrowserIntegration.HostName}.firefox.json");
        var actions = new List<string>();

        try
        {
            Directory.CreateDirectory(_manifestFolder);

            File.WriteAllText(chromiumManifest, BrowserIntegration.BuildChromiumManifest(host, id));
            File.WriteAllText(firefoxManifest, BrowserIntegration.BuildFirefoxManifest(host));
            actions.Add($"Wrote {chromiumManifest}");
            actions.Add($"Wrote {firefoxManifest}");

            foreach (BrowserIntegrationTarget target in BrowserIntegration.Targets)
            {
                string manifest = target.Family == BrowserFamily.Firefox ? firefoxManifest : chromiumManifest;
                _registry.Write(target.RegistryKeyPath, manifest);

                string? readBack = _registry.Read(target.RegistryKeyPath);
                if (!string.Equals(readBack, manifest, StringComparison.OrdinalIgnoreCase))
                {
                    return Failure(
                        $"{target.Browser} did not keep the value it was given ({target.RegistryKeyPath}). " +
                        "Nothing else was changed; run Remove integration to clean up.",
                        actions);
                }

                actions.Add($"{target.RegistryKeyPath} = {manifest} (read back and verified)");
            }
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or System.Security.SecurityException)
        {
            return Failure($"The integration could not be registered: {ex.Message}", actions);
        }

        return new BrowserIntegrationResult(
            true,
            $"Registered with {BrowserIntegration.Targets.Count} browsers under the current user. " +
            "Remove integration deletes every key this wrote.",
            actions);
    }

    /// <inheritdoc />
    public BrowserIntegrationResult Remove()
    {
        var actions = new List<string>();
        int removedKeys = 0;

        foreach (BrowserIntegrationTarget target in BrowserIntegration.Targets)
        {
            try
            {
                if (_registry.Delete(target.RegistryKeyPath))
                {
                    removedKeys++;
                    actions.Add($"Removed {target.RegistryKeyPath}");
                }
            }
            catch (Exception ex) when (ex is UnauthorizedAccessException or System.Security.SecurityException)
            {
                return Failure($"The key {target.RegistryKeyPath} could not be removed: {ex.Message}", actions);
            }
        }

        int removedFiles = 0;

        if (!StillRegistered(BrowserFamily.Chromium))
        {
            removedFiles += DeleteManifest($"{BrowserIntegration.HostName}.chromium.json", actions);
        }

        if (!StillRegistered(BrowserFamily.Firefox))
        {
            removedFiles += DeleteManifest($"{BrowserIntegration.HostName}.firefox.json", actions);
        }

        if (removedFiles > 0 && Directory.Exists(_manifestFolder))
        {
            try
            {
                if (!Directory.EnumerateFileSystemEntries(_manifestFolder).Any())
                {
                    Directory.Delete(_manifestFolder);
                    actions.Add($"Removed empty folder {_manifestFolder}");
                }
            }
            catch (IOException)
            {
                // A folder another process is using stays; nothing was registered any more.
            }
        }

        string message = removedKeys == 0 && removedFiles == 0
            ? "Nothing was registered, so there was nothing to remove."
            : $"Removed {removedKeys} registry {(removedKeys == 1 ? "key" : "keys")} and " +
              $"{removedFiles} manifest {(removedFiles == 1 ? "file" : "files")}. No browser key was left behind.";

        return new BrowserIntegrationResult(true, message, actions);

        bool StillRegistered(BrowserFamily family)
        {
            foreach (BrowserIntegrationEntry entry in Read().Browsers)
            {
                if (entry.Family == family && entry.RegisteredValue is not null)
                {
                    return true;
                }
            }

            return false;
        }
    }

    private int DeleteManifest(string fileName, List<string> actions)
    {
        string path = Path.Combine(_manifestFolder, fileName);

        if (!File.Exists(path))
        {
            return 0;
        }

        try
        {
            File.Delete(path);
            actions.Add($"Removed {path}");
            return 1;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            actions.Add($"{path} could not be removed: {ex.Message}");
            return 0;
        }
    }

    private static string? ReadExtensionId(string chromiumManifest)
    {
        try
        {
            return File.Exists(chromiumManifest)
                ? BrowserIntegration.ReadChromiumExtensionId(File.ReadAllText(chromiumManifest))
                : null;
        }
        catch (IOException)
        {
            return null;
        }
    }

    private static BrowserIntegrationResult Failure(string message, IReadOnlyList<string>? actions = null) =>
        new(false, message, actions ?? []);
}

/// <summary>
/// The real registry, mapped from the catalog's <c>HKCU\…</c> paths. Any other hive is refused, so a
/// mistyped catalog entry cannot reach <c>HKLM</c>.
/// </summary>
public sealed class HkcuNativeMessagingRegistry : INativeMessagingRegistry
{
    private const string Hive = "HKCU\\";

    /// <inheritdoc />
    public string? Read(string keyPath)
    {
        using RegistryKey? key = Registry.CurrentUser.OpenSubKey(SubKey(keyPath));
        return key?.GetValue(null) as string;
    }

    /// <inheritdoc />
    public void Write(string keyPath, string value)
    {
        using RegistryKey key = Registry.CurrentUser.CreateSubKey(SubKey(keyPath), writable: true)
            ?? throw new InvalidOperationException($"The key {keyPath} could not be created.");

        key.SetValue(null, value, RegistryValueKind.String);
    }

    /// <inheritdoc />
    public bool Delete(string keyPath)
    {
        string subKey = SubKey(keyPath);

        using (RegistryKey? key = Registry.CurrentUser.OpenSubKey(subKey))
        {
            if (key is null)
            {
                return false;
            }
        }

        Registry.CurrentUser.DeleteSubKeyTree(subKey, throwOnMissingSubKey: false);
        return true;
    }

    private static string SubKey(string keyPath) =>
        keyPath.StartsWith(Hive, StringComparison.OrdinalIgnoreCase)
            ? keyPath[Hive.Length..]
            : throw new ArgumentException($"Only {Hive} keys are written here, not '{keyPath}'.", nameof(keyPath));
}
