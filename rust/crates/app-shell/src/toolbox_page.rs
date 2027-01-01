// SPDX-License-Identifier: GPL-3.0-or-later
//! Toolbox page commands (card V10-R3-12): tool catalog, pin/hide persistence, real tool launches,
//! Capture & Act shortcut preference and the toolbar layout file (C# `ToolboxViewModel`).

use fpm_settings::SettingsStore;
use fpm_system::{
    CATEGORY_FILTERS, DEFAULT_SHORTCUT, DEFAULT_SHORTCUT_STATUS, PICK_TOOL_STATUS,
    RESTORED_TOOLS_STATUS, SHORTCUT_CLEARED_STATUS, TOOLBOX_TOOLS, ToolboxTool, build_preview,
    can_enable_metric, default_layout, find_tool, move_entry, recorded_shortcut_status,
    validate_shortcut,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{shell, toolbox_layout_io};
use toolbox_layout_io::{set_string_list, string_list};

const EXTRA_PINNED: &str = "PinnedAiToolIds";
const EXTRA_HIDDEN: &str = "HiddenAiToolIds";
const EXTRA_SHORTCUT: &str = "CircleToActShortcut";

fn shortcut_value(settings: &fpm_settings::AppSettings) -> String {
    settings
        .extra
        .get(EXTRA_SHORTCUT)
        .and_then(Value::as_str)
        .map_or_else(|| DEFAULT_SHORTCUT.to_owned(), str::to_owned)
}

fn shortcut_status(shortcut: &str) -> String {
    match validate_shortcut(shortcut) {
        Ok(()) => DEFAULT_SHORTCUT_STATUS.to_owned(),
        Err(error) => error,
    }
}

fn tool_json(tool: &ToolboxTool, pinned: &[String], hidden: &[String]) -> Value {
    json!({
        "id": tool.id,
        "title": tool.title,
        "description": tool.description,
        "icon": tool.icon,
        "category": tool.category.as_str(),
        "launchKind": tool.launch_kind.as_str(),
        "target": tool.target,
        "requiresProvider": tool.requires_provider,
        "pinned": pinned.iter().any(|id| id.eq_ignore_ascii_case(tool.id)),
        "hidden": hidden.iter().any(|id| id.eq_ignore_ascii_case(tool.id)),
        "isLocal": tool.launch_kind.is_local_window()
    })
}

fn state_json(store: &SettingsStore, settings: &fpm_settings::AppSettings, status: &str) -> String {
    let pinned = string_list(settings, EXTRA_PINNED);
    let hidden = string_list(settings, EXTRA_HIDDEN);
    let shortcut = shortcut_value(settings);
    let layout = toolbox_layout_io::load_layout(&store.data_dir());
    let tools: Vec<Value> = TOOLBOX_TOOLS
        .iter()
        .map(|tool| tool_json(tool, &pinned, &hidden))
        .collect();
    let layout_rows: Vec<Value> = layout
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "title": entry.title,
                "icon": entry.icon,
                "enabled": entry.enabled,
                "kind": entry.kind.as_str(),
                "status": entry.status
            })
        })
        .collect();
    json!({
        "tools": tools,
        "categories": CATEGORY_FILTERS,
        "hiddenIds": hidden,
        "pinnedIds": pinned,
        "layout": layout_rows,
        "preview": build_preview(&layout),
        "shortcut": shortcut,
        "shortcutStatus": shortcut_status(&shortcut),
        "showFloatingToolbar": settings.show_floating_toolbar,
        "textSelectionToolbarEnabled": settings.text_selection_toolbar_enabled,
        "toolbarNote": "The floating toolbar stays on top of other windows with live memory, Boost and Open buttons.",
        "status": status
    })
    .to_string()
}

/// Loads the Toolbox page state.
///
/// # Errors
///
/// Returns a message when the settings file cannot be read.
#[allow(clippy::unnecessary_wraps)]
pub fn toolbox_state() -> Result<String, String> {
    let store = shell::settings_store();
    let loaded = store.load();
    Ok(state_json(&store, &loaded.settings, PICK_TOOL_STATUS))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct IdRequest {
    id: String,
}

fn with_id(title: Option<&str>) -> String {
    title.map_or_else(|| "Unknown tool.".to_owned(), str::to_owned)
}

/// Pins or unpins a tool on the desktop toolbar strip.
///
/// # Errors
///
/// Returns a message when the request or settings file is not usable.
pub fn toolbox_pin(request: &str) -> Result<String, String> {
    let request: IdRequest =
        serde_json::from_str(request).map_err(|error| format!("bad pin request: {error}"))?;
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    let tool = find_tool(&request.id);
    let title = tool.map_or("Unknown tool.", |item| item.title);
    let mut pinned = string_list(&settings, EXTRA_PINNED);
    let index = pinned
        .iter()
        .position(|id| id.eq_ignore_ascii_case(&request.id));
    let status = if let Some(index) = index {
        pinned.remove(index);
        format!("{title} unpinned from the desktop toolbar.")
    } else {
        pinned.push(tool.map_or(request.id.clone(), |item| item.id.to_owned()));
        format!("{title} pinned. It appears in the toolbar's pinned-tool strip.")
    };
    set_string_list(&mut settings, EXTRA_PINNED, &pinned);
    store.save(&settings).map_err(|error| error.to_string())?;
    Ok(state_json(&store, &settings, &status))
}

/// Hides a tool from the grid and remembers it.
///
/// # Errors
///
/// Returns a message when the request or settings file is not usable.
pub fn toolbox_hide(request: &str) -> Result<String, String> {
    let request: IdRequest =
        serde_json::from_str(request).map_err(|error| format!("bad hide request: {error}"))?;
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    let title = with_id(find_tool(&request.id).map(|tool| tool.title));
    let mut hidden = string_list(&settings, EXTRA_HIDDEN);
    if !hidden.iter().any(|id| id.eq_ignore_ascii_case(&request.id)) {
        hidden.push(request.id.clone());
        set_string_list(&mut settings, EXTRA_HIDDEN, &hidden);
        store.save(&settings).map_err(|error| error.to_string())?;
    }
    let status = format!("{title} hidden. Use Restore hidden tools to bring it back.");
    Ok(state_json(&store, &settings, &status))
}

/// Restores every hidden tool.
///
/// # Errors
///
/// Returns a message when the settings file cannot be saved.
pub fn toolbox_restore_hidden() -> Result<String, String> {
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    set_string_list(&mut settings, EXTRA_HIDDEN, &[]);
    store.save(&settings).map_err(|error| error.to_string())?;
    Ok(state_json(&store, &settings, RESTORED_TOOLS_STATUS))
}

/// Turns the text-selection toolbar preference on or off. The global selection surface itself is
/// not built in the Rust shell.
///
/// # Errors
///
/// Returns a message when the request or settings file is not usable.
pub fn toolbox_set_text_selection(request: &str) -> Result<String, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Toggle {
        enabled: bool,
    }
    let request: Toggle = serde_json::from_str(request)
        .map_err(|error| format!("bad text selection request: {error}"))?;
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    settings.text_selection_toolbar_enabled = request.enabled;
    store.save(&settings).map_err(|error| error.to_string())?;
    let status = if request.enabled {
        "Text selection toolbar enabled. The selection toolbar surface is not built in the Rust shell yet; the choice is saved."
    } else {
        "Text selection toolbar disabled."
    };
    Ok(state_json(&store, &settings, status))
}

/// Records a validated Capture & Act shortcut preference.
///
/// # Errors
///
/// Returns a message when the request or settings file is not usable.
pub fn toolbox_record_shortcut(request: &str) -> Result<String, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Record {
        chord: String,
    }
    let request: Record =
        serde_json::from_str(request).map_err(|error| format!("bad shortcut request: {error}"))?;
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    if let Err(error) = validate_shortcut(&request.chord) {
        return Ok(json!({ "status": error, "accepted": false }).to_string());
    }
    let chord = request.chord.trim().to_owned();
    settings
        .extra
        .insert(EXTRA_SHORTCUT.to_owned(), json!(chord));
    store.save(&settings).map_err(|error| error.to_string())?;
    Ok(json!({
        "status": recorded_shortcut_status(request.chord.trim()),
        "accepted": true,
        "shortcut": chord
    })
    .to_string())
}

/// Clears the saved Capture & Act shortcut.
///
/// # Errors
///
/// Returns a message when the settings file cannot be saved.
pub fn toolbox_clear_shortcut() -> Result<String, String> {
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    settings.extra.insert(EXTRA_SHORTCUT.to_owned(), json!(""));
    store.save(&settings).map_err(|error| error.to_string())?;
    Ok(json!({ "status": SHORTCUT_CLEARED_STATUS, "shortcut": "" }).to_string())
}

/// Launches one Toolbox tool.
///
/// # Errors
///
/// Returns a message when the request JSON is not valid.
pub fn toolbox_launch(request: &str) -> Result<String, String> {
    crate::toolbox_launch::launch(request)
}

fn layout_response(layout: &[fpm_system::LayoutEntry], status: &str) -> String {
    let rows: Vec<Value> = layout
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "title": entry.title,
                "icon": entry.icon,
                "enabled": entry.enabled,
                "kind": entry.kind.as_str(),
                "status": entry.status
            })
        })
        .collect();
    json!({
        "layout": rows,
        "preview": build_preview(layout),
        "status": status
    })
    .to_string()
}

/// Moves a layout entry up (`offset = -1`) or down (`offset = 1`).
///
/// # Errors
///
/// Returns a message when the request or save fails.
pub fn toolbox_layout_move(request: &str) -> Result<String, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Move {
        id: String,
        offset: i32,
    }
    let request: Move =
        serde_json::from_str(request).map_err(|error| format!("bad move request: {error}"))?;
    let store = shell::settings_store();
    let data_dir = store.data_dir();
    let mut layout = toolbox_layout_io::load_layout(&data_dir);
    let status = if move_entry(&mut layout, &request.id, request.offset as isize) {
        toolbox_layout_io::save_layout(&data_dir, &layout)?;
        ""
    } else {
        "That entry cannot move further."
    };
    Ok(layout_response(&layout, status))
}

/// Enables or disables one layout entry, applying the three-line metric rule.
///
/// # Errors
///
/// Returns a message when the request or save fails.
pub fn toolbox_layout_toggle(request: &str) -> Result<String, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Toggle {
        id: String,
        enabled: bool,
    }
    let request: Toggle =
        serde_json::from_str(request).map_err(|error| format!("bad toggle request: {error}"))?;
    let store = shell::settings_store();
    let data_dir = store.data_dir();
    let mut layout = toolbox_layout_io::load_layout(&data_dir);
    let Some(index) = layout
        .iter()
        .position(|entry| entry.id.eq_ignore_ascii_case(&request.id))
    else {
        return Ok(layout_response(&layout, "Unknown layout entry."));
    };
    let mut updated = layout[index].clone();
    updated.enabled = request.enabled;
    if request.enabled && !can_enable_metric(&layout, &updated) {
        return Ok(layout_response(
            &layout,
            "The toolbar supports 1 ring plus up to 3 metric lines.",
        ));
    }
    layout[index].enabled = request.enabled;
    toolbox_layout_io::save_layout(&data_dir, &layout)?;
    Ok(layout_response(&layout, ""))
}

/// Resets the layout to the nine defaults.
///
/// # Errors
///
/// Returns a message when the save fails.
pub fn toolbox_layout_reset() -> Result<String, String> {
    let store = shell::settings_store();
    let data_dir = store.data_dir();
    let layout = default_layout();
    toolbox_layout_io::save_layout(&data_dir, &layout)?;
    Ok(layout_response(
        &layout,
        "Toolbox layout reset to defaults.",
    ))
}

/// Writes the export copy `<data>/toolbox.layout.export.json`.
///
/// # Errors
///
/// Returns a message when the write fails.
pub fn toolbox_layout_export() -> Result<String, String> {
    let store = shell::settings_store();
    let data_dir = store.data_dir();
    let layout = toolbox_layout_io::load_layout(&data_dir);
    let path = toolbox_layout_io::write_export(&data_dir, &layout)?;
    let status = format!("Toolbox layout exported to {}", path.to_string_lossy());
    Ok(layout_response(&layout, &status))
}

/// Imports `<data>/toolbox.layout.export.json`, keeping default titles and kinds.
///
/// # Errors
///
/// Returns a message when the save fails.
pub fn toolbox_layout_import() -> Result<String, String> {
    let store = shell::settings_store();
    let data_dir = store.data_dir();
    let current = toolbox_layout_io::load_layout(&data_dir);
    let text = std::fs::read_to_string(toolbox_layout_io::export_file(&data_dir)).ok();
    let imported = text.as_deref().and_then(toolbox_layout_io::parse_layout);
    match imported {
        Some(layout) => {
            toolbox_layout_io::save_layout(&data_dir, &layout)?;
            Ok(layout_response(&layout, "Toolbox layout imported."))
        }
        None => Ok(layout_response(
            &current,
            "Layout import unavailable: choose a valid exported layout.",
        )),
    }
}
