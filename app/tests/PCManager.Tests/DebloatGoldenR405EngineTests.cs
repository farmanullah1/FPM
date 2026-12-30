// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading;
using System.Threading.Tasks;
using PCManager.Core.Debloat;
using PCManager.Core.Elevation;
using PCManager.Services.Abstractions;
using PCManager.Services.Debloat;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R4-05: debloat engine orchestration, rollback and undo.</summary>
public sealed class DebloatGoldenR405EngineTests
{
    private static readonly JsonSerializerOptions Web = new(JsonSerializerDefaults.Web);

    [Fact]
    public void Engine_vectors_match_the_oracle()
    {
        AddCase("apply-success-undo",
            new[] { "win11debloat.DisableStartRecommended" }, true, "sid:S-1-5-21-333",
            Script.AllSuccess("win11debloat.DisableStartRecommended", "Run restore point text."),
            new OutcomeScript(true, false, false, null, "Created.", new()), true);
        AddCase("mid-run-failure-rollback",
            new[] { "win11debloat.DisableStartRecommended", "win11debloat.DisableDVR" }, true, "",
            Script.WithApplyFailure(
                new[] { "win11debloat.DisableStartRecommended", "win11debloat.DisableDVR" },
                "win11debloat.DisableDVR", "denied by policy"),
            null, true);
        AddCase("already-applied",
            new[] { "win11debloat.DisableStartRecommended" }, true, "",
            Script.AlreadyApplied("win11debloat.DisableStartRecommended"), null, false);
        AddCase("detect-cancelled",
            new[] { "win11debloat.DisableStartRecommended" }, true, "",
            Script.DetectFailure("win11debloat.DisableStartRecommended", true, "declined"), null, false);
        AddCase("detect-failed",
            new[] { "win11debloat.DisableStartRecommended" }, true, "",
            Script.DetectFailure("win11debloat.DisableStartRecommended", false, "boom"), null, false);
        AddCase("restore-created",
            new[] { "win11debloat.DisableTelemetry" }, true, "",
            Script.AllSuccess("win11debloat.DisableTelemetry", "restore ok"),
            new OutcomeScript(true, false, false, null, "", new()), false);
        AddCase("restore-skipped-off",
            new[] { "win11debloat.DisableTelemetry" }, false, "",
            Script.AllSuccess("win11debloat.DisableTelemetry", "restore not called"),
            new OutcomeScript(true, false, false, null, "", new()), false);
        AddCase("restore-skipped-failed",
            new[] { "win11debloat.DisableTelemetry" }, true, "",
            Script.AllSuccess("win11debloat.DisableTelemetry", "restore failed"),
            new OutcomeScript(false, false, false, null, "Restore points are disabled.", new()), false);
        AddCase("nothing-runnable",
            new[] { "missing.id" }, true, "",
            Script.Empty(), null, false);
    }

    private static void AddCase(
        string name,
        string[] tweakIds,
        bool createRestorePoint,
        string targetUser,
        Script script,
        OutcomeScript? restorePoint,
        bool undo)
    {
        string root = Path.Combine(Path.GetTempPath(), "fpm-debloat-golden-" + Guid.NewGuid().ToString("N"));
        string journalDir = Path.Combine(root, "journal");
        string backupDir = Path.Combine(root, "backups");
        var journal = new DebloatJournalStore(journalDir);
        var executor = new FakeExecutor(script);
        var restore = new FakeRestorePoint(restorePoint);
        var engine = new DebloatEngine(executor, restore, new NullLogger(), journal, backupDir);

        DebloatRunRecord returned = engine.ApplyAsync(tweakIds, 22631, true, createRestorePoint, targetUser)
            .GetAwaiter().GetResult();
        DebloatRunRecord? latest = engine.LatestRun();
        DebloatHelperOutcome? undoOutcome = null;
        DebloatHelperOutcome? undoAgain = null;

        if (undo)
        {
            undoOutcome = engine.UndoAsync().GetAwaiter().GetResult();
            undoAgain = engine.UndoAsync().GetAwaiter().GetResult();
        }

        DebloatRunRecord? latestAfter = engine.LatestRun();
        var caseNode = new JsonObject
        {
            ["name"] = name,
            ["input"] = new JsonObject
            {
                ["tweakIds"] = Array(tweakIds),
                ["createRestorePoint"] = createRestorePoint,
                ["targetUser"] = targetUser,
                ["script"] = JsonSerializer.SerializeToNode(script, Web),
                ["restorePoint"] = restorePoint is null ? null : JsonSerializer.SerializeToNode(restorePoint, Web),
                ["undo"] = undo,
            },
            ["expected"] = new JsonObject
            {
                ["returned"] = RecordNode(returned),
                ["latestExists"] = latest is not null,
                ["backupFileExists"] = returned.BackupPath.Length > 0 && File.Exists(returned.BackupPath),
                ["restorePointCalls"] = restore.Calls,
                ["detectCalls"] = Array(executor.DetectCalls),
                ["applyCalls"] = Array(executor.ApplyCalls),
                ["revertCalls"] = RevertCallsNode(executor),
                ["undo"] = undoOutcome is null ? null : OutcomeNode(undoOutcome, returned.RunId),
                ["undoAgain"] = undoAgain is null ? null : OutcomeNode(undoAgain, returned.RunId),
                ["latestAfterUndo"] = latestAfter is null ? null : RecordNode(latestAfter),
            },
        };
        Emit("debloat-engine-" + name + ".json", "debloat-engine-" + name,
            new JsonObject { ["cases"] = new JsonArray(caseNode) }, "DebloatEngine, DebloatJournalStore");

        try
        {
            Directory.Delete(root, recursive: true);
        }
        catch (IOException)
        {
        }
    }

    private static JsonObject RecordNode(DebloatRunRecord record)
    {
        var entries = new JsonArray();
        foreach (DebloatJournalEntry entry in record.Entries)
        {
            entries.Add(new JsonObject
            {
                ["tweakId"] = entry.TweakId,
                ["title"] = entry.Title,
                ["before"] = JsonSerializer.SerializeToNode(entry.Before, Web),
            });
        }

        return new JsonObject
        {
            ["completed"] = record.Completed,
            ["rolledBack"] = record.RolledBack,
            ["undone"] = record.Undone,
            ["failureMessage"] = record.FailureMessage,
            ["restorePointStatus"] = record.RestorePointStatus,
            ["targetUser"] = record.TargetUser,
            ["requiresReboot"] = record.RequiresReboot,
            ["requiresExplorerRestart"] = record.RequiresExplorerRestart,
            ["entries"] = entries,
            ["backupPathEmpty"] = record.BackupPath.Length == 0,
        };
    }

    private static JsonObject OutcomeNode(DebloatHelperOutcome outcome, string runId) => new()
    {
        ["success"] = outcome.Success,
        ["cancelled"] = outcome.Cancelled,
        ["rolledBack"] = outcome.RolledBack,
        ["message"] = outcome.Message.Replace(runId, "<runId>", StringComparison.Ordinal),
    };

    private static JsonArray RevertCallsNode(FakeExecutor executor)
    {
        var calls = new JsonArray();
        foreach ((string tweakId, IReadOnlyList<RegistryValueState> before, string target) in executor.RevertCalls)
        {
            calls.Add(new JsonObject
            {
                ["tweakId"] = tweakId,
                ["before"] = JsonSerializer.SerializeToNode(before, Web),
                ["targetUser"] = target,
            });
        }

        return calls;
    }

    private static JsonArray Array(IEnumerable<string> values) =>
        new(values.Select(value => (JsonNode?)JsonValue.Create(value)).ToArray());

    private static void Emit(string fileName, string area, JsonObject expected, string source)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = System.IO.Path.GetFileNameWithoutExtension(fileName),
            ["input"] = new JsonObject { ["area"] = area },
            ["expected"] = expected,
            ["source"] = source,
        };
        GoldenVectorExportIo.ExportOrCompare(fileName, GoldenVectorExportIo.ArrayJson(vector), "fpm-debloat-win");
    }

    private sealed record OutcomeScript(bool Success, bool Cancelled, bool RolledBack, bool? Detected, string Message, List<RegistryValueState> Values);

    private sealed class Script
    {
        public Dictionary<string, OutcomeScript> Detect { get; } = new(StringComparer.Ordinal);
        public Dictionary<string, OutcomeScript> Apply { get; } = new(StringComparer.Ordinal);
        public Dictionary<string, OutcomeScript> Revert { get; } = new(StringComparer.Ordinal);

        public static Script Empty() => new();

        public static Script AllSuccess(string tweakId, string restoreMessage)
        {
            var script = new Script();
            script.Detect[tweakId] = new OutcomeScript(true, false, false, false, "Not applied.",
                new List<RegistryValueState> { State(tweakId, 1) });
            script.Apply[tweakId] = new OutcomeScript(true, false, false, null, "Applied.", new());
            script.Revert[tweakId] = new OutcomeScript(true, false, false, null, restoreMessage, new());
            return script;
        }

        public static Script WithApplyFailure(IEnumerable<string> ids, string failId, string message)
        {
            var script = new Script();
            foreach (string id in ids)
            {
                script.Detect[id] = new OutcomeScript(true, false, false, false, "Not applied.",
                    new List<RegistryValueState> { State(id, 1) });
                script.Apply[id] = id == failId
                    ? new OutcomeScript(false, false, true, null, message, new())
                    : new OutcomeScript(true, false, false, null, "Applied.", new());
                script.Revert[id] = new OutcomeScript(true, false, false, null, "Restored.", new());
            }

            return script;
        }

        public static Script AlreadyApplied(string tweakId)
        {
            var script = new Script();
            script.Detect[tweakId] = new OutcomeScript(true, false, false, true, "Already applied.", new());
            return script;
        }

        public static Script DetectFailure(string tweakId, bool cancelled, string message)
        {
            var script = new Script();
            script.Detect[tweakId] = new OutcomeScript(false, cancelled, false, null, message, new());
            return script;
        }

        public static Script WithMissingRevert(string ids, string failId)
        {
            var script = new Script();
            foreach (string id in ids.Split(','))
            {
                script.Detect[id] = new OutcomeScript(true, false, false, false, "Not applied.",
                    new List<RegistryValueState> { State(id, 1) });
                script.Apply[id] = id == failId
                    ? new OutcomeScript(false, false, false, null, "failed", new())
                    : new OutcomeScript(true, false, false, null, "Applied.", new());
                script.Revert[id] = new OutcomeScript(false, false, false, null, "undo failed", new());
            }

            return script;
        }

        private static RegistryValueState State(string id, int value) => new()
        {
            Hive = "HKCU", Path = "Software\\Golden\\" + id, Name = "Value",
            Existed = true, ValueType = "DWord", Value = JsonSerializer.SerializeToElement(value),
        };
    }

    private sealed class FakeExecutor : IDebloatExecutor
    {
        private readonly Script _script;
        public List<string> DetectCalls { get; } = new();
        public List<string> ApplyCalls { get; } = new();
        public List<(string TweakId, IReadOnlyList<RegistryValueState> Before, string Target)> RevertCalls { get; } = new();

        public FakeExecutor(Script script) => _script = script;

        public Task<DebloatHelperOutcome> DetectAsync(DebloatTweak tweak, string targetUser = "", CancellationToken cancellationToken = default)
        {
            DetectCalls.Add(tweak.Id);
            return Task.FromResult(Outcome(_script.Detect, tweak.Id));
        }

        public Task<DebloatHelperOutcome> ApplyAsync(DebloatTweak tweak, string targetUser = "", CancellationToken cancellationToken = default)
        {
            ApplyCalls.Add(tweak.Id);
            return Task.FromResult(Outcome(_script.Apply, tweak.Id));
        }

        public Task<DebloatHelperOutcome> RevertAsync(DebloatTweak tweak, IReadOnlyList<RegistryValueState> before, string targetUser = "", CancellationToken cancellationToken = default)
        {
            RevertCalls.Add((tweak.Id, before, targetUser));
            return Task.FromResult(Outcome(_script.Revert, tweak.Id));
        }

        private static DebloatHelperOutcome Outcome(Dictionary<string, OutcomeScript> map, string id)
        {
            if (!map.TryGetValue(id, out OutcomeScript? script))
            {
                throw new InvalidOperationException("No scripted outcome for " + id);
            }

            return new DebloatHelperOutcome
            {
                Success = script.Success,
                Cancelled = script.Cancelled,
                RolledBack = script.RolledBack,
                Detected = script.Detected,
                Message = script.Message,
                Values = script.Values,
            };
        }
    }

    private sealed class FakeRestorePoint : IRestorePointService
    {
        private readonly OutcomeScript? _result;
        public int Calls { get; private set; }

        public FakeRestorePoint(OutcomeScript? result) => _result = result;

        public Task<ElevationOutcome> CreateAsync(CancellationToken cancellationToken = default)
        {
            Calls++;
            if (_result is null)
            {
                return Task.FromResult(ElevationOutcome.Failed("not scripted"));
            }

            return Task.FromResult(new ElevationOutcome(
                _result.Success, _result.Cancelled, 0, 0, 0, _result.Message));
        }
    }

    private sealed class NullLogger : IAppLogger
    {
        public string LogFilePath => "test.log";
        public void Info(string message)
        {
        }

        public void Error(string message, Exception? exception = null)
        {
        }
    }
}
