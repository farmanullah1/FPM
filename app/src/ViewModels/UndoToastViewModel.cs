// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

/// <summary>UX-01: one reversible action can show a six-second undo toast.</summary>
public sealed partial class UndoToastViewModel : ObservableObject
{
    public static readonly TimeSpan Lifetime = TimeSpan.FromSeconds(6);

    private readonly IAppLogger? _logger;
    private Action? _undo;
    private int _version;
    private long _shownAtMs;

    public UndoToastViewModel(IAppLogger? logger = null)
    {
        _logger = logger;
        UndoCommand = new RelayCommand(Undo);
        CloseCommand = new RelayCommand(Close);
    }

    [ObservableProperty]
    private bool _isOpen;

    [ObservableProperty]
    private string _message = string.Empty;

    public IRelayCommand UndoCommand { get; }

    public IRelayCommand CloseCommand { get; }

    public void Show(string message, Action undo)
    {
        _undo = undo;
        Message = message;
        IsOpen = true;
        _shownAtMs = Environment.TickCount64;
        _logger?.Info($"Undo toast shown at {_shownAtMs} ms.");
        int version = ++_version;
        _ = CloseAfterDelayAsync(version);
    }

    private async Task CloseAfterDelayAsync(int version)
    {
        await Task.Delay(Lifetime);
        if (version == _version)
        {
            IsOpen = false;
            _logger?.Info(
                $"Undo toast auto-dismissed at {Environment.TickCount64} ms " +
                $"(elapsed {Environment.TickCount64 - _shownAtMs} ms).");
        }
    }

    private void Undo()
    {
        Action? undo = _undo;
        Close();
        undo?.Invoke();
    }

    private void Close()
    {
        _undo = null;
        _version++;
        IsOpen = false;
    }
}
