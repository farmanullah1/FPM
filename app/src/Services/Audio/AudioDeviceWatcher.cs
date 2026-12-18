// SPDX-License-Identifier: GPL-3.0-or-later
using System.Runtime.InteropServices;
using PCManager.Core.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// Raw Core Audio device watcher using <c>IMMDeviceEnumerator</c> and
/// <c>IMMNotificationClient</c>. Bluetooth disconnect/reconnect is debounced (default 3 s) so a
/// brief flap never mutes or restores audio. No COM object or timer exists until <see cref="Start"/>.
/// </summary>
public sealed class AudioDeviceWatcher : IDeviceWatcher
{
    private readonly object _gate = new();
    private readonly AudioConnectionDebouncer _debouncer;

    private IMMDeviceEnumerator? _enumerator;
    private NotificationClient? _client;
    private bool _started;
    private bool _disposed;

    public AudioDeviceWatcher(IDebounceScheduler? scheduler = null, TimeSpan? debounce = null)
    {
        _debouncer = new AudioConnectionDebouncer(scheduler, debounce);
    }

    public event Action<string>? EarphonesDisconnected
    {
        add => _debouncer.Disconnected += value;
        remove => _debouncer.Disconnected -= value;
    }

    public event Action<string>? EarphonesReconnected
    {
        add => _debouncer.Reconnected += value;
        remove => _debouncer.Reconnected -= value;
    }

    public void Start()
    {
        lock (_gate)
        {
            if (_disposed || _started)
            {
                return;
            }

            IMMDeviceEnumerator? enumerator = ComAudio.TryCreateEnumerator();
            if (enumerator is null)
            {
                return;
            }

            var client = new NotificationClient(this);
            int result;
            try
            {
                result = enumerator.RegisterEndpointNotificationCallback(client);
            }
            catch (COMException)
            {
                result = -1;
            }

            if (result != 0)
            {
                ComAudio.Release(enumerator);
                return;
            }

            _enumerator = enumerator;
            _client = client;
            _started = true;
            _debouncer.SetInitial(QueryEarphonesConnectedLocked());
        }
    }

    public void Stop()
    {
        IMMDeviceEnumerator? enumerator;
        NotificationClient? client;

        lock (_gate)
        {
            if (!_started)
            {
                return;
            }

            _started = false;
            _debouncer.Stop();
            enumerator = _enumerator;
            client = _client;
            _enumerator = null;
            _client = null;
        }

        if (enumerator is not null && client is not null)
        {
            try
            {
                enumerator.UnregisterEndpointNotificationCallback(client);
            }
            catch (COMException)
            {
                // Audio service already gone; releasing the objects is enough.
            }
        }

        ComAudio.Release(enumerator);
        ComAudio.Release(client);
    }

    public IReadOnlyList<AudioEndpoint> EnumerateEndpoints()
    {
        lock (_gate)
        {
            if (!_started || _enumerator is null)
            {
                return Array.Empty<AudioEndpoint>();
            }

            return EnumerateEndpointsLocked(_enumerator);
        }
    }

    public string? GetDefaultPlaybackEndpointId()
    {
        lock (_gate)
        {
            if (!_started || _enumerator is null)
            {
                return null;
            }

            return GetDefaultEndpointIdLocked(_enumerator, ComAudioConstants.FlowRender);
        }
    }

    public bool EarphonesConnected()
    {
        lock (_gate)
        {
            return _started && QueryEarphonesConnectedLocked();
        }
    }

    public bool DefaultPlaybackIsBluetooth()
    {
        lock (_gate)
        {
            if (!_started || _enumerator is null)
            {
                return false;
            }

            IMMDevice? device = null;
            try
            {
                if (_enumerator.GetDefaultAudioEndpoint(
                        ComAudioConstants.FlowRender,
                        ComAudioConstants.RoleConsole,
                        out device) != 0 ||
                    device is null)
                {
                    return false;
                }

                ComAudio.ReadDeviceProperties(device, out _, out string? enumeratorName);
                return ComAudio.IsBluetoothEndpointName(enumeratorName);
            }
            catch (COMException)
            {
                return false;
            }
            finally
            {
                ComAudio.Release(device);
            }
        }
    }

    public void Dispose()
    {
        lock (_gate)
        {
            if (_disposed)
            {
                return;
            }

            _disposed = true;
        }

        Stop();
        _debouncer.Dispose();
    }

    private void OnDeviceEvent()
    {
        bool connected;
        lock (_gate)
        {
            if (!_started || _disposed || _enumerator is null)
            {
                return;
            }

            connected = QueryEarphonesConnectedLocked();
        }

        _debouncer.Report(connected);
    }

    private bool QueryEarphonesConnectedLocked()
    {
        if (_enumerator is null)
        {
            return false;
        }

        foreach (AudioEndpoint endpoint in EnumerateEndpointsLocked(_enumerator))
        {
            if (endpoint.IsPlayback && endpoint.IsBluetooth)
            {
                return true;
            }
        }

        return false;
    }

    private static string? GetDefaultEndpointIdLocked(IMMDeviceEnumerator enumerator, int flow)
    {
        IMMDevice? device = null;
        try
        {
            if (enumerator.GetDefaultAudioEndpoint(flow, ComAudioConstants.RoleConsole, out device) != 0 ||
                device is null)
            {
                return null;
            }

            return ComAudio.ReadId(device);
        }
        catch (COMException)
        {
            return null;
        }
        finally
        {
            ComAudio.Release(device);
        }
    }

    private static IReadOnlyList<AudioEndpoint> EnumerateEndpointsLocked(IMMDeviceEnumerator enumerator)
    {
        var endpoints = new List<AudioEndpoint>();
        string? defaultPlayback = GetDefaultEndpointIdLocked(enumerator, ComAudioConstants.FlowRender);
        string? defaultCapture = GetDefaultEndpointIdLocked(enumerator, ComAudioConstants.FlowCapture);

        foreach ((int flow, bool playback) in new[]
                 {
                     (ComAudioConstants.FlowRender, true),
                     (ComAudioConstants.FlowCapture, false),
                 })
        {
            IMMDeviceCollection? collection = null;
            try
            {
                if (enumerator.EnumAudioEndpoints(flow, ComAudioConstants.StateActive, out collection) != 0 ||
                    collection is null ||
                    collection.GetCount(out uint count) != 0)
                {
                    continue;
                }

                for (uint index = 0; index < count; index++)
                {
                    if (collection.Item(index, out IMMDevice device) != 0 || device is null)
                    {
                        continue;
                    }

                    try
                    {
                        string? id = ComAudio.ReadId(device);
                        if (string.IsNullOrEmpty(id))
                        {
                            continue;
                        }

                        ComAudio.ReadDeviceProperties(device, out string? friendlyName, out string? enumeratorName);
                        endpoints.Add(new AudioEndpoint(
                            id,
                            string.IsNullOrEmpty(friendlyName) ? "Unavailable" : friendlyName,
                            playback,
                            ComAudio.IsBluetoothEndpointName(enumeratorName),
                            playback && string.Equals(id, defaultPlayback, StringComparison.Ordinal),
                            !playback && string.Equals(id, defaultCapture, StringComparison.Ordinal)));
                    }
                    finally
                    {
                        ComAudio.Release(device);
                    }
                }
            }
            catch (COMException)
            {
                // Unavailable endpoints are omitted; nothing is invented.
            }
            finally
            {
                ComAudio.Release(collection);
            }
        }

        return endpoints;
    }

    private sealed class NotificationClient : IMMNotificationClient
    {
        private readonly AudioDeviceWatcher _owner;

        public NotificationClient(AudioDeviceWatcher owner) => _owner = owner;

        public int OnDeviceStateChanged(string deviceId, uint newState)
        {
            _owner.OnDeviceEvent();
            return 0;
        }

        public int OnDeviceAdded(string deviceId)
        {
            _owner.OnDeviceEvent();
            return 0;
        }

        public int OnDeviceRemoved(string deviceId)
        {
            _owner.OnDeviceEvent();
            return 0;
        }

        public int OnDefaultDeviceChanged(int flow, int role, string? deviceId)
        {
            if (flow == ComAudioConstants.FlowRender)
            {
                _owner.OnDeviceEvent();
            }

            return 0;
        }

        public int OnPropertyValueChanged(string deviceId, PROPERTYKEY key)
        {
            _owner.OnDeviceEvent();
            return 0;
        }
    }
}
