// SPDX-License-Identifier: GPL-3.0-or-later
//! Language state for the shell (card V10-R1-10): active catalog, direction, review labels,
//! coverage data for the Language card and persistence of the chosen language.

use fpm_i18n::{Catalog, embedded_catalog};
use fpm_settings::AppSettings;
use serde_json::{Map, Value, json};

/// Shell JSON description of the active language and every selectable language.
pub fn language_json(settings: &AppSettings) -> Value {
    let mut catalog = embedded_catalog();
    let applied = catalog.set_language(&settings.language);
    let languages: Vec<Value> = catalog
        .language_options()
        .iter()
        .map(|info| {
            json!({
                "tag": info.tag,
                "englishName": info.english_name,
                "nativeName": info.native_name,
                "rtl": info.right_to_left,
                "approved": info.approved,
                "draft": info.draft,
                "total": info.total,
                "percent": info.percent,
                "approvedPercent": info.approved_percent,
                "needsReview": info.needs_review
            })
        })
        .collect();
    let active = catalog.language_info(&applied.language);
    let strings: Map<String, Value> = catalog
        .shell_strings(&applied.language)
        .into_iter()
        .map(|(key, text)| (key, Value::String(text)))
        .collect();
    json!({
        "language": applied.language,
        "rtl": applied.right_to_left,
        "needsReview": active.as_ref().is_some_and(|info| info.needs_review),
        "languages": languages,
        "strings": strings,
        "coverage": catalog.coverage_report()
    })
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SetLanguageRequest {
    language: String,
}

/// Resolves a requested tag to a shipped language; unknown tags are rejected.
fn shipped_tag(catalog: &Catalog, requested: &str) -> Result<String, String> {
    let primary = requested
        .trim()
        .replace('_', "-")
        .split('-')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if catalog.languages().contains(&primary.as_str()) {
        Ok(primary)
    } else {
        Err(format!("unknown language {requested:?}"))
    }
}

/// Validates and persists the chosen language, then returns refreshed shell data.
///
/// # Errors
///
/// Returns an error for bad request JSON, an unknown language tag, or a failed save.
pub fn set_language(request: &str) -> Result<String, String> {
    let request: SetLanguageRequest =
        serde_json::from_str(request).map_err(|error| format!("bad language request: {error}"))?;
    let catalog = embedded_catalog();
    let tag = shipped_tag(&catalog, &request.language)?;
    let store = crate::shell::settings_store();
    let loaded = store.load();
    let mut settings = loaded.settings;
    settings.language = tag;
    store.save(&settings).map_err(|error| error.to_string())?;
    crate::shell::state_json_for(&settings)
}
