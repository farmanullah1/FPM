// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using Xunit;
using static PCManager.Tests.AudioGuardGoldenSupport;

namespace PCManager.Tests;

/// <summary>Card V10-R4-01: golden vectors for Audio Guard lifecycle, recovery and coexistence.</summary>
public sealed class AudioGuardGoldenControllerTests
{
    [Fact]
    public void Lifecycle_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-lifecycle.json",
        "controller-lifecycle",
        ControllerCase(
            "off-by-default-start-disabled-inert",
            BasicSetup(),
            Step("startFromSettings", ("enabled", false))),
        ControllerCase(
            "enable-watching-disable-off",
            BasicSetup(),
            Step("enable"),
            Step("disable")));

    [Fact]
    public void Coexistence_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-coexistence.json",
        "controller-coexistence",
        ControllerCase(
            "enable-paused-warn-once-resume",
            BasicSetup(guardianRunning: true),
            Step("enable"),
            Step("muteSpeaker", ("reason", "rule"), ("endpointId", "speaker")),
            Step("muteSpeaker", ("reason", "rule"), ("endpointId", "speaker")),
            Step("resume"),
            Step("setGuardianRunning", ("value", false)),
            Step("resume"),
            Step("muteSpeaker", ("reason", "rule"), ("endpointId", "speaker"))),
        ControllerCase(
            "guardian-starting-later-pauses-on-next-action",
            BasicSetup(),
            Step("enable"),
            Step("setGuardianRunning", ("value", true)),
            Step("muteSpeaker", ("reason", "rule"), ("endpointId", "speaker"))));

    [Fact]
    public void Pause_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-pause.json",
        "controller-pause",
        ControllerCase(
            "pause-ignores-disconnects-and-resume-watching",
            Setup(
                ("endpoints", Array(
                    EndpointValue("speaker", false, 70f),
                    EndpointValue("second-speaker", false, 50f))),
                ("endpointList", Array(ListEndpointValue(
                    "speaker", "Speakers (Test Audio)", true, false, true, false))),
                ("defaultPlaybackEndpointId", "speaker")),
            Step("enable"),
            Step("pause"),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("setDefaultPlayback", ("endpointId", "second-speaker")),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("resume")),
        ControllerCase(
            "pause-resume-keeps-muted-state",
            BasicSetup(),
            Step("enable"),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("pause"),
            Step("resume")));

    [Fact]
    public void Recovery_vectors_match_committed_golden_files()
    {
        JsonObject CrashSetup(bool muted, float volume) => BasicSetup(
            speakerMuted: muted,
            speakerVolume: volume,
            includeSpeakerList: false,
            journalEntries: Array(JournalEntrySpec(
                "crash-entry", "speaker", 65f, "Earphones disconnected before crash")));

        EmitControllerCases(
            "controller-recovery.json",
            "controller-recovery",
            ControllerCase(
                "crash-journal-restored-when-disabled",
                CrashSetup(true, 65f),
                Step("startFromSettings", ("enabled", false))),
            ControllerCase(
                "crash-journal-restored-when-enabled",
                CrashSetup(true, 65f),
                Step("enable")));
    }

    [Fact]
    public void Disable_dispose_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-disable-dispose.json",
        "controller-disable-dispose",
        ControllerCase(
            "disable-and-dispose-restore-owned-mutes",
            BasicSetup(),
            Step("enable"),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("disable"),
            Step("enable"),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("dispose")),
        ControllerCase(
            "dispose-off-with-pending-journal-restores",
            BasicSetup(
                speakerMuted: true,
                speakerVolume: 65f,
                includeSpeakerList: false,
                journalEntries: Array(JournalEntrySpec(
                    "pending-1", "speaker", 65f, "Earphones disconnected before crash"))),
            Step("dispose")));

    [Fact]
    public void Blocked_journal_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-blocked-journal.json",
        "controller-blocked-journal",
        ControllerCase(
            "newer-journal-blocks-muting",
            BasicSetup(journalText: "{\"schemaVersion\":99,\"entries\":[]}"),
            Step("enable"),
            Step("raiseDisconnected", ("reason", "Earphones disconnected"))),
        ControllerCase(
            "restore-delay-clamps-to-sixty",
            BasicSetup(),
            Step("setRestoreDelaySeconds", ("value", -5)),
            Step("setRestoreDelaySeconds", ("value", 99))));
}
