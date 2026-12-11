// SPDX-License-Identifier: GPL-3.0-or-later
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using PCManager.Core.Settings;

namespace PCManager.ViewModels;

/// <summary>V8-18 search and collapsible-section state.</summary>
public sealed partial class SettingsViewModel
{
    private bool _searchExpansionSaved;
    private bool _generalExpandedBeforeSearch;
    private bool _performanceExpandedBeforeSearch;
    private bool _rulesExpandedBeforeSearch;
    private bool _appearanceExpandedBeforeSearch;
    private bool _featuresExpandedBeforeSearch;
    private bool _toolbarExpandedBeforeSearch;
    private bool _cleanupExpandedBeforeSearch;
    private bool _notificationsExpandedBeforeSearch;
    private bool _privacyExpandedBeforeSearch;
    private bool _helpExpandedBeforeSearch;
    private bool _aboutExpandedBeforeSearch;

    public RelayCommand ClearSettingsSearchCommand { get; private set; } = null!;

    [ObservableProperty]
    private string _settingsSearchText = string.Empty;

    [ObservableProperty]
    private bool _isGeneralGroupExpanded = true;

    [ObservableProperty]
    private bool _isPerformanceGroupExpanded = true;

    [ObservableProperty]
    private bool _isRulesGroupExpanded = true;

    [ObservableProperty]
    private bool _isAppearanceGroupExpanded = true;

    [ObservableProperty]
    private bool _isFeaturesGroupExpanded = true;

    [ObservableProperty]
    private bool _isDesktopToolbarGroupExpanded = true;

    [ObservableProperty]
    private bool _isCleanupGroupExpanded = false;

    [ObservableProperty]
    private bool _isNotificationsGroupExpanded = false;

    [ObservableProperty]
    private bool _isPrivacyGroupExpanded = false;

    [ObservableProperty]
    private bool _isHelpGroupExpanded = false;

    [ObservableProperty]
    private bool _isAboutGroupExpanded = false;

    public bool IsGeneralGroupVisible => IsGroupVisible(SettingsSections.General);
    public bool IsPerformanceGroupVisible => IsGroupVisible(SettingsSections.Performance);
    public bool IsRulesGroupVisible => IsGroupVisible(SettingsSections.Rules);
    public bool IsAppearanceGroupVisible => IsGroupVisible(SettingsSections.Appearance);
    public bool IsFeaturesGroupVisible => IsGroupVisible(SettingsSections.Features);
    public bool IsDesktopToolbarGroupVisible => IsGroupVisible(SettingsSections.DesktopToolbar);
    public bool IsCleanupGroupVisible => IsGroupVisible(SettingsSections.Cleanup);
    public bool IsNotificationsGroupVisible => IsGroupVisible(SettingsSections.Notifications);
    public bool IsPrivacyGroupVisible => IsGroupVisible(SettingsSections.Privacy);
    public bool IsHelpGroupVisible => IsGroupVisible(SettingsSections.Help);
    public bool IsAboutGroupVisible => IsGroupVisible(SettingsSections.About);

    public bool HasSettingsSearch => !string.IsNullOrWhiteSpace(SettingsSearchText);

    public bool HasNoSettingsResults =>
        HasSettingsSearch &&
        SettingsSections.All.All(section => !IsGroupVisible(section.Key));

    public string SettingsSearchSummary
    {
        get
        {
            if (!HasSettingsSearch)
            {
                return "Search every setting. Matches open the right section.";
            }

            int count = SettingsSections.All.Count(section => IsGroupVisible(section.Key));
            return count == 1
                ? "1 section matches your search."
                : $"{count} sections match your search.";
        }
    }

    private void InitializeSearch()
    {
        ClearSettingsSearchCommand = new RelayCommand(() => SettingsSearchText = string.Empty);
    }

    partial void OnSettingsSearchTextChanged(string value)
    {
        if (string.IsNullOrWhiteSpace(value))
        {
            RestoreExpansionAfterSearch();
        }
        else
        {
            SaveExpansionBeforeSearch();
            ExpandMatches();
        }

        OnPropertyChanged(nameof(HasSettingsSearch));
        OnPropertyChanged(nameof(HasNoSettingsResults));
        OnPropertyChanged(nameof(SettingsSearchSummary));
        OnPropertyChanged(nameof(IsGeneralGroupVisible));
        OnPropertyChanged(nameof(IsPerformanceGroupVisible));
        OnPropertyChanged(nameof(IsRulesGroupVisible));
        OnPropertyChanged(nameof(IsAppearanceGroupVisible));
        OnPropertyChanged(nameof(IsFeaturesGroupVisible));
        OnPropertyChanged(nameof(IsDesktopToolbarGroupVisible));
        OnPropertyChanged(nameof(IsCleanupGroupVisible));
        OnPropertyChanged(nameof(IsNotificationsGroupVisible));
        OnPropertyChanged(nameof(IsPrivacyGroupVisible));
        OnPropertyChanged(nameof(IsHelpGroupVisible));
        OnPropertyChanged(nameof(IsAboutGroupVisible));
    }

    private bool IsGroupVisible(string key) => SettingsSections.Matches(key, SettingsSearchText);

    private void SaveExpansionBeforeSearch()
    {
        if (_searchExpansionSaved)
        {
            return;
        }

        _searchExpansionSaved = true;
        _generalExpandedBeforeSearch = IsGeneralGroupExpanded;
        _performanceExpandedBeforeSearch = IsPerformanceGroupExpanded;
        _rulesExpandedBeforeSearch = IsRulesGroupExpanded;
        _appearanceExpandedBeforeSearch = IsAppearanceGroupExpanded;
        _featuresExpandedBeforeSearch = IsFeaturesGroupExpanded;
        _toolbarExpandedBeforeSearch = IsDesktopToolbarGroupExpanded;
        _cleanupExpandedBeforeSearch = IsCleanupGroupExpanded;
        _notificationsExpandedBeforeSearch = IsNotificationsGroupExpanded;
        _privacyExpandedBeforeSearch = IsPrivacyGroupExpanded;
        _helpExpandedBeforeSearch = IsHelpGroupExpanded;
        _aboutExpandedBeforeSearch = IsAboutGroupExpanded;
    }

    private void RestoreExpansionAfterSearch()
    {
        if (!_searchExpansionSaved)
        {
            return;
        }

        _searchExpansionSaved = false;
        IsGeneralGroupExpanded = _generalExpandedBeforeSearch;
        IsPerformanceGroupExpanded = _performanceExpandedBeforeSearch;
        IsRulesGroupExpanded = _rulesExpandedBeforeSearch;
        IsAppearanceGroupExpanded = _appearanceExpandedBeforeSearch;
        IsFeaturesGroupExpanded = _featuresExpandedBeforeSearch;
        IsDesktopToolbarGroupExpanded = _toolbarExpandedBeforeSearch;
        IsCleanupGroupExpanded = _cleanupExpandedBeforeSearch;
        IsNotificationsGroupExpanded = _notificationsExpandedBeforeSearch;
        IsPrivacyGroupExpanded = _privacyExpandedBeforeSearch;
        IsHelpGroupExpanded = _helpExpandedBeforeSearch;
        IsAboutGroupExpanded = _aboutExpandedBeforeSearch;
    }

    private void ExpandMatches()
    {
        IsGeneralGroupExpanded |= IsGeneralGroupVisible;
        IsPerformanceGroupExpanded |= IsPerformanceGroupVisible;
        IsRulesGroupExpanded |= IsRulesGroupVisible;
        IsAppearanceGroupExpanded |= IsAppearanceGroupVisible;
        IsFeaturesGroupExpanded |= IsFeaturesGroupVisible;
        IsDesktopToolbarGroupExpanded |= IsDesktopToolbarGroupVisible;
        IsCleanupGroupExpanded |= IsCleanupGroupVisible;
        IsNotificationsGroupExpanded |= IsNotificationsGroupVisible;
        IsPrivacyGroupExpanded |= IsPrivacyGroupVisible;
        IsHelpGroupExpanded |= IsHelpGroupVisible;
        IsAboutGroupExpanded |= IsAboutGroupVisible;
    }
}
