// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;

namespace PCManager.ViewModels;

/// <summary>V9-12: one audio rule on the Audio Guard page, with its own toggle and Test now.</summary>
public sealed class AudioGuardRuleRow : ObservableObject
{
    private readonly Action<AudioGuardRuleRow, bool> _changed;
    private bool _isEnabled;

    public AudioGuardRuleRow(
        string id,
        string title,
        string description,
        bool isEnabled,
        Action<AudioGuardRuleRow, bool> changed)
    {
        Id = id;
        Title = title;
        Description = description;
        _isEnabled = isEnabled;
        _changed = changed ?? throw new ArgumentNullException(nameof(changed));
    }

    public string Id { get; }

    public string Title { get; }

    public string Description { get; }

    public bool IsEnabled
    {
        get => _isEnabled;
        set
        {
            if (SetProperty(ref _isEnabled, value))
            {
                _changed(this, value);
            }
        }
    }

    private string _resultText = string.Empty;

    public string ResultText
    {
        get => _resultText;
        set => SetProperty(ref _resultText, value);
    }

    /// <summary>Updates the check state without treating it as a user toggle.</summary>
    public void SyncEnabled(bool value)
    {
        if (_isEnabled != value)
        {
            SetProperty(ref _isEnabled, value, nameof(IsEnabled));
        }
    }
}

/// <summary>V9-12: one live or remembered audio app for per-app mode.</summary>
public sealed class AudioGuardSessionRow : ObservableObject
{
    private readonly Action<AudioGuardSessionRow, bool> _changed;
    private bool _isSelected;

    public AudioGuardSessionRow(
        string processName,
        bool isSelected,
        bool isLive,
        Action<AudioGuardSessionRow, bool> changed)
    {
        ProcessName = processName;
        _isSelected = isSelected;
        IsLive = isLive;
        _changed = changed ?? throw new ArgumentNullException(nameof(changed));
    }

    public string ProcessName { get; }

    public bool IsLive { get; }

    public string Label => IsLive ? $"{ProcessName} (playing now)" : ProcessName;

    public bool IsSelected
    {
        get => _isSelected;
        set
        {
            if (SetProperty(ref _isSelected, value))
            {
                _changed(this, value);
            }
        }
    }

    public void SyncSelected(bool value)
    {
        if (_isSelected != value)
        {
            SetProperty(ref _isSelected, value, nameof(IsSelected));
        }
    }
}

/// <summary>V9-12: one line of Audio Guard session history.</summary>
public sealed record AudioGuardHistoryRow(string Kind, string Text, string TimeText);
