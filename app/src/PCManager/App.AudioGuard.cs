// SPDX-License-Identifier: GPL-3.0-or-later
using Microsoft.Extensions.DependencyInjection;
using PCManager.Core.Audio;
using PCManager.Core.Input;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Audio;
using PCManager.Services.Windows;
using PCManager.ViewModels;

namespace PCManager;

/// <summary>
/// Audio Guard app wiring (V9-12): runtime startup/cleanup, tray icon, opt-in hotkey and the
/// Settings -> Features toggle. Off stays inert: nothing starts until the feature is enabled.
/// </summary>
public partial class App
{
    private AudioGuardTray? _audioGuardTray;

    /// <summary>V9-12: splash is suppressed in --background mode.</summary>
    private bool WantsSplash(AppSettings settings, string[] args) =>
        !_background
        && settings.ShowSplash
        && !args.Any(argument => string.Equals(argument, "--no-splash", StringComparison.OrdinalIgnoreCase));

    /// <summary>V9-12: --background with Audio Guard off has nothing to guard, so it exits quietly.</summary>
    private bool TryExitBackgroundWithoutAudioGuard(IAppLogger logger)
    {
        if (!_background || _services?.GetService<ISettingsService>()?.Current.AudioGuardEnabled == true)
        {
            return false;
        }

        logger.Info("Background mode started while Audio Guard is off; exiting.");
        _isExiting = true;
        Shutdown();
        return true;
    }

    /// <summary>V9-12: --background keeps the tray icon and Audio Guard alive with the window hidden.</summary>
    private void HideMainWindowForBackground(System.Windows.Window window, IAppLogger logger)
    {
        if (!_background)
        {
            return;
        }

        window.Hide();
        logger.Info("Background mode started: Audio Guard runs with the tray icon, window hidden.");
    }
    private IAudioGuardRuntime? _audioGuardRuntimeObserved;
    private bool _audioGuardHotkeyWired;

    private void StartAudioGuard(ServiceProvider services)
    {
        IAppLogger? logger = services.GetService<IAppLogger>();

        try
        {
            IAudioGuardRuntime? runtime = services.GetService<IAudioGuardRuntime>();
            if (runtime is null)
            {
                return;
            }

            if (!ReferenceEquals(_audioGuardRuntimeObserved, runtime))
            {
                if (_audioGuardRuntimeObserved is not null)
                {
                    _audioGuardRuntimeObserved.Changed -= OnAudioGuardRuntimeChanged;
                }

                _audioGuardRuntimeObserved = runtime;
                runtime.Changed += OnAudioGuardRuntimeChanged;
            }

            runtime.StartIfEnabled();

            AudioGuardViewModel? page = services.GetService<AudioGuardViewModel>();
            if (!_audioGuardHotkeyWired)
            {
                AudioGuardHotkeyService? hotkey = services.GetService<AudioGuardHotkeyService>();
                if (hotkey is not null)
                {
                    hotkey.Invoked += (_, _) => ToggleAudioGuardFromHotkey(services);
                    _audioGuardHotkeyWired = true;
                }

                if (page is not null)
                {
                    page.HotkeySettingsChanged += () => ApplyAudioGuardHotkey(services);
                }
            }

            ApplyAudioGuardHotkey(services);
            SyncAudioGuardTray(services);
        }
        catch (Exception ex)
        {
            logger?.Error("Audio Guard startup failed.", ex);
        }
    }

    private void OnAudioGuardRuntimeChanged()
    {
        if (_services is null || _isExiting)
        {
            return;
        }

        Dispatcher.BeginInvoke(new Action(() =>
        {
            if (_services is not null && !_isExiting)
            {
                SyncAudioGuardTray(_services);
            }
        }));
    }

    private void SyncAudioGuardTray(ServiceProvider services)
    {
        try
        {
            bool enabled = services.GetService<ISettingsService>()?.Current.AudioGuardEnabled ?? false;
            if (!enabled)
            {
                _audioGuardTray?.Dispose();
                _audioGuardTray = null;
                return;
            }

            if (_audioGuardTray is not null)
            {
                return;
            }

            IAudioGuardRuntime? runtime = services.GetService<IAudioGuardRuntime>();
            if (runtime is null)
            {
                return;
            }

            _audioGuardTray = new AudioGuardTray(
                runtime,
                () => Dispatcher.BeginInvoke(new Action(() =>
                {
                    RequestShow();
                    OpenPageFromTray(PageKeys.AudioGuard);
                })),
                () => Dispatcher.BeginInvoke(new Action(ExitNow)),
                Dispatcher);
        }
        catch (Exception ex)
        {
            services.GetService<IAppLogger>()?.Error("Audio Guard tray icon failed.", ex);
        }
    }

    private void ToggleAudioGuardFromHotkey(ServiceProvider services)
    {
        IAudioGuardRuntime? runtime = services.GetService<IAudioGuardRuntime>();
        if (runtime is null || !runtime.IsEnabled)
        {
            return;
        }

        if (runtime.State is AudioGuardState.Paused or AudioGuardState.Off)
        {
            return;
        }

        if (runtime.State == AudioGuardState.MutedByFpm)
        {
            runtime.UnmuteNow();
        }
        else
        {
            runtime.MuteNow();
        }
    }

    private void ApplyAudioGuardHotkey(ServiceProvider services)
    {
        try
        {
            AudioGuardHotkeyService? hotkey = services.GetService<AudioGuardHotkeyService>();
            AudioGuardViewModel? page = services.GetService<AudioGuardViewModel>();
            AppSettings? current = services.GetService<ISettingsService>()?.Current;
            if (hotkey is null || current is null)
            {
                return;
            }

            if (!current.AudioGuardEnabled || !current.AudioGuardHotkeyEnabled)
            {
                hotkey.Configure(default, false);
                page?.SetHotkeyStatus("Off. The hotkey is not registered.");
                return;
            }

            if (!AudioGuardHotkey.TryValidate(current.AudioGuardHotkey, null, out HotkeyChord chord, out string error))
            {
                hotkey.Configure(default, false);
                page?.SetHotkeyStatus($"Unavailable. {error}");
                return;
            }

            hotkey.Configure(chord, true);
            page?.SetHotkeyStatus(hotkey.StatusText);
        }
        catch (Exception ex)
        {
            services.GetService<IAppLogger>()?.Info($"Audio Guard hotkey update failed: {ex.Message}");
        }
    }

    private void StopAudioGuard(ServiceProvider? services)
    {
        if (services is null)
        {
            return;
        }

        try
        {
            _audioGuardTray?.Dispose();
            _audioGuardTray = null;

            if (_audioGuardRuntimeObserved is not null)
            {
                _audioGuardRuntimeObserved.Changed -= OnAudioGuardRuntimeChanged;
                _audioGuardRuntimeObserved = null;
            }

            services.GetService<AudioGuardHotkeyService>()?.Dispose();
            services.GetService<IAudioGuardRuntime>()?.Dispose();
        }
        catch (Exception ex)
        {
            services.GetService<IAppLogger>()?.Error("Audio Guard cleanup failed.", ex);
        }
    }
}
