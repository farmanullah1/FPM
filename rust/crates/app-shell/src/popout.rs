// SPDX-License-Identifier: GPL-3.0-or-later
//! Feature pop-out and feature windows (port of C# `FeatureWindows` / `FeatureSurfaces`):
//! supported pages open in their own native-decorated window with the same view and commands.
//! Health check and Deep cleanup have dedicated window surfaces. A second request for the same
//! key focuses the existing window.

use fpm_features::{FeatureState, Registry, visible_pages};
use serde::Deserialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::shell;

/// Pages that can open in their own window as a plain page pop-out.
const POPOUT_PAGES: [&str; 9] = [
    "process",
    "startup",
    "troubleshoot",
    "files",
    "downloads",
    "audio-guard",
    "deep-uninstall",
    "app-updates",
    "storage",
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct OpenRequest {
    page: String,
}

struct Surface {
    page: String,
    label: String,
    title: String,
    width: f64,
    height: f64,
    min_width: f64,
    min_height: f64,
    mode: Option<&'static str>,
}

fn page_title(page: &str) -> &'static str {
    fpm_nav::PAGES
        .iter()
        .find(|entry| entry.key == page)
        .map_or("FPM", |entry| entry.title)
}

/// True when the Health check feature is on (for the tray Windows submenu).
#[must_use]
pub fn health_surface_enabled() -> bool {
    let Ok(registry) = Registry::embedded() else {
        return false;
    };
    let loaded = shell::settings_store().load();
    let state = FeatureState::resolve(&registry, &loaded.settings, loaded.is_first_run);
    state.is_enabled("protect.health-check")
}

fn resolve(key: &str) -> Option<Surface> {
    if key == "health-check" {
        return Some(Surface {
            page: "home".to_owned(),
            label: "popout-health-check".to_owned(),
            title: "FPM - Health check".to_owned(),
            width: 940.0,
            height: 560.0,
            min_width: 640.0,
            min_height: 480.0,
            mode: Some("health-check"),
        });
    }
    if key == "deep-cleanup" {
        return Some(Surface {
            page: "storage".to_owned(),
            label: "popout-deep-cleanup".to_owned(),
            title: "FPM - Deep cleanup".to_owned(),
            width: 560.0,
            height: 760.0,
            min_width: 460.0,
            min_height: 640.0,
            mode: Some("deep-cleanup"),
        });
    }
    let page = if key == "memory" { "process" } else { key };
    if !POPOUT_PAGES.contains(&page) {
        return None;
    }
    Some(Surface {
        page: page.to_owned(),
        label: format!("popout-{page}"),
        title: format!("FPM - {}", page_title(page)),
        width: 960.0,
        height: 640.0,
        min_width: 420.0,
        min_height: 400.0,
        mode: None,
    })
}

/// Opens or focuses a pop-out page or dedicated feature window.
///
/// # Errors
///
/// Returns an error for an unsupported key, a hidden feature or page, or a failed window build.
pub fn open_surface(app: &AppHandle, key: &str) -> Result<String, String> {
    let Some(surface) = resolve(key) else {
        return Err(format!("This page cannot open in its own window: {key}"));
    };
    let registry = Registry::embedded().map_err(|error| error.to_string())?;
    let loaded = shell::settings_store().load();
    let state = FeatureState::resolve(&registry, &loaded.settings, loaded.is_first_run);
    if surface.mode == Some("health-check") && !state.is_enabled("protect.health-check") {
        return Err("Health check is turned off in Features.".to_owned());
    }
    if !visible_pages(&registry, &state).contains(&surface.page) {
        return Err(format!(
            "This page is turned off in Features: {}",
            surface.page
        ));
    }
    if let Some(window) = app.get_webview_window(&surface.label) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return Ok(format!("Focused {}.", surface.title));
    }
    let mut script = format!(
        "window.__FPM_POPOUT_PAGE__ = {};",
        serde_json::to_string(&surface.page).map_err(|error| error.to_string())?
    );
    if let Some(name) = surface.mode {
        script.push_str("window.__FPM_POPOUT_SURFACE__ = ");
        script.push_str(&serde_json::to_string(name).map_err(|error| error.to_string())?);
        script.push(';');
    }
    WebviewWindowBuilder::new(app, &surface.label, WebviewUrl::App("index.html".into()))
        .title(surface.title.clone())
        .inner_size(surface.width, surface.height)
        .min_inner_size(surface.min_width, surface.min_height)
        .center()
        .initialization_script(script)
        .build()
        .map_err(|error| format!("Could not open the pop-out window: {error}"))?;
    Ok(format!("Opened {}.", surface.title))
}

/// Opens or focuses one supported pop-out page or feature window.
///
/// # Errors
///
/// Returns an error for bad request JSON, an unsupported page or a failed window build.
pub fn popout_open(app: &AppHandle, request: &str) -> Result<String, String> {
    let request: OpenRequest =
        serde_json::from_str(request).map_err(|error| format!("bad pop-out request: {error}"))?;
    open_surface(app, &request.page)
}
