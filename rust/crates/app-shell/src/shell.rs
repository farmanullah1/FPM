// SPDX-License-Identifier: GPL-3.0-or-later
//! Registry-backed shell state (card V10-R1-08): loads settings, resolves feature choices,
//! filters pages and palette entries, and persists feature choices.

use std::collections::BTreeMap;
use std::path::PathBuf;

use fpm_features::{
    FeatureState, Preset, Registry, palette_for, visible_pages, write_legacy_values,
};
use fpm_nav::{PAGES, SHORTCUTS, default_palette, help_topic};
use fpm_settings::{AppSettings, LoadedSettings, SettingsStore, SettingsTarget};
use serde_json::{Value, json};

/// Data directory override for isolated tests and audits (never touches real user settings).
const DATA_DIR_ENV: &str = "FPM_DATA_DIR";

/// FPM data folder: `FPM_DATA_DIR` when set, otherwise `%LOCALAPPDATA%\FarmanullahPCManager`.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os(DATA_DIR_ENV).filter(|value| !value.is_empty()) {
        return PathBuf::from(dir);
    }
    let local_app_data =
        std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    local_app_data.join("FarmanullahPCManager")
}

/// Builds the settings store: `FPM_DATA_DIR` when set, otherwise the C# user-data folder
/// (`%LOCALAPPDATA%\FarmanullahPCManager`) so an upgrading user's choices are read.
pub fn settings_store() -> SettingsStore {
    if let Some(dir) = std::env::var_os(DATA_DIR_ENV).filter(|value| !value.is_empty()) {
        return SettingsStore::new(SettingsTarget::Custom {
            dir: PathBuf::from(dir),
        });
    }
    let local_app_data =
        std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    SettingsStore::new(SettingsTarget::Legacy { local_app_data })
}

fn registry() -> Result<Registry, String> {
    Registry::embedded().map_err(|error| error.to_string())
}

fn load(store: &SettingsStore) -> LoadedSettings {
    store.load()
}

/// JSON state for the web front end: visible pages, filtered palette, features, chooser flag.
pub fn state_json(registry: &Registry, settings: &AppSettings, is_first_run: bool) -> String {
    let state = FeatureState::resolve(registry, settings, is_first_run);
    let visible = visible_pages(registry, &state);
    let pages: Vec<Value> = PAGES
        .iter()
        .map(|page| {
            json!({
                "key": page.key,
                "title": page.title,
                "subtitle": page.subtitle,
                "pinned": page.pinned,
                "visible": visible.contains(page.key)
            })
        })
        .collect();
    let palette = palette_for(
        registry,
        &state,
        &default_palette(
            state.is_enabled("advanced.debloat-windows")
                || state.is_enabled("advanced.debloat-android"),
            state.is_enabled("protect.audio-guard"),
        ),
    );
    let help: Vec<_> = PAGES.iter().map(|page| help_topic(page.key)).collect();
    let features: Vec<Value> = registry
        .features()
        .iter()
        .filter(|feature| feature.available)
        .map(|feature| {
            let mut value = json!(feature);
            if let Some(object) = value.as_object_mut() {
                object.insert(
                    "enabled".to_owned(),
                    Value::Bool(state.is_enabled(&feature.id)),
                );
                object.insert(
                    "group_label".to_owned(),
                    Value::String(feature.group.label().to_owned()),
                );
            }
            value
        })
        .collect();
    let suppressed = std::env::args().any(|arg| {
        arg.eq_ignore_ascii_case("--no-splash") || arg.eq_ignore_ascii_case("--background")
    });
    json!({
        "pages": pages,
        "palette": palette,
        "shortcuts": SHORTCUTS,
        "help": help,
        "features": features,
        "chooserNeeded": state.chooser_needed(),
        "onboardingNeeded": !settings.onboarding_completed,
        "appearance": crate::appearance::appearance_json(settings),
        "i18n": crate::language::language_json(settings),
        "splash": {
            "show": settings.show_splash && !suppressed,
            "version": env!("CARGO_PKG_VERSION"),
            "firstRun": is_first_run
        }
    })
    .to_string()
}

/// Shell state for already-loaded settings (used after saving appearance choices).
///
/// # Errors
///
/// Returns an error when the embedded registry fails validation.
pub fn state_json_for(settings: &AppSettings) -> Result<String, String> {
    let registry = registry()?;
    Ok(state_json(&registry, settings, false))
}

/// Shell state from disk.
///
/// # Errors
///
/// Returns an error when the embedded registry fails validation.
pub fn shell_data() -> Result<String, String> {
    let registry = registry()?;
    let store = settings_store();
    let loaded = load(&store);
    Ok(state_json(&registry, &loaded.settings, loaded.is_first_run))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SaveRequest {
    choices: BTreeMap<String, bool>,
    #[serde(default)]
    mark_chooser: bool,
    #[serde(default)]
    preset: Option<String>,
}

/// Applies feature choices, validates dependencies, writes legacy C# fields and saves.
///
/// # Errors
///
/// Returns an error for bad request JSON, invalid choices, or a failed save.
pub fn save_features(request: &str) -> Result<String, String> {
    let registry = registry()?;
    let request: SaveRequest =
        serde_json::from_str(request).map_err(|error| format!("bad save request: {error}"))?;
    let store = settings_store();
    let loaded = load(&store);
    let mut settings = loaded.settings;
    let current = FeatureState::resolve(&registry, &settings, loaded.is_first_run);
    let applied = if let Some(name) = request.preset.as_deref() {
        let preset = match name {
            "recommended" => Preset::Recommended,
            "minimal" => Preset::Minimal,
            "everything" => Preset::Everything,
            other => return Err(format!("unknown preset {other}")),
        };
        FeatureState::preset(&registry, preset)
    } else {
        FeatureState::apply_choices(&registry, &current, &request.choices)
            .map_err(|error| error.to_string())?
    };
    let applied = if request.mark_chooser {
        applied.with_chooser_done()
    } else {
        applied
    };
    write_legacy_values(&mut settings, &registry, &applied);
    settings.feature_choices = applied.choices_map();
    if request.mark_chooser {
        settings.feature_chooser_seen = true;
    }
    store.save(&settings).map_err(|error| error.to_string())?;
    Ok(state_json(&registry, &settings, false))
}
