// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using PCManager.Core;
using PCManager.Core.Boost;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Boost;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-03: emits the Boost pure logic vectors from the C# oracle (`BoostVisualPolicy`,
/// `TempConsentPolicy`, `BoostPolicy`, `BoostCoordinator`) and fails on a mismatch.
/// </summary>
public sealed class BoostGoldenVectorExporterTests
{
    private const int SchemaVersion = 1;
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    [Fact]
    public void Boost_visual_vector_matches_committed_golden_file()
    {
        ExportOrCompare("boost-visual.json", ArrayJson(VisualVector()));
    }

    [Fact]
    public void Boost_consent_vector_matches_committed_golden_file()
    {
        ExportOrCompare("boost-consent.json", ArrayJson(ConsentVector()));
    }

    [Fact]
    public void Boost_runs_vector_matches_committed_golden_file()
    {
        ExportOrCompare("boost-runs.json", ArrayJson(RunVector()));
    }

    [Fact]
    public void Boost_texts_vector_matches_committed_golden_file()
    {
        ExportOrCompare("boost-texts.json", ArrayJson(TextVector()));
    }

    private static string ArrayJson(JsonObject vector)
    {
        var vectors = new JsonArray { vector };
        return Normalize(vectors.ToJsonString(JsonOptions)) + "\n";
    }

    private static JsonObject VisualVector()
    {
        (string Name, BoostPhase Phase, double Progress, MotionLevel Motion, bool Cancelled)[] cases =
        [
            ("measuringHalf", BoostPhase.Measuring, 0.5, MotionLevel.Full, false),
            ("workingNoDenominator", BoostPhase.Working, double.NaN, MotionLevel.Full, false),
            ("workingReducedProgress", BoostPhase.Working, 0.25, MotionLevel.Reduced, false),
            ("workingNoneMotion", BoostPhase.Working, 0.5, MotionLevel.None, false),
            ("completedFull", BoostPhase.Completed, double.NaN, MotionLevel.Full, false),
            ("completedReduced", BoostPhase.Completed, 0.0, MotionLevel.Reduced, false),
            ("completedNone", BoostPhase.Completed, 0.0, MotionLevel.None, false),
            ("failedFull", BoostPhase.Failed, double.NaN, MotionLevel.Full, false),
            ("idleFull", BoostPhase.Idle, double.NaN, MotionLevel.Full, false),
            ("idleCancelled", BoostPhase.Idle, double.NaN, MotionLevel.Full, true),
            ("idleReduced", BoostPhase.Idle, 0.0, MotionLevel.Reduced, false)
        ];
        var input = new JsonArray();
        var expected = new JsonObject();
        foreach (var item in cases)
        {
            BoostVisual visual = BoostVisualPolicy.For(item.Phase, item.Progress, item.Motion, item.Cancelled);
            input.Add(new JsonObject
            {
                ["name"] = item.Name,
                ["phase"] = item.Phase.ToString(),
                ["progress"] = double.IsNaN(item.Progress) ? null : item.Progress,
                ["motion"] = item.Motion.ToString(),
                ["cancelled"] = item.Cancelled
            });
            expected[item.Name] = new JsonObject
            {
                ["fill"] = visual.Fill.ToString(),
                ["showRocket"] = visual.ShowRocket,
                ["rocketLeaving"] = visual.RocketLeaving,
                ["showCheck"] = visual.ShowCheck,
                ["shake"] = visual.Shake,
                ["showCancel"] = visual.ShowCancel,
                ["label"] = visual.Label,
                ["compactLabel"] = visual.CompactLabel,
                ["progress"] = visual.Progress,
                ["isBusy"] = visual.IsBusy
            };
        }
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "boost-visual",
            ["input"] = new JsonObject { ["cases"] = input },
            ["expected"] = expected,
            ["source"] = "BoostVisualPolicyTests"
        };
    }

    private static JsonObject ConsentVector()
    {
        var input = new JsonObject
        {
            ["choices"] = new JsonArray("Ask", "SafeOnly", "Never"),
            ["plan"] = new JsonArray
            {
                new JsonObject { ["choice"] = "Ask", ["reclaimableBytes"] = 100 },
                new JsonObject { ["choice"] = "Ask", ["reclaimableBytes"] = 0 },
                new JsonObject { ["choice"] = "SafeOnly", ["reclaimableBytes"] = 100 },
                new JsonObject { ["choice"] = "Never", ["reclaimableBytes"] = 100 }
            },
            ["remember"] = new JsonArray
            {
                new JsonObject { ["current"] = "Ask", ["allowed"] = true, ["remember"] = true },
                new JsonObject { ["current"] = "Ask", ["allowed"] = false, ["remember"] = true },
                new JsonObject { ["current"] = "SafeOnly", ["allowed"] = true, ["remember"] = false }
            },
            ["allowsTempCleanup"] = new JsonObject
            {
                ["manualAllowed"] = BoostPolicy.AllowsTempCleanup(BoostTrigger.Manual, true),
                ["manualDenied"] = BoostPolicy.AllowsTempCleanup(BoostTrigger.Manual, false),
                ["automaticAllowed"] = BoostPolicy.AllowsTempCleanup(BoostTrigger.Automatic, true)
            }
        };
        var expected = new JsonObject
        {
            ["plans"] = new JsonArray
            {
                PlanNode(TempConsentChoice.Ask, 100),
                PlanNode(TempConsentChoice.Ask, 0),
                PlanNode(TempConsentChoice.SafeOnly, 100),
                PlanNode(TempConsentChoice.Never, 100)
            },
            ["remembers"] = new JsonArray
            {
                TempConsentPolicy.Remember(TempConsentChoice.Ask, true, true).ToString(),
                TempConsentPolicy.Remember(TempConsentChoice.Ask, false, true).ToString(),
                TempConsentPolicy.Remember(TempConsentChoice.SafeOnly, true, false).ToString()
            },
            ["labels"] = new JsonObject
            {
                ["Ask"] = TempConsentPolicy.Label(TempConsentChoice.Ask),
                ["SafeOnly"] = TempConsentPolicy.Label(TempConsentChoice.SafeOnly),
                ["Never"] = TempConsentPolicy.Label(TempConsentChoice.Never)
            },
            ["shouldAsk"] = new JsonObject
            {
                ["Ask"] = TempConsentPolicy.ShouldAsk(TempConsentChoice.Ask),
                ["SafeOnly"] = TempConsentPolicy.ShouldAsk(TempConsentChoice.SafeOnly),
                ["Never"] = TempConsentPolicy.ShouldAsk(TempConsentChoice.Never)
            },
            ["allowsTemp"] = new JsonObject
            {
                ["Ask"] = TempConsentPolicy.AllowsTemp(TempConsentChoice.Ask),
                ["SafeOnly"] = TempConsentPolicy.AllowsTemp(TempConsentChoice.SafeOnly),
                ["Never"] = TempConsentPolicy.AllowsTemp(TempConsentChoice.Never)
            },
            ["allowsTempCleanup"] = new JsonObject
            {
                ["manualAllowed"] = true,
                ["manualDenied"] = false,
                ["automaticAllowed"] = false
            },
            ["isBusy"] = new JsonObject
            {
                ["idle"] = BoostPolicy.IsBusy(BoostPhase.Idle),
                ["measuring"] = BoostPolicy.IsBusy(BoostPhase.Measuring),
                ["working"] = BoostPolicy.IsBusy(BoostPhase.Working),
                ["completed"] = BoostPolicy.IsBusy(BoostPhase.Completed),
                ["failed"] = BoostPolicy.IsBusy(BoostPhase.Failed)
            },
            ["settleDelaySeconds"] = BoostVisualPolicy.SettleDelay.TotalSeconds
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "boost-consent",
            ["input"] = input,
            ["expected"] = expected,
            ["source"] = "TempConsentPolicy"
        };
    }

    private static JsonObject PlanNode(TempConsentChoice choice, long reclaimable)
    {
        TempConsentDecision decision = TempConsentPolicy.Plan(choice, reclaimable);
        return new JsonObject
        {
            ["choice"] = choice.ToString(),
            ["reclaimableBytes"] = reclaimable,
            ["ask"] = decision.Ask,
            ["allowTemp"] = decision.AllowTemp
        };
    }

    private static JsonObject RunVector()
    {
        var manual = new FakeBoost();
        var manualCoordinator = new BoostCoordinator(manual, new TestLogger());
        manualCoordinator.RunAsync(BoostTrigger.Manual, allowTempCleanup: true).GetAwaiter().GetResult();

        var automatic = new FakeBoost();
        var automaticCoordinator = new BoostCoordinator(automatic, new TestLogger());
        automaticCoordinator.RunAsync(BoostTrigger.Automatic).GetAwaiter().GetResult();

        var declined = new FakeBoost();
        var declinedCoordinator = new BoostCoordinator(declined, new TestLogger());
        declinedCoordinator.RunAsync(BoostTrigger.Manual, allowTempCleanup: false).GetAwaiter().GetResult();

        var failing = new FakeBoost { FailTrim = true };
        var failingCoordinator = new BoostCoordinator(failing, new TestLogger());
        failingCoordinator.RunAsync(BoostTrigger.Manual).GetAwaiter().GetResult();

        var cancelling = new FakeBoost();
        var cancellingCoordinator = new BoostCoordinator(cancelling, new TestLogger());
        Task cancelRun = cancellingCoordinator.RunAsync(BoostTrigger.Manual, allowTempCleanup: true);
        cancellingCoordinator.Cancel();
        cancelRun.GetAwaiter().GetResult();

        var expected = new JsonObject
        {
            ["manual"] = RunNode(manualCoordinator, manual),
            ["automatic"] = RunNode(automaticCoordinator, automatic),
            ["declined"] = RunNode(declinedCoordinator, declined),
            ["failing"] = RunNode(failingCoordinator, failing),
            ["cancelled"] = RunNode(cancellingCoordinator, cancelling)
        };
        return new JsonObject
        {
            ["schema"] = SchemaVersion,
            ["name"] = "boost-runs",
            ["input"] = new JsonObject
            {
                ["before"] = new JsonObject { ["loadPercent"] = 60, ["availableBytes"] = 6UL * 1024 * 1024 * 1024 },
                ["after"] = new JsonObject { ["loadPercent"] = 40, ["availableBytes"] = 10UL * 1024 * 1024 * 1024 },
                ["workingSetsTrimmed"] = 12,
                ["tempBytes"] = 3L * 1024 * 1024
            },
            ["expected"] = expected,
            ["source"] = "BoostCoordinator"
        };
    }

    private static JsonObject RunNode(BoostCoordinator coordinator, FakeBoost boost) =>
        new()
        {
            ["phase"] = coordinator.Phase.ToString(),
            ["headline"] = coordinator.Headline,
            ["resultText"] = coordinator.ResultText,
            ["tempFreedBytes"] = coordinator.TempFreedBytes,
            ["wasCancelled"] = coordinator.WasCancelled,
            ["isBusy"] = coordinator.IsBusy,
            ["trimCalls"] = boost.TrimCalls,
            ["tempCalls"] = boost.TempCalls,
            ["workingSetsTrimmed"] = coordinator.LastResult?.WorkingSetsTrimmed ?? 0,
            ["availableDeltaText"] = coordinator.LastResult?.AvailableDeltaText ?? string.Empty
        };

    private static JsonObject TextVector() =>
        new()
        {
            ["schema"] = SchemaVersion,
            ["name"] = "boost-texts",
            ["input"] = new JsonObject(),
            ["expected"] = new JsonObject
            {
                ["idleLabel"] = BoostVisualPolicy.IdleLabel,
                ["busyLabel"] = BoostVisualPolicy.BusyLabel,
                ["resultLabel"] = BoostVisualPolicy.ResultLabel,
                ["errorLabel"] = BoostVisualPolicy.ErrorLabel,
                ["cancelledLabel"] = BoostVisualPolicy.CancelledLabel,
                ["errorCompactLabel"] = BoostVisualPolicy.ErrorCompactLabel,
                ["initialBoostStatus"] = "0 KB of temporary files released so far.",
                ["initialResultText"] = "Nothing has been optimised yet.",
                ["smartOn"] = "Smart Boost on - memory is trimmed automatically above 75%.",
                ["smartOff"] = "Smart Boost off.",
                ["statusCancelled"] = "Boost cancelled.",
                ["statusFailed"] = "Boost failed — nothing was trimmed.",
                ["statusComplete"] = "Boost complete.",
                ["statusAutomaticComplete"] = "Smart Boost finished.",
                ["consentRememberLabel"] = "Don't ask again for safe temp files",
                ["consentTitle"] = "Temporary-file consent",
                ["consentAllowLabel"] = "Release safe temp files",
                ["consentSkipLabel"] = "Skip temp files this time",
                ["consentCancelLabel"] = "Cancel Boost consent",
                ["smartToggleLabel"] = "Smart boost",
                ["smartToggleTooltip"] = "Trim memory automatically when usage crosses the threshold",
                ["boostButtonTooltip"] = "Trim process working sets and release safe temporary files when allowed",
                ["cardTitle"] = "PC boost",
                ["memoryUsageLabel"] = "Memory usage",
                ["tempFilesLabel"] = "Temporary files"
            },
            ["source"] = "BoostVisualPolicy and HomeViewModel"
        };

    private static string Normalize(string text) => text.Replace("\r\n", "\n", StringComparison.Ordinal);

    private static string GoldenDirectory()
    {
        var directory = new DirectoryInfo(AppContext.BaseDirectory);
        while (directory is not null)
        {
            if (Directory.Exists(Path.Combine(directory.FullName, "contracts", "v1")))
            {
                return Path.Combine(directory.FullName, "contracts", "golden", "fpm-system");
            }
            directory = directory.Parent;
        }
        throw new DirectoryNotFoundException("Could not locate contracts/v1 above AppContext.BaseDirectory.");
    }

    private static void ExportOrCompare(string fileName, string generated)
    {
        string directory = GoldenDirectory();
        string path = Path.Combine(directory, fileName);
        if (Environment.GetEnvironmentVariable("FPM_EXPORT_GOLDEN") == "1")
        {
            Directory.CreateDirectory(directory);
            File.WriteAllText(path, generated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            Assert.True(File.Exists(path));
            return;
        }
        Assert.True(File.Exists(path), $"Golden vector file is missing: {path}. Run the exporter with FPM_EXPORT_GOLDEN=1.");
        Assert.Equal(generated, Normalize(File.ReadAllText(path)));
    }

    private sealed class FakeBoost : IPcBoostService
    {
        public int TrimCalls { get; private set; }
        public int TempCalls { get; private set; }
        public bool FailTrim { get; set; }

        public MemorySnapshot GetMemorySnapshot() => new()
        {
            LoadPercent = 50,
            AvailableBytes = 8UL * 1024 * 1024 * 1024,
            TotalPhysicalBytes = 16UL * 1024 * 1024 * 1024,
        };

        public async Task<MemoryTrimResult> OptimizeAsync(CancellationToken cancellationToken = default)
        {
            TrimCalls++;
            await Task.Delay(20, cancellationToken);

            if (FailTrim)
            {
                throw new InvalidOperationException("trim exploded");
            }

            var before = new MemorySnapshot
            {
                LoadPercent = 60,
                AvailableBytes = 6UL * 1024 * 1024 * 1024,
                TotalPhysicalBytes = 16UL * 1024 * 1024 * 1024,
            };
            var after = new MemorySnapshot
            {
                LoadPercent = 40,
                AvailableBytes = 10UL * 1024 * 1024 * 1024,
                TotalPhysicalBytes = 16UL * 1024 * 1024 * 1024,
            };
            return new MemoryTrimResult { Before = before, After = after, WorkingSetsTrimmed = 12 };
        }

        public Task<long> CleanSafeTempFilesAsync(CancellationToken cancellationToken = default)
        {
            TempCalls++;
            return Task.FromResult(3L * 1024 * 1024);
        }
    }
}
