// SPDX-License-Identifier: GPL-3.0-or-later
using Microsoft.Extensions.DependencyInjection;
using PCManager.Services.Abstractions;

namespace PCManager;

/// <summary>Audio Guard startup/cleanup helper (V9-10 core, V9-11 battery/power/rules).</summary>
public partial class App
{
    private static void StartAudioGuard(ServiceProvider services)
    {
        ISettingsService settings = services.GetRequiredService<ISettingsService>();
        var controller = services.GetService<PCManager.Services.Audio.AudioGuardController>();
        if (controller is null)
        {
            return;
        }

        controller.StartFromSettings(settings.Current.AudioGuardEnabled);
        if (!settings.Current.AudioGuardEnabled)
        {
            return;
        }

        var power = services.GetService<PCManager.Services.Audio.IPowerWatcher>();
        var coordinator = services.GetService<PCManager.Services.Audio.AudioRuleCoordinator>();
        power?.Start();
        coordinator?.Attach();
        coordinator?.EvaluateNow();
    }

    private static void StopAudioGuard(ServiceProvider? services)
    {
        if (services is null)
        {
            return;
        }

        try
        {
            services.GetService<PCManager.Services.Audio.AudioRuleCoordinator>()?.Dispose();
            services.GetService<PCManager.Services.Audio.IPowerWatcher>()?.Dispose();
            services.GetService<PCManager.Services.Audio.AudioGuardController>()?.Dispose();
        }
        catch (Exception ex)
        {
            services.GetService<IAppLogger>()?.Error("Audio Guard cleanup failed.", ex);
        }
    }
}
