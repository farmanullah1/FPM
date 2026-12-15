// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Navigation;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class KeyboardShortcutsTests
{
    [Fact]
    public void KeyboardShortcutsCatalog_ListsGlobalShortcuts_WithNonEmptyKeysAndDescriptions()
    {
        Assert.NotEmpty(KeyboardShortcutsCatalog.Items);
        Assert.All(KeyboardShortcutsCatalog.Items, item =>
        {
            Assert.False(string.IsNullOrWhiteSpace(item.Keys));
            Assert.False(string.IsNullOrWhiteSpace(item.Description));
        });
        Assert.Contains(KeyboardShortcutsCatalog.Items, i => i.Keys == "Ctrl + K");
        Assert.Contains(KeyboardShortcutsCatalog.Items, i => i.Keys == "Ctrl + /");
        Assert.Contains(KeyboardShortcutsCatalog.Items, i => i.Keys == "F1");
        Assert.Contains(KeyboardShortcutsCatalog.Items, i => i.Keys == "Esc");
    }

    [Fact]
    public void HelpSheetViewModel_OpenShortcuts_PopulatesSheetAndOpens()
    {
        var vm = new HelpSheetViewModel();

        vm.OpenShortcuts();

        Assert.True(vm.IsOpen);
        Assert.False(vm.IsWhatsNew);
        Assert.Equal("Shortcuts", vm.Eyebrow);
        Assert.Equal("Keyboard shortcuts", vm.Title);
        Assert.Equal(KeyboardShortcutsCatalog.Items.Count, vm.Items.Count);
        Assert.Equal("Ctrl + K", vm.Items[0].Heading);
    }
}
