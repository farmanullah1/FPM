// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.ViewModels;

public sealed partial class AiToolWindowViewModel
{
    public async void HandleCapture(BitmapSource screenshot, Int32Rect region, bool colorOnly)
    {
        if (colorOnly)
        {
            ReadColor(screenshot, region);
            return;
        }

        try
        {
            var cropped = new CroppedBitmap(screenshot, region);
            CapturedPreview = cropped;
            OcrText = string.Empty;
            OcrStatus = "Reading the selected region...";
            IsOcrBusy = true;

            string temp = Path.Combine(
                Path.GetTempPath(),
                "fpm-ocr-" + Guid.NewGuid().ToString("N") + ".png");

            var encoder = new PngBitmapEncoder();
            encoder.Frames.Add(BitmapFrame.Create(cropped));
            await using (var stream = new FileStream(temp, FileMode.Create, FileAccess.Write, FileShare.None))
            {
                encoder.Save(stream);
            }

            OcrResult result = await _ocr.RecognizeAsync(temp);
            OcrText = result.Text;
            OcrStatus = result.Message;

            try { File.Delete(temp); } catch { /* best effort */ }
        }
        catch (Exception ex) when (ex is ArgumentException or IOException or NotSupportedException)
        {
            OcrStatus = "The region could not be read: " + ex.Message;
            _logger.Info("OCR capture failed: " + ex.Message);
        }
        finally
        {
            IsOcrBusy = false;
        }
    }

    private void ReadColor(BitmapSource screenshot, Int32Rect region)
    {
        try
        {
            BitmapSource source = screenshot.Format == PixelFormats.Bgra32
                ? screenshot
                : new FormatConvertedBitmap(screenshot, PixelFormats.Bgra32, null, 0);

            var pixel = new byte[4];
            source.CopyPixels(new Int32Rect(region.X, region.Y, 1, 1), pixel, 4, 0);
            byte b = pixel[0];
            byte g = pixel[1];
            byte r = pixel[2];

            ColorHex = ColorFormats.Hex(r, g, b);
            ColorRgb = ColorFormats.Rgb(r, g, b);
            ColorHsl = ColorFormats.Hsl(r, g, b);
            ColorBrush = new SolidColorBrush(Color.FromRgb(r, g, b));
            ColorStatus = "Color copied when you press Copy.";
        }
        catch (Exception ex)
        {
            ColorStatus = "The pixel could not be read: " + ex.Message;
            _logger.Info("Color picker failed: " + ex.Message);
        }
    }
}