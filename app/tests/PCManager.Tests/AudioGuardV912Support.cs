// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using PCManager.Core.Audio;
using PCManager.Core.Models;
using PCManager.Core.Rules;
using PCManager.Services.Abstractions;
using PCManager.Services.Audio;
using PCManager.Services.Rules;
using PCManager.ViewModels;

namespace PCManager.Tests;

internal sealed class FakeRunValueStore : IRunValueStore
{
    public Dictionary<string, string> Values { get; } = new(StringComparer.Ordinal);

    public string? Get(string name) => Values.TryGetValue(name, out string? value) ? value : null;

    public bool Set(string name, string value)
    {
        Values[name] = value;
        return true;
    }

    public bool Delete(string name) => Values.Remove(name);
}

internal sealed class FakePortableMode : IPortableModeService
{
    public bool Blocked { get; set; }

    public PortableModeStatus Status => throw new NotSupportedException();

    public bool IsPortable => Blocked;

    public bool AllowsStartupRegistration => !Blocked;

    public string StartupBlockedReason => "Portable mode keeps startup registration off.";
}

    internal sealed class AudioGuardV912Harness : IDisposable
    {
        public AudioGuardV912Harness(string root)
        {
            Temp = new TempJournal();
            Endpoints = new FakeEndpointController();
            Endpoints.SetEndpoint(Speaker, muted: false, volumePercent: 70f);
            Sessions = new FakeSessionController();
            Watcher = new FakeDeviceWatcher
            {
                DefaultPlaybackEndpointId = Speaker,
                Connected = true,
            };
            Watcher.Endpoints.Add(new AudioEndpoint(Speaker, "Buds", true, true, true, false));
            Guardian = new FakeGuardianProbe();
            Power = new FakePowerWatcher();
            Battery = new FakeEarphoneBatteryReader();
            Settings = new FakeSettings();
            Run = new FakeRunValueStore();
            Portable = new FakePortableMode { Blocked = true };
            Scheduler = new FakeDebounceScheduler();
            Clock = new FakeClock(new DateTimeOffset(2026, 12, 20, 9, 0, 0, TimeSpan.Zero));
            Catalog = new RuleCatalogService(new FakeLogger(), Path.Combine(root, "overrides.json"));
            Controller = new AudioGuardController(
                Temp.Path, Endpoints, Sessions, Watcher, Guardian, new FakeLogger(), Clock.Read);
            Facts = new AudioGuardFactSource(
                Watcher, Sessions, Battery, Power, AudioQuietHours.Disabled, Clock.Read);
            Coordinator = new AudioRuleCoordinator(
                new RuleEngine(Catalog.Document.Rules),
                Controller, Power, Watcher, Endpoints, Facts,
                AudioGuardSettingsMapper.ToRuleOptions(Settings.Current),
                new FakeMediaKeySender(),
                _ => { },
                Clock.Read);
            AutoStart = new AudioGuardAutoStart(Run, new FakePortableMode(), () => @"C:\FPM\FPM.exe");
            Runtime = new AudioGuardRuntime(
                Settings, Controller, Power, Coordinator, Watcher, Facts, AutoStart, Scheduler, Clock.Read);
            Page = new AudioGuardViewModel(
                Runtime, Settings, Watcher, Battery, Catalog, Guardian, Sessions, new FakeLogger());
        }

        private const string Speaker = "speaker";

        public TempJournal Temp { get; }
        public FakeEndpointController Endpoints { get; }
        public FakeSessionController Sessions { get; }
        public FakeDeviceWatcher Watcher { get; }
        public FakeGuardianProbe Guardian { get; }
        public FakePowerWatcher Power { get; }
        public FakeEarphoneBatteryReader Battery { get; }
        public FakeSettings Settings { get; }
        public FakeRunValueStore Run { get; }
        public FakePortableMode Portable { get; }
        public FakeDebounceScheduler Scheduler { get; }
        public FakeClock Clock { get; }
        public RuleCatalogService Catalog { get; }
        public AudioGuardController Controller { get; }
        public AudioGuardFactSource Facts { get; }
        public AudioRuleCoordinator Coordinator { get; }
        public AudioGuardAutoStart AutoStart { get; }
        public AudioGuardRuntime Runtime { get; }
        public AudioGuardViewModel Page { get; }

        public void Dispose()
        {
            Runtime.Dispose();
            Temp.Dispose();
        }
    }

