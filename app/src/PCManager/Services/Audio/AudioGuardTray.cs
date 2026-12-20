// SPDX-License-Identifier: GPL-3.0-or-later
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using System.Windows.Threading;
using PCManager.Core.Audio;
using PCManager.Services.Abstractions;
using PCManager.Services.Audio;

namespace PCManager.Services.Audio;

/// <summary>
/// V9-12 Audio Guard tray icon: state colour, tooltip of at most 63 characters, and a menu with
/// Open, Pause 15 min, Pause 1 h, Pause until restart, Mute/Unmute now and Quit.
/// </summary>
public sealed class AudioGuardTray : IDisposable
{
    private readonly IAudioGuardRuntime _runtime;
    private readonly Action _open;
    private readonly Action _quit;
    private readonly Dispatcher _dispatcher;
    private readonly NotifyIcon _icon;
    private readonly ContextMenuStrip _menu;
    private readonly ToolStripMenuItem _pause15;
    private readonly ToolStripMenuItem _pause60;
    private readonly ToolStripMenuItem _pauseUntilRestart;
    private readonly ToolStripMenuItem _resume;
    private readonly ToolStripMenuItem _muteNow;
    private readonly ToolStripMenuItem _unmuteNow;
    private Icon? _stateIcon;
    private IntPtr _stateHandle;
    private bool _disposed;

    public AudioGuardTray(
        IAudioGuardRuntime runtime,
        Action open,
        Action quit,
        Dispatcher dispatcher)
    {
        _runtime = runtime ?? throw new ArgumentNullException(nameof(runtime));
        _open = open ?? throw new ArgumentNullException(nameof(open));
        _quit = quit ?? throw new ArgumentNullException(nameof(quit));
        _dispatcher = dispatcher;

        _menu = new ContextMenuStrip();
        _menu.Items.Add("Open Audio Guard", null, (_, _) => _open());

        _pause15 = new ToolStripMenuItem("Pause 15 min", null,
            (_, _) => _runtime.PauseFor(TimeSpan.FromMinutes(15)));
        _pause60 = new ToolStripMenuItem("Pause 1 h", null,
            (_, _) => _runtime.PauseFor(TimeSpan.FromHours(1)));
        _pauseUntilRestart = new ToolStripMenuItem("Pause until restart", null,
            (_, _) => _runtime.PauseUntilRestart());
        _resume = new ToolStripMenuItem("Resume", null, (_, _) => _runtime.Resume());
        _muteNow = new ToolStripMenuItem("Mute now", null, (_, _) => _runtime.MuteNow());
        _unmuteNow = new ToolStripMenuItem("Unmute now", null, (_, _) => _runtime.UnmuteNow());

        _menu.Items.Add(new ToolStripSeparator());
        _menu.Items.Add(_pause15);
        _menu.Items.Add(_pause60);
        _menu.Items.Add(_pauseUntilRestart);
        _menu.Items.Add(_resume);
        _menu.Items.Add(new ToolStripSeparator());
        _menu.Items.Add(_muteNow);
        _menu.Items.Add(_unmuteNow);
        _menu.Items.Add(new ToolStripSeparator());
        _menu.Items.Add("Quit FPM", null, (_, _) => _quit());

        _icon = new NotifyIcon
        {
            ContextMenuStrip = _menu,
            Visible = false,
        };
        _icon.DoubleClick += (_, _) => _open();
        _runtime.Changed += OnChanged;

        Update();
        _icon.Visible = true;
    }

    /// <summary>Tooltip for a state; always short enough for the 63-character tray limit.</summary>
    public static string TooltipFor(AudioGuardState state) => state switch
    {
        AudioGuardState.Watching => "FPM Audio Guard: Watching",
        AudioGuardState.MutedByFpm => "FPM Audio Guard: Muted by FPM",
        AudioGuardState.Paused => "FPM Audio Guard: Paused",
        _ => "FPM Audio Guard: Off",
    };

    public static Color ColorFor(AudioGuardState state) => state switch
    {
        AudioGuardState.Watching => Color.FromArgb(16, 124, 16),
        AudioGuardState.MutedByFpm => Color.FromArgb(193, 156, 0),
        AudioGuardState.Paused => Color.FromArgb(0, 120, 212),
        _ => Color.FromArgb(128, 128, 128),
    };

    public string CurrentTooltip => _icon.Text;

    private void OnChanged()
    {
        if (_disposed)
        {
            return;
        }

        if (_dispatcher.CheckAccess())
        {
            Update();
        }
        else
        {
            _ = _dispatcher.BeginInvoke(new Action(Update));
        }
    }

    private void Update()
    {
        if (_disposed)
        {
            return;
        }

        AudioGuardState state = _runtime.State;
        string tooltip = TooltipFor(state);
        _icon.Text = tooltip.Length <= 63 ? tooltip : tooltip[..63];
        SetStateIcon(state);

        bool active = state is AudioGuardState.Watching or AudioGuardState.MutedByFpm;
        _pause15.Enabled = active;
        _pause60.Enabled = active;
        _pauseUntilRestart.Enabled = active;
        _resume.Enabled = state == AudioGuardState.Paused;
        _muteNow.Enabled = active;
        _unmuteNow.Enabled = active || _runtime.Controller.ActiveEntries.Count > 0;
    }

    private void SetStateIcon(AudioGuardState state)
    {
        using var bitmap = new Bitmap(16, 16);
        using (Graphics graphics = Graphics.FromImage(bitmap))
        {
            graphics.SmoothingMode = SmoothingMode.AntiAlias;
            graphics.Clear(Color.Transparent);
            using var brush = new SolidBrush(ColorFor(state));
            graphics.FillEllipse(brush, 2, 2, 12, 12);
        }

        IntPtr handle = bitmap.GetHicon();
        _stateIcon = Icon.FromHandle(handle);
        _icon.Icon = _stateIcon;

        if (_stateHandle != IntPtr.Zero)
        {
            DestroyIcon(_stateHandle);
        }

        _stateHandle = handle;
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;
        _runtime.Changed -= OnChanged;
        _icon.Visible = false;
        _icon.Dispose();
        _menu.Dispose();
        _stateIcon?.Dispose();

        if (_stateHandle != IntPtr.Zero)
        {
            DestroyIcon(_stateHandle);
            _stateHandle = IntPtr.Zero;
        }
    }

    [DllImport("user32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool DestroyIcon(IntPtr hIcon);
}
