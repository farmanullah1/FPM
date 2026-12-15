// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Services.Abstractions;

/// <summary>Applies a language change to the running UI without a restart.</summary>
public interface ILanguageSwitchService
{
    /// <summary>Returns true when the applied language is right-to-left.</summary>
    bool Apply(string language);
}
