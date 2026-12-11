// SPDX-License-Identifier: GPL-3.0-or-later
using System.Drawing;
using System.Drawing.Imaging;
using PCManager.Core.Models;
using PCManager.Core.Tools;
using PCManager.Services.Abstractions;
using PCManager.Services.Toolbox;
using Xunit;

namespace PCManager.Tests;

public sealed class AiToolTests
{
    [Fact]
    public void Shortcut_validation_accepts_default_and_rejects_reserved_chord()
    {
        Assert.True(AiShortcut.TryValidate(AiShortcut.Default, out string error));
        Assert.Empty(error);
        Assert.False(AiShortcut.TryValidate("Ctrl+Shift+A", out error));
        Assert.Contains("reserved", error, StringComparison.OrdinalIgnoreCase);
        Assert.False(AiShortcut.TryValidate("Y", out error));
        Assert.Contains("modifier", error, StringComparison.OrdinalIgnoreCase);
        Assert.False(AiShortcut.TryValidate("Ctrl+Alt", out error));
        Assert.Contains("non-modifier", error, StringComparison.OrdinalIgnoreCase);
    }

    [Fact]
    public void Unit_converter_uses_real_factors_and_temperature_formula()
    {
        Assert.True(UnitConverter.TryConvert("length", "km", "m", 1.5, out double metres, out _));
        Assert.Equal(1500, metres, 6);
        Assert.True(UnitConverter.TryConvert("data", "gb", "mb", 2, out double megabytes, out _));
        Assert.Equal(2048, megabytes, 6);
        Assert.True(UnitConverter.TryConvert("temperature", "c", "f", 100, out double fahrenheit, out _));
        Assert.Equal(212, fahrenheit, 6);
        Assert.True(UnitConverter.TryConvert("temperature", "f", "c", 32, out double celsius, out _));
        Assert.Equal(0, celsius, 6);
        Assert.False(UnitConverter.TryConvert("length", "m", "bogus", 1, out _, out string error));
        Assert.Contains("supported", error, StringComparison.OrdinalIgnoreCase);
    }

    [Fact]
    public void Text_cleaner_removes_line_breaks_spaces_and_changes_case()
    {
        string cleaned = TextCleaner.Clean(
            "  hello   world\r\n  next   line  ",
            removeLineBreaks: true,
            collapseSpaces: true,
            TextCaseChange.Title);
        Assert.Equal("Hello World Next Line", cleaned);

        string upper = TextCleaner.Clean("fpm", false, false, TextCaseChange.Upper);
        Assert.Equal("FPM", upper);
    }

    [Fact]
    public void Color_formats_produce_hex_rgb_and_hsl()
    {
        Assert.Equal("#FF0000", ColorFormats.Hex(255, 0, 0));
        Assert.Equal("rgb(255, 0, 0)", ColorFormats.Rgb(255, 0, 0));
        Assert.Equal("hsl(0, 100%, 50%)", ColorFormats.Hsl(255, 0, 0));
    }

    [Fact]
    public async Task File_hash_reads_a_real_file_and_compares_case_insensitively()
    {
        string path = Path.Combine(Path.GetTempPath(), "fpm-hash-" + Guid.NewGuid().ToString("N") + ".txt");
        await File.WriteAllTextAsync(path, "hello");
        try
        {
            var service = new FileHashService();
            FileHashResult result = await service.ComputeAsync(
                path,
                "2CF24DBA5FB0A30E26E83B2AC5B9E29E1B161E5C1FA7425E73043362938B9824");

            Assert.True(result.Success, result.Message);
            Assert.Equal("2CF24DBA5FB0A30E26E83B2AC5B9E29E1B161E5C1FA7425E73043362938B9824", result.Sha256);
            Assert.True(result.Matches);
        }
        finally
        {
            File.Delete(path);
        }
    }

    [Fact]
    public async Task Image_resize_writes_a_new_file_and_never_overwrites()
    {
        string root = Path.Combine(Path.GetTempPath(), "fpm-resize-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(root);
        string input = Path.Combine(root, "source.png");
        string output = Path.Combine(root, "small.png");

        try
        {
            using (var bitmap = new Bitmap(100, 50))
            using (Graphics graphics = Graphics.FromImage(bitmap))
            {
                graphics.Clear(Color.CornflowerBlue);
                bitmap.Save(input, ImageFormat.Png);
            }

            var service = new ImageResizeService();
            OperationResult first = await service.ResizeAsync(input, output, 40, 90);
            Assert.True(first.Success, first.Message);
            Assert.True(File.Exists(input));
            Assert.True(File.Exists(output));

            using (Image resized = Image.FromFile(output))
            {
                Assert.Equal(40, resized.Width);
                Assert.Equal(20, resized.Height);
            }

            OperationResult second = await service.ResizeAsync(input, output, 40, 90);
            Assert.False(second.Success);
            Assert.Contains("already exists", second.Message, StringComparison.OrdinalIgnoreCase);
        }
        finally
        {
            try { Directory.Delete(root, recursive: true); } catch { }
        }
    }

    [Fact]
    public async Task Windows_ocr_reads_text_from_a_real_bitmap()
    {
        string path = Path.Combine(Path.GetTempPath(), "fpm-ocr-" + Guid.NewGuid().ToString("N") + ".png");
        try
        {
            using (var bitmap = new Bitmap(420, 130))
            using (Graphics graphics = Graphics.FromImage(bitmap))
            using (var font = new Font("Segoe UI", 30, FontStyle.Bold))
            {
                graphics.Clear(Color.White);
                graphics.DrawString("FPM OCR TEST 123", font, Brushes.Black, 10, 35);
                bitmap.Save(path, ImageFormat.Png);
            }

            var service = new OcrService(new TestLogger());
            OcrResult result = await service.RecognizeAsync(path);
            Assert.True(result.Success, result.Message);
            Assert.Contains("FPM", result.Text, StringComparison.OrdinalIgnoreCase);
        }
        finally
        {
            File.Delete(path);
        }
    }

    [Fact]
    public void Catalog_contains_named_tools_and_hides_unavailable_qr_decoder()
    {
        var service = new ToolboxService(new NoOpLauncher(), new TestLogger());
        var tools = service.GetTools();

        Assert.Contains(tools, tool => tool.Id == "circle-to-act");
        Assert.Contains(tools, tool => tool.Id == "color-picker");
        Assert.Contains(tools, tool => tool.Id == "file-hash");
        Assert.Contains(tools, tool => tool.Id == "image-resize");
        Assert.Contains(tools, tool => tool.Id == "unit-converter");
        Assert.Contains(tools, tool => tool.Id == "focus-timer");
        Assert.Contains(tools, tool => tool.Id == "text-cleaner");
        Assert.Contains(tools, tool => tool.Id == "clipboard-history");
        Assert.DoesNotContain(tools, tool => tool.Id.Contains("qr", StringComparison.OrdinalIgnoreCase));
        Assert.All(tools, tool => Assert.False(string.IsNullOrWhiteSpace(tool.Icon3DKey)));
        Assert.All(tools, tool => Assert.True(Enum.IsDefined(tool.Category)));
        Assert.All(tools.Where(tool => tool.RequiresProvider), tool => Assert.False(string.IsNullOrWhiteSpace(tool.Target)));
    }

    [Fact]
    public void Catalog_filter_uses_real_categories_and_hidden_ids()
    {
        var service = new ToolboxService(new NoOpLauncher(), new TestLogger());
        var tools = service.GetTools();

        var capture = AiToolFilter.Filter(tools, "Capture", Array.Empty<string>());
        Assert.Contains(capture, tool => tool.Id == "circle-to-act");
        Assert.Contains(capture, tool => tool.Id == "color-picker");
        Assert.DoesNotContain(capture, tool => tool.Id == "file-hash");

        var withoutHash = AiToolFilter.Filter(tools, "All", new[] { "file-hash" });
        Assert.DoesNotContain(withoutHash, tool => tool.Id == "file-hash");
        Assert.Equal(tools.Count - 1, withoutHash.Count);
    }

    private sealed class NoOpLauncher : IToolLauncher
    {
        public void Start(string fileName, string? arguments = null) { }
        public void OpenUri(string uri) { }
        public void OpenFolder(string path) { }
    }
}