using System.ComponentModel;
using System.Windows;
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

public sealed class LocalizedText : INotifyPropertyChanged
{
    public static LocalizedText Current { get; } = new();

    public string this[string key] => AppLocalization.Get(key);

    public event PropertyChangedEventHandler? PropertyChanged;

    internal void Refresh() =>
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs("Item[]"));
}
