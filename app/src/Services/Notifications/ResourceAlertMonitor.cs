// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Notifications;

/// <summary>
/// V8-21c9c: samples memory and battery once a minute and raises at most one tray alert per
/// threshold window. The tray applies the Settings switch and quiet mode, so turning
/// "Resource alerts" off or entering quiet hours silences these without stopping the monitor.
/// </summary>
public sealed class ResourceAlertMonitor : IResourceAlertMonitor
{
    private static readonly TimeSpan FirstSampleDelay = TimeSpan.FromSeconds(20);
    private static readonly TimeSpan SampleInterval = TimeSpan.FromSeconds(60);

    private readonly ISensorService _sensors;
    private readonly IMemoryDiagnosticsService _memory;
    private readonly ITrayNotificationService _notifications;
    private readonly IAppLogger _logger;
    private readonly ResourceAlertState _state = new();
    private readonly ResourceAlertThresholds _thresholds = ResourceAlertThresholds.Default;

    private Timer? _timer;
    private SynchronizationContext? _context;

    public ResourceAlertMonitor(
        ISensorService sensors,
        IMemoryDiagnosticsService memory,
        ITrayNotificationService notifications,
        IAppLogger logger)
    {
        _sensors = sensors;
        _memory = memory;
        _notifications = notifications;
        _logger = logger;
    }

    public void Start()
    {
        if (_timer is not null)
        {
            return;
        }

        _context = SynchronizationContext.Current;
        _timer = new Timer(_ => Post(Tick), null, FirstSampleDelay, SampleInterval);
        _logger.Info("Resource alerts monitor started (60 s cadence).");
    }

    public void Stop()
    {
        _timer?.Dispose();
        _timer = null;
        _logger.Info("Resource alerts monitor stopped.");
    }

    private void Post(Action action)
    {
        if (_context is { } context)
        {
            context.Post(_ => action(), null);
            return;
        }

        action();
    }

    private void Tick()
    {
        try
        {
            BatteryReading battery = _sensors.Battery;
            int? memoryLoad;

            try
            {
                memoryLoad = (int)_memory.GetExtendedSnapshot().LoadPercent;
            }
            catch (Exception ex)
            {
                // A failed memory read is a quiet sample, never a made-up number.
                _logger.Error("Resource alerts could not read memory.", ex);
                memoryLoad = null;
            }

            var reading = new ResourceAlertReading(
                battery.HasBattery,
                battery.Percent,
                battery.PowerLine == BatteryPowerLine.Online,
                memoryLoad);

            ResourceAlertDecision decision = _state.Evaluate(reading, DateTime.UtcNow, _thresholds);
            if (!decision.ShouldAlert)
            {
                return;
            }

            bool shown = _notifications.Notify(
                NotificationKind.ResourceAlerts,
                decision.Title,
                decision.Message);

            _logger.Info(shown
                ? $"Resource alert '{decision.Kind}' shown."
                : $"Resource alert '{decision.Kind}' was not shown; the notification policy held it.");
        }
        catch (Exception ex)
        {
            _logger.Error("Resource alerts sample failed.", ex);
        }
    }
}
