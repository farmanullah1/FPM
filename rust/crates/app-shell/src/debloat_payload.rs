// SPDX-License-Identifier: GPL-3.0-or-later
//! JSON payload builders for the Debloat page (card V10-R4-06).

use fpm_debloat_win::cli_text::DISABLED_MESSAGE;
use fpm_debloat_win::page::{build_impact_summary, describe_actions};
use fpm_debloat_win::presets;
use fpm_debloat_win::view;
use serde_json::{Value, json};

use crate::debloat_state::{Session, TweakRow};

/// Feature availability flags for the Debloat page.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FeatureFlags {
    pub(crate) windows: bool,
    pub(crate) android: bool,
}

/// Payload returned when Windows debloat is off in Settings → Features.
pub(crate) fn off_payload(flags: FeatureFlags) -> String {
    json!({
        "windowsAvailable": flags.windows,
        "androidAvailable": flags.android,
        "featureOff": !flags.windows && !flags.android,
        "disabledMessage": DISABLED_MESSAGE,
        "offDetail": view::FEATURE_OFF_DETAIL,
        "loaded": false,
        "statusMessage": DISABLED_MESSAGE,
    })
    .to_string()
}

/// Minimal Debloat shell payload when only Android extras is enabled.
pub(crate) fn android_only_payload(flags: FeatureFlags) -> String {
    json!({
        "windowsAvailable": false,
        "androidAvailable": flags.android,
        "featureOff": false,
        "disabledMessage": DISABLED_MESSAGE,
        "offDetail": view::FEATURE_OFF_DETAIL,
        "loaded": false,
        "osText": "Android extras",
        "catalogStatus": "ADB and package tools",
        "statusMessage": "Android extras enabled.",
    })
    .to_string()
}

/// Builds the full Debloat page payload from the session and feature flags.
#[allow(clippy::too_many_lines)]
pub(crate) fn build_payload(session: &Session, flags: FeatureFlags) -> String {
    let plan = session.plan();
    let selected_ids = session.selected_ids();
    let visible = session.visible_ids();
    let tweaks: Vec<Value> = session
        .rows
        .iter()
        .filter(|row| visible.contains(&row.tweak_id))
        .map(|row| row_json(session, row))
        .collect();
    let plan_rows: Vec<Value> = view::plan_rows(&plan)
        .into_iter()
        .map(|row| plan_row_json(&row))
        .collect();
    let categories = categories_json(session);
    let presets: Vec<Value> = presets::all()
        .iter()
        .map(|preset| {
            json!({
                "id": preset.id,
                "name": preset.name,
                "description": preset.description,
            })
        })
        .collect();
    let preset_description = presets::all()
        .iter()
        .find(|preset| preset.id == session.selected_preset)
        .map_or("", |preset| preset.description);
    let targets: Vec<Value> = session
        .targets
        .iter()
        .map(|option| {
            json!({
                "token": option.token,
                "displayName": option.display_name,
                "warning": option.warning,
                "selected": option.token.eq_ignore_ascii_case(&session.selected_target),
            })
        })
        .collect();
    let latest = session.history.first();
    let history_rows: Vec<String> = session.history.iter().map(view::history_row).collect();
    let apps: Vec<Value> = session
        .apps
        .iter()
        .map(|app| {
            json!({
                "id": app.id,
                "title": app.title,
                "recommendation": app.recommendation,
                "packagesText": app.package_ids.join(", "),
                "removalText": view::removal_label(&app.removal_method),
                "selected": session.selected_apps.contains(&app.id),
            })
        })
        .collect();
    let report = session.report.clone().unwrap_or_default();
    let os_text = format!(
        "Windows {} · build {}",
        if session.is_windows11 { "11" } else { "10" },
        session.os_build
    );
    let catalog_status = if session.has_error {
        "No catalog".to_owned()
    } else {
        format!(
            "{} tweaks · {} apps · catalog {}",
            session.catalog.tweaks.len(),
            session.catalog.apps.len(),
            session.catalog.version
        )
    };

    json!({
        "windowsAvailable": flags.windows,
        "androidAvailable": flags.android,
        "featureOff": !flags.windows && !flags.android,
        "disabledMessage": DISABLED_MESSAGE,
        "offDetail": view::FEATURE_OFF_DETAIL,
        "loaded": session.loaded,
        "osText": os_text,
        "catalogStatus": catalog_status,
        "categories": categories,
        "selectedCategory": session.selected_category.clone().unwrap_or_else(|| "All tweaks".to_owned()),
        "searchText": session.search,
        "presets": presets,
        "selectedPreset": session.selected_preset,
        "presetDescription": preset_description,
        "createRestorePoint": session.create_restore_point,
        "tweaks": tweaks,
        "planRows": plan_rows,
        "planSummary": format!("Plan: {}", build_impact_summary(&plan)),
        "selectedCount": selected_ids.len(),
        "hasSelection": !selected_ids.is_empty(),
        "selectedIds": selected_ids,
        "reviewOpen": session.review_open,
        "reviewItems": session.review_items,
        "reportVisible": session.report.is_some(),
        "reportHeadline": report.headline,
        "reportDetail": report.detail,
        "reportIsFailure": report.is_failure,
        "reportRolledBack": report.rolled_back,
        "canUndo": report.can_undo,
        "historyCanUndo": view::history_can_undo(latest),
        "historyText": view::latest_history_text(latest),
        "historyRows": history_rows,
        "hasError": session.has_error,
        "errorText": session.error_text,
        "statusMessage": session.status_message,
        "targets": targets,
        "selectedTarget": session.selected_target,
        "targetWarning": session.target_warning,
        "driftText": session.drift_text,
        "presetFileText": session.preset_file_text,
        "presetFilePath": session.preset_file_path,
        "appsSummary": view::apps_summary(&session.catalog),
        "appFilters": ["All", "Recommended safe", "Optional", "Unsafe"],
        "apps": apps,
        "selectedAppCount": session.selected_apps.len(),
    })
    .to_string()
}

fn row_json(session: &Session, row: &TweakRow) -> Value {
    let Some(tweak) = session
        .catalog
        .tweaks
        .iter()
        .find(|tweak| tweak.id == row.tweak_id)
    else {
        return json!({
            "tweakId": row.tweak_id,
            "title": row.tweak_id,
            "category": "",
            "description": "",
            "risk": "",
            "riskText": "",
            "impactText": "",
            "stateText": row.reason,
            "automationName": row.tweak_id,
            "iconKey": "WindowsDebloat",
            "selectable": false,
            "reason": row.reason,
            "selected": row.selected,
            "applied": row.applied,
            "reviewLine": "",
        });
    };
    let state = view::state_text(row.selectable, &tweak.risk, &row.reason);
    json!({
        "tweakId": row.tweak_id,
        "title": tweak.title,
        "category": tweak.category,
        "description": tweak.description,
        "risk": tweak.risk,
        "riskText": view::risk_text(&tweak.risk),
        "impactText": view::impact_text(&tweak.risk),
        "stateText": state,
        "automationName": view::automation_name(&tweak.title, &tweak.risk),
        "iconKey": view::icon_key(&tweak.category),
        "selectable": row.selectable,
        "reason": row.reason,
        "selected": row.selected,
        "applied": row.applied,
        "reviewLine": describe_actions(tweak),
    })
}

fn plan_row_json(row: &view::PlanRow) -> Value {
    json!({
        "title": row.title,
        "statusText": row.status_text,
        "riskText": row.risk_text,
        "isReady": row.is_ready,
    })
}

fn categories_json(session: &Session) -> Vec<Value> {
    let selected = session.selected_category.as_deref().unwrap_or("All tweaks");
    let mut rows = vec![json!({
        "name": "All tweaks",
        "count": session.catalog.tweaks.len(),
        "isAll": true,
        "selected": selected.eq_ignore_ascii_case("All tweaks"),
    })];
    for category in &session.catalog.categories {
        let count = session
            .catalog
            .tweaks
            .iter()
            .filter(|tweak| tweak.category == category.name)
            .count();
        rows.push(json!({
            "name": category.name,
            "count": count,
            "isAll": false,
            "selected": selected.eq_ignore_ascii_case(&category.name),
        }));
    }
    rows
}

/// Helper used by commands to update one row's applied flag from journal entries.
pub(crate) fn mark_applied(session: &mut Session, ids: &[String]) {
    for row in &mut session.rows {
        if ids.iter().any(|id| id == &row.tweak_id) {
            row.applied = true;
        }
    }
}
