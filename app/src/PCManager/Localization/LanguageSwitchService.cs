// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Abstractions;

namespace PCManager.Localization;

public sealed class LanguageSwitchService : ILanguageSwitchService
{
    public bool Apply(string language) => AppLocalization.Apply(language).RightToLeft;
}
