// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Services.Audio;
using Xunit;

namespace PCManager.Tests;

public sealed class BatteryReaderTests
{
    private sealed class FakeSource : IBluetoothBatteryDeviceSource
    {
        public List<BluetoothBatteryDevice> Devices { get; } = new();
        public bool Throw { get; set; }

        public IReadOnlyList<BluetoothBatteryDevice> Enumerate()
        {
            if (Throw)
            {
                throw new InvalidOperationException("boom");
            }

            return Devices.ToArray();
        }
    }

    [Fact]
    public void No_bluetooth_device_is_unavailable_with_a_reason_not_zero()
    {
        var reader = new BatteryReader(new FakeSource());

        AudioBatteryReading reading = reader.Read();

        Assert.False(reading.Available);
        Assert.Null(reading.OverallPercent);
        Assert.Equal(BatteryReader.NoDeviceReason, reading.UnavailableReason);
    }

    [Fact]
    public void A_device_without_battery_property_is_unavailable_with_a_reason()
    {
        var source = new FakeSource();
        source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\headset", "Headset", null, null));

        AudioBatteryReading reading = new BatteryReader(source).Read();

        Assert.False(reading.Available);
        Assert.Null(reading.OverallPercent);
        Assert.Equal(BatteryReader.NotReportedReason, reading.UnavailableReason);
    }

    [Fact]
    public void Overall_percent_and_charging_are_read_when_windows_exposes_them()
    {
        var source = new FakeSource();
        source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\buds", "Wireless Buds", 64, 3));

        AudioBatteryReading reading = new BatteryReader(source).Read();

        Assert.True(reading.Available);
        Assert.Equal(64, reading.OverallPercent);
        Assert.True(reading.Charging);
        Assert.Equal("Wireless Buds", reading.DeviceName);
        Assert.Null(reading.UnavailableReason);
    }

    [Fact]
    public void Per_part_values_are_split_into_left_right_and_case()
    {
        var source = new FakeSource();
        source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\left", "Buds Left", 80, 1));
        source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\right", "Buds Right", 75, 1));
        source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\case", "Buds Case", 90, 3));

        AudioBatteryReading reading = new BatteryReader(source).Read();

        Assert.True(reading.Available);
        Assert.Equal(80, reading.LeftPercent);
        Assert.Equal(75, reading.RightPercent);
        Assert.Equal(90, reading.CasePercent);
        Assert.Null(reading.OverallPercent);
        Assert.True(reading.Charging);
    }

    [Fact]
    public void An_out_of_range_battery_value_is_not_reported_as_a_fake_percentage()
    {
        var source = new FakeSource();
        source.Devices.Add(new BluetoothBatteryDevice("BTHENUM\\buds", "Buds", 200, 1));

        AudioBatteryReading reading = new BatteryReader(source).Read();

        Assert.False(reading.Available);
        Assert.Null(reading.OverallPercent);
        Assert.Equal(BatteryReader.NotReportedReason, reading.UnavailableReason);
    }

    [Fact]
    public void A_throwing_source_reports_unavailable_instead_of_throwing()
    {
        var source = new FakeSource { Throw = true };

        AudioBatteryReading reading = new BatteryReader(source).Read();

        Assert.False(reading.Available);
        Assert.Contains("could not be read", reading.UnavailableReason ?? string.Empty, StringComparison.Ordinal);
    }
}
