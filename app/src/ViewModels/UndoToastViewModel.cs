using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace PCManager.ViewModels;

/// <summary>UX-01: one reversible action can show a six-second undo toast.</summary>
public sealed partial class UndoToastViewModel : ObservableObject
{
    private Action? _undo;
    private int _version;

    public UndoToastViewModel()
    {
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
        int version = ++_version;
        _ = CloseAfterDelayAsync(version);
    }

    private async Task CloseAfterDelayAsync(int version)
    {
        await Task.Delay(TimeSpan.FromSeconds(6));
        if (version == _version)
        {
            IsOpen = false;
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
