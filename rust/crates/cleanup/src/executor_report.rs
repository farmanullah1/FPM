// SPDX-License-Identifier: GPL-3.0-or-later
//! Expired-plan report, summary text and drive-root helpers for the cleanup executor.

use std::fmt::Write as _;
use std::time::{Duration, SystemTime};

use crate::report::{CleanupItemResult, CleanupReport};

pub(crate) fn expired_report(
    plan: &crate::plan::CleanupPlan,
    dry_run: bool,
    now: SystemTime,
) -> CleanupReport {
    CleanupReport {
        items: Vec::new(),
        estimated_bytes: plan.total_bytes(),
        bytes_deleted: 0,
        bytes_quarantined: 0,
        files_quarantined: 0,
        files_deleted: 0,
        files_skipped: 0,
        duration: Duration::ZERO,
        dry_run,
        expired: true,
        plan_id: plan.plan_id.clone(),
        completed_utc: now,
        drive_changes: Vec::new(),
        drive_measurements: Vec::new(),
        quarantine_entries: Vec::new(),
        summary: "The approval expired after 15 minutes. Nothing was deleted. Scan again and approve a fresh plan.".to_owned(),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_summary(
    results: &[CleanupItemResult],
    dry_run: bool,
    quarantine: bool,
    plan: &crate::plan::CleanupPlan,
    bytes_deleted: u64,
    files_deleted: u32,
    bytes_quarantined: u64,
    files_quarantined: u32,
    files_skipped: u32,
    item_count: usize,
    drive_changes: &[String],
) -> String {
    let total = plan.total_text();
    if dry_run {
        if quarantine {
            return format!(
                "Dry run: {item_count} item(s), {total} would be moved to quarantine or permanently removed. Nothing was changed."
            );
        }
        return format!(
            "Dry run: {item_count} item(s), {total} would be removed. Nothing was deleted."
        );
    }

    let handled = results.iter().filter(|result| result.is_handled()).count();
    let skipped = results.len() - handled;
    let mut summary = format!(
        "Handled {handled} of {item_count} item(s). Deleted {} ({} file(s))",
        crate::format::format_bytes(i64::try_from(bytes_deleted).unwrap_or(i64::MAX)),
        crate::text::group_digits(u64::from(files_deleted))
    );
    if bytes_quarantined > 0 || files_quarantined > 0 {
        let _ = write!(
            summary,
            "; moved {} ({} file(s)) to quarantine, which still occupies disk until the retention policy removes it",
            crate::format::format_bytes(i64::try_from(bytes_quarantined).unwrap_or(i64::MAX)),
            crate::text::group_digits(u64::from(files_quarantined))
        );
    }
    let _ = write!(summary, ". Estimate was {total}");
    if files_skipped > 0 {
        let _ = write!(
            summary,
            "; {} skipped",
            crate::text::group_digits(u64::from(files_skipped))
        );
    }
    if skipped > 0 {
        let _ = write!(summary, "; {skipped} item(s) skipped");
    }
    summary.push('.');
    if !drive_changes.is_empty() {
        summary.push(' ');
        summary.push_str(&drive_changes.join("; "));
        summary.push('.');
    }
    summary.push_str(
        " File totals and drive free space can differ because of compression, open handles and other disk activity.",
    );
    summary
}

/// Windows drive root of `path` (for example `"C:\\"`), or `None` for UNC or relative paths.
#[must_use]
pub fn drive_root(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        return Some(format!("{}:\\", &path[..2]));
    }
    None
}
