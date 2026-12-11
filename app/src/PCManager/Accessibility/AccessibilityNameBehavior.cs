// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;

namespace PCManager.Accessibility;

/// <summary>
/// V8-21b: template-created and virtualized controls sometimes reach the accessibility tree
/// without an AutomationProperties.Name. This fills the gap from the control's own visible
/// content, tooltip or tag; explicit XAML names always win because they are set first.
/// </summary>
public static class AccessibilityNameBehavior
{
    public static void Apply(FrameworkElement element)
    {
        if (!string.IsNullOrWhiteSpace(AutomationProperties.GetName(element)))
        {
            return;
        }

        string? name = element switch
        {
            Window window => window.Title,
            ButtonBase button => Text(button.Content) ?? Text(button.ToolTip) ?? Text(button.Tag),
            TextBox textBox => Text(textBox.ToolTip) ?? Text(textBox.Tag),
            PasswordBox passwordBox => Text(passwordBox.ToolTip) ?? Text(passwordBox.Tag),
            ComboBox comboBox => Text(comboBox.ToolTip) ?? Text(comboBox.Tag),
            ListView listView => Text(listView.Tag) ?? "List",
            ListBox listBox => Text(listBox.Tag) ?? "List",
            MenuItem menu => Text(menu.Header) ?? "Menu item",
            ItemsControl items => Text(items.Tag) ?? "List",
            ComboBoxItem item => Text(item.Content) ?? "Choice",
            ListBoxItem item => Text(item.Content) ?? "List item",
            TabItem tab => Text(tab.Header) ?? "Tab",
            Expander expander => Text(expander.Header) ?? "Section",
            Slider slider => Text(slider.ToolTip) ?? "Slider",
            Popup => "Popup",
            ScrollViewer => "Scrollable content",
            FrameworkElement focusable when focusable.Focusable =>
                Text(focusable.Tag) ?? "Content area",
            _ => null,
        };

        if (!string.IsNullOrWhiteSpace(name))
        {
            AutomationProperties.SetName(element, name);
        }
    }

    private static string? Text(object? value) =>
        value is string text && !string.IsNullOrWhiteSpace(text)
            ? text.Trim()
            : null;
}
