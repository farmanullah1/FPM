// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core;
using PCManager.Core.Diagnostics;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R1-01: emits the identity, redaction and domain-validator golden vectors from the C#
/// oracle and fails when a committed file in <c>contracts/golden/fpm-core/</c> differs. Set
/// <c>FPM_EXPORT_GOLDEN=1</c> to regenerate the files.
/// </summary>
public sealed class CoreGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void Identity_vectors_match_committed_golden_file()
        => ExportOrCompare("identity.json", BuildIdentityVectors());

    [Fact]
    public void Redaction_vectors_match_committed_golden_file()
        => ExportOrCompare("redaction.json", BuildRedactionVectors());

    [Fact]
    public void DomainValidator_vectors_match_committed_golden_file()
        => ExportOrCompare("domain-validator.json", BuildDomainValidatorVectors());

    private static void ExportOrCompare(string fileName, string generated)
    {
        string path = Path.Combine(ContractsGoldenDirectory(), "fpm-core", fileName);
        if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
        {
            Directory.CreateDirectory(Path.GetDirectoryName(path)!);
            File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            Assert.True(File.Exists(path));
            return;
        }

        Assert.True(File.Exists(path), $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
        Assert.Equal(generated, Normalize(File.ReadAllText(path)));
    }

    private static string BuildIdentityVectors()
    {
        var vectors = new JsonArray
        {
            Vector(
                "author-info-identity",
                new JsonObject { ["operation"] = "authorInfo" },
                new JsonObject
                {
                    ["name"] = AuthorInfo.Name,
                    ["title"] = AuthorInfo.Title,
                    ["portfolio"] = AuthorInfo.Portfolio,
                    ["linkedin"] = AuthorInfo.LinkedIn,
                    ["github"] = AuthorInfo.GitHub,
                    ["repository"] = AuthorInfo.Repository,
                    ["email"] = AuthorInfo.Email,
                },
                Source(nameof(CoreGoldenTests.AuthorInfo_has_expected_identity_and_owner_email))),
            Vector(
                "app-info-identity",
                new JsonObject { ["operation"] = "appInfo" },
                new JsonObject
                {
                    ["productName"] = AppInfo.ProductName,
                    ["productSubtitle"] = AppInfo.ProductSubtitle,
                    ["appUserModelId"] = AppInfo.AppUserModelId,
                    ["singleInstanceMutexName"] = AppInfo.SingleInstanceMutexName,
                    ["dataFolderName"] = AppInfo.DataFolderName,
                    ["runValueName"] = AppInfo.RunValueName,
                    ["runKeyPath"] = AppInfo.RunKeyPath,
                    ["registryRootKey"] = AppInfo.RegistryRootKey,
                    ["legacyDataFolderName"] = AppInfo.LegacyDataFolderName,
                    ["legacySingleInstanceMutexName"] = AppInfo.LegacySingleInstanceMutexName,
                },
                Source(nameof(CoreGoldenTests.AppInfo_has_expected_identity_and_protected_processes))),
        };

        int protectedIndex = 0;
        foreach (string name in new[] { "FPM", "FPM.Custom", "mspcmanager", "MSPCManagerExtra", "explorer", "notepad", "" })
        {
            vectors.Add(Vector(
                $"protected-process-{protectedIndex}-{Slug(name)}",
                new JsonObject { ["operation"] = "protectedProcess", ["name"] = name },
                new JsonObject { ["result"] = AppInfo.IsProtectedProcessName(name) },
                Source(nameof(CoreGoldenTests.AppInfo_has_expected_identity_and_protected_processes))));
            protectedIndex++;
        }

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static string BuildRedactionVectors()
    {
        (string Name, string Value)[] cases =
        [
            ("windows-user-profile", @"Failed reading C:\Users\alice\Documents\secret.txt"),
            ("posix-home", "/home/alice/.config/fpm.log"),
            ("macos-users", "/Users/alice/Library/Logs/fpm.log"),
            ("windows-lowercase-drive-mixed-user", @"c:\users\Alice\AppData\Local\FPM\settings.json"),
            ("multiple-lines", "line1 C:\\Users\\alice\\a.txt\nline2 /home/alice/b.txt"),
            ("empty-value", string.Empty),
        ];

        var vectors = new JsonArray();
        foreach ((string name, string value) in cases)
        {
            vectors.Add(Vector(
                $"redact-text-{name}",
                new JsonObject { ["value"] = value },
                new JsonObject { ["redacted"] = CrashReportFormatter.RedactText(value) },
                Source(nameof(CoreGoldenTests.CrashReportFormatter_redacts_user_folders_in_text))));
        }

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static string BuildDomainValidatorVectors()
    {
        string[] domains =
        [
            "ads.example.com",
            "UPPER.EXAMPLE.COM",
            "a-b.example.co",
            "localhost",
            "*.example.com",
            "https://example.com",
            "-bad.example.com",
            "bad-.example.com",
            "a..com",
            new string('a', 64) + ".com",
        ];
        var vectors = new JsonArray();
        int domainIndex = 0;
        foreach (string domain in domains)
        {
            vectors.Add(Vector(
                $"domain-{domainIndex}-{Slug(domain)}",
                new JsonObject { ["domain"] = domain },
                new JsonObject { ["valid"] = HostsDomainValidator.IsValid(domain) },
                Source(nameof(CoreGoldenTests.HostsDomainValidator_accepts_valid_and_refuses_invalid_domains))));
            domainIndex++;
        }

        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject Vector(string name, JsonObject input, JsonObject expected, string source) =>
        new()
        {
            ["schema"] = SchemaVersion,
            ["name"] = name,
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = source,
        };

    private static string Source(string testMethod) => $"{nameof(CoreGoldenTests)}.{testMethod}";

    private static string Slug(string value)
    {
        string slug = new(value.Select(c => char.IsAsciiLetterOrDigit(c) ? char.ToLowerInvariant(c) : '-').ToArray());
        while (slug.Contains("--", StringComparison.Ordinal))
        {
            slug = slug.Replace("--", "-", StringComparison.Ordinal);
        }
        slug = slug.Trim('-');
        return slug.Length == 0 ? "blank" : slug;
    }

    private static string Normalize(string text) => text.Replace("\r\n", "\n", StringComparison.Ordinal);

    private static string ContractsGoldenDirectory()
    {
        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            if (Directory.Exists(Path.Combine(directory.FullName, "contracts", "v1")))
            {
                return Path.Combine(directory.FullName, "contracts", "golden");
            }
            directory = directory.Parent;
        }
        throw new DirectoryNotFoundException("Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }
}
