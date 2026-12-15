// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Microsoft.Win32;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Core.Tools;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

public enum AiCapturePurpose
{
    Color,
    Region,
}

/// <summary>Backs the single AI tool window; each tab uses a real local service.</summary>
public sealed partial class AiToolWindowViewModel : ObservableObject
{
    private readonly IFileHashService _hashes;
    private readonly IImageResizeService _images;
    private readonly IOcrService _ocr;
    private readonly IFocusTimerService _focus;
    private readonly IQuietModeService _quiet;
    private readonly IAppLogger _logger;

    public AiToolWindowViewModel(
        IFileHashService hashes,
        IImageResizeService images,
        IOcrService ocr,
        IFocusTimerService focus,
        IQuietModeService quiet,
        IAppLogger logger)
    {
        _hashes = hashes;
        _images = images;
        _ocr = ocr;
        _focus = focus;
        _quiet = quiet;
        _logger = logger;

        UnitCategories = new ObservableCollection<UnitCategory>(UnitConverter.Categories);
        UnitUnits = new ObservableCollection<UnitDefinition>();
        _selectedUnitCategory = UnitCategories[0];
        RefreshUnits();
        _selectedFromUnit = UnitUnits[0];
        _selectedToUnit = UnitUnits[Math.Min(1, UnitUnits.Count - 1)];

        BrowseHashFileCommand = new RelayCommand(BrowseHashFile);
        ComputeHashCommand = new AsyncRelayCommand(ComputeHashAsync, () => !IsHashBusy);
        CopySha256Command = new RelayCommand(() => Copy(HashSha256));
        BrowseResizeInputCommand = new RelayCommand(BrowseResizeInput);
        BrowseResizeOutputCommand = new RelayCommand(BrowseResizeOutput);
        ResizeCommand = new AsyncRelayCommand(ResizeAsync, () => !IsResizeBusy);
        ConvertUnitCommand = new RelayCommand(ConvertUnit);
        CleanTextCommand = new RelayCommand(CleanText);
        CopyTextCommand = new RelayCommand(() => Copy(TextOutput));
        StartFocusCommand = new RelayCommand(() => _focus.Start(FocusMinutes));
        PauseFocusCommand = new RelayCommand(_focus.TogglePause);
        ResetFocusCommand = new RelayCommand(_focus.Reset);
        CaptureCommand = new RelayCommand(() =>
            CaptureRequested?.Invoke(this, CapturePurpose));
        CaptureOcrCommand = new RelayCommand(() => CaptureRequested?.Invoke(this, AiCapturePurpose.Region));
        CaptureColorCommand = new RelayCommand(() => CaptureRequested?.Invoke(this, AiCapturePurpose.Color));
        CopyOcrCommand = new RelayCommand(() => Copy(OcrText));
        CopyColorCommand = new RelayCommand(() => Copy(ColorHex));

        _focus.Changed += OnFocusChanged;
        RefreshFocus();
    }

    public event EventHandler<AiCapturePurpose>? CaptureRequested;

    public ObservableCollection<UnitCategory> UnitCategories { get; }
    public ObservableCollection<UnitDefinition> UnitUnits { get; }
    public RelayCommand BrowseHashFileCommand { get; }
    public AsyncRelayCommand ComputeHashCommand { get; }
    public RelayCommand CopySha256Command { get; }
    public RelayCommand BrowseResizeInputCommand { get; }
    public RelayCommand BrowseResizeOutputCommand { get; }
    public AsyncRelayCommand ResizeCommand { get; }
    public RelayCommand ConvertUnitCommand { get; }
    public RelayCommand CleanTextCommand { get; }
    public RelayCommand CopyTextCommand { get; }
    public RelayCommand StartFocusCommand { get; }
    public RelayCommand PauseFocusCommand { get; }
    public RelayCommand ResetFocusCommand { get; }
    public RelayCommand CaptureCommand { get; }
    public RelayCommand CaptureOcrCommand { get; }
    public RelayCommand CaptureColorCommand { get; }
    public RelayCommand CopyOcrCommand { get; }
    public RelayCommand CopyColorCommand { get; }

    [ObservableProperty] private string _windowTitle = "AI tool";
    [ObservableProperty] private int _selectedTabIndex;
    [ObservableProperty] private AiCapturePurpose _capturePurpose;

    [ObservableProperty] private string _hashFilePath = string.Empty;
    [ObservableProperty] private string _expectedHash = string.Empty;
    [ObservableProperty] private string _hashSha256 = string.Empty;
    [ObservableProperty] private string _hashSha1 = string.Empty;
    [ObservableProperty] private string _hashMd5 = string.Empty;
    [ObservableProperty] private string _hashStatus = "Choose a file to calculate its hashes.";
    [ObservableProperty] private bool _isHashBusy;

    [ObservableProperty] private string _resizeInputPath = string.Empty;
    [ObservableProperty] private string _resizeOutputPath = string.Empty;
    [ObservableProperty] private int _resizeMaxSide = 1920;
    [ObservableProperty] private int _resizeQuality = 90;
    [ObservableProperty] private string _resizeStatus = "Choose an image and a new output path.";
    [ObservableProperty] private bool _isResizeBusy;

    [ObservableProperty] private UnitCategory? _selectedUnitCategory;
    [ObservableProperty] private UnitDefinition? _selectedFromUnit;
    [ObservableProperty] private UnitDefinition? _selectedToUnit;
    [ObservableProperty] private string _unitInput = "1";
    [ObservableProperty] private string _unitResult = string.Empty;
    [ObservableProperty] private string _unitStatus = "Choose units and enter a value.";

    [ObservableProperty] private string _textInput = string.Empty;
    [ObservableProperty] private string _textOutput = string.Empty;
    [ObservableProperty] private bool _removeLineBreaks;
    [ObservableProperty] private bool _collapseSpaces = true;
    [ObservableProperty] private TextCaseChange _textCase;
    [ObservableProperty] private string _textStatus = "Paste text, choose a cleanup and copy the result.";

    [ObservableProperty] private int _focusMinutes = 25;
    [ObservableProperty] private string _focusRemaining = "25:00";
    [ObservableProperty] private string _focusStatus = "Focus timer is ready.";
    [ObservableProperty] private bool _focusRunning;

    [ObservableProperty] private BitmapSource? _capturedPreview;
    [ObservableProperty] private string _ocrText = string.Empty;
    [ObservableProperty] private string _ocrStatus = "Capture a region to read its text.";
    [ObservableProperty] private bool _isOcrBusy;
    [ObservableProperty] private string _colorHex = string.Empty;
    [ObservableProperty] private string _colorRgb = string.Empty;
    [ObservableProperty] private string _colorHsl = string.Empty;
    [ObservableProperty] private Brush _colorBrush = Brushes.Transparent;
    [ObservableProperty] private string _colorStatus = "Pick a pixel to read its color.";

    public void Configure(string toolId)
    {
        (WindowTitle, SelectedTabIndex, CapturePurpose) = toolId switch
        {
            "circle-to-act" => ("Capture & Act", 5, AiCapturePurpose.Region),
            "ocr" => ("OCR text & table", 5, AiCapturePurpose.Region),
            "color-picker" => ("Color picker", 6, AiCapturePurpose.Color),
            "file-hash" => ("File hash checker", 0, AiCapturePurpose.Region),
            "image-resize" => ("Image resize & convert", 1, AiCapturePurpose.Region),
            "unit-converter" => ("Unit converter", 2, AiCapturePurpose.Region),
            "text-cleaner" => ("Text cleaner", 3, AiCapturePurpose.Region),
            "focus-timer" => ("Focus timer", 4, AiCapturePurpose.Region),
            _ => ("AI tool", 0, AiCapturePurpose.Region),
        };
    }

    partial void OnSelectedUnitCategoryChanged(UnitCategory? value) => RefreshUnits();

    partial void OnIsHashBusyChanged(bool value) => ComputeHashCommand.NotifyCanExecuteChanged();

    partial void OnIsResizeBusyChanged(bool value) => ResizeCommand.NotifyCanExecuteChanged();

    partial void OnSelectedTabIndexChanged(int value) =>
        CapturePurpose = value == 6 ? AiCapturePurpose.Color : AiCapturePurpose.Region;

    private void RefreshUnits()
    {
        UnitUnits.Clear();
        if (SelectedUnitCategory is null)
        {
            return;
        }

        foreach (UnitDefinition unit in SelectedUnitCategory.Units)
        {
            UnitUnits.Add(unit);
        }

        SelectedFromUnit = UnitUnits[0];
        SelectedToUnit = UnitUnits[Math.Min(1, UnitUnits.Count - 1)];
    }

    private void BrowseHashFile()
    {
        var dialog = new OpenFileDialog { Title = "Choose a file to hash", CheckFileExists = true };
        if (dialog.ShowDialog() == true)
        {
            HashFilePath = dialog.FileName;
            HashStatus = "Ready to calculate.";
        }
    }

    private async Task ComputeHashAsync()
    {
        IsHashBusy = true;
        HashStatus = "Reading the file...";
        FileHashResult result = await _hashes.ComputeAsync(HashFilePath, ExpectedHash);
        HashSha256 = result.Sha256;
        HashSha1 = result.Sha1;
        HashMd5 = result.Md5;
        HashStatus = result.Message;
        if (!result.Success)
        {
            _logger.Info("File hash failed: " + result.Message);
        }
        IsHashBusy = false;
    }

    private void BrowseResizeInput()
    {
        var dialog = new OpenFileDialog
        {
            Title = "Choose an image",
            CheckFileExists = true,
            Filter = "Images (*.png;*.jpg;*.jpeg;*.bmp)|*.png;*.jpg;*.jpeg;*.bmp",
        };
        if (dialog.ShowDialog() != true)
        {
            return;
        }

        ResizeInputPath = dialog.FileName;
        string folder = System.IO.Path.GetDirectoryName(dialog.FileName) ?? string.Empty;
        string name = System.IO.Path.GetFileNameWithoutExtension(dialog.FileName);
        ResizeOutputPath = System.IO.Path.Combine(folder, name + "-resized" + System.IO.Path.GetExtension(dialog.FileName));
        ResizeStatus = "Choose a new output name, then resize.";
    }

    private void BrowseResizeOutput()
    {
        var dialog = new SaveFileDialog
        {
            Title = "Save resized image",
            Filter = "PNG image (*.png)|*.png|JPEG image (*.jpg)|*.jpg|Bitmap (*.bmp)|*.bmp",
            AddExtension = true,
            OverwritePrompt = false,
        };
        if (dialog.ShowDialog() == true)
        {
            ResizeOutputPath = dialog.FileName;
        }
    }

    private async Task ResizeAsync()
    {
        IsResizeBusy = true;
        ResizeStatus = "Converting...";
        OperationResult result = await _images.ResizeAsync(
            ResizeInputPath,
            ResizeOutputPath,
            ResizeMaxSide,
            ResizeQuality);
        ResizeStatus = result.Message;
        if (!result.Success)
        {
            _logger.Info("Image resize failed: " + result.Message);
        }
        IsResizeBusy = false;
    }

    private void ConvertUnit()
    {
        if (SelectedUnitCategory is null || SelectedFromUnit is null || SelectedToUnit is null ||
            !double.TryParse(UnitInput, out double value))
        {
            UnitResult = string.Empty;
            UnitStatus = "Enter a number and choose both units.";
            return;
        }

        if (UnitConverter.TryConvert(
                SelectedUnitCategory.Id,
                SelectedFromUnit.Id,
                SelectedToUnit.Id,
                value,
                out double converted,
                out string error))
        {
            UnitResult = converted.ToString("0.##########");
            UnitStatus = $"{value:0.##########} {SelectedFromUnit.Label} = {UnitResult} {SelectedToUnit.Label}";
        }
        else
        {
            UnitResult = string.Empty;
            UnitStatus = error;
        }
    }

    private void CleanText()
    {
        TextOutput = TextCleaner.Clean(TextInput, RemoveLineBreaks, CollapseSpaces, TextCase);
        TextStatus = $"Cleaned {TextInput.Length} characters into {TextOutput.Length}.";
    }

    private void OnFocusChanged(object? sender, EventArgs e)
    {
        if (Application.Current?.Dispatcher is { } dispatcher && !dispatcher.CheckAccess())
        {
            dispatcher.Invoke(RefreshFocus);
            return;
        }

        RefreshFocus();
    }

    private void RefreshFocus()
    {
        FocusTimerSnapshot snapshot = _focus.Snapshot;
        FocusRemaining = $"{snapshot.Remaining.Minutes:00}:{snapshot.Remaining.Seconds:00}";
        FocusRunning = snapshot.IsRunning;
        FocusStatus = snapshot.IsComplete
            ? _quiet.ShouldSuppressNotification(DateTime.Now)
                ? "Focus complete. Quiet mode is active, so no notification was raised."
                : "Focus complete."
            : snapshot.IsRunning ? "Focus is running." : "Focus timer is ready.";
    }

    private static void Copy(string? text)
    {
        if (string.IsNullOrEmpty(text))
        {
            return;
        }

        try
        {
            Clipboard.SetText(text);
        }
        catch (Exception)
        {
            // The clipboard can be held by another process; the text remains selectable.
        }
    }
}