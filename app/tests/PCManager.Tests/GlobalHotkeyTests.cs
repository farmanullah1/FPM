// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Input;
using PCManager.Services.Abstractions;
using PCManager.Services.Windows;
using Xunit;

namespace PCManager.Tests;

/// <summary>V8-21c9: the shipped chord and the state machine behind the Settings toggle.</summary>
public sealed class GlobalHotkeyTests
{
    [Fact]
    public void Health_check_chord_reads_ctrl_alt_shift_h()
    {
        Assert.Equal("Ctrl+Alt+Shift+H", GlobalHotkeys.HealthCheck.Display);
    }

    [Fact]
    public void Modifiers_follow_the_windows_order()
    {
        Assert.Equal(
            "Ctrl+Alt+Shift+Win+A",
            HotkeyChord.Format(
                HotkeyChord.ModWin | HotkeyChord.ModShift | HotkeyChord.ModAlt | HotkeyChord.ModControl,
                0x41));
    }

    [Fact]
    public void Unknown_keys_stay_honest_about_their_code()
    {
        Assert.Equal("0x70", HotkeyChord.KeyName(0x70));
    }

    [Fact]
    public void The_shortcut_starts_off_until_settings_enables_it()
    {
        var api = new FakeHotkeyApi();
        var service = new GlobalHotkeyService(new FakeLogger(), api);

        service.Attach(new IntPtr(42));

        Assert.Equal(HotkeyStatus.Disabled, service.Status);
        Assert.Empty(api.Registered);
    }

    [Fact]
    public void Enabling_registers_the_chord_on_the_shell_window_once()
    {
        var api = new FakeHotkeyApi();
        var service = new GlobalHotkeyService(new FakeLogger(), api);

        service.Attach(new IntPtr(42));
        service.SetEnabled(true);
        service.SetEnabled(true);

        Assert.Equal(HotkeyStatus.Registered, service.Status);
        Assert.Single(api.Registered);
        Assert.Equal(new IntPtr(42), api.Registered[0].Window);
        Assert.Equal(GlobalHotkeys.HealthCheck, api.Registered[0].Chord);
    }

    [Fact]
    public void A_chord_held_by_another_app_is_reported_not_claimed()
    {
        var api = new FakeHotkeyApi { Allow = false };
        var service = new GlobalHotkeyService(new FakeLogger(), api);

        service.Attach(new IntPtr(42));
        service.SetEnabled(true);

        Assert.Equal(HotkeyStatus.Unavailable, service.Status);
        Assert.Contains("Another app", service.StatusText);
    }

    [Fact]
    public void Turning_it_off_releases_the_chord()
    {
        var api = new FakeHotkeyApi();
        var service = new GlobalHotkeyService(new FakeLogger(), api);

        service.Attach(new IntPtr(42));
        service.SetEnabled(true);
        service.SetEnabled(false);

        Assert.Equal(HotkeyStatus.Disabled, service.Status);
        Assert.Single(api.Unregistered);
    }

    [Fact]
    public void Detaching_releases_the_chord_and_drops_the_window()
    {
        var api = new FakeHotkeyApi();
        var service = new GlobalHotkeyService(new FakeLogger(), api);

        service.Attach(new IntPtr(42));
        service.SetEnabled(true);
        service.Detach();
        service.SetEnabled(true);

        Assert.Equal(HotkeyStatus.Unavailable, service.Status);
        Assert.Single(api.Unregistered);
        Assert.Single(api.Registered);
    }

    private sealed class FakeHotkeyApi : IHotkeyRegistration
    {
        public bool Allow { get; init; } = true;

        public List<(IntPtr Window, HotkeyChord Chord)> Registered { get; } = new();

        public List<IntPtr> Unregistered { get; } = new();

        public bool Register(IntPtr windowHandle, int id, HotkeyChord chord)
        {
            if (!Allow)
            {
                return false;
            }

            Registered.Add((windowHandle, chord));
            return true;
        }

        public void Unregister(IntPtr windowHandle, int id) => Unregistered.Add(windowHandle);
    }
}
