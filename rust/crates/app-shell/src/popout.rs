// SPDX-License-Identifier: GPL-3.0-or-later
//! Feature pop-out windows (port of C# `FeatureWindows` / `FeatureSurfaces`): each supported
//! page opens in its own native-decorated window with the same view and commands. A second
//! request for the same page focuses the existing window.

use fpm_features::{FeatureState, Registry, visible_pages};
use serde::Deserialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::shell;

/// Pages that can open in their own window, matching the C# feature surfaces that Rust has.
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

fn page_title(page: &str) -> &'static str {
    fpm_nav::PAGES
        .iter()
        .find(|entry| entry.key == page)
        .map_or("FPM", |entry| entry.title)
}

/// Opens or focuses the pop-out window for one supported page.
///
/// # Errors
///
/// Returns an error for bad request JSON, an unsupported page, a hidden page or a failed window
/// build.
pub fn popout_open(app: &AppHandle, request: &str) -> Result<String, String> {
    let request: OpenRequest =
        serde_json::from_str(request).map_err(|error| format!("bad pop-out request: {error}"))?;
    let page = if request.page == "memory" {
        "process"
    } else {
        request.page.as_str()
    };
    if !POPOUT_PAGES.contains(&page) {
        return Err(format!("This page cannot open in its own window: {page}"));
    }
    let registry = Registry::embedded().map_err(|error| error.to_string())?;
    let loaded = shell::settings_store().load();
    let state = FeatureState::resolve(&registry, &loaded.settings, loaded.is_first_run);
    if !visible_pages(&registry, &state).contains(page) {
        return Err(format!("This page is turned off in Features: {page}"));
    }
    let label = format!("popout-{page}");
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return Ok(format!("Focused FPM - {}.", page_title(page)));
    }
    let title = format!("FPM - {}", page_title(page));
    let script = format!(
        "window.__FPM_POPOUT_PAGE__ = {};",
        serde_json::to_string(page).map_err(|error| error.to_string())?
    );
    WebviewWindowBuilder::new(app, &label, WebviewUrl::App("index.html".into()))
        .title(title)
        .inner_size(960.0, 640.0)
        .min_inner_size(420.0, 400.0)
        .center()
        .initialization_script(script)
        .build()
        .map_err(|error| format!("Could not open the pop-out window: {error}"))?;
    Ok(format!("Opened FPM - {}.", page_title(page)))
}
