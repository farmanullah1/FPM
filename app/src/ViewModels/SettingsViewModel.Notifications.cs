// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

/// <summary>V8-20 UX-06: one row per real notification producer; writes the same AppSettings the tray reads.</summary>
public sealed class NotificationTypeOption : ObservableObject
{
    private readonly SettingsViewModel _owner;

    public NotificationTypeOption(SettingsViewModel owner, NotificationTypeDefinition definition)
    {
        _owner = owner;
        Kind = definition.Kind;
        Label = definition.Label;
        Description = definition.Description;
    }

    public NotificationKind Kind { get; }
    public string Label { get; }
    public string Description { get; }

    public bool IsEnabled
    {
        get => _owner.NotificationIsEnabled(Kind);
        set
        {
            if (IsEnabled == value)
            {
                return;
            }

            _owner.SetNotificationEnabled(Kind, value);
            OnPropertyChanged();
        }
    }

    public void Refresh() => OnPropertyChanged(nameof(IsEnabled));
}

public sealed partial class SettingsViewModel
{
    public ObservableCollection<NotificationTypeOption> NotificationTypes { get; } = new();

    private void InitializeNotifications()
    {
        NotificationTypes.Clear();
        foreach (NotificationTypeDefinition definition in NotificationCatalog.All)
        {
            NotificationTypes.Add(new NotificationTypeOption(this, definition));
        }
    }

    internal bool NotificationIsEnabled(NotificationKind kind) =>
        _settings.Current.Notifications.IsEnabled(kind);

    internal void SetNotificationEnabled(NotificationKind kind, bool enabled)
    {
        _settings.Current.Notifications.SetEnabled(kind, enabled);
        _settings.Save();
        StatusMessage = enabled
            ? $"{NotificationCatalog.Get(kind).Label} enabled."
            : $"{NotificationCatalog.Get(kind).Label} disabled.";
    }
}
