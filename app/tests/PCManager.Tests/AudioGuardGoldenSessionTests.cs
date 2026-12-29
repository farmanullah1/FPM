// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using Xunit;
using static PCManager.Tests.AudioGuardGoldenSupport;

namespace PCManager.Tests;

/// <summary>Card V10-R4-01: golden vectors for per-app sessions and journal restore.</summary>
public sealed class AudioGuardGoldenSessionTests
{
    [Fact]
    public void Session_mute_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-session-mute.json",
        "controller-session-mute",
        ControllerCase(
            "per-app-mute-restore-user-change-and-ended",
            Setup(
                ("sessions", Array(SessionValue("session-1", "Spotify", false, 55f)))),
            Step("enable"),
            Step("muteApp", ("processName", "Spotify"), ("reason", "Rule fired")),
            Step("raiseReconnected", ("reason", "Earphones reconnected")),
            Step("muteApp", ("processName", "Spotify"), ("reason", "Rule fired")),
            Step("setSession", ("id", "session-1"), ("muted", true), ("volumePercent", 30f)),
            Step("restore"),
            Step("muteApp", ("processName", "Spotify"), ("reason", "Rule fired")),
            Step("setSession", ("id", "session-1"), ("muted", false), ("volumePercent", 55f)),
            Step("muteApp", ("processName", "Spotify"), ("reason", "Rule fired")),
            Step("removeSession", ("id", "session-1")),
            Step("restore")),
        ControllerCase(
            "per-app-mute-skips-unknown-process",
            Setup(
                ("sessions", Array(
                    SessionValue("session-1", "Spotify", false, 55f),
                    SessionValue("", "Spotify", false, 50f)))),
            Step("enable"),
            Step("muteApp", ("processName", " "), ("reason", "Rule fired")),
            Step("muteApp", ("processName", "Zoom"), ("reason", "Rule fired"))));

    [Fact]
    public void Session_guard_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-session-guard.json",
        "controller-session-guard",
        ControllerCase(
            "meeting-guard-skips-capture-app",
            Setup(
                ("sessions", Array(
                    SessionValue("call-1", "Zoom", false, 80f, capture: true),
                    SessionValue("music-1", "Spotify", false, 80f)))),
            Step("enable"),
            Step("setMeetingGuard", ("value", true)),
            Step("muteApp", ("processName", "Zoom"), ("reason", "Rule fired")),
            Step("muteApp", ("processName", "Spotify"), ("reason", "Rule fired"))),
        ControllerCase(
            "meeting-guard-off-allows-capture-app",
            Setup(
                ("meetingGuardEnabled", true),
                ("sessions", Array(SessionValue("call-1", "Zoom", false, 80f, capture: true)))),
            Step("enable"),
            Step("setMeetingGuard", ("value", false)),
            Step("muteApp", ("processName", "Zoom"), ("reason", "Rule fired"))));

    [Fact]
    public void Session_recovery_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-session-recovery.json",
        "controller-session-recovery",
        ControllerCase(
            "session-recovery-starts-and-stops-temp-session",
            Setup(
                ("sessions", Array(SessionValue("session-1", "Spotify", true, 45f))),
                ("journalInitialEntries", Array(JournalEntrySpec(
                    "entry-1", "session-1", 45f, "Crash while muted", isSession: true)))),
            Step("startFromSettings", ("enabled", false))),
        ControllerCase(
            "unavailable-endpoint-entry-kept-and-retried",
            Setup(
                ("endpoints", Array()),
                ("defaultPlaybackEndpointId", "bluetooth-endpoint"),
                ("journalInitialEntries", Array(JournalEntrySpec(
                    "pending-1", "bluetooth-endpoint", 60f,
                    "Earphones disconnected before crash")))),
            Step("enable"),
            Step("setEndpoint", ("id", "bluetooth-endpoint"), ("muted", true), ("volumePercent", 60f)),
            Step("raiseReconnected", ("reason", "Earphones reconnected"))));

    [Fact]
    public void Restore_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-restore.json",
        "controller-restore",
        ControllerCase(
            "restore-targeted-and-all-from-journal",
            Setup(
                ("endpoints", Array(
                    EndpointValue("speaker", true, 70f),
                    EndpointValue("other", true, 50f))),
                ("endpointList", Array()),
                ("journalInitialEntries", Array(
                    JournalEntrySpec("a", "speaker", 70f, "first"),
                    JournalEntrySpec("b", "other", 50f, "second")))),
            Step("restore", ("journalId", "a")),
            Step("restore")),
        ControllerCase(
            "restore-failure-keeps-entry-and-retries",
            Setup(
                ("endpoints", Array(EndpointValue("speaker", true, 70f))),
                ("endpointList", Array()),
                ("failures", Array(FailureValue("endpointRestore", "speaker"))),
                ("journalInitialEntries", Array(JournalEntrySpec(
                    "fail-1", "speaker", 70f, "reason")))),
            Step("restore"),
            Step("setFailure", ("target", "endpointRestore"), ("id", "speaker"), ("fail", false)),
            Step("restore")));
}
