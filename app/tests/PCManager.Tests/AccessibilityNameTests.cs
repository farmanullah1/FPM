// SPDX-License-Identifier: GPL-3.0-or-later
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using PCManager.Accessibility;
using Xunit;

namespace PCManager.Tests;

public sealed class AccessibilityNameTests
{
    [Fact]
    public void Icon_button_uses_its_tooltip_when_no_name_is_set()
    {
        RunSta(() =>
        {
            var button = new Button { ToolTip = "Pin on top" };

            AccessibilityNameBehavior.Apply(button);

            Assert.Equal("Pin on top", AutomationProperties.GetName(button));
        });
    }

    [Fact]
    public void Explicit_name_is_never_replaced()
    {
        RunSta(() =>
        {
            var button = new Button { ToolTip = "Tooltip" };
            AutomationProperties.SetName(button, "Keep me");

            AccessibilityNameBehavior.Apply(button);

            Assert.Equal("Keep me", AutomationProperties.GetName(button));
        });
    }

    [Fact]
    public void Text_input_without_a_label_gets_a_non_empty_name()
    {
        RunSta(() =>
        {
            var input = new TextBox { ToolTip = "Search settings" };

            AccessibilityNameBehavior.Apply(input);

            Assert.Equal("Search settings", AutomationProperties.GetName(input));
            Assert.False(string.IsNullOrWhiteSpace(AutomationProperties.GetName(input)));
        });
    }

    [Fact]
    public void List_container_gets_a_non_empty_name()
    {
        RunSta(() =>
        {
            var list = new ListBox();

            AccessibilityNameBehavior.Apply(list);

            Assert.Equal("List", AutomationProperties.GetName(list));
        });
    }

    private static void RunSta(Action action)
    {
        Exception? failure = null;
        var thread = new Thread(() =>
        {
            try
            {
                action();
            }
            catch (Exception exception)
            {
                failure = exception;
            }
        });

        thread.SetApartmentState(ApartmentState.STA);
        thread.Start();
        thread.Join();

        if (failure is not null)
        {
            throw new Xunit.Sdk.XunitException(failure.ToString());
        }
    }
}
