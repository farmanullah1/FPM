// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.Input;

namespace PCManager.ViewModels;

public sealed partial class SettingsViewModel
{
    private void InitializeHelp()
    {
        ReplayTourCommand = new RelayCommand(
            () => _tourLauncher?.Launch(),
            () => _tourLauncher?.IsAvailable == true);
    }
}
