// SPDX-License-Identifier: GPL-3.0-or-later
using System.Drawing;
using System.Drawing.Imaging;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Infrastructure;
using PCManager.Services.Interop;
using PCManager.Services.Sensors;

namespace PCManager.Services.Toolbox;

/// <summary>
/// Toolbox entries. Every tool performs a real action:
///   - Screenshot  : GDI BitBlt of the whole virtual desktop into a PNG.
///   - Recorder    : opens the built-in Xbox Game Bar recorder (ms-gamebar:), falling back
///                   to the Windows Steps Recorder (psr.exe) when Game Bar is unavailable.
///   - Calculator  : calc.exe through the shell.
///   - Notepad     : notepad.exe.
///   - DNS flush   : ipconfig /flushdns, the documented way to clear the resolver cache.
///   - Quick links : opens the everyday web destinations in the default browser.
/// </summary>
public sealed class ToolboxService : IToolboxService
{
    private static readonly string[] QuickLinks =
    {
        "https://www.bing.com/",
        "https://github.com/",
        "https://learn.microsoft.com/"
    };

    private readonly IToolLauncher _launcher;
    private readonly IAppLogger _logger;
    private readonly IBatteryProbe? _battery;

    public ToolboxService(IToolLauncher launcher, IAppLogger logger, IBatteryProbe? battery = null)
    {
        _launcher = launcher;
        _logger = logger;
        _battery = battery;
    }

    public event EventHandler? Changed;

    public void NotifyChanged() => Changed?.Invoke(this, EventArgs.Empty);

    public IReadOnlyList<ToolboxTool> GetTools() => new List<ToolboxTool>
    {
        new() { Id = "circle-to-act", Title = "Capture & Act", Description = "Capture a region, read its text and copy the result.", Icon3DKey = "CircleToAct", Category = AiToolCategory.Capture, LaunchKind = AiToolLaunchKind.CircleToAct },
        new() { Id = "screenshot", Title = "Screenshot", Description = "Capture every screen and save a PNG.", Icon3DKey = "Screenshot", Category = AiToolCategory.Capture, LaunchKind = AiToolLaunchKind.Screenshot },
        new() { Id = "screenshot-folder", Title = "Screenshot folder", Description = "Open the folder where FPM saves screenshots.", Icon3DKey = "Screenshot", Category = AiToolCategory.Capture, LaunchKind = AiToolLaunchKind.OpenFolder },
        new() { Id = "color-picker", Title = "Color picker", Description = "Pick a pixel and copy HEX, RGB or HSL.", Icon3DKey = "ImageSearch", Category = AiToolCategory.Capture, LaunchKind = AiToolLaunchKind.LocalWindow },
        new() { Id = "screen-recorder", Title = "Screen recorder", Description = "Record the screen with Windows Game Bar.", Icon3DKey = "Screenshot", Category = AiToolCategory.Capture, LaunchKind = AiToolLaunchKind.External },

        new() { Id = "translate", Title = "Translate", Description = "Translate text in your browser; no provider key is required.", Icon3DKey = "Translate", Category = AiToolCategory.Text, LaunchKind = AiToolLaunchKind.Browser, Target = "https://www.bing.com/translator", RequiresProvider = true },
        new() { Id = "ocr", Title = "OCR text & table", Description = "Read text from a captured region with Windows OCR.", Icon3DKey = "Ocr", Category = AiToolCategory.Text, LaunchKind = AiToolLaunchKind.LocalWindow },
        new() { Id = "captions", Title = "Captions", Description = "Open Windows live captions settings.", Icon3DKey = "Captions", Category = AiToolCategory.Text, LaunchKind = AiToolLaunchKind.External, Target = "ms-settings:easeofaccess-closedcaptioning" },
        new() { Id = "notepad", Title = "Notepad", Description = "Open a blank text document.", Icon3DKey = "Notepad", Category = AiToolCategory.Text, LaunchKind = AiToolLaunchKind.External, Target = "notepad.exe" },
        new() { Id = "text-cleaner", Title = "Text cleaner", Description = "Remove line breaks and extra spaces, change case and copy.", Icon3DKey = "Notepad", Category = AiToolCategory.Text, LaunchKind = AiToolLaunchKind.LocalWindow },
        new() { Id = "clipboard-history", Title = "Clipboard history", Description = "Open Windows clipboard history settings; FPM never monitors it.", Icon3DKey = "Lock", Category = AiToolCategory.Text, LaunchKind = AiToolLaunchKind.ClipboardSettings },

        new() { Id = "file-hash", Title = "File hash checker", Description = "Verify SHA-256, SHA-1 and MD5 against a pasted value.", Icon3DKey = "Lock", Category = AiToolCategory.System, LaunchKind = AiToolLaunchKind.LocalWindow },
        new() { Id = "image-resize", Title = "Image resize & convert", Description = "Resize to a maximum side and save PNG, JPG or BMP.", Icon3DKey = "ImageSearch", Category = AiToolCategory.Convert, LaunchKind = AiToolLaunchKind.LocalWindow },
        new() { Id = "unit-converter", Title = "Unit converter", Description = "Convert length, mass, temperature, data size and speed offline.", Icon3DKey = "Calculator", Category = AiToolCategory.Convert, LaunchKind = AiToolLaunchKind.LocalWindow },

        new() { Id = "calculator", Title = "Calculator", Description = "Open the Windows calculator.", Icon3DKey = "Calculator", Category = AiToolCategory.System, LaunchKind = AiToolLaunchKind.External, Target = "calc.exe" },
        new() { Id = "taskmgr", Title = "Task Manager", Description = "Open Windows Task Manager.", Icon3DKey = "ProcessList", Category = AiToolCategory.System, LaunchKind = AiToolLaunchKind.External, Target = "taskmgr.exe" },
        new() { Id = "dns-flush", Title = "DNS / network flush", Description = "Clear the DNS cache and renew the resolver state.", Icon3DKey = "Network", Category = AiToolCategory.System, LaunchKind = AiToolLaunchKind.External },
        new() { Id = "focus-timer", Title = "Focus timer", Description = "Start a Pomodoro timer that respects quiet mode.", Icon3DKey = "ResourceMonitor", Category = AiToolCategory.System, LaunchKind = AiToolLaunchKind.LocalWindow },
        new() { Id = "battery-report", Title = "Battery report", Description = "Generate Windows' own battery report and open it.", Icon3DKey = "Battery", Category = AiToolCategory.System, LaunchKind = AiToolLaunchKind.External },

        new() { Id = "quick-links", Title = "Quick web links", Description = "Open your saved web destinations.", Icon3DKey = "QuickLinks", Category = AiToolCategory.Web, LaunchKind = AiToolLaunchKind.Browser },
        new() { Id = "translator", Title = "Translator", Description = "Open a full translator in your browser.", Icon3DKey = "Translate", Category = AiToolCategory.Web, LaunchKind = AiToolLaunchKind.Browser, Target = "https://translate.google.com/", RequiresProvider = true },
        new() { Id = "currency", Title = "Currency converter", Description = "Open a currency converter in your browser.", Icon3DKey = "Currency", Category = AiToolCategory.Web, LaunchKind = AiToolLaunchKind.Browser, Target = "https://www.bing.com/search?q=currency+converter", RequiresProvider = true },
        new() { Id = "weather", Title = "Weather", Description = "Open the weather forecast in your browser.", Icon3DKey = "Weather", Category = AiToolCategory.Web, LaunchKind = AiToolLaunchKind.Browser, Target = "https://www.bing.com/weather", RequiresProvider = true },
        new() { Id = "image-search", Title = "Image search", Description = "Search images in your browser.", Icon3DKey = "ImageSearch", Category = AiToolCategory.Web, LaunchKind = AiToolLaunchKind.Browser, Target = "https://www.bing.com/images", RequiresProvider = true },
        new() { Id = "calendar", Title = "Calendar", Description = "Open the Windows calendar app.", Icon3DKey = "Calendar", Category = AiToolCategory.Web, LaunchKind = AiToolLaunchKind.External, Target = "outlookcal:" },
    };

    public async Task<OperationResult> LaunchAsync(string toolId, CancellationToken cancellationToken = default)
    {
        try
        {
            switch (toolId)
            {
                case "screenshot":
                    string? path = await TakeScreenshotAsync(cancellationToken).ConfigureAwait(false);
                    if (path is null)
                    {
                        return OperationResult.Fail("The screenshot could not be captured.");
                    }

                    _launcher.Start(path);
                    _logger.Info($"Screenshot saved to {path}.");
                    return OperationResult.Ok($"Screenshot saved to {path}");

                case "screen-recorder":
                    return StartRecorder();

                case "calculator":
                    _launcher.Start("calc.exe");
                    return OperationResult.Ok("Calculator opened.");

                case "notepad":
                    _launcher.Start("notepad.exe");
                    return OperationResult.Ok("Notepad opened.");

                case "taskmgr":
                    _launcher.Start("taskmgr.exe");
                    return OperationResult.Ok("Task Manager opened.");

                case "battery-report":
                    return GenerateBatteryReport();

                case "dns-flush":
                    ProcessResult result = ProcessRunner.Run("ipconfig.exe", "/flushdns", TimeSpan.FromSeconds(20));
                    _logger.Info($"DNS flush exit code {result.ExitCode}.");
                    return result.Success
                        ? OperationResult.Ok("DNS resolver cache flushed.")
                        : OperationResult.Fail(result.Message.Length > 0 ? result.Message : "The flush command failed.");

                case "quick-links":
                    foreach (string link in QuickLinks)
                    {
                        _launcher.OpenUri(link);
                    }

                    return OperationResult.Ok("Opened quick links in your browser.");

                case "screenshot-folder":
                {
                    string folder = Path.Combine(
                        Environment.GetFolderPath(Environment.SpecialFolder.MyPictures),
                        "Farmanullah PC Manager Screenshots");
                    Directory.CreateDirectory(folder);
                    _launcher.OpenFolder(folder);
                    return OperationResult.Ok("Screenshot folder opened.");
                }

                case "translate":
                case "translator":
                case "currency":
                case "weather":
                case "image-search":
                {
                    ToolboxTool? browserTool = GetTools().FirstOrDefault(tool => tool.Id == toolId);
                    if (browserTool is not null && browserTool.Target.Length > 0)
                    {
                        _launcher.OpenUri(browserTool.Target);
                        return OperationResult.Ok($"{browserTool.Title} opened in your browser. No provider key is configured, so the browser fallback was used.");
                    }

                    return OperationResult.Fail("No browser address is configured for this tool.");
                }

                case "captions":
                    _launcher.OpenUri("ms-settings:easeofaccess-closedcaptioning");
                    return OperationResult.Ok("Windows captions settings opened.");

                case "clipboard-history":
                    _launcher.OpenUri("ms-settings:clipboard");
                    return OperationResult.Ok("Windows clipboard history settings opened. FPM does not monitor the clipboard.");

                case "calendar":
                    try
                    {
                        _launcher.Start("outlookcal:");
                    }
                    catch (Exception)
                    {
                        _launcher.OpenUri("https://outlook.live.com/calendar/");
                    }

                    return OperationResult.Ok("Calendar opened.");

                case "circle-to-act":
                case "color-picker":
                case "ocr":
                case "file-hash":
                case "image-resize":
                case "unit-converter":
                case "focus-timer":
                case "text-cleaner":
                    return OperationResult.Fail("This local tool opens its own panel; launch it from AI Tools.");

                default:
                    return OperationResult.Fail($"Unknown tool '{toolId}'.");
            }
        }
        catch (Exception ex)
        {
            _logger.Error($"Tool '{toolId}' failed.", ex);
            return OperationResult.Fail(ex.Message);
        }
    }

    /// <summary>
    /// V8-21c9b: Windows' own <c>powercfg /batteryreport</c> writes an HTML report; on a desktop
    /// with no battery there is nothing to report, so that is said plainly instead of writing an
    /// empty document and calling it a success.
    /// </summary>
    private OperationResult GenerateBatteryReport()
    {
        if (_battery is not null && !_battery.Read().HasBattery)
        {
            return OperationResult.Fail(
                "No battery detected, so Windows has no battery data to report on this PC.");
        }

        string path = Path.Combine(AppInfo.DataFolder, "battery-report.html");
        try
        {
            Directory.CreateDirectory(AppInfo.DataFolder);
        }
        catch (Exception ex)
        {
            _logger.Error("The battery report folder could not be created.", ex);
            return OperationResult.Fail("The report folder could not be created: " + ex.Message);
        }

        ProcessResult result = ProcessRunner.Run(
            "powercfg.exe",
            new[] { "/batteryreport", "/output", path },
            TimeSpan.FromSeconds(30));
        _logger.Info($"Battery report exit code {result.ExitCode}.");

        if (result.ExitCode != 0 || !File.Exists(path))
        {
            string detail = result.StandardError.Trim();
            return OperationResult.Fail(detail.Length > 0
                ? detail
                : "Windows did not write a battery report.");
        }

        _launcher.Start(path);
        return OperationResult.Ok($"Battery report saved to {path} and opened.");
    }

    /// <summary>Game Bar records the foreground window or the whole screen to MP4.</summary>
    private OperationResult StartRecorder()
    {
        try
        {
            _launcher.OpenUri("ms-gamebar:");
            return OperationResult.Ok("Game Bar opened - press the record button (or Win+Alt+R) to start recording.");
        }
        catch (Exception)
        {
            // Game Bar can be removed by policy; Steps Recorder ships with Windows.
            _launcher.Start("psr.exe");
            return OperationResult.Ok("Game Bar is unavailable, so the Windows Steps Recorder was opened instead.");
        }
    }

    private Task<string?> TakeScreenshotAsync(CancellationToken cancellationToken = default) => Task.Run(() =>
    {
        try
        {
            // Virtual desktop bounds cover all monitors, including monitors left of the
            // primary one (negative X).
            int x = NativeMethods.GetSystemMetrics(NativeMethods.SM_XVIRTUALSCREEN);
            int y = NativeMethods.GetSystemMetrics(NativeMethods.SM_YVIRTUALSCREEN);
            int width = NativeMethods.GetSystemMetrics(NativeMethods.SM_CXVIRTUALSCREEN);
            int height = NativeMethods.GetSystemMetrics(NativeMethods.SM_CYVIRTUALSCREEN);

            if (width <= 0 || height <= 0)
            {
                return null;
            }

            string folder = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.MyPictures),
                "Farmanullah PC Manager Screenshots");

            Directory.CreateDirectory(folder);

            string file = Path.Combine(folder, $"Screenshot_{DateTime.Now:yyyyMMdd_HHmmss}.png");

            using var bitmap = new Bitmap(width, height);
            using (Graphics graphics = Graphics.FromImage(bitmap))
            {
                graphics.CopyFromScreen(x, y, 0, 0, new Size(width, height), CopyPixelOperation.SourceCopy);
            }

            bitmap.Save(file, ImageFormat.Png);
            return file;
        }
        catch (Exception)
        {
            return null;
        }
    }, cancellationToken);
}
