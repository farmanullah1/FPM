param(
    [int]$Runs = 3,
    [int]$Rows = 10000,
    [double]$StepPx = 360,
    [string]$OutCsv = "artifacts/v10-r0-04/scroll.csv"
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase, System.Xaml

$code = @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Data;
using System.Windows.Media;
using System.Windows.Threading;

public sealed class FpmBenchRow
{
    public string Name { get; set; }
    public string Folder { get; set; }
}

public sealed class FpmScrollResult
{
    public int Frames { get; set; }
    public double ElapsedMs { get; set; }
    public double ScrollHeight { get; set; }
    public double P50 { get; set; }
    public double P95 { get; set; }
    public double Worst { get; set; }
    public int Slow { get; set; }
    public double SlowPercent { get; set; }
}

public static class FpmScrollBench
{
    private static T FindChild<T>(DependencyObject parent) where T : DependencyObject
    {
        int count = VisualTreeHelper.GetChildrenCount(parent);
        for (int i = 0; i < count; i++)
        {
            DependencyObject child = VisualTreeHelper.GetChild(parent, i);
            if (child is T) return (T)child;
            T nested = FindChild<T>(child);
            if (nested != null) return nested;
        }
        return null;
    }

    public static FpmScrollResult Run(int rows, double stepPx)
    {
        List<FpmBenchRow> items = new List<FpmBenchRow>(rows);
        for (int i = 0; i < rows; i++)
        {
            items.Add(new FpmBenchRow
            {
                Name = "Download row " + (i + 1).ToString(CultureInfo.InvariantCulture),
                Folder = "C:\\Users\\owner\\Downloads\\sample-" + (i + 1).ToString(CultureInfo.InvariantCulture)
            });
        }

        DataTemplate template = new DataTemplate();
        StackPanelFactory(out template);

        ListBox list = new ListBox();
        list.ItemsSource = items;
        list.ItemTemplate = template;
        list.Background = Brushes.Transparent;
        list.BorderThickness = new Thickness(0);
        list.HorizontalContentAlignment = HorizontalAlignment.Stretch;
        VirtualizingPanel.SetIsVirtualizing(list, true);
        VirtualizingPanel.SetVirtualizationMode(list, VirtualizationMode.Recycling);
        VirtualizingPanel.SetScrollUnit(list, ScrollUnit.Pixel);
        ScrollViewer.SetCanContentScroll(list, true);
        ScrollViewer.SetHorizontalScrollBarVisibility(list, ScrollBarVisibility.Disabled);
        list.SetValue(ScrollViewer.VerticalScrollBarVisibilityProperty, ScrollBarVisibility.Auto);

        Window window = new Window();
        window.Title = "FPM 10k-row scroll baseline (synthetic WPF list)";
        window.Width = 1000;
        window.Height = 700;
        window.Content = list;

        ScrollViewer scroller = null;
        Stopwatch clock = new Stopwatch();
        List<double> intervals = new List<double>();
        double offset = 0;
        double last = 0;
        int frames = 0;
        int settle = 0;
        bool started = false;
        DispatcherFrame frame = new DispatcherFrame();
        DispatcherTimer timer = new DispatcherTimer();
        timer.Interval = TimeSpan.FromMilliseconds(900);

        EventHandler rendering = null;
        rendering = delegate(object sender, EventArgs e)
        {
            if (!started) return;
            double now = clock.Elapsed.TotalMilliseconds;
            if (last > 0) intervals.Add(now - last);
            last = now;
            frames++;
            if (offset <= scroller.ScrollableHeight + 1)
            {
                scroller.ScrollToVerticalOffset(offset);
                offset += stepPx;
                return;
            }
            settle++;
            if (settle >= 4) frame.Continue = false;
        };

        timer.Tick += delegate(object sender, EventArgs e)
        {
            timer.Stop();
            scroller = FindChild<ScrollViewer>(list);
            if (scroller == null) { frame.Continue = false; return; }
            clock.Start();
            started = true;
            CompositionTarget.Rendering += rendering;
        };

        window.Loaded += delegate(object sender, RoutedEventArgs e)
        {
            timer.Start();
        };

        window.Show();
        Dispatcher.PushFrame(frame);
        CompositionTarget.Rendering -= rendering;
        timer.Stop();
        window.Close();

        FpmScrollResult result = new FpmScrollResult();
        result.Frames = frames;
        result.ElapsedMs = clock.Elapsed.TotalMilliseconds;
        result.ScrollHeight = scroller == null ? 0 : scroller.ScrollableHeight;
        intervals.Sort();
        result.P50 = Percentile(intervals, 0.50);
        result.P95 = Percentile(intervals, 0.95);
        result.Worst = intervals.Count == 0 ? 0 : intervals[intervals.Count - 1];
        result.Slow = intervals.Count(x => x > 33.0);
        result.SlowPercent = intervals.Count == 0 ? 0 : result.Slow * 100.0 / intervals.Count;
        return result;
    }

    private static void StackPanelFactory(out DataTemplate template)
    {
        template = new DataTemplate();
        FrameworkElementFactory stack = new FrameworkElementFactory(typeof(StackPanel));
        stack.SetValue(StackPanel.MarginProperty, new Thickness(10, 6, 10, 6));
        FrameworkElementFactory name = new FrameworkElementFactory(typeof(TextBlock));
        name.SetBinding(TextBlock.TextProperty, new Binding("Name"));
        name.SetValue(TextBlock.FontWeightProperty, FontWeights.SemiBold);
        FrameworkElementFactory folder = new FrameworkElementFactory(typeof(TextBlock));
        folder.SetBinding(TextBlock.TextProperty, new Binding("Folder"));
        folder.SetValue(TextBlock.ForegroundProperty, Brushes.Gray);
        folder.SetValue(TextBlock.FontSizeProperty, 11.0);
        stack.AppendChild(name);
        stack.AppendChild(folder);
        template.VisualTree = stack;
        template.Seal();
    }

    private static double Percentile(List<double> sorted, double percentile)
    {
        if (sorted.Count == 0) return 0;
        int index = (int)Math.Ceiling(percentile * sorted.Count) - 1;
        if (index < 0) index = 0;
        if (index >= sorted.Count) index = sorted.Count - 1;
        return sorted[index];
    }
}
'@

Add-Type -TypeDefinition $code -ReferencedAssemblies PresentationFramework, PresentationCore, WindowsBase, System.Xaml

$repoRoot = Split-Path -Parent $PSScriptRoot
$out = Join-Path $repoRoot $OutCsv
New-Item -ItemType Directory -Force (Split-Path -Parent $out) | Out-Null

$rowsOut = New-Object System.Collections.Generic.List[object]
for ($run = 1; $run -le $Runs; $run++) {
    $result = [FpmScrollBench]::Run($Rows, $StepPx)
    $row = [pscustomobject][ordered]@{
        run = $run
        rows = $Rows
        step_px = $StepPx
        frames = $result.Frames
        elapsed_ms = [math]::Round($result.ElapsedMs, 1)
        scroll_height = [math]::Round($result.ScrollHeight, 1)
        p50_ms = [math]::Round($result.P50, 2)
        p95_ms = [math]::Round($result.P95, 2)
        worst_ms = [math]::Round($result.Worst, 2)
        slow_frames_gt_33ms = $result.Slow
        slow_percent = [math]::Round($result.SlowPercent, 1)
        condition = "synthetic WPF virtualized ListBox, 10000 rows, Recycling, pixel scroll, 360 px/frame; 60 Hz display"
    }
    $rowsOut.Add($row)
    Write-Host ("Run {0}: frames={1}, elapsed={2} ms, p50={3} ms, p95={4} ms, worst={5} ms, slow>33ms={6} ({7}%)" -f `
        $run, $result.Frames, [math]::Round($result.ElapsedMs, 1), [math]::Round($result.P50, 2), `
        [math]::Round($result.P95, 2), [math]::Round($result.Worst, 2), $result.Slow, [math]::Round($result.SlowPercent, 1))
}
$rowsOut | Export-Csv $out -NoTypeInformation -Encoding UTF8
Write-Host "Wrote $out"
