// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.Json.Nodes;
using PCManager.Core.Audio;
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

/// <summary>Card V10-R4-02: golden vectors for quiet hours, battery reading and audio facts.</summary>
public sealed class AudioGuardGoldenPowerTests
{
    private const string SourceText =
        "AudioQuietHours, BatteryReader, AudioGuardFactSource, PowerSnapshot";

    private sealed class FakeBatterySource : IBluetoothBatteryDeviceSource
    {
        public List<BluetoothBatteryDevice> Devices { get; } = new();
        public bool Throw { get; set; }

        public IReadOnlyList<BluetoothBatteryDevice> Enumerate() =>
            Throw ? throw new InvalidOperationException("test") : Devices.ToArray();
    }

    private static JsonNode? NullableNumber(int? value) =>
        value is { } present ? JsonValue.Create(present) : null;

    private static JsonNode? NullableFloat(float? value) =>
        value is { } present ? JsonValue.Create(present) : null;

    private static JsonNode? NullableBool(bool? value) =>
        value is { } present ? JsonValue.Create(present) : null;

    private static JsonArray DayArray(IEnumerable<DayOfWeek> days) =>
        new(days.OrderBy(day => (int)day).Select(day => JsonValue.Create((int)day)).ToArray());

    private static DateTimeOffset Moment(int weekday, int minutes)
    {
        int day = 20 + weekday; // 2026-12-20 is a Sunday.
        return new DateTimeOffset(2026, 12, day, minutes / 60, minutes % 60, 0, TimeSpan.Zero);
    }

    private static JsonObject QuietCase(
        string name,
        bool enabled,
        int start,
        int end,
        DayOfWeek[] days,
        params (int Weekday, int Minutes)[] moments)
    {
        var quiet = new AudioQuietHours(
            enabled,
            new TimeOnly(start / 60, start % 60),
            new TimeOnly(end / 60, end % 60),
            days.ToHashSet());
        var results = new JsonArray();
        foreach ((int weekday, int minutes) in moments)
        {
            results.Add(new JsonObject
            {
                ["weekday"] = weekday,
                ["minutes"] = minutes,
                ["active"] = quiet.IsActive(Moment(weekday, minutes)),
            });
        }

        return new JsonObject
        {
            ["name"] = name,
            ["enabled"] = enabled,
            ["start"] = start,
            ["end"] = end,
            ["days"] = DayArray(days),
            ["moments"] = results,
        };
    }

    [Fact]
    public void Quiet_hours_vectors_match_committed_golden_files()
    {
        DayOfWeek[] weekdays =
        {
            DayOfWeek.Monday, DayOfWeek.Tuesday, DayOfWeek.Wednesday,
            DayOfWeek.Thursday, DayOfWeek.Friday,
        };
        var cases = new JsonArray
        {
            QuietCase(
                "overnight-anchored-to-start-day", true, 22 * 60, 7 * 60, weekdays,
                (1, 23 * 60), (2, 2 * 60), (6, 2 * 60), (6, 23 * 60), (0, 23 * 60), (1, 6 * 60)),
            QuietCase(
                "daytime-half-open-end", true, 9 * 60, 17 * 60, new[] { DayOfWeek.Wednesday },
                (3, 12 * 60), (3, 17 * 60), (4, 12 * 60)),
            QuietCase(
                "disabled-never-active", false, 9 * 60, 17 * 60, new[] { DayOfWeek.Wednesday },
                (3, 12 * 60)),
            QuietCase(
                "no-days-never-active", true, 9 * 60, 17 * 60, Array.Empty<DayOfWeek>(),
                (3, 12 * 60)),
            QuietCase(
                "equal-start-end-covers-whole-selected-day", true, 8 * 60, 8 * 60,
                new[] { DayOfWeek.Sunday, DayOfWeek.Saturday },
                (0, 0), (6, 23 * 60 + 59), (1, 12 * 60)),
        };

        AudioGuardGoldenSupport.EmitWithSource(
            "quiet-hours.json", "quiet-hours",
            new JsonObject { ["cases"] = cases }, SourceText);
    }

    private static JsonObject ReadingObject(AudioBatteryReading reading) => new()
    {
        ["available"] = reading.Available,
        ["overallPercent"] = NullableNumber(reading.OverallPercent),
        ["leftPercent"] = NullableNumber(reading.LeftPercent),
        ["rightPercent"] = NullableNumber(reading.RightPercent),
        ["casePercent"] = NullableNumber(reading.CasePercent),
        ["charging"] = NullableBool(reading.Charging),
        ["deviceName"] = reading.DeviceName,
        ["unavailableReason"] = reading.UnavailableReason,
    };

    private static JsonObject BatteryCase(
        string name,
        Action<FakeBatterySource> setup)
    {
        var source = new FakeBatterySource();
        setup(source);
        AudioBatteryReading reading = new BatteryReader(source).Read();
        var devices = new JsonArray();
        foreach (BluetoothBatteryDevice device in source.Devices)
        {
            devices.Add(new JsonObject
            {
                ["deviceId"] = device.DeviceId,
                ["name"] = device.Name,
                ["percent"] = NullableNumber(device.Percent),
                ["status"] = NullableNumber(device.Status),
            });
        }

        return new JsonObject
        {
            ["name"] = name,
            ["throw"] = source.Throw,
            ["devices"] = devices,
            ["reading"] = ReadingObject(reading),
        };
    }

    [Fact]
    public void Battery_reader_vectors_match_committed_golden_files()
    {
        var cases = new JsonArray
        {
            BatteryCase("no-device", _ => { }),
            BatteryCase("throwing-source", source => source.Throw = true),
            BatteryCase("device-without-battery-property", source =>
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\headset", "Headset", null, null))),
            BatteryCase("overall-percent-and-charging", source =>
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\buds", "Wireless Buds", 64, 3))),
            BatteryCase("per-part-left-right-case", source =>
            {
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\left", "Buds Left", 80, 1));
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\right", "Buds Right", 75, 1));
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\case", "Buds Case", 90, 3));
            }),
            BatteryCase("token-match-by-id", source =>
            {
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\dev-l", "(L)", 55, 2));
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\dev-r", "(R)", 45, 2));
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\dev_box", "Charging Box", 88, 1));
            }),
            BatteryCase("out-of-range-ignored", source =>
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\buds", "Buds", 200, 1))),
            BatteryCase("blank-name-falls-back", source =>
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\buds", "   ", 42, 2))),
            BatteryCase("invalid-device-skipped-next-kept", source =>
            {
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\bad", "Bad", -1, 1));
                source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\good", "Good", 33, 1));
            }),
        };

        AudioGuardGoldenSupport.EmitWithSource(
            "battery-reader.json", "battery-reader",
            new JsonObject { ["cases"] = cases }, SourceText);
    }

    private sealed class FactSetup
    {
        public FakeDeviceWatcher Watcher { get; } = new();
        public FakeSessionController Sessions { get; } = new();
        public FakePowerWatcher Power { get; } = new();
        public FakeEarphoneBatteryReader Battery { get; } = new();
        public FakeClock Clock { get; } = new(new DateTimeOffset(2026, 12, 21, 23, 0, 0, TimeSpan.Zero));
        public AudioQuietHours Quiet { get; set; } = AudioQuietHours.Disabled;
    }

    private static JsonObject FactCase(
        string name,
        Action<FactSetup> setup)
    {
        var fixture = new FactSetup();
        setup(fixture);
        fixture.Watcher.Start();
        fixture.Sessions.Start();
        var source = new AudioGuardFactSource(
            fixture.Watcher, fixture.Sessions, fixture.Battery,
            fixture.Power, fixture.Quiet, fixture.Clock.Read);
        AudioFacts? facts = source.GetFacts();
        var power = fixture.Power.Snapshot;
        var result = new JsonObject();
        if (facts is null)
        {
            result["facts"] = null;
        }
        else
        {
            result["facts"] = new JsonObject
            {
                ["endpointCount"] = NullableNumber(facts.EndpointCount),
                ["defaultPlaybackIsBluetooth"] = NullableBool(facts.DefaultPlaybackIsBluetooth),
                ["earphonesConnected"] = NullableBool(facts.EarphonesConnected),
                ["earphoneBatteryPercent"] = NullableNumber(facts.EarphoneBatteryPercent),
                ["earphoneCharging"] = NullableBool(facts.EarphoneCharging),
                ["batterySaverActive"] = NullableBool(facts.BatterySaverActive),
                ["lidClosed"] = NullableBool(facts.LidClosed),
                ["sessionLocked"] = NullableBool(facts.SessionLocked),
                ["captureSessionCount"] = NullableNumber(facts.CaptureSessionCount),
                ["quietHoursActive"] = facts.QuietHoursActive,
            };
        }

        return new JsonObject
        {
            ["name"] = name,
            ["snapshot"] = new JsonObject
            {
                ["endpointCount"] = fixture.Watcher.Endpoints.Count,
                ["defaultPlaybackIsBluetooth"] = fixture.Watcher.DefaultPlaybackIsBluetoothFlag,
                ["connected"] = fixture.Watcher.Connected,
                ["battery"] = new JsonObject
                {
                    ["available"] = fixture.Battery.Reading.Available,
                    ["overallPercent"] = NullableNumber(fixture.Battery.Reading.OverallPercent),
                    ["leftPercent"] = NullableNumber(fixture.Battery.Reading.LeftPercent),
                    ["rightPercent"] = NullableNumber(fixture.Battery.Reading.RightPercent),
                    ["casePercent"] = NullableNumber(fixture.Battery.Reading.CasePercent),
                    ["charging"] = NullableBool(fixture.Battery.Reading.Charging),
                },
                ["captures"] = fixture.Sessions.Sessions.Count(session => session.HasActiveCapture),
                ["power"] = new JsonObject
                {
                    ["batteryPercent"] = NullableNumber(power.BatteryPercent),
                    ["charging"] = NullableBool(power.Charging),
                    ["batterySaverActive"] = power.BatterySaverActive,
                    ["lidClosed"] = power.LidClosed,
                    ["sessionLocked"] = power.SessionLocked,
                },
                ["quiet"] = new JsonObject
                {
                    ["enabled"] = fixture.Quiet.Enabled,
                    ["start"] = fixture.Quiet.Start.Hour * 60 + fixture.Quiet.Start.Minute,
                    ["end"] = fixture.Quiet.End.Hour * 60 + fixture.Quiet.End.Minute,
                    ["days"] = DayArray(fixture.Quiet.Days),
                },
                ["weekday"] = fixture.Clock.Now.DayOfWeek switch
                {
                    DayOfWeek.Sunday => 0, DayOfWeek.Monday => 1, DayOfWeek.Tuesday => 2,
                    DayOfWeek.Wednesday => 3, DayOfWeek.Thursday => 4,
                    DayOfWeek.Friday => 5, _ => 6,
                },
                ["minutes"] = fixture.Clock.Now.Hour * 60 + fixture.Clock.Now.Minute,
            },
            ["facts"] = result["facts"]?.DeepClone(),
        };
    }

    private static AudioEndpoint Endpoint(string id) =>
        new(id, id, true, false, true, false);

    private static AudioSession Session(string id, string process, bool capture) =>
        new(id, 42, process, "sp1", false, 80f, capture);

    [Fact]
    public void Audio_facts_vectors_match_committed_golden_files()
    {
        DayOfWeek[] weekdays =
        {
            DayOfWeek.Monday, DayOfWeek.Tuesday, DayOfWeek.Wednesday,
            DayOfWeek.Thursday, DayOfWeek.Friday,
        };
        var cases = new JsonArray
        {
            FactCase("full-reading", fixture =>
            {
                fixture.Watcher.Endpoints.Add(Endpoint("sp1"));
                fixture.Watcher.Endpoints.Add(Endpoint("sp2"));
                fixture.Watcher.DefaultPlaybackIsBluetoothFlag = true;
                fixture.Watcher.Connected = true;
                fixture.Battery.Reading = new AudioBatteryReading(
                    true, 64, null, null, null, true, "Buds", null);
                fixture.Sessions.AddSession(Session("s1", "app.exe", false));
                fixture.Sessions.AddSession(Session("s2", "meeting.exe", true));
                fixture.Power.Snapshot = new PowerSnapshot(80, true, true, true, false);
                fixture.Quiet = new AudioQuietHours(
                    true, new TimeOnly(22, 0), new TimeOnly(7, 0), weekdays.ToHashSet());
            }),
            FactCase("battery-unavailable", fixture =>
            {
                fixture.Watcher.Endpoints.Add(Endpoint("sp1"));
                fixture.Battery.Reading = AudioBatteryReading.Unavailable(BatteryReader.NotReportedReason);
                fixture.Power.Snapshot = new PowerSnapshot(null, null, false, false, true);
            }),
            FactCase("per-part-minimum-is-used", fixture =>
            {
                fixture.Battery.Reading = new AudioBatteryReading(
                    true, null, 80, 55, 90, false, "Buds", null);
            }),
            FactCase("overall-percent-wins-over-minimum", fixture =>
            {
                fixture.Battery.Reading = new AudioBatteryReading(
                    true, 70, 20, 35, 40, null, "Buds", null);
            }),
            FactCase("overnight-quiet-hours-saturday-from-friday", fixture =>
            {
                fixture.Clock.Now = new DateTimeOffset(2026, 12, 19, 2, 0, 0, TimeSpan.Zero);
                fixture.Quiet = new AudioQuietHours(
                    true, new TimeOnly(22, 0), new TimeOnly(7, 0), weekdays.ToHashSet());
            }),
            FactCase("quiet-hours-disabled", fixture =>
            {
                fixture.Quiet = AudioQuietHours.Disabled;
            }),
        };

        AudioGuardGoldenSupport.EmitWithSource(
            "audio-facts.json", "audio-facts",
            new JsonObject { ["cases"] = cases }, SourceText);
    }
}
