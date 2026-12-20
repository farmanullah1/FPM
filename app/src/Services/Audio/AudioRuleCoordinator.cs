// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Audio;
using PCManager.Core.Rules;

namespace PCManager.Services.Audio;

/// <summary>Settings the Audio Guard rule coordinator honours; every action stays opt-in (L16).</summary>
public sealed record AudioRuleOptions(
    AudioGuardMode Mode = AudioGuardMode.WholeSystem,
    float SafeVolumeCapPercent = 40f,
    bool PauseMediaOnDisconnect = false,
    bool RememberVolumePerDevice = false,
    IReadOnlySet<string>? PerAppProcessNames = null);

/// <summary>Sends the media pause key when the opt-in "pause media on disconnect" option is on.</summary>
public interface IMediaKeySender
{
    void SendPlayPause();
}

/// <summary>
/// Evaluates the declarative audio rules against measured facts and applies only opt-in audio
/// actions (rule + actsAutomatically + enabled feature). Rules still advise; the controller's
/// ownership journal and the meeting guard keep the final veto (L17, L19).
/// </summary>
public sealed class AudioRuleCoordinator : IDisposable
{
    private RuleEngine _engine;
    private readonly AudioGuardController _controller;
    private readonly IPowerWatcher _power;
    private readonly IDeviceWatcher _devices;
    private readonly IEndpointController _endpoints;
    private readonly IAudioFactSource _facts;
    private readonly IMediaKeySender? _mediaKeys;
    private readonly Action<string>? _notify;
    private readonly Func<DateTimeOffset> _clock;
    private readonly Dictionary<string, float> _volumeMemory = new(StringComparer.Ordinal);
    private const string EarphonesDisconnectedRuleId = "audio.earphones-disconnected";
    private bool _attached;
    private bool _disposed;
    private bool? _observedEarphonesConnected;

    public AudioRuleCoordinator(
        RuleEngine engine,
        AudioGuardController controller,
        IPowerWatcher power,
        IDeviceWatcher devices,
        IEndpointController endpoints,
        IAudioFactSource facts,
        AudioRuleOptions? options = null,
        IMediaKeySender? mediaKeys = null,
        Action<string>? notify = null,
        Func<DateTimeOffset>? clock = null)
    {
        _engine = engine ?? throw new ArgumentNullException(nameof(engine));
        _controller = controller ?? throw new ArgumentNullException(nameof(controller));
        _power = power ?? throw new ArgumentNullException(nameof(power));
        _devices = devices ?? throw new ArgumentNullException(nameof(devices));
        _endpoints = endpoints ?? throw new ArgumentNullException(nameof(endpoints));
        _facts = facts ?? throw new ArgumentNullException(nameof(facts));
        Options = options ?? new AudioRuleOptions();
        _mediaKeys = mediaKeys;
        _notify = notify;
        _clock = clock ?? (() => DateTimeOffset.Now);
    }

    /// <summary>Live options; the runtime updates this when the page saves a change.</summary>
    public AudioRuleOptions Options { get; set; }

    /// <summary>V9-12: applies saved rule toggles without recreating the coordinator.</summary>
    public void ReloadRules(IEnumerable<Rule> rules)
    {
        _engine = new RuleEngine(rules ?? throw new ArgumentNullException(nameof(rules)));
    }

    public IReadOnlyDictionary<string, float> VolumeMemory => _volumeMemory;

    /// <summary>Reacts to power changes and disconnect events while attached; nothing while off.</summary>
    public void Attach()
    {
        if (_disposed || _attached)
        {
            return;
        }

        _power.Changed += OnPowerChanged;
        _devices.EarphonesDisconnected += OnDisconnected;
        _devices.EarphonesReconnected += OnReconnected;
        _observedEarphonesConnected = TryReadEarphonesConnected();
        _controller.AutoMuteOnDisconnect = false;
        _attached = true;
    }

    public void Detach()
    {
        if (!_attached)
        {
            return;
        }

        _power.Changed -= OnPowerChanged;
        _devices.EarphonesDisconnected -= OnDisconnected;
        _devices.EarphonesReconnected -= OnReconnected;
        _observedEarphonesConnected = null;
        _controller.AutoMuteOnDisconnect = true;
        _attached = false;
    }

    /// <summary>Evaluates every rule now and applies fired opt-in audio actions.</summary>
    public IReadOnlyList<RuleOutcome> EvaluateNow()
    {
        if (_disposed || _controller.State is AudioGuardState.Off or AudioGuardState.Paused)
        {
            return Array.Empty<RuleOutcome>();
        }

        AudioFacts? facts = _facts.GetFacts();
        bool disconnectedNow = false;
        if (facts?.EarphonesConnected is bool connected)
        {
            disconnectedNow = _observedEarphonesConnected == true && !connected;
            _observedEarphonesConnected = connected;
        }

        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddAudio(builder, facts);
        PowerSnapshot power = _power.Read();
        RuleFactSnapshot.AddBattery(
            builder,
            power.BatteryPercent is not null,
            power.BatteryPercent,
            power.Charging ?? false);

        IReadOnlyList<RuleOutcome> outcomes = _engine.Evaluate(builder.Build().Facts, _clock());
        foreach (RuleOutcome outcome in outcomes)
        {
            if (outcome.Fired && outcome.Rule.ActsAutomatically)
            {
                // The disconnect rule is state-based; act only on a real connected -> disconnected
                // transition so unrelated events (or enabling without earphones) never mute sound.
                if (string.Equals(outcome.Rule.Id, EarphonesDisconnectedRuleId, StringComparison.Ordinal) &&
                    !disconnectedNow)
                {
                    continue;
                }

                Apply(outcome.Rule);
            }
        }

        return outcomes;
    }

    /// <summary>"Test now": evaluates one rule without applying any action or consuming cooldown.</summary>
    public RuleOutcome? TestNow(string ruleId)
    {
        Rule? rule = _engine.Rules.FirstOrDefault(candidate =>
            string.Equals(candidate.Id, ruleId, StringComparison.Ordinal));
        if (rule is null)
        {
            return null;
        }

        AudioFacts? facts = _facts.GetFacts();
        var builder = new RuleFactSnapshot.Builder();
        RuleFactSnapshot.AddAudio(builder, facts);
        PowerSnapshot power = _power.Read();
        RuleFactSnapshot.AddBattery(
            builder,
            power.BatteryPercent is not null,
            power.BatteryPercent,
            power.Charging ?? false);

        return new RuleEngine(new[] { rule with { Enabled = true, CooldownSeconds = 0 } })
            .Evaluate(builder.Build().Facts, _clock())[0];
    }

    private void Apply(Rule rule)
    {
        switch (rule.AudioAction)
        {
            case RuleAudioAction.MuteSpeaker:
                ApplyMute(rule.Explain);
                break;
            case RuleAudioAction.UnmuteSpeaker:
                _controller.Restore();
                break;
            case RuleAudioAction.Notify:
                _notify?.Invoke(rule.Explain);
                break;
            case RuleAudioAction.CapSpeaker:
                string? capEndpoint = _devices.GetDefaultPlaybackEndpointId();
                if (!string.IsNullOrEmpty(capEndpoint))
                {
                    _controller.CapSpeaker(rule.Explain, capEndpoint, Options.SafeVolumeCapPercent);
                }

                break;
        }
    }

    private void ApplyMute(string reason)
    {
        if (Options.Mode == AudioGuardMode.PerApp &&
            Options.PerAppProcessNames is { Count: > 0 } apps)
        {
            foreach (string app in apps)
            {
                _controller.MuteApp(app, reason);
            }

            return;
        }

        string? endpointId = _devices.GetDefaultPlaybackEndpointId();
        if (!string.IsNullOrEmpty(endpointId))
        {
            _controller.MuteSpeaker(reason, endpointId);
        }
    }

    private bool? TryReadEarphonesConnected()
    {
        try
        {
            return _devices.EarphonesConnected();
        }
        catch (Exception)
        {
            return null;
        }
    }

    private void OnPowerChanged(string reason)
    {
        EvaluateNow();
    }

    private void OnDisconnected(string reason)
    {
        RememberPlaybackVolume();
        if (Options.PauseMediaOnDisconnect)
        {
            _mediaKeys?.SendPlayPause();
        }

        EvaluateNow();
    }

    private void OnReconnected(string reason)
    {
        if (Options.RememberVolumePerDevice)
        {
            RestoreRememberedVolume();
        }

        EvaluateNow();
    }

    private void RememberPlaybackVolume()
    {
        if (!Options.RememberVolumePerDevice)
        {
            return;
        }

        string? endpointId = _devices.GetDefaultPlaybackEndpointId();
        if (string.IsNullOrEmpty(endpointId) || IsOwned(endpointId))
        {
            return;
        }

        AudioEndpointState? state = _endpoints.GetState(endpointId);
        if (state is not null && !state.IsMuted)
        {
            _volumeMemory[endpointId] = state.VolumePercent;
        }
    }

    private void RestoreRememberedVolume()
    {
        if (!Options.RememberVolumePerDevice)
        {
            return;
        }

        string? endpointId = _devices.GetDefaultPlaybackEndpointId();
        if (string.IsNullOrEmpty(endpointId) ||
            !_volumeMemory.TryGetValue(endpointId, out float remembered) ||
            IsOwned(endpointId))
        {
            return;
        }

        AudioEndpointState? state = _endpoints.GetState(endpointId);
        if (state is not null && !state.IsMuted &&
            Math.Abs(state.VolumePercent - remembered) > 0.5f)
        {
            _endpoints.SetVolume(endpointId, remembered);
        }
    }

    private bool IsOwned(string endpointId) =>
        _controller.ActiveEntries.Any(entry =>
            !entry.IsSession && string.Equals(entry.EndpointId, endpointId, StringComparison.Ordinal));

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        Detach();
        _disposed = true;
    }
}
