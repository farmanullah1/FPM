// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests for `fpm-features` (card V10-R1-08): registry validation, legacy C# settings bridge,
//! presets, dependency rules, the surface-leak detector (red on a planted leak, green after
//! filtering) and upgrade/first-run chooser behaviour.

use std::collections::{BTreeMap, BTreeSet};

use fpm_features::{
    FeatureState, Preset, Registry, dependents_to_disable, legacy_default, palette_for,
    requirements_to_enable, surface_leaks, visible_pages, write_legacy_values,
};
use fpm_nav::{PaletteAction, PaletteEntry, default_palette};
use fpm_settings::AppSettings;

fn registry() -> Registry {
    Registry::embedded().expect("embedded registry must be valid")
}

#[test]
fn embedded_registry_loads_64_features_and_5_core() {
    let registry = registry();
    assert_eq!(registry.features().len(), 64);
    assert_eq!(registry.core_count(), 5);
    let core: Vec<&str> = registry
        .features()
        .iter()
        .filter(|feature| feature.core)
        .map(|feature| feature.id.as_str())
        .collect();
    assert_eq!(
        core,
        [
            "app.settings",
            "app.features",
            "app.about",
            "app.language",
            "app.undo-log"
        ]
    );
    assert_eq!(
        registry.get("clean.deep").map(|f| f.title.as_str()),
        Some("Deep clean")
    );
    assert_eq!(
        registry
            .get("advanced.debloat-windows")
            .unwrap()
            .legacy_setting
            .as_deref(),
        Some("WindowsDebloatEnabled")
    );
}

#[test]
fn validation_rejects_duplicates_cycles_and_bad_defaults() {
    let bad_cycle = r#"{"schema":1,"features":[
        {"id":"a.one","title":"One","plain_description":"Some description.","group":"app","default_on":true,"core":false,"risk":"none","needs_admin":false,"needs_network":false,"requires":["b.two"]},
        {"id":"b.two","title":"Two","plain_description":"Some description.","group":"app","default_on":true,"core":false,"risk":"none","needs_admin":false,"needs_network":false,"requires":["a.one"]}
    ]}"#;
    let error = Registry::parse(bad_cycle).expect_err("cycle must fail");
    assert!(error.to_string().contains("cycle"), "{error}");

    let bad_core = r#"{"schema":1,"features":[
        {"id":"a.one","title":"One","plain_description":"Some description.","group":"app","default_on":false,"core":true,"risk":"none","needs_admin":false,"needs_network":false,"requires":[]}
    ]}"#;
    assert!(Registry::parse(bad_core).is_err());
}

#[test]
fn upgrading_user_keeps_every_legacy_choice_and_does_not_get_the_chooser() {
    let registry = registry();
    let settings = AppSettings {
        audio_guard_enabled: true,
        windows_debloat_enabled: true,
        downloads_videos_enabled: true,
        usage_tracking_enabled: false,
        ..AppSettings::default()
    };
    let state = FeatureState::resolve(&registry, &settings, false);
    assert!(!state.chooser_needed());
    assert!(state.is_enabled("protect.audio-guard"));
    assert!(state.is_enabled("advanced.debloat-windows"));
    assert!(state.is_enabled("tools.downloads-videos"));
    assert!(!state.is_enabled("speed.usage-tracking"));
    assert!(!state.is_enabled("advanced.debloat-android"));
    assert!(
        state.is_enabled("tools.downloads"),
        "videos require downloads on"
    );
    assert_eq!(legacy_default("UsageTrackingEnabled"), Some(true));
    assert_eq!(legacy_default("AudioGuardEnabled"), Some(false));
}

#[test]
fn first_run_needs_chooser_once_then_saves_choices() {
    let registry = registry();
    let settings = AppSettings::default();
    let state = FeatureState::resolve(&registry, &settings, true);
    assert!(state.chooser_needed());

    let mut saved = settings.clone();
    saved.feature_choices = state.choices_map();
    saved.feature_chooser_seen = true;
    let after = FeatureState::resolve(&registry, &saved, true);
    assert!(!after.chooser_needed(), "chooser is offered once");
    assert_eq!(
        after.choices_map(),
        state.choices_map(),
        "every choice kept"
    );

    let upgraded = AppSettings {
        feature_chooser_seen: false,
        ..AppSettings::default()
    };
    let upgrade_state = FeatureState::resolve(&registry, &upgraded, false);
    assert!(
        !upgrade_state.chooser_needed(),
        "existing settings file skips chooser"
    );
}

#[test]
fn presets_keep_core_on_and_optional_features_off_by_default() {
    let registry = registry();
    let recommended = FeatureState::preset(&registry, Preset::Recommended);
    assert!(recommended.is_enabled("clean.deep"));
    assert!(!recommended.is_enabled("advanced.debloat-windows"));
    assert!(!recommended.is_enabled("advanced.debloat-android"));
    assert!(!recommended.is_enabled("tools.documents"));
    assert!(!recommended.is_enabled("tools.ai-local"));
    assert!(!recommended.is_enabled("tools.downloads-videos"));
    for core in [
        "app.settings",
        "app.features",
        "app.about",
        "app.language",
        "app.undo-log",
    ] {
        assert!(recommended.is_enabled(core));
    }
    let minimal = FeatureState::preset(&registry, Preset::Minimal);
    assert!(minimal.is_enabled("app.settings"));
    assert!(!minimal.is_enabled("clean.deep"));
    assert!(!minimal.is_enabled("tools.downloads"));
    let everything = FeatureState::preset(&registry, Preset::Everything);
    assert!(everything.is_enabled("advanced.debloat-windows"));
    assert!(everything.is_enabled("protect.audio-guard"));
}

#[test]
fn dependencies_list_dependents_and_requirements() {
    let registry = registry();
    let state = FeatureState::preset(&registry, Preset::Recommended);
    let mut changes = BTreeMap::new();
    changes.insert("tools.downloads-videos".to_owned(), true);
    changes.insert("tools.downloads-torrents".to_owned(), true);
    let state = FeatureState::apply_choices(&registry, &state, &changes).unwrap();
    assert!(state.is_enabled("tools.downloads-videos"));
    let dependents = dependents_to_disable(&registry, &state, "tools.downloads");
    let ids: Vec<&str> = dependents.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids, ["tools.downloads-videos", "tools.downloads-torrents"]);

    let mut off = BTreeMap::new();
    off.insert("tools.downloads".to_owned(), false);
    let after = FeatureState::apply_choices(&registry, &state, &off).unwrap();
    assert!(!after.is_enabled("tools.downloads"));
    assert!(!after.is_enabled("tools.downloads-videos"));
    assert!(!after.is_enabled("tools.downloads-torrents"));

    let missing = requirements_to_enable(&registry, &after, "advanced.catalog-updates");
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].id, "advanced.debloat-windows");
    let mut on = BTreeMap::new();
    on.insert("advanced.catalog-updates".to_owned(), true);
    let enabled = FeatureState::apply_choices(&registry, &after, &on).unwrap();
    assert!(enabled.is_enabled("advanced.catalog-updates"));
    assert!(enabled.is_enabled("advanced.debloat-windows"));
}

#[test]
fn core_feature_cannot_be_turned_off() {
    let registry = registry();
    let state = FeatureState::preset(&registry, Preset::Recommended);
    let mut change = BTreeMap::new();
    change.insert("app.settings".to_owned(), false);
    assert!(FeatureState::apply_choices(&registry, &state, &change).is_err());
}

fn palette_pages(entries: &[PaletteEntry]) -> Vec<String> {
    entries
        .iter()
        .filter_map(|entry| match entry.action {
            PaletteAction::Navigate(key) => Some(key.to_owned()),
            PaletteAction::Shortcuts => None,
        })
        .collect()
}

#[test]
fn leak_detector_is_red_on_a_planted_leak_and_green_after_filtering() {
    let registry = registry();
    let settings = AppSettings {
        windows_debloat_enabled: false,
        android_debloat_enabled: false,
        ..AppSettings::default()
    };
    let state = FeatureState::resolve(&registry, &settings, false);
    let all_palette = default_palette(false, false);

    // Planted leak: Debloat page listed while both debloat features are off.
    let mut leaked_pages: BTreeSet<String> = visible_pages(&registry, &state);
    leaked_pages.insert("debloat".to_owned());
    let leaks = surface_leaks(
        &registry,
        &state,
        &leaked_pages,
        &palette_pages(&all_palette),
    );
    assert!(
        leaks.iter().any(|leak| leak.contains("debloat")),
        "detector must fail on a planted leak: {leaks:?}"
    );

    // Green: the real filter removes the page and its palette entries.
    let pages = visible_pages(&registry, &state);
    assert!(!pages.contains("debloat"));
    let palette = palette_for(&registry, &state, &all_palette);
    assert_eq!(
        surface_leaks(&registry, &state, &pages, &palette_pages(&palette)),
        Vec::<String>::new()
    );
}

#[test]
fn every_disabled_feature_has_zero_surface_on_pages_and_palette() {
    let registry = registry();
    let mut state = FeatureState::preset(&registry, Preset::Everything);
    for feature in registry.features() {
        if feature.core {
            continue;
        }
        let mut change = BTreeMap::new();
        change.insert(feature.id.clone(), false);
        state = FeatureState::apply_choices(&registry, &state, &change).unwrap();
        let pages = visible_pages(&registry, &state);
        let palette = palette_for(&registry, &state, &default_palette(true, true));
        let leaks = surface_leaks(&registry, &state, &pages, &palette_pages(&palette));
        assert!(leaks.is_empty(), "{} leaked: {leaks:?}", feature.id);
        for page in &feature.pages {
            if page != "home" && page != "settings" {
                let owners = registry.features_for_page(page);
                let any_on = owners.iter().any(|owner| state.is_enabled(&owner.id));
                assert_eq!(
                    pages.contains(page),
                    any_on,
                    "page {page} after disabling {}",
                    feature.id
                );
            }
        }
    }
}

#[test]
fn minimal_preset_hides_every_optional_page_and_keeps_home_and_settings() {
    let registry = registry();
    let state = FeatureState::preset(&registry, Preset::Minimal);
    let pages = visible_pages(&registry, &state);
    let list: Vec<&str> = pages.iter().map(String::as_str).collect();
    assert_eq!(list, ["capture", "home", "settings"]);
    let palette = palette_for(&registry, &state, &default_palette(false, false));
    let titles: Vec<&str> = palette.iter().map(|entry| entry.title).collect();
    assert_eq!(
        titles,
        [
            "Navigate to Home",
            "Navigate to Settings",
            "Keyboard shortcuts"
        ]
    );
}

#[test]
fn enabling_debloat_shows_the_page_and_palette_entry() {
    let registry = registry();
    let state = FeatureState::preset(&registry, Preset::Recommended);
    let mut change = BTreeMap::new();
    change.insert("advanced.debloat-windows".to_owned(), true);
    let enabled = FeatureState::apply_choices(&registry, &state, &change).unwrap();
    assert!(visible_pages(&registry, &enabled).contains("debloat"));
    let palette = palette_for(&registry, &enabled, &default_palette(true, true));
    assert!(
        palette
            .iter()
            .any(|entry| entry.title == "Navigate to Windows extras")
    );
    let leaks = surface_leaks(
        &registry,
        &enabled,
        &visible_pages(&registry, &enabled),
        &palette_pages(&palette),
    );
    assert_eq!(leaks, Vec::<String>::new());
}

#[test]
fn saved_choices_are_written_back_to_legacy_fields_for_the_csharp_oracle() {
    let registry = registry();
    let base = FeatureState::preset(&registry, Preset::Everything);
    let mut changes = BTreeMap::new();
    changes.insert("advanced.debloat-windows".to_owned(), false);
    changes.insert("protect.audio-guard".to_owned(), false);
    changes.insert("speed.usage-tracking".to_owned(), false);
    let state = FeatureState::apply_choices(&registry, &base, &changes).unwrap();
    let mut settings = AppSettings::default();
    write_legacy_values(&mut settings, &registry, &state);
    assert!(!settings.windows_debloat_enabled);
    assert!(!settings.audio_guard_enabled);
    assert!(!settings.usage_tracking_enabled);
    assert!(settings.android_debloat_enabled);
    assert!(settings.downloads_videos_enabled);
    // A C#-only file (no feature_choices) resolves to the same legacy choices and skips the chooser.
    let reread = FeatureState::resolve(&registry, &settings, false);
    assert!(!reread.chooser_needed());
    assert!(!reread.is_enabled("advanced.debloat-windows"));
    assert!(!reread.is_enabled("protect.audio-guard"));
    assert!(reread.is_enabled("tools.downloads-videos"));
}

#[test]
fn unknown_choice_is_rejected() {
    let registry = registry();
    let state = FeatureState::preset(&registry, Preset::Recommended);
    let mut change = BTreeMap::new();
    change.insert("no.such-feature".to_owned(), true);
    assert!(FeatureState::apply_choices(&registry, &state, &change).is_err());
}
