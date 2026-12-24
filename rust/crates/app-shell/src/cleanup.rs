// SPDX-License-Identifier: GPL-3.0-or-later
//! Storage page read-only cleanup scan (card V10-R2-02).
//!
//! Mirrors the review half of the C# deep cleanup: expand the shared rule catalog against the
//! real folders, measure what is there and hand the rows to the page. Nothing here deletes,
//! moves or opens a shell action; deletion arrives with the executor cards.

use fpm_cleanup::{NoWhitelist, RuleCatalog, ScanCandidate, ScanResult, scan_system};
use serde_json::{Value, json};

/// Runs one read-only cleanup scan and returns the JSON payload for the Storage page.
///
/// # Errors
///
/// Returns an `Unavailable` message when the bundled rule data cannot be loaded against this
/// machine. A failed scan is never shown as an empty result.
pub fn cleanup_scan() -> Result<String, String> {
    let catalog = RuleCatalog::from_environment().map_err(|err| format!("Unavailable: {err}"))?;
    let result = scan_system(&catalog, &NoWhitelist);
    Ok(render(&result))
}

fn render(result: &ScanResult) -> String {
    let rows: Vec<Value> = result.items.iter().map(row_json).collect();
    let payload = json!({
        "rows": rows,
        "notes": result.notes,
        "totalText": result.total_text(),
        "selectedBytes": result.selected_bytes(),
        "selectableCount": result.selectable_count(),
        "itemCount": result.items.len(),
    });
    payload.to_string()
}

fn row_json(row: &ScanCandidate) -> Value {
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

#[cfg(test)]
mod tests {
    use super::render;
    use fpm_cleanup::ScanResult;

    #[test]
    fn empty_result_renders_zero_rows_and_total() {
        let payload = render(&ScanResult {
            items: Vec::new(),
            notes: Vec::new(),
        });
        let value: serde_json::Value = serde_json::from_str(&payload).expect("json");
        assert_eq!(value["itemCount"], 0);
        assert_eq!(value["rows"], serde_json::json!([]));
        assert_eq!(value["totalText"], "0 B found · 0 B selected");
    }
}
