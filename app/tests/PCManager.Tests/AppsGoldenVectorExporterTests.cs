// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json.Nodes;
using PCManager.Core.Models;
using PCManager.Services.Apps;
using PCManager.Services.Cleanup;
using PCManager.Services.Toolbox;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-10: emits the Apps hub, deep uninstall, app updates, leftover and usage-tracker
/// pure-logic vectors from the C# oracle and fails on a mismatch.
/// </summary>
public sealed class AppsGoldenVectorExporterTests
{
    private static readonly DateTime Now = new(2026, 12, 9, 12, 0, 0, DateTimeKind.Utc);

    [Fact]
    public void Apps_hub_vectors_match_committed_golden_files()
    {
        ProcessInfo P(string name, double cpu, long memory) => new()
        {
            ProcessId = 1, Name = name, CpuPercent = cpu, MemoryBytes = memory
        };
        RunningAppViewModel Row(ProcessInfo info) => new(info, _ => System.Threading.Tasks.Task.CompletedTask);

        var apps = new[] { P("alpha", 2.5, 100), P("Beta", 10.0, 300), P("gamma", 10.0, 300), P("delta", 0.5, 50) }
            .Select(Row).ToArray();

        JsonArray Names(string? search, string? sort) => new(
            AppsViewModel.FilterAndSortProcesses(apps, search, sort)
                .Select(row => (JsonNode?)JsonValue.Create(row.Name)).ToArray());

        var expected = new JsonObject
        {
            ["maxRows"] = 60,
            ["sortOptions"] = new JsonArray("Memory", "CPU", "Name"),
            ["startupFilters"] = new JsonArray("All", "Enabled", "Disabled"),
            ["storeUri"] = "ms-windows-store:",
            ["runningSummary"] = "4 running applications",
            ["filterAndSort"] = new JsonArray(
                new JsonObject { ["case"] = "memory", ["names"] = Names(null, "Memory") },
                new JsonObject { ["case"] = "cpu", ["names"] = Names(null, "CPU") },
                new JsonObject { ["case"] = "name", ["names"] = Names(null, "Name") },
                new JsonObject { ["case"] = "unknown-sort", ["names"] = Names(null, "Other") },
                new JsonObject { ["case"] = "search", ["names"] = Names("ET", "Memory") },
                new JsonObject { ["case"] = "search-blank", ["names"] = Names("   ", "Name") })
        };

        ExportOrCompare("apps-hub.json", "apps-hub", expected,
            "AppsViewModelTests.FilterAndSortProcesses");
    }

    [Fact]
    public void App_updates_vectors_match_committed_golden_files()
    {
        const string table =
            "Name                                             Id                                 Version        Available       Source\r\n" +
            "-------------------------------------------------------------------------------------------------------------------------\r\n" +
            "Amazon Corretto JRE 8 (x86)                      Amazon.Corretto.8.JRE              1.8.0.492      1.8.0.514       winget\r\n" +
            "Antigravity 2.33.0                               Google.Antigravity                 2.33.0         2.38.0          winget\r\n" +
            "19 upgrades available.\r\n";

        JsonNode? Updates(string? output)
        {
            IReadOnlyList<AppUpdateInfo>? updates = WingetOutputParser.Parse(output);
            if (updates is null)
            {
                return null;
            }
            return new JsonArray(updates.Select(update => (JsonNode?)new JsonObject
            {
                ["name"] = update.Name,
                ["id"] = update.Id,
                ["installedVersion"] = update.InstalledVersion,
                ["availableVersion"] = update.AvailableVersion,
                ["source"] = update.Source
            }).ToArray());
        }

        var expected = new JsonObject
        {
            ["listUpgrades"] = new JsonArray(WingetArguments.ListUpgrades.Select(a => (JsonNode?)JsonValue.Create(a)).ToArray()),
            ["upgradeArgs"] = new JsonArray(WingetArguments.Upgrade("Vendor.App & Tool")
                .Select(a => (JsonNode?)JsonValue.Create(a)).ToArray()),
            ["parse"] = new JsonArray(
                new JsonObject { ["case"] = "table", ["updates"] = Updates(table) },
                new JsonObject { ["case"] = "no-header", ["updates"] = Updates("Installing package...\r\nSuccessfully installed\r\n") },
                new JsonObject { ["case"] = "empty", ["updates"] = Updates(string.Empty) },
                new JsonObject { ["case"] = "null", ["updates"] = Updates(null) },
                new JsonObject { ["case"] = "no-upgrades",
                    ["updates"] = Updates("Name  Id  Version  Available  Source\r\n----- ---- ------- --------- ------\r\nNo installed package found matching input criteria.\r\n") }),
            ["availableEmpty"] = AppUpdateScanResult.Available(Array.Empty<AppUpdateInfo>()).Message,
            ["availableTwo"] = AppUpdateScanResult.Available(new[]
            {
                new AppUpdateInfo("A", "Vendor.A", "1.0", "2.0", "winget"),
                new AppUpdateInfo("B", "Vendor.B", "1.0", "1.1", "winget")
            }).Message,
            ["unavailable"] = AppUpdateScanResult.Unavailable("Unavailable — winget not found.").Message
        };

        ExportOrCompare("app-updates.json", "app-updates", expected,
            "AppUpdateTests.Parser_reads_real_winget_table_with_spaces_and_dotted_ids");
    }

    [Fact]
    public void Deep_uninstall_vectors_match_committed_golden_files()
    {
        var apps = new[]
        {
            new InstalledApp { Name = "OldTool", Version = "1.0", Publisher = "Contoso", InstallLocation = @"C:\Apps\Old", SizeBytes = 500, InstallDate = new DateTime(2023, 5, 1), DisplayIcon = @"C:\Apps\Old\old.exe,0" },
            new InstalledApp { Name = "ActiveEditor", Version = "", Publisher = "", InstallLocation = "", SizeBytes = 100, InstallDate = null, DisplayIcon = @"C:\Apps\Active\editor.exe" },
            new InstalledApp { Name = "beta", Version = "2.1", Publisher = "Fabrikam", InstallLocation = @"C:\Apps\Beta", SizeBytes = 500, InstallDate = new DateTime(2024, 1, 31) }
        };
        var lastUsed = new Dictionary<string, DateTime?>
        {
            ["ActiveEditor"] = Now,
            ["OldTool"] = Now.AddDays(-40)
        };
        DateTime? LastUsed(InstalledApp app) => lastUsed.TryGetValue(app.Name, out DateTime? seen) ? seen : null;

        JsonArray Sorted(InstalledAppSort sort) => new(
            InstalledAppOrdering.Sort(apps, sort, LastUsed).Select(app => (JsonNode?)JsonValue.Create(app.Name)).ToArray());

        JsonNode? Date(string? input)
        {
            DateTime? parsed = InstalledAppService.ParseInstallDate(input);
            return parsed is null ? null : JsonValue.Create(parsed.Value.ToString("yyyy-MM-dd"));
        }

        InstalledAppViewModel View(InstalledApp app, DateTime? seen, bool rarely, string? reason, bool tracker) =>
            new(app, _ => System.Threading.Tasks.Task.CompletedTask, null, null, seen, rarely, reason, tracker);

        JsonObject Row(string name, InstalledAppViewModel view) => new()
        {
            ["name"] = name,
            ["versionText"] = view.VersionText,
            ["sizeText"] = view.SizeText,
            ["installDateText"] = view.InstallDateText,
            ["subtitle"] = view.Subtitle,
            ["installLocation"] = view.InstallLocation,
            ["lastUsedText"] = view.LastUsedText,
            ["rarelyUsedReason"] = view.RarelyUsedReason
        };

        var expected = new JsonObject
        {
            ["sortOptions"] = new JsonArray("Size", "Install date", "Last used"),
            ["sort"] = new JsonObject
            {
                ["size"] = Sorted(InstalledAppSort.Size),
                ["installDate"] = Sorted(InstalledAppSort.InstallDate),
                ["lastUsed"] = Sorted(InstalledAppSort.LastUsed),
                ["name"] = Sorted(InstalledAppSort.Name)
            },
            ["parseInstallDate"] = new JsonArray(
                new JsonObject { ["input"] = "20240131", ["date"] = Date("20240131") },
                new JsonObject { ["input"] = "", ["date"] = Date("") },
                new JsonObject { ["input"] = "not-a-date", ["date"] = Date("not-a-date") },
                new JsonObject { ["input"] = "20240231", ["date"] = Date("20240231") }),
            ["rows"] = new JsonArray(
                Row("old", View(apps[0], Now.AddDays(-40), true, "Last observed 40 day(s) ago.", true)),
                Row("active", View(apps[1], Now, false, "   ", true)),
                Row("untracked", View(apps[2], null, false, null, false)))
        };

        ExportOrCompare("deep-uninstall.json", "deep-uninstall", expected,
            "DeepUninstallTests.Install_date_parser_reads_the_registry_yyyyMMdd_shape");
    }

    [Fact]
    public void Appx_vectors_match_committed_golden_files()
    {
        const string json = """
            [
              {"Name":"Contoso.Notes","PackageFullName":"Contoso.Notes_1.0_x64__abc","Version":"1.2.3","Publisher":"Contoso","InstallLocation":"C:\\Apps\\Notes","SignatureKind":"Store","IsFramework":false,"IsResourcePackage":false},
              {"Name":"Framework.X","PackageFullName":"Framework.X_1.0_x64__abc","Version":"1.0","Publisher":"Contoso","SignatureKind":"Store","IsFramework":true,"IsResourcePackage":false},
              {"Name":"Resource.Y","PackageFullName":"Resource.Y_1.0_x64__abc","Version":"1.0","Publisher":"Contoso","SignatureKind":"Store","IsFramework":false,"IsResourcePackage":true},
              {"Name":"System.Z","PackageFullName":"System.Z_1.0_x64__abc","Version":"1.0","Publisher":"Microsoft","SignatureKind":4,"IsFramework":false,"IsResourcePackage":false},
              {"Name":"Microsoft.MicrosoftPCManager","PackageFullName":"Microsoft.MicrosoftPCManager_1.0_x64__abc","Version":"1.0","Publisher":"Microsoft","SignatureKind":"Store","IsFramework":false,"IsResourcePackage":false},
              {"Name":"","PackageFullName":"","Version":"","Publisher":"","SignatureKind":"None","IsFramework":false,"IsResourcePackage":false},
              {"PackageFullName":"Only.Full_1.0_x64__abc","Version":"2.0","Publisher":"","SignatureKind":3,"IsFramework":false,"IsResourcePackage":false}
            ]
            """;

        JsonArray Packages(string? input) => new(
            AppxPackageParser.Parse(input).Select(package => (JsonNode?)new JsonObject
            {
                ["name"] = package.Name,
                ["packageFullName"] = package.PackageFullName,
                ["version"] = package.Version,
                ["publisher"] = package.Publisher,
                ["signatureKind"] = package.SignatureKind,
                ["subtitle"] = package.Subtitle,
                ["canUninstall"] = package.CanUninstall,
                ["isSystem"] = package.IsSystem,
                ["isMicrosoftPcManager"] = package.IsMicrosoftPcManager
            }).ToArray());

        var expected = new JsonObject
        {
            ["parse"] = new JsonArray(
                new JsonObject { ["case"] = "array", ["packages"] = Packages(json) },
                new JsonObject { ["case"] = "single-object",
                    ["packages"] = Packages("{\"Name\":\"Solo.App\",\"PackageFullName\":\"Solo.App_1_x64__x\",\"Version\":\"1.0\",\"SignatureKind\":\"Store\"}") },
                new JsonObject { ["case"] = "invalid", ["packages"] = Packages("{not json") },
                new JsonObject { ["case"] = "empty", ["packages"] = Packages("   ") })
        };

        ExportOrCompare("appx.json", "appx", expected,
            "AppxPackageParserTests");
    }

    [Fact]
    public async System.Threading.Tasks.Task App_leftover_vectors_match_committed_golden_files()
    {
        var scanner = new AppLeftoverScanner(new SafetyGuard(new WhitelistService()), new TestLogger());

        var items = new[]
        {
            new AppLeftoverItem("dir", @"C:\Data\Dir", AppLeftoverKind.Directory, 0, "-", true, "Safe"),
            new AppLeftoverItem("key", @"HKEY_CURRENT_USER\Software\X", AppLeftoverKind.RegistryKey, 0, "0 value(s), 0 subkey(s)", true, "Safe"),
            new AppLeftoverItem("file", @"C:\Data\File.bin", AppLeftoverKind.File, 0, "-", false, "Refused")
        };

        OperationResult cleanEmpty = await scanner.CleanLeftoversAsync(Array.Empty<AppLeftoverItem>(), createRegBackup: false);
        OperationResult exportNone = await scanner.ExportRegBackupAsync(Array.Empty<string>(), "unused.reg");
        OperationResult exportNoFolder = await scanner.ExportRegBackupAsync(new[] { @"HKEY_CURRENT_USER\Software\X" }, "backup.reg");

        var expected = new JsonObject
        {
            ["kindText"] = new JsonArray("Folder", "Registry", "File"),
            ["items"] = new JsonArray(items.Select(item => (JsonNode?)new JsonObject
            {
                ["name"] = item.Name,
                ["kindText"] = item.KindText,
                ["isSafeToRemove"] = item.IsSafeToRemove,
                ["isSelected"] = item.IsSelected,
                ["formattedSize"] = item.FormattedSize,
                ["safetyReason"] = item.SafetyReason
            }).ToArray()),
            ["cleanEmpty"] = new JsonObject { ["success"] = cleanEmpty.Success, ["message"] = cleanEmpty.Message },
            ["exportNone"] = new JsonObject { ["success"] = exportNone.Success, ["message"] = exportNone.Message },
            ["exportNoFolder"] = new JsonObject { ["success"] = exportNoFolder.Success, ["message"] = exportNoFolder.Message }
        };

        ExportOrCompare("app-leftovers.json", "app-leftovers", expected,
            "AppLeftoverScannerTests.CleanLeftoversAsync_EmptyItems_ReturnsOk");
    }

    [Fact]
    public void App_usage_vectors_match_committed_golden_files()
    {
        string folder = Path.Combine(Path.GetTempPath(), "fpm-apps-golden-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(folder);
        try
        {
            string seeded = Path.Combine(folder, "seeded.json");
            File.WriteAllText(seeded,
                "{\"TrackingStartedUtc\":\"2026-11-01T00:00:00Z\",\"LastSeenUtcByKey\":" +
                "{\"visual studio code|c:\\\\apps\\\\vscode\":\"2026-12-09T12:00:00Z\"}}");
            var tracker = new LocalAppUsageTracker(seeded);

            var code = new InstalledApp { Name = "Visual Studio Code", InstallLocation = @"C:\Apps\VSCode", DisplayIcon = @"C:\Apps\VSCode\Code.exe,0" };
            var unseen = new InstalledApp { Name = "RarelyOpenedTool", InstallLocation = @"C:\Apps\Rare", DisplayIcon = @"C:\Apps\Rare\rare.exe" };

            JsonArray Cases()
            {
                var list = new JsonArray();
                (string Name, InstalledApp App, DateTime At)[] cases =
                {
                    ("recent", code, Now.AddDays(5)),
                    ("stale", code, Now.AddDays(31)),
                    ("unseen-early", unseen, Now.AddDays(5)),
                    ("unseen-late", unseen, Now.AddDays(36))
                };
                foreach ((string name, InstalledApp app, DateTime at) in cases)
                {
                    bool rarely = tracker.IsRarelyUsed(app, at, out string reason);
                    list.Add(new JsonObject { ["case"] = name, ["rarely"] = rarely, ["reason"] = reason });
                }
                return list;
            }

            string fresh = Path.Combine(folder, "fresh.json");
            File.WriteAllText(fresh, "{\"TrackingStartedUtc\":\"2026-12-09T12:00:00Z\",\"LastSeenUtcByKey\":{}}");
            var freshTracker = new LocalAppUsageTracker(fresh);
            freshTracker.RecordObservedRunning(new[] { code, unseen }, new[] { "Code" }, Now);
            DateTime? codeSeen = freshTracker.GetLastUsed(code);
            DateTime? unseenSeen = freshTracker.GetLastUsed(unseen);

            var expected = new JsonObject
            {
                ["buildKey"] = new JsonArray(
                    new JsonObject { ["name"] = "Visual Studio Code", ["location"] = @"C:\Apps\VSCode", ["key"] = LocalAppUsageTracker.BuildKey(code) },
                    new JsonObject { ["name"] = "  OldTool ", ["location"] = "  ", ["key"] = LocalAppUsageTracker.BuildKey(unseen) }),
                ["verdicts"] = Cases(),
                ["record"] = new JsonObject
                {
                    ["codeSeen"] = codeSeen?.ToString("yyyy-MM-ddTHH:mm:ssZ"),
                    ["unseenSeen"] = unseenSeen?.ToString("yyyy-MM-ddTHH:mm:ssZ")
                }
            };

            ExportOrCompare("app-usage.json", "app-usage", expected,
                "AppUsageTrackerTests.LocalAppUsageTracker_PersistsObservedApps_AndNeverInventsUnseenDates");
        }
        finally
        {
            try { Directory.Delete(folder, recursive: true); } catch { /* best effort */ }
        }
    }

    private static void ExportOrCompare(string fileName, string behaviour, JsonObject expected, string source)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = behaviour,
            ["input"] = new JsonObject { ["area"] = behaviour },
            ["expected"] = expected,
            ["source"] = "PCManager.Tests.AppsGoldenVectorExporterTests." + source
        };
        GoldenVectorExportIo.ExportOrCompare(fileName, GoldenVectorExportIo.ArrayJson(vector));
    }
}
