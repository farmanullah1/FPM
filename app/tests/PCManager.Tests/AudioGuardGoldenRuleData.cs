// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Tests;

/// <summary>Rule JSON fixtures shared by the Audio Guard rule golden exporter.</summary>
internal static class AudioGuardGoldenRuleData
{
    internal const string SpeakerRules = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "audio.battery-saver",
              "scope": "audio",
              "severity": "info",
              "enabled": true,
              "when": { "all": [ { "fact": "audio.pcsaver.active", "op": "==", "value": true } ] },
              "explain": "The PC battery saver is active.",
              "actsAutomatically": true,
              "audioAction": "mute-speaker"
            },
            {
              "id": "audio.saver-ended",
              "scope": "audio",
              "severity": "info",
              "enabled": true,
              "when": { "all": [ { "fact": "audio.pcsaver.active", "op": "==", "value": false } ] },
              "explain": "The PC battery saver ended.",
              "actsAutomatically": true,
              "audioAction": "unmute-speaker"
            }
          ]
        }
        """;

    internal const string CapRules = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "audio.cap",
              "scope": "audio",
              "severity": "info",
              "enabled": true,
              "when": { "all": [ { "fact": "audio.pcsaver.active", "op": "==", "value": true } ] },
              "explain": "The PC battery saver is active.",
              "actsAutomatically": true,
              "audioAction": "cap-speaker"
            }
          ]
        }
        """;

    internal const string LowBatteryRules = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "audio.earphones-low-battery",
              "scope": "audio",
              "severity": "warning",
              "enabled": true,
              "cooldownSeconds": 900,
              "when": { "all": [ { "fact": "audio.battery.earphones.pct", "op": "<=", "value": 15, "hysteresis": 5 } ] },
              "explain": "Earphone battery is at or below 15%.",
              "actsAutomatically": true,
              "audioAction": "notify"
            }
          ]
        }
        """;

    internal const string DisconnectRules = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "audio.earphones-disconnected",
              "scope": "audio",
              "severity": "warning",
              "enabled": true,
              "cooldownSeconds": 600,
              "when": { "all": [ { "fact": "audio.earphones.connected", "op": "==", "value": false } ] },
              "explain": "Your Bluetooth earphones disconnected; speakers are muted until they reconnect.",
              "actsAutomatically": true,
              "audioAction": "mute-speaker"
            }
          ]
        }
        """;

    internal const string QuietRules = """
        {
          "schemaVersion": 1,
          "rules": [
            {
              "id": "audio.schedule-quiet-hours",
              "scope": "audio",
              "severity": "info",
              "enabled": true,
              "when": { "all": [ { "fact": "audio.quiet.hours.active", "op": "==", "value": true } ] },
              "explain": "Quiet hours are active; speakers are muted.",
              "actsAutomatically": true,
              "audioAction": "mute-speaker"
            }
          ]
        }
        """;
}
