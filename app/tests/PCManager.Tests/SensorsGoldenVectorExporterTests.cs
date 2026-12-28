// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.Text.Json.Nodes;
using PCManager.Core.Formatting;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Sensors;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R3-09: emits the Sensors pure logic vectors from the C# oracle
/// (`SensorService.Build`, `BatteryText`, `TemperatureText`, `WindowsTemperatureProbe.FromTenthsKelvin`)
/// and fails on a mismatch. All expected values come from the C# oracle itself.
/// </summary>
public sealed class SensorsGoldenVectorExporterTests
{
    private static readonly DateTime FixedSample = new(2026, 1, 15, 14, 30, 5);

    [Fact]
    public void Sensors_vectors_match_committed_golden_files()
    {
        var batteryCases = new JsonArray
        {
            Battery("no-battery", new BatteryProbeResult { HasBattery = false }),
            Battery("ac-percent-only", new BatteryProbeResult
            {
                HasBattery = true, AcOnline = true, Percent = 87
            }),
            Battery("discharge-os-time", new BatteryProbeResult
            {
                HasBattery = true, AcOnline = false, Percent = 47,
                LifeRemaining = TimeSpan.FromMinutes(130)
            }),
            Battery("discharge-estimated", new BatteryProbeResult
            {
                HasBattery = true, AcOnline = false, Percent = 50,
                RateMilliwatts = 10000, RemainingMilliwattHours = 20000
            }),
            Battery("charging-estimated", new BatteryProbeResult
            {
                HasBattery = true, AcOnline = true, Charging = true, Percent = 50,
                RateMilliwatts = 15000, RemainingMilliwattHours = 15000,
                FullChargedMilliwattHours = 30000
            }),
            Battery("health-capacity", new BatteryProbeResult
            {
                HasBattery = true, AcOnline = true, Percent = 100,
                DesignedMilliwattHours = 40000, FullChargedMilliwattHours = 30844
            }),
            Battery("fully-charged-estimate", new BatteryProbeResult
            {
                HasBattery = true, AcOnline = true, Charging = false, Percent = 100,
                RateMilliwatts = 10000, RemainingMilliwattHours = 30000,
                FullChargedMilliwattHours = 30000
            }),
            Battery("missing-everything", new BatteryProbeResult { HasBattery = true })
        };

        var temperatureCases = new JsonArray
        {
            Temperature("acpi-system-zone", "Celsius", new TemperatureProbeResult
            {
                Status = SensorStatus.Ok,
                Readings = new[]
                {
                    new TemperatureProbeReading(
                        TemperatureText.SystemZoneName, 46.85, TemperatureText.SystemZoneSource)
                }
            }),
            Temperature("gpu-fahrenheit", "Fahrenheit", new TemperatureProbeResult
            {
                Status = SensorStatus.Ok,
                Readings = new[]
                {
                    new TemperatureProbeReading(TemperatureText.GpuName, 64, TemperatureText.NvmlSource)
                }
            }),
            Temperature("warm-zone", "Celsius", new TemperatureProbeResult
            {
                Status = SensorStatus.Ok,
                Readings = new[]
                {
                    new TemperatureProbeReading(TemperatureText.SystemZoneName, 72, TemperatureText.SystemZoneSource)
                }
            }),
            Temperature("hot-zone", "Celsius", new TemperatureProbeResult
            {
                Status = SensorStatus.Ok,
                Readings = new[]
                {
                    new TemperatureProbeReading(TemperatureText.GpuName, 90, TemperatureText.NvmlSource)
                }
            }),
            Temperature("needs-permission", "Celsius", new TemperatureProbeResult
            {
                Status = SensorStatus.NeedsPermission,
                Reason = TemperatureText.NeedsAdminReason
            }),
            Temperature("no-zone", "Celsius", new TemperatureProbeResult
            {
                Status = SensorStatus.Unavailable,
                Reason = TemperatureText.NoZoneReason
            }),
            Temperature("empty-ok-readings", "Celsius", new TemperatureProbeResult
            {
                Status = SensorStatus.Ok,
                Readings = Array.Empty<TemperatureProbeReading>()
            })
        };

        var conversions = new JsonArray
        {
            TenthsKelvin(3000),
            TenthsKelvin(3200),
            TenthsKelvin(0)
        };

        var formats = new JsonArray
        {
            Format(62.4, TemperatureUnit.Celsius),
            Format(62.4, TemperatureUnit.Fahrenheit),
            Format(null, TemperatureUnit.Celsius),
            Format(null, TemperatureUnit.Fahrenheit)
        };

        var severities = new JsonArray
        {
            Severity(69.9),
            Severity(70),
            Severity(84.9),
            Severity(85),
            Severity(null)
        };

        Emit("sensors-battery.json", "battery", new JsonObject
        {
            ["sampledAt"] = "14:30:05",
            ["cases"] = batteryCases,
            ["constants"] = new JsonObject
            {
                ["noBattery"] = BatteryText.NoBattery,
                ["unavailable"] = BatteryText.Unavailable,
                ["calculating"] = BatteryText.Calculating,
                ["onAc"] = BatteryText.OnAc,
                ["fullyCharged"] = BatteryText.FullyCharged,
                ["charging"] = BatteryText.Charging,
                ["onBattery"] = BatteryText.OnBattery,
                ["estimatedSuffix"] = BatteryText.EstimatedSuffix,
                ["healthLabel"] = BatteryText.HealthLabel,
                ["powerStatusSource"] = BatteryText.PowerStatusSource,
                ["wmiSource"] = BatteryText.WmiSource,
                ["unknownReason"] = BatteryText.UnknownReason
            }
        });
        Emit("sensors-temperature.json", "temperature", new JsonObject
        {
            ["sampledAt"] = "14:30:05",
            ["conversions"] = conversions,
            ["formats"] = formats,
            ["severities"] = severities,
            ["cases"] = temperatureCases,
            ["constants"] = new JsonObject
            {
                ["unavailable"] = TemperatureText.Unavailable,
                ["systemZoneName"] = TemperatureText.SystemZoneName,
                ["gpuName"] = TemperatureText.GpuName,
                ["systemZoneSource"] = TemperatureText.SystemZoneSource,
                ["nvmlSource"] = TemperatureText.NvmlSource,
                ["noZoneReason"] = TemperatureText.NoZoneReason,
                ["needsAdminReason"] = TemperatureText.NeedsAdminReason,
                ["noNvmlReason"] = TemperatureText.NoNvmlReason,
                ["cpuNotClaimed"] = TemperatureText.CpuNotClaimed
            }
        });
    }

    private static JsonObject Battery(string name, BatteryProbeResult raw)
    {
        BatteryReading reading = SensorService.Build(raw, FixedSample);
        string timeLabel = reading.Status == SensorStatus.Ok
            ? reading.PowerLine switch
            {
                BatteryPowerLine.Online when reading.Charging =>
                    BatteryText.Time(reading.TimeRemaining, reading.TimeEstimated),
                BatteryPowerLine.Online when reading.Percent >= 100 => BatteryText.FullyCharged,
                BatteryPowerLine.Online => BatteryText.OnAc,
                _ => BatteryText.Time(reading.TimeRemaining, reading.TimeEstimated)
            }
            : BatteryText.Unavailable;
        string percentText = BatteryText.Percent(reading.Percent);
        string detailText = BatteryText.Detail(reading);
        string healthText = BatteryText.Health(reading.HealthPercent);
        string sampledText = BatteryText.SampledAt(reading.SampledAt);
        string tooltip = $"{detailText}\nTime: {timeLabel}\n{BatteryText.HealthLabel}: {healthText}\n" +
            $"Source: {reading.Source}\n{sampledText}";
        return new JsonObject
        {
            ["name"] = name,
            ["input"] = new JsonObject
            {
                ["hasBattery"] = raw.HasBattery,
                ["acOnline"] = raw.AcOnline,
                ["charging"] = raw.Charging,
                ["percent"] = raw.Percent,
                ["lifeRemainingSeconds"] = raw.LifeRemaining?.TotalSeconds,
                ["rateMilliwatts"] = raw.RateMilliwatts,
                ["remainingMilliwattHours"] = raw.RemainingMilliwattHours,
                ["designedMilliwattHours"] = raw.DesignedMilliwattHours,
                ["fullChargedMilliwattHours"] = raw.FullChargedMilliwattHours
            },
            ["expected"] = new JsonObject
            {
                ["status"] = reading.Status.ToString(),
                ["reason"] = reading.Reason,
                ["hasBattery"] = reading.HasBattery,
                ["percent"] = reading.Percent,
                ["powerLine"] = reading.PowerLine.ToString(),
                ["charging"] = reading.Charging,
                ["timeRemainingSeconds"] = reading.TimeRemaining?.TotalSeconds,
                ["timeEstimated"] = reading.TimeEstimated,
                ["healthPercent"] = reading.HealthPercent,
                ["source"] = reading.Source,
                ["percentText"] = percentText,
                ["detailText"] = detailText,
                ["timeText"] = timeLabel,
                ["healthText"] = healthText,
                ["healthBadgeText"] = $"{BatteryText.HealthLabel} {healthText}",
                ["sampledText"] = sampledText,
                ["tooltip"] = tooltip,
                ["automationName"] = $"Battery {percentText}, {detailText}"
            }
        };
    }

    private static JsonObject Temperature(string name, string unit, TemperatureProbeResult raw)
    {
        using var service = new SensorService(new NoBatteryProbe(), new FakeTemperatureProbe(raw), new TestLogger());
        IReadOnlyList<TemperatureReading> readings = service.Temperatures;
        TemperatureReading primary = readings.Count > 0 ? readings[0] : new TemperatureReading();
        TemperatureUnit parsedUnit = unit == "Fahrenheit" ? TemperatureUnit.Fahrenheit : TemperatureUnit.Celsius;
        bool available = primary.Status == SensorStatus.Ok && primary.Celsius is not null;
        string valueText = TemperatureText.Format(primary.Celsius, parsedUnit);
        string label = primary.Name.Length > 0 ? primary.Name : TemperatureText.SystemZoneName;
        TemperatureSeverity severity = TemperatureText.Severity(primary.Celsius);
        string statusText = available
            ? TemperatureText.SeverityLabel(severity)
            : primary.Reason.Length > 0 ? primary.Reason : TemperatureText.Unavailable;
        DateTime sampledAt = readings.Count > 0 ? FixedSample : default;
        string sampledText = TemperatureText.SampledAt(sampledAt);
        string tooltip = $"{label}\n{valueText} \u00b7 {statusText}\nSource: {primary.Source}\n{sampledText}\n" +
            TemperatureText.CpuNotClaimed;
        return new JsonObject
        {
            ["name"] = name,
            ["input"] = new JsonObject
            {
                ["unit"] = unit,
                ["status"] = raw.Status.ToString(),
                ["reason"] = raw.Reason,
                ["readings"] = Readings(raw.Readings)
            },
            ["expected"] = new JsonObject
            {
                ["count"] = readings.Count,
                ["status"] = primary.Status.ToString(),
                ["reason"] = primary.Reason,
                ["name"] = primary.Name,
                ["celsius"] = primary.Celsius,
                ["source"] = primary.Source,
                ["available"] = available,
                ["valueText"] = valueText,
                ["label"] = label,
                ["statusText"] = statusText,
                ["severity"] = severity.ToString(),
                ["sampledText"] = sampledText,
                ["tooltip"] = tooltip,
                ["automationName"] = $"Temperature {valueText}, {label}"
            }
        };
    }

    private static JsonArray Readings(IReadOnlyList<TemperatureProbeReading> readings)
    {
        var result = new JsonArray();
        foreach (TemperatureProbeReading reading in readings)
        {
            result.Add(new JsonObject
            {
                ["name"] = reading.Name,
                ["celsius"] = reading.Celsius,
                ["source"] = reading.Source
            });
        }

        return result;
    }

    private static JsonObject TenthsKelvin(int raw) => new()
    {
        ["raw"] = raw,
        ["celsius"] = WindowsTemperatureProbe.FromTenthsKelvin(raw)
    };

    private static JsonObject Format(double? celsius, TemperatureUnit unit) => new()
    {
        ["celsius"] = celsius,
        ["unit"] = unit.ToString(),
        ["text"] = TemperatureText.Format(celsius, unit)
    };

    private static JsonObject Severity(double? celsius)
    {
        TemperatureSeverity severity = TemperatureText.Severity(celsius);
        return new JsonObject
        {
            ["celsius"] = celsius,
            ["severity"] = severity.ToString(),
            ["label"] = TemperatureText.SeverityLabel(severity)
        };
    }

    private static void Emit(string fileName, string area, JsonObject expected)
    {
        var vector = new JsonObject
        {
            ["schema"] = 1,
            ["name"] = System.IO.Path.GetFileNameWithoutExtension(fileName),
            ["input"] = new JsonObject { ["area"] = area },
            ["expected"] = expected,
            ["source"] = "SensorService, BatteryText, TemperatureText, WindowsTemperatureProbe"
        };
        GoldenVectorExportIo.ExportOrCompare(
            fileName,
            GoldenVectorExportIo.ArrayJson(vector),
            "fpm-sensors");
    }


    private sealed class NoBatteryProbe : IBatteryProbe
    {
        public BatteryProbeResult Read() => new() { HasBattery = false };
    }

    private sealed class FakeTemperatureProbe(TemperatureProbeResult result) : ITemperatureProbe
    {
        public TemperatureProbeResult Read() => result;
    }

}
