// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json.Nodes;
using Xunit;
using static PCManager.Tests.AudioGuardGoldenSupport;

namespace PCManager.Tests;

/// <summary>Card V10-R4-01: golden vectors for mute, ownership, failures, cap and controller settings.</summary>
public sealed class AudioGuardGoldenMuteTests
{
    [Fact]
    public void Mute_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-mute.json",
        "controller-mute",
        ControllerCase(
            "disconnect-mutes-and-reconnect-restores",
            BasicSetup(),
            Step("enable"),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("raiseReconnected", ("reason", "Earphones reconnected"))),
        ControllerCase(
            "mute-skips-missing-muted-silent",
            BasicSetup(),
            Step("enable"),
            Step("setDefaultPlayback", ("endpointId", null)),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("setDefaultPlayback", ("endpointId", "speaker")),
            Step("setEndpoint", ("id", "speaker"), ("muted", true), ("volumePercent", 70f)),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("setEndpoint", ("id", "speaker"), ("muted", false), ("volumePercent", 0f)),
            Step("raiseDisconnected", ("reason", "Earphones disconnected"))));

    [Fact]
    public void Ownership_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-ownership.json",
        "controller-ownership",
        ControllerCase(
            "user-changed-endpoint-restore-skipped",
            BasicSetup(),
            Step("enable"),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("setEndpoint", ("id", "speaker"), ("muted", false), ("volumePercent", 70f)),
            Step("raiseReconnected", ("reason", "Earphones reconnected"))),
        ControllerCase(
            "user-changed-volume-restore-skipped",
            BasicSetup(),
            Step("enable"),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("setEndpoint", ("id", "speaker"), ("muted", true), ("volumePercent", 40f)),
            Step("raiseReconnected", ("reason", "Earphones reconnected"))));

    [Fact]
    public void Failure_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-failures.json",
        "controller-failures",
        ControllerCase(
            "failed-mute-rolls-back-and-failed-restore-keeps-entry",
            BasicSetup(),
            Step("enable"),
            Step("setFailure", ("target", "endpointMute"), ("id", "speaker"), ("fail", true)),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("setFailure", ("target", "endpointMute"), ("id", "speaker"), ("fail", false)),
            Step("setFailure", ("target", "endpointRestore"), ("id", "speaker"), ("fail", true)),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("raiseReconnected", ("reason", "Earphones reconnected"))));

    [Fact]
    public void Cap_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-cap.json",
        "controller-cap",
        ControllerCase(
            "cap-speaker-success-and-skips",
            BasicSetup(speakerVolume: 80f),
            Step("enable"),
            Step("capSpeaker", ("reason", "Loud"), ("endpointId", "speaker"), ("capPercent", 40f)),
            Step("capSpeaker", ("reason", "Loud"), ("endpointId", "speaker"), ("capPercent", 40f)),
            Step("setEndpoint", ("id", "speaker"), ("muted", true), ("volumePercent", 40f)),
            Step("capSpeaker", ("reason", "Loud"), ("endpointId", "speaker"), ("capPercent", 30f)),
            Step("capSpeaker", ("reason", "Loud"), ("endpointId", " "), ("capPercent", 30f)),
            Step("capSpeaker", ("reason", "Loud"), ("endpointId", "ghost"), ("capPercent", 30f))),
        ControllerCase(
            "cap-failure-rolls-back",
            Setup(
                ("endpoints", Array(EndpointValue("speaker", false, 80f))),
                ("endpointList", Array(ListEndpointValue(
                    "speaker", "Speakers (Test Audio)", true, false, true, false))),
                ("failures", Array(FailureValue("endpointSetVolume", "speaker")))),
            Step("enable"),
            Step("capSpeaker", ("reason", "Loud"), ("endpointId", "speaker"), ("capPercent", 40f))));

    [Fact]
    public void Settings_vectors_match_committed_golden_files() => EmitControllerCases(
        "controller-settings.json",
        "controller-settings",
        ControllerCase(
            "auto-mute-off-and-restore-on-reconnect-off",
            Setup(
                ("endpoints", Array(EndpointValue("speaker", false, 70f))),
                ("endpointList", Array(ListEndpointValue(
                    "speaker", "Speakers (Test Audio)", true, false, true, false))),
                ("autoMuteOnDisconnect", false),
                ("restoreOnReconnect", false)),
            Step("enable"),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("raiseReconnected", ("reason", "Earphones reconnected")),
            Step("setAutoMuteOnDisconnect", ("value", true)),
            Step("raiseDisconnected", ("reason", "Earphones disconnected")),
            Step("raiseReconnected", ("reason", "Earphones reconnected"))));
}
