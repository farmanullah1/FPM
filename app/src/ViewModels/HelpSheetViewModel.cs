// SPDX-License-Identifier: GPL-3.0-or-later
using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Core;
using PCManager.Core.Help;
using PCManager.Core.Navigation;

namespace PCManager.ViewModels;

public sealed record HelpSheetItem(string Heading, string Text)
{
    /// <summary>UI Automation otherwise announces the record's type and every field.</summary>
    public override string ToString() => string.IsNullOrWhiteSpace(Heading) ? Text : Heading;
}

/// <summary>
/// One sheet for both V8-19 surfaces: the page help opened by the shell "?" and the once-per-update
/// What's New list read from CHANGELOG.md.
/// </summary>
public sealed partial class HelpSheetViewModel : ObservableObject
{
    [ObservableProperty]
    private bool _isOpen;

    [ObservableProperty]
    private string _eyebrow = "Help";

    [ObservableProperty]
    private string _title = "FPM help";

    [ObservableProperty]
    private string _summary = string.Empty;

    public ObservableCollection<HelpSheetItem> Items { get; } = new();

    public bool IsWhatsNew { get; private set; }

    public void OpenPage(string? pageKey)
    {
        HelpCatalog.TryGet(pageKey, out HelpTopic topic);
        IsWhatsNew = false;
        Eyebrow = "Help · this page";
        Title = topic.Title;
        Summary = topic.Summary;
        Items.Clear();

        foreach (string point in topic.Points)
        {
            Items.Add(new HelpSheetItem(string.Empty, point));
        }

        IsOpen = true;
    }

    public void OpenWhatsNew(IReadOnlyList<WhatsNewEntry> entries)
    {
        if (entries.Count == 0)
        {
            return;
        }

        IsWhatsNew = true;
        Eyebrow = "What's new";
        Title = $"What's new in FPM {AppInfo.Version}";
        Summary = "The latest additions in this build. Everything here is local and reversible unless the note says otherwise.";
        Items.Clear();

        foreach (WhatsNewEntry entry in entries)
        {
            Items.Add(new HelpSheetItem(entry.Title, entry.Details));
        }

        IsOpen = true;
    }

    public void OpenShortcuts()
    {
        IsWhatsNew = false;
        Eyebrow = "Shortcuts";
        Title = "Keyboard shortcuts";
        Summary = "Global navigation and overlay shortcuts available across the main window.";
        Items.Clear();

        foreach (KeyboardShortcutSpec shortcut in KeyboardShortcutsCatalog.Items)
        {
            Items.Add(new HelpSheetItem(shortcut.Keys, shortcut.Description));
        }

        IsOpen = true;
    }

    public void Close() => IsOpen = false;
}
