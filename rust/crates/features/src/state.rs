// SPDX-License-Identifier: GPL-3.0-or-later
//! Feature choices: legacy C# settings bridge, presets, dependencies and surface filtering.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use fpm_nav::{PaletteAction, PaletteEntry};
use fpm_settings::AppSettings;

use crate::registry::{Feature, FeatureError, Registry};

/// Pages that are always present and belong to no switchable feature.
pub const ALWAYS_ON_PAGES: [&str; 3] = ["home", "settings", "capture"];

/// The chooser presets (Q-V10-20: Recommended is the default selection).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// Registry `default_on` values (safe cleaning, speed and protection features).
    Recommended,
    /// Core features only.
    Minimal,
    /// Every feature on.
    Everything,
}

/// Default value of a C# `AppSettings` property that backs a `legacy_setting` (from
/// `app/src/Core/Models/ToolboxModels.cs`).
#[must_use]
pub fn legacy_default(key: &str) -> Option<bool> {
    match key {
        "UsageTrackingEnabled" | "GlobalHotkeyEnabled" => Some(true),
        "AudioGuardEnabled"
        | "WindowsDebloatEnabled"
        | "AndroidDebloatEnabled"
        | "DownloadsVideosEnabled"
        | "DownloadsTorrentsEnabled"
        | "DownloadsLocalApiEnabled"
        | "DownloadsMcpEnabled"
        | "TextSelectionToolbarEnabled" => Some(false),
        _ => None,
    }
}

/// Reads a legacy choice from C# settings; `None` for an unknown field name.
#[must_use]
pub fn legacy_value(settings: &AppSettings, key: &str) -> Option<bool> {
    match key {
        "AudioGuardEnabled" => Some(settings.audio_guard_enabled),
        "WindowsDebloatEnabled" => Some(settings.windows_debloat_enabled),
        "AndroidDebloatEnabled" => Some(settings.android_debloat_enabled),
        "DownloadsVideosEnabled" => Some(settings.downloads_videos_enabled),
        "DownloadsTorrentsEnabled" => Some(settings.downloads_torrents_enabled),
        "DownloadsLocalApiEnabled" => Some(settings.downloads_local_api_enabled),
        "DownloadsMcpEnabled" => Some(settings.downloads_mcp_enabled),
        "TextSelectionToolbarEnabled" => Some(settings.text_selection_toolbar_enabled),
        "UsageTrackingEnabled" => Some(settings.usage_tracking_enabled),
        "GlobalHotkeyEnabled" => Some(settings.global_hotkey_enabled),
        _ => None,
    }
}

/// Writes resolved choices back into the C# `AppSettings` legacy fields, so the C# oracle and the
/// Rust shell read the same values for features that predate the registry.
pub fn write_legacy_values(settings: &mut AppSettings, registry: &Registry, state: &FeatureState) {
    for feature in registry.features() {
        let Some(key) = feature.legacy_setting.as_deref() else {
            continue;
        };
        let value = state.is_enabled(&feature.id);
        match key {
            "AudioGuardEnabled" => settings.audio_guard_enabled = value,
            "WindowsDebloatEnabled" => settings.windows_debloat_enabled = value,
            "AndroidDebloatEnabled" => settings.android_debloat_enabled = value,
            "DownloadsVideosEnabled" => settings.downloads_videos_enabled = value,
            "DownloadsTorrentsEnabled" => settings.downloads_torrents_enabled = value,
            "DownloadsLocalApiEnabled" => settings.downloads_local_api_enabled = value,
            "DownloadsMcpEnabled" => settings.downloads_mcp_enabled = value,
            "TextSelectionToolbarEnabled" => settings.text_selection_toolbar_enabled = value,
            "UsageTrackingEnabled" => settings.usage_tracking_enabled = value,
            "GlobalHotkeyEnabled" => settings.global_hotkey_enabled = value,
            _ => {}
        }
    }
}

/// Resolved on/off state for every feature plus whether the first-run chooser is still due.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureState {
    enabled: BTreeMap<String, bool>,
    chooser_needed: bool,
}

impl FeatureState {
    /// Resolves state from saved choices, then legacy C# settings, then registry defaults.
    ///
    /// An existing settings file (upgrade) never shows the chooser: its legacy values are kept.
    #[must_use]
    pub fn resolve(registry: &Registry, settings: &AppSettings, is_first_run: bool) -> Self {
        let mut enabled = BTreeMap::new();
        let mut explicit_off = BTreeSet::new();
        for feature in registry.features() {
            let legacy = feature
                .legacy_setting
                .as_deref()
                .and_then(|key| legacy_value(settings, key))
                .unwrap_or(feature.default_on);
            let chosen = settings
                .feature_choices
                .get(&feature.id)
                .copied()
                .unwrap_or(legacy);
            let value = if feature.core { true } else { chosen };
            if !value
                && (settings.feature_choices.contains_key(&feature.id)
                    || feature.legacy_setting.is_some())
            {
                explicit_off.insert(feature.id.clone());
            }
            enabled.insert(feature.id.clone(), value);
        }
        let enabled = normalize(registry, enabled, &explicit_off);
        Self {
            enabled,
            chooser_needed: is_first_run && !settings.feature_chooser_seen,
        }
    }

    /// True when the feature exists and is on.
    #[must_use]
    pub fn is_enabled(&self, id: &str) -> bool {
        self.enabled.get(id).copied().unwrap_or(false)
    }

    /// True when the feature exists and the Rust build offers it.
    #[must_use]
    pub fn is_available(registry: &Registry, id: &str) -> bool {
        registry.get(id).is_some_and(|feature| feature.available)
    }

    /// True while the first-run chooser must be shown.
    #[must_use]
    pub fn chooser_needed(&self) -> bool {
        self.chooser_needed
    }

    /// Every feature's state, in registry order.
    #[must_use]
    pub fn enabled_map(&self) -> &BTreeMap<String, bool> {
        &self.enabled
    }

    /// Explicit choices map for saving: every feature id to its resolved state.
    #[must_use]
    pub fn choices_map(&self) -> BTreeMap<String, bool> {
        self.enabled.clone()
    }

    /// Builds the state for a chooser preset.
    #[must_use]
    pub fn preset(registry: &Registry, preset: Preset) -> Self {
        let mut enabled = BTreeMap::new();
        for feature in registry.features() {
            let on = match preset {
                Preset::Recommended => feature.default_on,
                Preset::Minimal => feature.core,
                Preset::Everything => true,
            };
            enabled.insert(feature.id.clone(), feature.core || on);
        }
        Self {
            enabled: normalize(registry, enabled, &BTreeSet::new()),
            chooser_needed: false,
        }
    }

    /// Applies the user's changes and normalises dependencies.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::Choice`] for an unknown feature id or an attempt to turn off a core
    /// feature.
    pub fn apply_choices(
        registry: &Registry,
        state: &Self,
        changes: &BTreeMap<String, bool>,
    ) -> Result<Self, FeatureError> {
        let mut enabled = state.enabled.clone();
        let mut explicit_off = BTreeSet::new();
        for (id, value) in changes {
            let Some(feature) = registry.get(id) else {
                return Err(FeatureError::Choice(format!("unknown feature {id}")));
            };
            if feature.core && !value {
                return Err(FeatureError::Choice(format!(
                    "core feature {id} cannot be turned off"
                )));
            }
            enabled.insert(id.clone(), *value);
            if !value {
                explicit_off.insert(id.clone());
            }
        }
        Ok(Self {
            enabled: normalize(registry, enabled, &explicit_off),
            chooser_needed: state.chooser_needed,
        })
    }

    /// Returns a copy with the chooser marked as offered.
    #[must_use]
    pub fn with_chooser_done(&self) -> Self {
        Self {
            enabled: self.enabled.clone(),
            chooser_needed: false,
        }
    }
}

/// Forces core features on, enables the requirements of enabled features (unless they were
/// explicitly turned off), then turns off the dependents of every disabled feature.
fn normalize(
    registry: &Registry,
    mut enabled: BTreeMap<String, bool>,
    explicit_off: &BTreeSet<String>,
) -> BTreeMap<String, bool> {
    for feature in registry.features() {
        let value = if !feature.available {
            false
        } else if feature.core {
            true
        } else {
            enabled
                .get(&feature.id)
                .copied()
                .unwrap_or(feature.default_on)
        };
        enabled.insert(feature.id.clone(), value);
    }
    let mut changed = true;
    while changed {
        changed = false;
        for feature in registry.features() {
            if enabled.get(&feature.id).copied().unwrap_or(false) {
                for required in &feature.requires {
                    if !enabled.get(required).copied().unwrap_or(false)
                        && !explicit_off.contains(required)
                    {
                        enabled.insert(required.clone(), true);
                        changed = true;
                    }
                }
            }
        }
    }
    changed = true;
    while changed {
        changed = false;
        for feature in registry.features() {
            if !enabled.get(&feature.id).copied().unwrap_or(false) {
                for dependent in registry.direct_dependents(&feature.id) {
                    if enabled.get(&dependent.id).copied().unwrap_or(false) {
                        enabled.insert(dependent.id.clone(), false);
                        changed = true;
                    }
                }
            }
        }
    }
    enabled
}

/// Enabled features that would turn off when `id` is turned off, in registry order.
#[must_use]
pub fn dependents_to_disable<'a>(
    registry: &'a Registry,
    state: &FeatureState,
    id: &str,
) -> Vec<&'a Feature> {
    if !state.is_enabled(id) {
        return Vec::new();
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(id.to_owned());
    while let Some(current) = queue.pop_front() {
        for dependent in registry.direct_dependents(&current) {
            if state.is_enabled(&dependent.id) && seen.insert(dependent.id.clone()) {
                queue.push_back(dependent.id.clone());
            }
        }
    }
    registry
        .features()
        .iter()
        .filter(|feature| seen.contains(&feature.id))
        .collect()
}

/// Disabled requirements that would turn on when `id` is turned on, in registry order.
#[must_use]
pub fn requirements_to_enable<'a>(
    registry: &'a Registry,
    state: &FeatureState,
    id: &str,
) -> Vec<&'a Feature> {
    if state.is_enabled(id) {
        return Vec::new();
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(id.to_owned());
    while let Some(current) = queue.pop_front() {
        let Some(feature) = registry.get(&current) else {
            continue;
        };
        for required in &feature.requires {
            if !state.is_enabled(required) && seen.insert(required.clone()) {
                queue.push_back(required.clone());
            }
        }
    }
    registry
        .features()
        .iter()
        .filter(|feature| seen.contains(&feature.id))
        .collect()
}

/// Page keys allowed by the enabled features. Home and Settings are always present.
#[must_use]
pub fn visible_pages(registry: &Registry, state: &FeatureState) -> BTreeSet<String> {
    let mut pages: BTreeSet<String> = ALWAYS_ON_PAGES
        .iter()
        .map(|page| (*page).to_owned())
        .collect();
    for feature in registry.features() {
        if state.is_enabled(&feature.id) {
            for page in &feature.pages {
                pages.insert(page.clone());
            }
        }
    }
    pages
}

/// Keeps only palette entries whose destination page is visible.
#[must_use]
pub fn palette_for(
    registry: &Registry,
    state: &FeatureState,
    entries: &[PaletteEntry],
) -> Vec<PaletteEntry> {
    let pages = visible_pages(registry, state);
    entries
        .iter()
        .filter(|entry| match entry.action {
            PaletteAction::Navigate(key) => {
                let page = if key == "memory" { "process" } else { key };
                pages.contains(page)
            }
            PaletteAction::Shortcuts => true,
        })
        .cloned()
        .collect()
}

/// Lists surfaces that belong to a feature whose features are all off. An empty list means no leak.
#[must_use]
pub fn surface_leaks(
    registry: &Registry,
    state: &FeatureState,
    pages: &BTreeSet<String>,
    palette_pages: &[String],
) -> Vec<String> {
    let mut leaks: Vec<String> = Vec::new();
    for page in pages
        .iter()
        .map(String::as_str)
        .chain(palette_pages.iter().map(String::as_str))
    {
        if ALWAYS_ON_PAGES.contains(&page) {
            continue;
        }
        let owners = registry.features_for_page(page);
        if owners.is_empty() {
            leaks.push(format!("page '{page}' is not claimed by any feature"));
        } else if !owners.iter().any(|feature| state.is_enabled(&feature.id)) {
            leaks.push(format!(
                "page '{page}' is shown but all its features are off"
            ));
        }
    }
    leaks.sort();
    leaks.dedup();
    leaks
}
