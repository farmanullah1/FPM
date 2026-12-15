// SPDX-License-Identifier: GPL-3.0-or-later
using System.ComponentModel;
using System.Runtime.CompilerServices;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Data;
using System.Windows.Markup;

namespace PCManager.Localization;

/// <summary>
/// XAML entry point for localization: <c>{loc:T Ui_Key}</c>. Returning a
/// DynamicResource lets a live language switch update every bound control.
/// </summary>
[MarkupExtensionReturnType(typeof(object))]
public class TExtension : MarkupExtension
{
    public TExtension()
    {
    }

    public TExtension(string key) => Key = key;

    [ConstructorArgument("key")]
    public string Key { get; set; } = string.Empty;

    public override object ProvideValue(IServiceProvider serviceProvider) =>
        new DynamicResourceExtension("Loc." + Key).ProvideValue(serviceProvider);
}

/// <summary>Long-form alias kept for code and tests that prefer the descriptive name.</summary>
public sealed class LocExtension : TExtension
{
    public LocExtension()
    {
    }

    public LocExtension(string key) : base(key)
    {
    }
}

/// <summary>
/// Localized values for Style setters. A DynamicResource expression is not a legal
/// Setter.Value, so this returns a Binding to a singleton indexer that raises
/// PropertyChanged for every item when the language changes.
/// </summary>
[MarkupExtensionReturnType(typeof(BindingBase))]
public sealed class BindExtension : MarkupExtension
{
    public BindExtension()
    {
    }

    public BindExtension(string key) => Key = key;

    [ConstructorArgument("key")]
    public string Key { get; set; } = string.Empty;

    public override object ProvideValue(IServiceProvider serviceProvider) =>
        new Binding($"[{Key}]")
        {
            Source = LocalizedText.Current,
            Mode = BindingMode.OneWay,
        };
}

/// <summary>
/// AutomationProperties.Name and HelpText are strings, so a DynamicResource or
/// Binding expression is rejected. This returns the current string and records the
/// target so a live language switch can update accessible names in place.
/// </summary>
[MarkupExtensionReturnType(typeof(string))]
public sealed class NameExtension : MarkupExtension
{
    public NameExtension()
    {
    }

    public NameExtension(string key) => Key = key;

    [ConstructorArgument("key")]
    public string Key { get; set; } = string.Empty;

    public override object ProvideValue(IServiceProvider serviceProvider)
    {
        if (serviceProvider.GetService(typeof(IProvideValueTarget)) is IProvideValueTarget target &&
            target.TargetObject is DependencyObject dependencyObject)
        {
            LocalizedText.Current.Register(dependencyObject, Key);
        }

        return AppLocalization.Get(Key);
    }
}

public sealed class LocalizedText : INotifyPropertyChanged
{
    private sealed record AutomationEntry(string Key);

    private static readonly ConditionalWeakTable<DependencyObject, AutomationEntry> AutomationNames = new();

    public static LocalizedText Current { get; } = new();

    public string this[string key] => AppLocalization.Get(key);

    public event PropertyChangedEventHandler? PropertyChanged;

    internal void Register(DependencyObject target, string key) =>
        AutomationNames.AddOrUpdate(target, new AutomationEntry(key));

    internal void Refresh()
    {
        foreach ((DependencyObject target, AutomationEntry entry) in AutomationNames)
        {
            AutomationProperties.SetName(target, AppLocalization.Get(entry.Key));
        }

        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs("Item[]"));
    }
}
