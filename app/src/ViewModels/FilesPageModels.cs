// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using CommunityToolkit.Mvvm.ComponentModel;
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

/// <summary>One selectable file row for Downloads or Large files on the Files page.</summary>
public sealed partial class SelectableFileItem : ObservableObject
{
    private readonly Action _selectionChanged;

    [ObservableProperty]
    private bool _isSelected;

    public SelectableFileItem(
        string name,
        string path,
        long sizeBytes,
        DateTime lastWriteUtc,
        LargeFileCategory category,
        string detailText,
        bool isInstaller,
        bool isExtractedArchiveSuggestion,
        Action selectionChanged)
    {
        Name = name;
        Path = path;
        SizeBytes = sizeBytes;
        SizeText = ByteFormatter.Format(sizeBytes);
        LastWriteUtc = lastWriteUtc;
        Category = category;
        CategoryText = FilesClassifier.CategoryLabel(category);
        DetailText = detailText;
        IsInstaller = isInstaller;
        IsExtractedArchiveSuggestion = isExtractedArchiveSuggestion;
        _selectionChanged = selectionChanged;
    }

    public string Name { get; }
    public string Path { get; }
    public long SizeBytes { get; }
    public string SizeText { get; }
    public DateTime LastWriteUtc { get; }
    public LargeFileCategory Category { get; }
    public string CategoryText { get; }
    public string DetailText { get; }
    public string ModifiedText => LastWriteUtc == default
        ? "Date unavailable"
        : LastWriteUtc.ToLocalTime().ToString("yyyy-MM-dd HH:mm");

    public string LocationText
    {
        get
        {
            try
            {
                return System.IO.Path.GetDirectoryName(Path) ?? Path;
            }
            catch
            {
                return Path;
            }
        }
    }

    public bool IsInstaller { get; }
    public bool IsExtractedArchiveSuggestion { get; }
    public string AutomationName => $"{Name}, {SizeText}, {ModifiedText}";

    partial void OnIsSelectedChanged(bool value) => _selectionChanged();
}

/// <summary>One duplicate group row with keep-copy rule and optional local thumbnail path (ST-05).</summary>
public sealed partial class DuplicateGroupItemViewModel : ObservableObject
{
    private readonly Action _selectionChanged;

    [ObservableProperty]
    private bool _isSelected;

    [ObservableProperty]
    private string _keepPath;

    [ObservableProperty]
    private string _keepText;

    public DuplicateGroupItemViewModel(DuplicateGroup group, Action selectionChanged)
    {
        Group = group;
        _selectionChanged = selectionChanged;
        _keepPath = group.KeepPath;
        _keepText = $"Keep: {group.KeepPath}";
        ThumbnailPath = group.Paths.FirstOrDefault(FilesClassifier.IsImageFile) ?? string.Empty;
    }

    public DuplicateGroup Group { get; }
    public string DisplayName => Group.DisplayName;
    public string CountText => Group.CountText;
    public string GroupTotalText => $"{Group.CountText} · {Group.SizeText} each";
    public string WasteText => Group.WasteText;
    public long WasteBytes => Group.WasteBytes;
    public int ExtraCount => Math.Max(0, Group.Paths.Count - 1);
    public string ThumbnailPath { get; }
    public bool HasThumbnail => !string.IsNullOrEmpty(ThumbnailPath);
    public string AutomationName => $"{DisplayName}, {CountText}, {WasteText}";

    public void ApplyKeepRule(DuplicateKeepRule rule, string? preferredFolder, Func<string, DateTime> lastWriteUtc)
    {
        string chosen = FilesClassifier.SelectKeepPath(Group, rule, preferredFolder, lastWriteUtc);
        KeepPath = chosen;
        KeepText = $"Keep: {chosen}";
    }

    partial void OnIsSelectedChanged(bool value) => _selectionChanged();
}

/// <summary>Filter chip item for the Files page.</summary>
public sealed class FilesChipOption<T>(string label, T value)
{
    public string Label { get; } = label;
    public T Value { get; } = value;
    public override string ToString() => Label;
}

/// <summary>
/// Testable ordering for the Files page. The page and its tests call the same rules, so the
/// selected sort cannot disagree with the list that was scanned from disk.
/// </summary>
public static class FilesPageOrdering
{
    public static IReadOnlyList<SelectableFileItem> SortLargeFiles(
        IEnumerable<SelectableFileItem> items,
        LargeFileSort sort) => sort switch
    {
        LargeFileSort.Name => items
            .OrderBy(item => item.Name, StringComparer.OrdinalIgnoreCase)
            .ThenBy(item => item.Path, StringComparer.OrdinalIgnoreCase)
            .ToList(),
        LargeFileSort.Modified => items
            .OrderByDescending(item => item.LastWriteUtc)
            .ThenBy(item => item.Name, StringComparer.OrdinalIgnoreCase)
            .ToList(),
        LargeFileSort.Location => items
            .OrderBy(item => item.LocationText, StringComparer.OrdinalIgnoreCase)
            .ThenByDescending(item => item.SizeBytes)
            .ThenBy(item => item.Name, StringComparer.OrdinalIgnoreCase)
            .ToList(),
        _ => items
            .OrderByDescending(item => item.SizeBytes)
            .ThenBy(item => item.Name, StringComparer.OrdinalIgnoreCase)
            .ThenBy(item => item.Path, StringComparer.OrdinalIgnoreCase)
            .ToList()
    };
}
