// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure CLI output formatting matching `DebloatCliFormat` and `DebloatCli` (card V10-R4-06).

use crate::model::{DebloatPlan, DebloatTarget};
use crate::state::DebloatPlanItem;

/// Product name used in the CLI banner.
pub const PRODUCT_NAME: &str = "FPM";
/// Feature-off refusal message.
pub const DISABLED_MESSAGE: &str = "Windows debloat is turned off in Settings → Features.";
/// Exit code when Windows debloat is off in Settings → Features.
pub const DISABLED_EXIT_CODE: i32 = 3;
/// Usage lines in C# order.
pub const USAGE: [&str; 5] = [
    "Usage:",
    "  FPM.exe --debloat --preset <recommended|privacy|performance|minimal|custom> [options]",
    "  FPM.exe --debloat --tweaks <id,id> [options]",
    "Options: --user <name|SID|default>  --dry-run  --silent --accept-risk",
    "--apps is reserved for the Apps flow; app removal is refused in this build.",
];

/// Captured CLI output for one step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliResult {
    /// Lines written to standard output.
    pub stdout: Vec<String>,
    /// Lines written to standard error.
    pub stderr: Vec<String>,
    /// Process exit code.
    pub exit_code: i32,
    /// Optional interactive prompt written without a newline.
    pub prompt: Option<String>,
}

/// Banner line.
#[must_use]
pub fn banner(product_name: &str) -> String {
    format!("{product_name} debloat engine")
}

/// Usage lines.
#[must_use]
pub fn usage() -> Vec<String> {
    USAGE.iter().map(|line| (*line).to_owned()).collect()
}

/// Refusal when Windows debloat is disabled.
#[must_use]
pub fn feature_off(product_name: &str) -> CliResult {
    CliResult {
        stdout: vec![banner(product_name)],
        stderr: vec![format!("Refused: {DISABLED_MESSAGE}")],
        exit_code: DISABLED_EXIT_CODE,
        prompt: None,
    }
}

/// Refusal for a command-line parse error with usage.
#[must_use]
pub fn parse_refusal(product_name: &str, error: &str) -> CliResult {
    let mut stdout = vec![banner(product_name)];
    stdout.extend(usage());
    CliResult {
        stdout,
        stderr: vec![format!("Refused: {error}")],
        exit_code: 2,
        prompt: None,
    }
}

/// Refusal when `--apps` is present.
#[must_use]
pub fn apps_refusal(product_name: &str) -> CliResult {
    CliResult {
        stdout: vec![banner(product_name)],
        stderr: vec![
            "Refused: app removal is not enabled. Appx changes stay blocked until FPM can capture \
             and journal package state. Remove --apps to preview or apply tweaks only."
                .to_owned(),
        ],
        exit_code: 2,
        prompt: None,
    }
}

/// Refusal when the target cannot be resolved.
#[must_use]
pub fn target_refusal(product_name: &str, message: &str) -> CliResult {
    CliResult {
        stdout: vec![banner(product_name)],
        stderr: vec![format!("Refused: {message}")],
        exit_code: 2,
        prompt: None,
    }
}

/// Refusal for unknown tweak ids.
#[must_use]
pub fn unknown_tweaks(product_name: &str, ids: &[String]) -> CliResult {
    CliResult {
        stdout: vec![banner(product_name)],
        stderr: vec![format!("Refused: unknown tweak id(s): {}", ids.join(", "))],
        exit_code: 2,
        prompt: None,
    }
}

/// Refusal when `--preset custom` has no tweak ids.
#[must_use]
pub fn custom_needs_tweaks(product_name: &str) -> CliResult {
    CliResult {
        stdout: vec![banner(product_name)],
        stderr: vec!["Refused: --preset custom needs --tweaks with catalog ids.".to_owned()],
        exit_code: 2,
        prompt: None,
    }
}

/// One plan item line, matching the C# width columns.
#[must_use]
pub fn plan_item_line(item: &DebloatPlanItem) -> String {
    let status = if item.is_runnable() {
        "ready".to_owned()
    } else {
        format!("skipped: {}", item.reason)
    };
    format!("  {:<55} {:<6} {status}", item.tweak.id, item.tweak.risk)
}

/// Target, warning and plan lines.
#[must_use]
pub fn plan_lines(target: &DebloatTarget, plan: &DebloatPlan) -> Vec<String> {
    let ready = plan.items.iter().filter(|item| item.is_runnable()).count();
    let mut lines = vec![format!("Target: {}", target.display_name)];
    if !target.warning.trim().is_empty() {
        lines.push(format!("Warning: {}", target.warning));
    }
    lines.push(format!(
        "Plan: {} selected, {ready} ready, {} skipped.",
        plan.items.len(),
        plan.items.len() - ready
    ));
    lines.extend(plan.items.iter().map(plan_item_line));
    lines
}

/// Dry-run result.
#[must_use]
pub fn dry_run(product_name: &str, target: &DebloatTarget, plan: &DebloatPlan) -> CliResult {
    let ready = plan.items.iter().filter(|item| item.is_runnable()).count();
    let mut stdout = vec![banner(product_name)];
    stdout.extend(plan_lines(target, plan));
    stdout.push("Dry run: no elevation, no registry write, no journal or backup file.".to_owned());
    CliResult {
        stdout,
        stderr: Vec::new(),
        exit_code: if ready > 0 { 0 } else { 4 },
        prompt: None,
    }
}

/// Result when no plan item is runnable.
#[must_use]
pub fn nothing_to_apply(
    product_name: &str,
    target: &DebloatTarget,
    plan: &DebloatPlan,
) -> CliResult {
    let mut stdout = vec![banner(product_name)];
    stdout.extend(plan_lines(target, plan));
    stdout.push("Nothing to apply.".to_owned());
    CliResult {
        stdout,
        stderr: Vec::new(),
        exit_code: 4,
        prompt: None,
    }
}

/// Interactive confirmation prompt text.
#[must_use]
pub fn prompt(ready: usize, display_name: &str) -> String {
    format!("Apply {ready} tweak(s) to {display_name}? [y/N] ")
}

/// Result when the confirmation is not `y`.
#[must_use]
pub fn declined(product_name: &str, target: &DebloatTarget, plan: &DebloatPlan) -> CliResult {
    let ready = plan.items.iter().filter(|item| item.is_runnable()).count();
    let mut stdout = vec![banner(product_name)];
    stdout.extend(plan_lines(target, plan));
    stdout.push("Cancelled; nothing was changed.".to_owned());
    CliResult {
        stdout,
        stderr: Vec::new(),
        exit_code: 2,
        prompt: Some(prompt(ready, &target.display_name)),
    }
}

/// One applied entry line.
#[must_use]
pub fn applied_line(title: &str) -> String {
    format!("  applied  {title}")
}

/// Completed apply result.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn apply_completed(
    product_name: &str,
    target: &DebloatTarget,
    plan: &DebloatPlan,
    applied_titles: &[String],
    entry_count: usize,
    restore_point_status: &str,
    journal_path: &str,
) -> CliResult {
    let mut stdout = vec![banner(product_name)];
    stdout.extend(plan_lines(target, plan));
    stdout.extend(applied_titles.iter().map(|title| applied_line(title)));
    stdout.push(format!(
        "Completed: {entry_count} applied. Restore point: {restore_point_status}."
    ));
    stdout.push(format!("Journal: {journal_path}"));
    stdout.push("Undo from the Debloat page or pass the same target after review.".to_owned());
    CliResult {
        stdout,
        stderr: Vec::new(),
        exit_code: if entry_count > 0 { 0 } else { 4 },
        prompt: None,
    }
}

/// Apply result with partial rollback.
#[must_use]
pub fn apply_rolled_back(
    product_name: &str,
    target: &DebloatTarget,
    plan: &DebloatPlan,
    applied_titles: &[String],
    failure_message: &str,
    journal_path: &str,
) -> CliResult {
    let mut stdout = vec![banner(product_name)];
    stdout.extend(plan_lines(target, plan));
    stdout.extend(applied_titles.iter().map(|title| applied_line(title)));
    CliResult {
        stdout,
        stderr: vec![
            format!("Failed and partially rolled back: {failure_message}"),
            format!("Journal: {journal_path}"),
        ],
        exit_code: 1,
        prompt: None,
    }
}

/// Apply result stopped without rollback; declined permission exits 3.
#[must_use]
pub fn apply_stopped(
    product_name: &str,
    target: &DebloatTarget,
    plan: &DebloatPlan,
    applied_titles: &[String],
    failure_message: &str,
) -> CliResult {
    let mut stdout = vec![banner(product_name)];
    stdout.extend(plan_lines(target, plan));
    stdout.extend(applied_titles.iter().map(|line| applied_line(line)));
    let declined = failure_message.to_ascii_lowercase().contains("declined");
    CliResult {
        stdout,
        stderr: vec![format!("Stopped: {failure_message}")],
        exit_code: if declined { 3 } else { 1 },
        prompt: None,
    }
}
