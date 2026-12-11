// SPDX-License-Identifier: GPL-3.0-or-later
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media.Imaging;
using Point = System.Windows.Point;

namespace PCManager.Views;

public enum RegionCaptureMode
{
    Color,
    Region,
}

public sealed record RegionCaptureResult(BitmapSource Screenshot, Int32Rect Region);

public partial class RegionCaptureWindow : Window
{
    private readonly RegionCaptureMode _mode;
    private Point _start;
    private bool _dragging;

    public RegionCaptureWindow(RegionCaptureMode mode)
    {
        _mode = mode;
        InitializeComponent();
        HintText.Text = mode == RegionCaptureMode.Color
            ? "Click a pixel to read its color. Esc cancels."
            : "Drag a region to read its text. Esc cancels.";

        Left = SystemParameters.VirtualScreenLeft;
        Top = SystemParameters.VirtualScreenTop;
        Width = SystemParameters.VirtualScreenWidth;
        Height = SystemParameters.VirtualScreenHeight;
        ScreenImage.Source = CaptureScreen();
    }

    public RegionCaptureResult? Result { get; private set; }

    protected override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        base.OnMouseLeftButtonDown(e);
        _start = e.GetPosition(ScreenImage);
        _dragging = true;
        Mouse.Capture(this);

        if (_mode == RegionCaptureMode.Color)
        {
            Complete(ToRegion(_start, _start));
            return;
        }

        SelectionBorder.Visibility = Visibility.Visible;
        PositionSelection(_start, _start);
    }

    protected override void OnMouseMove(MouseEventArgs e)
    {
        base.OnMouseMove(e);
        if (_dragging && _mode == RegionCaptureMode.Region)
        {
            PositionSelection(_start, e.GetPosition(ScreenImage));
        }
    }

    protected override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        base.OnMouseLeftButtonUp(e);
        if (!_dragging)
        {
            return;
        }

        _dragging = false;
        Mouse.Capture(null);

        if (_mode == RegionCaptureMode.Region)
        {
            Point end = e.GetPosition(ScreenImage);
            Int32Rect region = ToRegion(_start, end);
            if (region.Width < 2 || region.Height < 2)
            {
                SelectionBorder.Visibility = Visibility.Collapsed;
                return;
            }

            Complete(region);
        }
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (e.Key == Key.Escape)
        {
            DialogResult = false;
        }
    }

    private void Complete(Int32Rect region)
    {
        if (ScreenImage.Source is not BitmapSource source)
        {
            DialogResult = false;
            return;
        }

        Result = new RegionCaptureResult(source, region);
        DialogResult = true;
    }

    private void PositionSelection(Point start, Point end)
    {
        double left = Math.Min(start.X, end.X);
        double top = Math.Min(start.Y, end.Y);
        SelectionBorder.Margin = new Thickness(left, top, 0, 0);
        SelectionBorder.Width = Math.Abs(end.X - start.X);
        SelectionBorder.Height = Math.Abs(end.Y - start.Y);
        SelectionBorder.HorizontalAlignment = HorizontalAlignment.Left;
        SelectionBorder.VerticalAlignment = VerticalAlignment.Top;
    }

    private Int32Rect ToRegion(Point start, Point end)
    {
        if (ScreenImage.Source is not BitmapSource source || ScreenImage.ActualWidth <= 0 || ScreenImage.ActualHeight <= 0)
        {
            return new Int32Rect(0, 0, 1, 1);
        }

        double scaleX = source.PixelWidth / ScreenImage.ActualWidth;
        double scaleY = source.PixelHeight / ScreenImage.ActualHeight;
        int x = (int)Math.Round(Math.Min(start.X, end.X) * scaleX);
        int y = (int)Math.Round(Math.Min(start.Y, end.Y) * scaleY);
        int width = Math.Max(1, (int)Math.Round(Math.Abs(end.X - start.X) * scaleX));
        int height = Math.Max(1, (int)Math.Round(Math.Abs(end.Y - start.Y) * scaleY));

        x = Math.Clamp(x, 0, Math.Max(0, source.PixelWidth - 1));
        y = Math.Clamp(y, 0, Math.Max(0, source.PixelHeight - 1));
        width = Math.Clamp(width, 1, source.PixelWidth - x);
        height = Math.Clamp(height, 1, source.PixelHeight - y);
        return new Int32Rect(x, y, width, height);
    }

    private static BitmapSource CaptureScreen()
    {
        int x = (int)SystemParameters.VirtualScreenLeft;
        int y = (int)SystemParameters.VirtualScreenTop;
        int width = Math.Max(1, (int)SystemParameters.VirtualScreenWidth);
        int height = Math.Max(1, (int)SystemParameters.VirtualScreenHeight);

        using var bitmap = new Bitmap(width, height);
        using (Graphics graphics = Graphics.FromImage(bitmap))
        {
            graphics.CopyFromScreen(x, y, 0, 0, new System.Drawing.Size(width, height), CopyPixelOperation.SourceCopy);
        }

        IntPtr handle = bitmap.GetHbitmap();
        try
        {
            BitmapSource source = Imaging.CreateBitmapSourceFromHBitmap(
                handle,
                IntPtr.Zero,
                Int32Rect.Empty,
                BitmapSizeOptions.FromEmptyOptions());
            source.Freeze();
            return source;
        }
        finally
        {
            DeleteObject(handle);
        }
    }

    [DllImport("gdi32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool DeleteObject(IntPtr hObject);
}