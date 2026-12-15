// SPDX-License-Identifier: GPL-3.0-or-later
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Toolbox;

/// <summary>Resizes and re-encodes an image into a new file; the source is never overwritten.</summary>
public sealed class ImageResizeService : IImageResizeService
{
    private static readonly HashSet<string> SupportedExtensions =
        new(StringComparer.OrdinalIgnoreCase) { ".png", ".jpg", ".jpeg", ".bmp" };

    public bool CanEncode(string extension) => SupportedExtensions.Contains(extension);

    public Task<OperationResult> ResizeAsync(
        string inputPath,
        string outputPath,
        int maxSide,
        int quality,
        CancellationToken cancellationToken = default) => Task.Run(() =>
    {
        if (string.IsNullOrWhiteSpace(inputPath) || !File.Exists(inputPath))
        {
            return OperationResult.Fail("Choose an existing image first.");
        }

        string inputFull = Path.GetFullPath(inputPath);
        string outputFull = Path.GetFullPath(outputPath);
        string extension = Path.GetExtension(outputFull);

        if (!CanEncode(extension))
        {
            return OperationResult.Fail("Choose PNG, JPG or BMP. WebP is not supported by this Windows codec set.");
        }

        if (string.Equals(inputFull, outputFull, StringComparison.OrdinalIgnoreCase))
        {
            return OperationResult.Fail("Choose a different output file; the source is never overwritten.");
        }

        if (File.Exists(outputFull))
        {
            return OperationResult.Fail("The output file already exists. Choose a new name.");
        }

        if (maxSide is < 16 or > 16000)
        {
            return OperationResult.Fail("Max side must be between 16 and 16000 pixels.");
        }

        if (quality is < 10 or > 100)
        {
            return OperationResult.Fail("Quality must be between 10 and 100.");
        }

        try
        {
            cancellationToken.ThrowIfCancellationRequested();
            using Image source = Image.FromFile(inputFull);
            double scale = Math.Min(1d, maxSide / (double)Math.Max(source.Width, source.Height));
            int width = Math.Max(1, (int)Math.Round(source.Width * scale));
            int height = Math.Max(1, (int)Math.Round(source.Height * scale));

            using var resized = new Bitmap(width, height);
            using (Graphics graphics = Graphics.FromImage(resized))
            {
                graphics.CompositingQuality = CompositingQuality.HighQuality;
                graphics.InterpolationMode = InterpolationMode.HighQualityBicubic;
                graphics.SmoothingMode = SmoothingMode.HighQuality;
                graphics.PixelOffsetMode = PixelOffsetMode.HighQuality;
                graphics.DrawImage(source, 0, 0, width, height);
            }

            string? directory = Path.GetDirectoryName(outputFull);
            if (!string.IsNullOrEmpty(directory))
            {
                Directory.CreateDirectory(directory);
            }

            string temporary = outputFull + ".tmp-" + Guid.NewGuid().ToString("N");
            Save(resized, temporary, extension, quality);
            File.Move(temporary, outputFull);
            return OperationResult.Ok(
                $"Saved {width} x {height} px to {outputFull} ({new FileInfo(outputFull).Length / 1024d:0.0} KB).");
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or OutOfMemoryException or ArgumentException)
        {
            return OperationResult.Fail("The image could not be converted: " + ex.Message);
        }
    }, cancellationToken);

    private static void Save(Bitmap bitmap, string path, string extension, int quality)
    {
        ImageFormat format = extension.Equals(".png", StringComparison.OrdinalIgnoreCase)
            ? ImageFormat.Png
            : extension.Equals(".bmp", StringComparison.OrdinalIgnoreCase)
                ? ImageFormat.Bmp
                : ImageFormat.Jpeg;

        if (format == ImageFormat.Jpeg)
        {
            ImageCodecInfo? codec = ImageCodecInfo.GetImageEncoders().FirstOrDefault(item =>
                item.FormatID == ImageFormat.Jpeg.Guid);
            if (codec is null)
            {
                bitmap.Save(path, format);
                return;
            }

            using var parameters = new EncoderParameters(1);
            parameters.Param[0] = new EncoderParameter(Encoder.Quality, (long)quality);
            bitmap.Save(path, codec, parameters);
            return;
        }

        bitmap.Save(path, format);
    }
}