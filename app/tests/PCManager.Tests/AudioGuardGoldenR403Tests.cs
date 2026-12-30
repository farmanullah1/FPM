// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.Generic;
using System.Drawing;
using System.Text.Json.Nodes;
using PCManager.Core.Audio;
using PCManager.Core.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

/// <summary>Golden vectors for V10-R4-03: hotkey parsing, tray state and opt-in sign-in sync.</summary>
public sealed class AudioGuardGoldenR403Tests
{
    private sealed class GoldenRunStore : IRunValueStore
    {
        public Dictionary<string, string> Values { get; } = new(System.StringComparer.Ordinal);
        public bool SetResult { get; set; } = true;
        public bool DeleteResult { get; set; } = true;
        public string? LastDeleted { get; private set; }

        public string? Get(string name) => Values.TryGetValue(name, out string? value) ? value : null;

        public bool Set(string name, string value)
        {
            if (!SetResult)
            {
                return false;
            }

            Values[name] = value;
            return true;
        }

        public bool Delete(string name)
        {
            LastDeleted = name;
            if (!DeleteResult)
            {
                return false;
            }

            Values.Remove(name);
            return true;
        }
    }

    private sealed class GoldenPortable : IPortableModeService
    {
        public bool Blocked { get; set; }
        public PortableModeStatus Status => throw new System.NotSupportedException();
        public bool IsPortable => Blocked;
        public bool AllowsStartupRegistration => !Blocked;
        public string StartupBlockedReason => "Portable mode keeps startup registration off.";
    }

    [Fact]
    public void Hotkey_vectors_match_the_oracle()
    {
        var cases = new JsonArray();
        AddHotkey(cases, "default-chord", "Ctrl+Alt+M", null);
        AddHotkey(cases, "mixed-case-and-spacing", "ctrl + win + 9", null);
        AddHotkey(cases, "missing-modifier", "M", null);
        AddHotkey(cases, "unknown-key", "Ctrl+Nope", null);
        AddHotkey(cases, "empty-text", " ", null);
        AddHotkey(cases, "health-check-conflict", "Ctrl+Alt+Shift+H", null);
        AddHotkey(cases, "capture-conflict", "Ctrl+Shift+M", "Ctrl+Shift+M");
        AddHotkey(cases, "hex-key", "Alt+0x41", null);
        AddHotkey(cases, "two-keys", "Ctrl+A+B", null);
        AddHotkey(cases, "only-modifier", "Ctrl+Alt", null);

        AudioGuardGoldenSupport.EmitWithSource(
            "audio-guard-hotkey.json",
            "audio-guard-hotkey",
            new JsonObject { ["cases"] = cases },
            "AudioGuardHotkey, HotkeyChord, GlobalHotkeys");
    }

    private static void AddHotkey(JsonArray cases, string name, string text, string? capture)
    {
        bool valid = AudioGuardHotkey.TryValidate(text, capture, out HotkeyChord chord, out string error);
        var expected = new JsonObject
        {
            ["valid"] = valid,
            ["modifiers"] = chord.Modifiers,
            ["virtualKey"] = chord.VirtualKey,
            ["display"] = valid ? chord.Display : string.Empty,
            ["error"] = error,
        };
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["text"] = text,
            ["capture"] = capture,
            ["expected"] = expected,
        });
    }

    [Fact]
    public void Tray_vectors_match_the_oracle()
    {
        var cases = new JsonArray();
        AddTray(cases, "watching", AudioGuardState.Watching);
        AddTray(cases, "muted-by-fpm", AudioGuardState.MutedByFpm);
        AddTray(cases, "paused", AudioGuardState.Paused);
        AddTray(cases, "off", AudioGuardState.Off);

        AudioGuardGoldenSupport.EmitWithSource(
            "audio-guard-tray.json",
            "audio-guard-tray",
            new JsonObject { ["cases"] = cases },
            "AudioGuardTray.TooltipFor, AudioGuardTray.ColorFor");
    }

    private static void AddTray(JsonArray cases, string name, AudioGuardState state)
    {
        string tooltip = AudioGuardTray.TooltipFor(state);
        Color color = AudioGuardTray.ColorFor(state);
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["state"] = state.ToString(),
            ["expected"] = new JsonObject
            {
                ["tooltip"] = tooltip,
                ["tooltipLength"] = tooltip.Length,
                ["color"] = new JsonArray(color.R, color.G, color.B),
            },
        });
    }

    [Fact]
    public void Auto_start_vectors_match_the_oracle()
    {
        var cases = new JsonArray();
        AddAutoStart(cases, "enable-writes-run-value", true, false, @"C:\Apps\FPM\FPM.exe",
            null, setResult: true, deleteResult: true);
        AddAutoStart(cases, "disable-deletes-run-value", false, false, @"C:\Apps\FPM\FPM.exe",
            "\"C:\\Apps\\FPM\\FPM.exe\" --background", setResult: true, deleteResult: true);
        AddAutoStart(cases, "disable-delete-failure", false, false, @"C:\Apps\FPM\FPM.exe",
            null, setResult: true, deleteResult: false);
        AddAutoStart(cases, "portable-is-refused", true, true, @"C:\Apps\FPM\FPM.exe",
            null, setResult: true, deleteResult: true);
        AddAutoStart(cases, "missing-executable", true, false, null,
            null, setResult: true, deleteResult: true);
        AddAutoStart(cases, "write-failure", true, false, @"C:\Apps\FPM\FPM.exe",
            null, setResult: false, deleteResult: true);
        AddAutoStart(cases, "path-with-spaces", true, false, @"C:\Program Files\FPM\FPM.exe",
            null, setResult: true, deleteResult: true);

        AudioGuardGoldenSupport.EmitWithSource(
            "audio-guard-autostart.json",
            "audio-guard-autostart",
            new JsonObject { ["runValueName"] = AudioGuardAutoStart.RunValueName, ["cases"] = cases },
            "AudioGuardAutoStart, IRunValueStore");
    }

    private static void AddAutoStart(
        JsonArray cases,
        string name,
        bool enabled,
        bool portableBlocked,
        string? executable,
        string? existing,
        bool setResult,
        bool deleteResult)
    {
        var store = new GoldenRunStore { SetResult = setResult, DeleteResult = deleteResult };
        if (existing is not null)
        {
            store.Values[AudioGuardAutoStart.RunValueName] = existing;
        }

        var portable = new GoldenPortable { Blocked = portableBlocked };
        var autoStart = new AudioGuardAutoStart(store, portable, () => executable);
        OperationResult result = autoStart.Sync(enabled);
        string? stored = store.Get(AudioGuardAutoStart.RunValueName);
        cases.Add(new JsonObject
        {
            ["name"] = name,
            ["enabled"] = enabled,
            ["portableBlocked"] = portableBlocked,
            ["executable"] = executable,
            ["existing"] = existing,
            ["setResult"] = setResult,
            ["deleteResult"] = deleteResult,
            ["expected"] = new JsonObject
            {
                ["success"] = result.Success,
                ["message"] = result.Message,
                ["registered"] = autoStart.IsRegistered(),
                ["stored"] = stored,
                ["deleted"] = store.LastDeleted is not null,
            },
        });
    }
}
