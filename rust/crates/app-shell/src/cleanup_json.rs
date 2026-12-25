// SPDX-License-Identifier: GPL-3.0-or-later
//! Storage page cleanup payloads (cards V10-R2-02…R2-05): scan rows and modes, approved plan
//! review copy and measured report labels. Text comes from `fpm-cleanup` helpers so the page
//! matches the C# oracle.

use fpm_cleanup::{
    ApprovedPlan, CleanupItemResult, CleanupReport, STEP_LABELS, ScanCandidate, ScanResult,
    confirm_button_text, delete_button_text, format_bytes, method_for, method_note, modes,
    report_drive_text, report_freed_text, report_row_detail, report_skipped_text, report_text,
    review_headline, review_tier_text, steps, summarize_all, undo_button_text,
};
use serde_json::{Value, json};

pub fn clarification_json(message: &str) -> String {
    json!({ "kind": "Clarification", "message": message }).to_string()
}

pub fn steps_json(current: Option<usize>) -> Value {
    Value::Array(
        steps(current)
            .into_iter()
            .map(|step| json!({ "label": step.label, "current": step.current, "done": step.done }))
            .collect(),
    )
}

pub fn approved_json(plan: &ApprovedPlan, message: &str) -> String {
    let plan = plan.plan();
    let count = plan.items.len();
    let total = plan.total_text();
    let caution = plan
        .items
        .iter()
        .filter(|item| item.tier == fpm_cleanup::Tier::Caution)
        .count();
    let opt_in = plan
        .items
        .iter()
        .filter(|item| item.tier == fpm_cleanup::Tier::OptIn)
        .count();
    let items: Vec<Value> = plan
        .items
        .iter()
        .map(|item| {
            let recycle = item.action == fpm_cleanup::Action::EmptyRecycleBin;
            json!({
                "number": item.number,
                "ruleId": item.rule_id,
                "title": item.name,
                "category": item.category,
                "roots": item.roots,
                "pathText": if item.roots.is_empty() { "Recycle Bin".to_owned() } else { item.roots.join(" | ") },
                "bytes": item.bytes,
                "sizeText": format_bytes(i64::try_from(item.bytes).unwrap_or(i64::MAX)),
                "tier": serde_json::to_value(item.tier).unwrap_or(Value::Null),
                "action": serde_json::to_value(item.action).unwrap_or(Value::Null),
                "actionText": if recycle { "Empty the Recycle Bin" } else { "Delete old files inside the folders" },
                "methodQuarantine": method_for(recycle, true),
                "methodDelete": method_for(recycle, false),
            })
        })
        .collect();
    json!({
        "kind": "Approved",
        "message": message,
        "planId": plan.plan_id,
        "items": items,
        "totalBytes": plan.total_bytes(),
        "totalText": total,
        "headline": review_headline(count, &total),
        "tierText": review_tier_text(caution, opt_in),
        "confirmText": confirm_button_text(count, &total),
        "methodNoteQuarantine": method_note(true),
        "methodNoteDelete": method_note(false),
        "steps": steps_json(Some(2)),
    })
    .to_string()
}

pub fn scan_json(result: &ScanResult) -> String {
    let rows: Vec<Value> = result.items.iter().map(scan_row_json).collect();
    let selection = summarize_all(&result.items);
    let selectable_modes: Vec<Value> = modes()
        .into_iter()
        .filter(|mode| mode.is_selectable)
        .map(|mode| json!({ "id": mode.id, "label": mode.label, "hint": mode.hint }))
        .collect();
    json!({
        "rows": rows,
        "notes": result.notes,
        "totalText": result.total_text(),
        "selectedBytes": result.selected_bytes(),
        "selectableCount": result.selectable_count(),
        "itemCount": result.items.len(),
        "modes": selectable_modes,
        "steps": steps_json(Some(1)),
        "selectionText": selection.summary_text(),
        "deleteButtonText": delete_button_text(selection.count, &selection.size_text()),
        "stepLabels": STEP_LABELS,
    })
    .to_string()
}

pub fn scan_row_json(row: &ScanCandidate) -> Value {
    json!({
        "number": row.number,
        "ruleId": row.rule.id,
        "title": row.title(),
        "category": row.rule.category,
        "application": row.rule.application,
        "tierText": row.tier_text(),
        "confidenceText": row.confidence_text(),
        "isOptIn": row.is_opt_in(),
        "isCaution": row.is_caution(),
        "sizeText": row.size_text(),
        "detailText": row.detail_text(),
        "pathText": row.path_text(),
        "safetyText": row.safety_text(),
        "rebuildText": row.rebuild_text(),
        "isSelected": row.is_selected,
        "isRunning": row.is_running,
        "bytes": row.bytes,
        "fileCount": row.file_count,
        "folderCount": row.folder_count,
    })
}

pub fn report_json(report: &CleanupReport) -> String {
    let items: Vec<Value> = report.items.iter().map(result_row_json).collect();
    let quarantine: Vec<Value> = report
        .quarantine_entries
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "name": entry.name(),
                "originalPath": entry.original_path,
                "sizeText": entry.size_text(),
                "detailText": entry.detail_text(),
            })
        })
        .collect();
    let measured = format_bytes(report.measured_freed_bytes().max(0));
    let deleted = format_bytes(i64::try_from(report.bytes_deleted).unwrap_or(i64::MAX));
    let drive_lines: Vec<String> = if report.drive_measurements.is_empty() {
        report.drive_changes.clone()
    } else {
        report
            .drive_measurements
            .iter()
            .map(fpm_cleanup::DriveMeasurement::text)
            .collect()
    };
    json!({
        "planId": report.plan_id,
        "summary": report.summary,
        "dryRun": report.dry_run,
        "expired": report.expired,
        "estimatedBytes": report.estimated_bytes,
        "bytesDeleted": report.bytes_deleted,
        "filesDeleted": report.files_deleted,
        "bytesQuarantined": report.bytes_quarantined,
        "filesQuarantined": report.files_quarantined,
        "filesSkipped": report.files_skipped,
        "measuredFreedBytes": report.measured_freed_bytes(),
        "hasMeasuredFreeSpace": report.has_measured_free_space(),
        "driveChanges": report.drive_changes,
        "freedText": report_freed_text(report.has_measured_free_space(), &measured, &deleted),
        "skippedText": report_skipped_text(report.skipped_items()),
        "driveText": report_drive_text(&drive_lines),
        "reportText": report_text("", &report.summary),
        "quarantineEntries": quarantine,
        "canUndoQuarantine": !report.quarantine_entries.is_empty(),
        "undoText": undo_button_text(report.quarantine_entries.len(), false),
        "undoRestoredText": undo_button_text(report.quarantine_entries.len(), true),
        "items": items,
    })
    .to_string()
}

fn result_row_json(row: &CleanupItemResult) -> Value {
    json!({
        "number": row.number,
        "title": row.name,
        "pathText": row.path_text,
        "outcomeText": row.outcome_text(),
        "message": row.message,
        "detailText": report_row_detail(
            row.bytes_deleted,
            row.files_deleted,
            row.bytes_quarantined,
            row.files_quarantined,
            &row.message,
        ),
        "bytesDeleted": row.bytes_deleted,
        "filesDeleted": row.files_deleted,
        "filesSkipped": row.files_skipped,
        "bytesRemaining": row.bytes_remaining,
        "sizeText": format_bytes(i64::try_from(row.bytes_deleted).unwrap_or(i64::MAX)),
    })
}
