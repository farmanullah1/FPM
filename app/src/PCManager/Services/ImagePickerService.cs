// SPDX-License-Identifier: GPL-3.0-or-later
using Microsoft.Win32;
using PCManager.Services.Abstractions;

namespace PCManager.Services;

/// <summary>Native image picker for the Feedback screenshot field.</summary>
public sealed class ImagePickerService : IImagePickerService
{
    public string? PickScreenshot()
    {
        var dialog = new OpenFileDialog
        {
            Title = "Choose a screenshot for the feedback bundle",
            Filter = "Images (*.png;*.jpg;*.jpeg;*.webp)|*.png;*.jpg;*.jpeg;*.webp",
            CheckFileExists = true,
            Multiselect = false,
        };

        return dialog.ShowDialog() == true ? dialog.FileName : null;
    }
}
