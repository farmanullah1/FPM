// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json.Nodes;
using PCManager.Core.Android;
using PCManager.Services.Android;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R4-07: pure ADB/Android logic from Core/Android and Services/Android.</summary>
public sealed class AndroidGoldenR407Tests
{
    [Fact]
    public void Adb_core_vectors_match_the_oracle()
    {
        string devicesText =
            "List of devices attached\n" +
            "R58M123456 device product:beyond1q model:SM_G973F device:beyond1q transport_id:3\n" +
            "emulator-5554 device product:sdk_gphone_x86 model:sdk_gphone_x86 device:generic_x86 transport_id:1\n" +
            "4C:12:34 unauthorized usb:1-2 transport_id:4\n" +
            "???????????? no permissions (user in plugdev group); see [http://developer.android.com/tools/device.html]\n" +
            "192.168.1.7:5555 offline transport_id:5\n";
        IReadOnlyList<AdbDevice> devices = AdbParsers.ParseDevices(devicesText);
        var deviceRows = new JsonArray();
        foreach (AdbDevice device in devices)
        {
            deviceRows.Add(new JsonObject
            {
                ["serial"] = device.Serial,
                ["state"] = device.State.ToString(),
                ["rawState"] = device.RawState,
                ["model"] = device.Model,
                ["product"] = device.Product,
                ["device"] = device.Device,
                ["transportId"] = device.TransportId,
                ["connection"] = device.Connection.ToString(),
                ["isUsable"] = device.IsUsable,
                ["displayName"] = device.DisplayName,
                ["stateText"] = device.StateText,
            });
        }

        const string props =
            "[ro.product.brand]: [Google]\n" +
            "[ro.product.manufacturer]: [Google]\n" +
            "[ro.product.model]: [Pixel 7]\n" +
            "[ro.product.device]: [panther]\n" +
            "[ro.build.version.release]: [15]\n" +
            "[ro.build.version.sdk]: [35]\n" +
            "[ro.build.fingerprint]: [google/panther/panther:15/AP4A/12345678:user/release-keys]\n" +
            "[ro.build.version.security_patch]: [2026-11-05]\n" +
            "[ro.build.version.incremental]: [12345678]\n";
        AdbDeviceInfo info = AdbParsers.BuildInfo(
            new AdbDevice("R58M123456", AdbDeviceState.Device, "device", "Pixel 7",
                "panther", "panther", "3", AdbConnectionKind.Usb),
            AdbParsers.ParseGetProp(props));

        const string usersText =
            "Users:\n\tUserInfo{0:Owner:c13} running\n\tUserInfo{10:Work profile:1030} running\n\tUserInfo{11:Guest:404} stopped\n";
        var users = new JsonArray();
        foreach (AdbUser user in AdbParsers.ParseUsers(usersText))
        {
            users.Add(new JsonObject
            {
                ["id"] = user.Id,
                ["name"] = user.Name,
                ["flags"] = user.Flags,
                ["isRunning"] = user.IsRunning,
                ["isWorkProfile"] = user.IsWorkProfile,
            });
        }

        var validCommands = new JsonArray();
        Recipient[] handlers =
        {
            new("start-server", AdbCommand.StartServer()),
            new("kill-server", AdbCommand.KillServer()),
            new("devices", AdbCommand.Devices()),
            new("getprop", AdbCommand.GetProperties("R58M123456")),
            new("list-users", AdbCommand.ListUsers("R58M123456")),
            new("list-all", AdbCommand.ListPackages("R58M123456", 0, PackageListFilter.All)),
            new("list-system", AdbCommand.ListPackages("R58M123456", 10, PackageListFilter.System)),
            new("list-enabled", AdbCommand.ListPackages("R58M123456", 0, PackageListFilter.Enabled)),
            new("list-disabled", AdbCommand.ListPackages("R58M123456", 0, PackageListFilter.Disabled)),
            new("uninstall", AdbCommand.UninstallPackage("R58M123456", "com.example.app", 10)),
            new("disable", AdbCommand.DisablePackage("R58M123456", "com.example.app", 10)),
            new("enable", AdbCommand.EnablePackage("R58M123456", "com.example.app", 10)),
            new("restore", AdbCommand.RestorePackage("R58M123456", "com.example.app", 10)),
            new("pair", AdbCommand.PairWireless("192.168.1.7", 37111, "123456")),
            new("connect", AdbCommand.ConnectWireless("192.168.1.7", 5555)),
            new("disconnect", AdbCommand.DisconnectWireless("192.168.1.7:5555")),
            new("battery", AdbCommand.GetBattery("R58M123456")),
        };
        foreach (Recipient handler in handlers)
        {
            validCommands.Add(new JsonObject
            {
                ["name"] = handler.Name,
                ["args"] = Strings(AdbCommandLine.Build(handler.Command)),
            });
        }

        IReadOnlyList<PackageDependencyWarning> warnings = PackageDependencyWarnings.Build(new[]
        {
            new AndroidPackage("com.example.a", PackageState.Enabled, false, new FpmPackageEntry(
                "com.example.a", "Example A", FpmRemovalTier.Advanced, FpmPackageListSource.BuiltIn,
                new[] { "com.example.b", "com.example.b", " " }, new[] { "com.example.c" }, Array.Empty<string>())),
            new AndroidPackage("com.example.b", PackageState.Disabled, true, null),
        });
        var warningRows = new JsonArray();
        foreach (PackageDependencyWarning warning in warnings)
        {
            warningRows.Add(new JsonObject
            {
                ["kind"] = warning.Kind.ToString(),
                ["packageId"] = warning.PackageId,
                ["relatedIds"] = Strings(warning.RelatedIds),
                ["message"] = warning.Message,
            });
        }

        var packages = new JsonArray();
        foreach (AndroidPackage package in new[]
        {
            new AndroidPackage("com.example.a", PackageState.Enabled, false, new FpmPackageEntry(
                "com.example.a", "Example A", FpmRemovalTier.Advanced, FpmPackageListSource.BuiltIn,
                new[] { "com.example.b" }, new[] { "com.example.c" }, Array.Empty<string>())),
            new AndroidPackage("com.example.b", PackageState.Disabled, true, null),
            new AndroidPackage("com.android.systemui", PackageState.Enabled, true, null),
            new AndroidPackage("com.example.expert", PackageState.Enabled, false, new FpmPackageEntry(
                "com.example.expert", string.Empty, FpmRemovalTier.Expert, FpmPackageListSource.Imported,
                Array.Empty<string>(), Array.Empty<string>(), Array.Empty<string>())),
        })
        {
            packages.Add(new JsonObject
            {
                ["id"] = package.Id,
                ["listText"] = package.ListText,
                ["tierText"] = package.TierText,
                ["description"] = package.Description,
                ["stateText"] = package.StateText,
                ["denylisted"] = package.IsDenylisted(),
                ["selectableNormal"] = package.IsSelectable(false),
                ["selectableExpert"] = package.IsSelectable(true),
            });
        }

        Emit("adb-core.json", "adb-core", new JsonObject
        {
            ["package"] = new JsonObject
            {
                ["version"] = AdbPackage.Version,
                ["archiveName"] = AdbPackage.ArchiveName,
                ["downloadUrl"] = AdbPackage.DownloadUrl,
                ["sha256"] = AdbPackage.Sha256,
                ["archiveBytes"] = AdbPackage.ArchiveBytes,
                ["licenseUrl"] = AdbPackage.LicenseUrl,
                ["licenseNotice"] = AdbPackage.LicenseNotice,
            },
            ["onboarding"] = new JsonObject
            {
                ["Ready"] = AdbOnboarding.For(AdbStatusKind.Ready),
                ["Missing"] = AdbOnboarding.For(AdbStatusKind.Missing),
                ["Unverified"] = AdbOnboarding.For(AdbStatusKind.Unverified),
                ["Declined"] = AdbOnboarding.For(AdbStatusKind.Declined),
                ["DownloadFailed"] = AdbOnboarding.For(AdbStatusKind.DownloadFailed),
                ["ChecksumMismatch"] = AdbOnboarding.For(AdbStatusKind.ChecksumMismatch),
                ["NoDevice"] = AdbOnboarding.For(AdbStatusKind.NoDevice),
                ["Unauthorized"] = AdbOnboarding.For(AdbStatusKind.Unauthorized),
                ["Offline"] = AdbOnboarding.For(AdbStatusKind.Offline),
                ["NoPermissions"] = AdbOnboarding.For(AdbStatusKind.NoPermissions),
                ["ProcessFailed"] = AdbOnboarding.For(AdbStatusKind.ProcessFailed),
            },
            ["validity"] = new JsonObject
            {
                ["serials"] = new JsonArray("R58M123456", "192.168.1.7:5555", "emulator-5554", "4C:12:34", "", "bad serial", "-leading", "a/b")
                    .Select(node => new JsonObject
                    {
                        ["value"] = node!.GetValue<string>(),
                        ["valid"] = AdbCommandLine.IsValidSerial(node.GetValue<string>()),
                    }).Aggregate(new JsonArray(), (array, item) => { array.Add(item); return array; }),
                ["packages"] = new JsonArray("com.example.app", "android", "a.b_c.d2", "", "com..app", "1com.example", "com.Example", "com.example.")
                    .Select(node => new JsonObject
                    {
                        ["value"] = node!.GetValue<string>(),
                        ["valid"] = AdbCommandLine.IsValidPackageId(node.GetValue<string>()),
                    }).Aggregate(new JsonArray(), (array, item) => { array.Add(item); return array; }),
                ["hosts"] = new JsonArray("10.0.0.1", "172.16.0.1", "172.31.255.255", "192.168.1.7", "8.8.8.8", "172.32.0.1", "localhost", "::1", "192.168.1")
                    .Select(node => new JsonObject
                    {
                        ["host"] = node!.GetValue<string>(),
                        ["isPrivate"] = AdbCommandLine.IsPrivateIpAddress(node.GetValue<string>()),
                    }).Aggregate(new JsonArray(), (array, item) => { array.Add(item); return array; }),
            },
            ["devices"] = deviceRows,
            ["info"] = new JsonObject
            {
                ["serial"] = info.Serial,
                ["brand"] = info.Brand,
                ["manufacturer"] = info.Manufacturer,
                ["model"] = info.Model,
                ["device"] = info.Device,
                ["androidVersion"] = info.AndroidVersion,
                ["sdkLevel"] = info.SdkLevel,
                ["buildFingerprint"] = info.BuildFingerprint,
                ["securityPatch"] = info.SecurityPatch,
                ["incremental"] = info.Incremental,
                ["displayName"] = info.DisplayName,
                ["transport"] = info.Transport,
            },
            ["users"] = users,
            ["packageList"] = Strings(AdbParsers.ParsePackageList(
                "package:com.example.b\npackage:com.example.a\npackage:com.example.b\nnoise\n")),
            ["battery"] = new JsonObject
            {
                ["valid"] = AdbParsers.ParseBatteryPercent("  level: 87\n  scale: 100\n"),
                ["outOfRange"] = AdbParsers.ParseBatteryPercent("level: 120\n"),
                ["missing"] = AdbParsers.ParseBatteryPercent("scale: 100\n"),
            },
        }, "Core/Android AdbModels, AdbPackage, AdbParsers");

        Emit("adb-commands.json", "adb-commands", new JsonObject
        {
            ["commands"] = validCommands,
            ["commandErrors"] = new JsonObject
            {
                ["badSerial"] = ErrorOf(() => AdbCommandLine.Build(AdbCommand.GetProperties("bad serial"))),
                ["emptySerial"] = ErrorOf(() => AdbCommandLine.Build(AdbCommand.ListUsers(string.Empty))),
                ["badUserId"] = ErrorOf(() => AdbCommandLine.Build(
                    AdbCommand.ListPackages("R58M123456", -1, PackageListFilter.All))),
                ["badPackage"] = ErrorOf(() => AdbCommandLine.Build(
                    AdbCommand.DisablePackage("R58M123456", "bad package", 0))),
                ["publicHost"] = ErrorOf(() => AdbCommandLine.Build(AdbCommand.ConnectWireless("8.8.8.8", 5555))),
                ["badPort"] = ErrorOf(() => AdbCommandLine.Build(AdbCommand.ConnectWireless("192.168.1.7", 0))),
                ["badCode"] = ErrorOf(() => AdbCommandLine.Build(
                    AdbCommand.PairWireless("192.168.1.7", 37111, "12345a"))),
            },
        }, "Core/Android AdbCommandLine");

        Emit("adb-packages.json", "adb-packages", new JsonObject
        {
            ["denylist"] = new JsonObject
            {
                ["criticalSample"] = new JsonArray("android", "com.android.systemui", "com.miui.home", "com.android.updater")
                    .Select(node => new JsonObject
                    {
                        ["id"] = node!.GetValue<string>(),
                        ["contains"] = PackageDenylist.Contains(node.GetValue<string>()),
                    }).Aggregate(new JsonArray(), (array, item) => { array.Add(item); return array; }),
                ["nonCritical"] = new JsonArray("com.example.app", "com.android.systemui.extra")
                    .Select(node => new JsonObject
                    {
                        ["id"] = node!.GetValue<string>(),
                        ["contains"] = PackageDenylist.Contains(node.GetValue<string>()),
                    }).Aggregate(new JsonArray(), (array, item) => { array.Add(item); return array; }),
                ["message"] = PackageDenylist.Message,
            },
            ["warnings"] = warningRows,
            ["packages"] = packages,
            ["rules"] = new JsonObject
            {
                ["alreadyUninstalled"] = RuleAlready(new AndroidPackage("p", PackageState.Uninstalled, false, null), PackageAction.Uninstall),
                ["alreadyDisabled"] = RuleAlready(new AndroidPackage("p", PackageState.Disabled, false, null), PackageAction.Disable),
                ["alreadyInstalled"] = RuleAlready(new AndroidPackage("p", PackageState.Enabled, false, null), PackageAction.Restore),
                ["alreadyEnabled"] = RuleAlready(new AndroidPackage("p", PackageState.Enabled, false, null), PackageAction.Enable),
                ["summary"] = PackageEngineRules.BuildSummary(new[]
                {
                    new PackageActionResult("a", PackageAction.Disable, PackageAction.Disable, PackageState.Enabled, PackageState.Disabled, PackageResultStatus.Ok, "ok"),
                    new PackageActionResult("b", PackageAction.Disable, PackageAction.Disable, PackageState.Disabled, PackageState.Disabled, PackageResultStatus.Already, "already"),
                    new PackageActionResult("c", PackageAction.Disable, PackageAction.Disable, PackageState.Enabled, null, PackageResultStatus.Failed, "failed"),
                    new PackageActionResult("d", PackageAction.Disable, PackageAction.Disable, PackageState.Enabled, null, PackageResultStatus.BlockedDenylist, "blocked"),
                }),
                ["failureMessages"] = new JsonObject
                {
                    ["cancelled"] = PackageEngineRules.Message(new AdbProcessResult(-1, "", "", Cancelled: true)),
                    ["timedOut"] = PackageEngineRules.Message(new AdbProcessResult(-1, "", "", TimedOut: true)),
                    ["combined"] = PackageEngineRules.Message(new AdbProcessResult(1, " out ", " err ")),
                    ["exitCode"] = PackageEngineRules.Message(new AdbProcessResult(7, "", "")),
                },
                ["disconnect"] = new JsonObject
                {
                    ["offline"] = AdbFailures.IsDeviceDisconnect(new AdbProcessResult(1, "", "error: device offline")),
                    ["closed"] = AdbFailures.IsDeviceDisconnect(new AdbProcessResult(1, "error: closed", "")),
                    ["normalFailure"] = AdbFailures.IsDeviceDisconnect(new AdbProcessResult(1, "", "pm: not found")),
                    ["cancelled"] = AdbFailures.IsDeviceDisconnect(new AdbProcessResult(-1, "", "", Cancelled: true)),
                    ["successWithMarker"] = AdbFailures.IsDeviceDisconnect(new AdbProcessResult(0, "device offline", "")),
                },
            },
        }, "PackageModels, PackageDenylist, PackageDependencyWarnings, PackageEngineRules, AdbFailures");
    }

    [Fact]
    public void Android_catalog_vectors_match_the_oracle()
    {
        FpmPackageLoadResult builtIn = FpmPackageCatalogLoader.LoadEmbedded();
        FpmPackageCatalog catalog = builtIn.Catalog!;
        var tiers = new JsonObject();
        foreach (FpmRemovalTier tier in Enum.GetValues<FpmRemovalTier>())
        {
            tiers[tier.ToString()] = catalog.Count(tier);
        }
        var sources = new JsonObject();
        foreach (FpmPackageListSource source in Enum.GetValues<FpmPackageListSource>())
        {
            sources[source.ToString()] = catalog.Count(source);
        }
        var samples = new JsonArray();
        foreach (string id in new[]
        {
            catalog.Packages[0].Id,
            "com.android.systemui",
            "com.android.settings",
            "com.google.android.gms",
            catalog.Packages[^1].Id,
        })
        {
            FpmPackageEntry? entry = catalog.ById.GetValueOrDefault(id);
            samples.Add(entry is null
                ? new JsonObject { ["id"] = id, ["found"] = false }
                : new JsonObject
                {
                    ["id"] = entry.Id,
                    ["found"] = true,
                    ["description"] = entry.Description,
                    ["tier"] = entry.Tier.ToString(),
                    ["source"] = entry.Source.ToString(),
                    ["dependencies"] = Strings(entry.Dependencies),
                    ["neededBy"] = Strings(entry.NeededBy),
                    ["labels"] = Strings(entry.Labels),
                    ["tierText"] = entry.TierText,
                    ["sourceText"] = entry.SourceText,
                });
        }

        const string uadJson = """
            [
              { "id": "com.example.a", "list": "Oem", "description": "First", "removal": "Recommended", "labels": ["oem"] },
              { "id": "com.example.a", "list": "Oem", "description": "Second", "removal": "Recommended" },
              { "id": "com.example.b", "list": "Aosp", "removal": "Unsafe" },
              { "id": "com.example.c", "description": " Expert ", "removal": "expert", "dependencies": ["com.example.a"], "neededBy": ["com.example.d"] }
            ]
            """;
        FpmPackageParser.TryParseUadList(uadJson, out FpmPackageCatalog? uadCatalog, out string uadError);
        var uadRows = new JsonArray();
        foreach (FpmPackageEntry entry in uadCatalog!.Packages)
        {
            uadRows.Add(new JsonObject
            {
                ["id"] = entry.Id,
                ["description"] = entry.Description,
                ["tier"] = entry.Tier.ToString(),
                ["source"] = entry.Source.ToString(),
                ["dependencies"] = Strings(entry.Dependencies),
                ["neededBy"] = Strings(entry.NeededBy),
                ["labels"] = Strings(entry.Labels),
            });
        }

        FpmPackageCatalog deviceCatalog =
            FpmPackageCatalogLoader.CreateFromDevicePackages(new[] { "com.example.two", "com.example.one", "com.example.two" });

        Emit("adb-catalog.json", "adb-catalog", new JsonObject
        {
            ["builtIn"] = new JsonObject
            {
                ["status"] = builtIn.Status.ToString(),
                ["message"] = builtIn.Message,
                ["version"] = catalog.Version,
                ["sha256"] = catalog.Sha256,
                ["count"] = catalog.Packages.Count,
                ["tiers"] = tiers,
                ["sources"] = sources,
                ["samples"] = samples,
            },
            ["uad"] = new JsonObject
            {
                ["error"] = uadError,
                ["version"] = uadCatalog.Version,
                ["sha256"] = uadCatalog.Sha256,
                ["packages"] = uadRows,
            },
            ["errors"] = new JsonObject
            {
                ["empty"] = TryParse("   "),
                ["noPackages"] = TryParse("{\"version\":\"1.0.0\",\"packages\":[]}"),
                ["missingVersion"] = TryParse("{\"packages\":[{\"id\":\"a.b\",\"tier\":\"Safe\",\"source\":\"BuiltIn\"}]}"),
                ["missingId"] = TryParse("{\"version\":\"1.0.0\",\"packages\":[{\"id\":\"\",\"tier\":\"Safe\",\"source\":\"BuiltIn\"}]}"),
                ["duplicateId"] = TryParse("{\"version\":\"1.0.0\",\"packages\":[{\"id\":\"a.b\",\"tier\":\"Safe\",\"source\":\"BuiltIn\"},{\"id\":\"a.b\",\"tier\":\"Safe\",\"source\":\"BuiltIn\"}]}"),
                ["badTier"] = TryParse("{\"version\":\"1.0.0\",\"packages\":[{\"id\":\"a.b\",\"tier\":\"Bogus\",\"source\":\"BuiltIn\"}]}"),
                ["badSource"] = TryParse("{\"version\":\"1.0.0\",\"packages\":[{\"id\":\"a.b\",\"tier\":\"Safe\",\"source\":\"Bogus\"}]}"),
                ["uadEmpty"] = TryUad("[]"),
                ["uadNotObject"] = TryUad("[1]"),
                ["uadMissingId"] = TryUad("[{\"removal\":\"Safe\"}]"),
                ["uadMissingRemoval"] = TryUad("[{\"id\":\"a.b\"}]"),
                ["uadBadRemoval"] = TryUad("[{\"id\":\"a.b\",\"removal\":\"Bogus\"}]"),
                ["uadBadDescription"] = TryUad("[{\"id\":\"a.b\",\"removal\":\"Safe\",\"description\":3}]"),
                ["uadBadDependencies"] = TryUad("[{\"id\":\"a.b\",\"removal\":\"Safe\",\"dependencies\":\"x\"}]"),
                ["uadBadList"] = TryUad("[{\"id\":\"a.b\",\"removal\":\"Safe\",\"list\":3}]"),
            },
            ["device"] = new JsonObject
            {
                ["version"] = deviceCatalog.Version,
                ["sha256"] = deviceCatalog.Sha256,
                ["packages"] = deviceCatalog.Packages.Select(entry => (JsonNode?)new JsonObject
                {
                    ["id"] = entry.Id,
                    ["tier"] = entry.Tier.ToString(),
                    ["source"] = entry.Source.ToString(),
                }).Aggregate(new JsonArray(), (array, item) => { array.Add(item); return array; }),
                ["summary"] = new JsonObject
                {
                    ["description"] = deviceCatalog.Packages[0].Description,
                    ["dependencies"] = Strings(deviceCatalog.Packages[0].Dependencies),
                    ["labels"] = Strings(deviceCatalog.Packages[0].Labels),
                },
            },
        }, "Core/Android FpmPackageParser, FpmPackageCatalogLoader");
    }

    private sealed record Recipient(string Name, AdbCommand Command);

    private static JsonArray Strings(IEnumerable<string> values) =>
        new(values.Select(value => (JsonNode?)JsonValue.Create(value)).ToArray());

    private static string ErrorOf(Action action)
    {
        try
        {
            action();
            return "no error";
        }
        catch (ArgumentException ex)
        {
            return ex.ParamName is null ? ex.Message : ex.ParamName + ": " + ex.Message;
        }
    }

    private static JsonObject RuleAlready(AndroidPackage package, PackageAction action)
    {
        bool already = PackageEngineRules.AlreadyInState(package, action, out string message);
        bool canApply = PackageEngineRules.CanApply(package, action, out string canMessage);
        return new JsonObject { ["already"] = already, ["message"] = message, ["canApply"] = canApply, ["canMessage"] = canMessage };
    }

    private static string TryParse(string json)
    {
        FpmPackageParser.TryParse(json, out _, out string error);
        return error;
    }

    private static string TryUad(string json)
    {
        FpmPackageParser.TryParseUadList(json, out _, out string error);
        return error;
    }

    private static void Emit(string fileName, string area, JsonObject expected, string source)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = Path.GetFileNameWithoutExtension(fileName),
            ["input"] = new JsonObject { ["area"] = area },
            ["expected"] = expected,
            ["source"] = source,
        };
        GoldenVectorExportIo.ExportOrCompare(fileName, GoldenVectorExportIo.ArrayJson(vector), "fpm-adb");
    }
}
