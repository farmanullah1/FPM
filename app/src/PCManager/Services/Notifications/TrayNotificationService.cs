// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Notifications;

/// <summary>
/// V8-20 UX-06: applies the per-type switch and quiet mode before any tray balloon is shown. The
/// presenter is attached after the tray icon exists, so toolbar-only and full launches share it.
/// </summary>
public sealed class TrayNotificationService(
    ISettingsService settings,
    IQuietModeService quiet,
    INotificationCenterService center,
    IAppLogger logger) : ITrayNotificationService
{
    private System.Windows.Forms.NotifyIcon? _tray;
    private NotificationKind? _lastShownKind;

    public event Action<NotificationKind>? BalloonClicked;

    public void Attach(System.Windows.Forms.NotifyIcon tray)
    {
        if (_tray is not null)
        {
            _tray.BalloonTipClicked -= OnBalloonTipClicked;
        }

        _tray = tray;
        _tray.BalloonTipClicked += OnBalloonTipClicked;
    }

    public bool Notify(NotificationKind kind, string title, string message)
    {
        NotificationDecision decision = NotificationPolicy.Decide(
            kind, settings.Current.Notifications, quiet.Evaluate(DateTime.Now));

        if (!decision.ShouldShow)
        {
            logger.Info(
                $"Notification '{NotificationCatalog.Get(kind).Label}' held: {decision.Reason}.");
            return false;
        }

        center.Add(kind, title, message);

        if (_tray is null)
        {
            logger.Info("Notification not shown: the tray icon is unavailable.");
            return false;
        }

        _lastShownKind = kind;
        logger.Info($"Notification '{NotificationCatalog.Get(kind).Label}' shown.");
        _tray.ShowBalloonTip(
            3000,
            title,
            message,
            System.Windows.Forms.ToolTipIcon.Info);
        return true;
    }

    private void OnBalloonTipClicked(object? sender, EventArgs e)
    {
        if (_lastShownKind is { } kind)
        {
            BalloonClicked?.Invoke(kind);
        }
    }
}
