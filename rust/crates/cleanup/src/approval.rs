// SPDX-License-Identifier: GPL-3.0-or-later
//! In-app approval gate (card V10-R2-03), ported from C# `CleanupCommandParser`.
//!
//! Only three forms produce a plan: `proceed` (every ticked row), `only 1, 2` and `keep 1, 2`.
//! Ranges work, duplicates are rejected and unknown words produce a clarification. Opt-in rows
//! are never added implicitly; `only` is the explicit way to choose one.
//!
//! [`ApprovedPlan`] has a private field and is constructed only inside this module, so the
//! executor cannot run without an explicit approval (skill fpm-rust-cleanup-safety).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::format::format_bytes;
use crate::plan::{CleanupPlan, CleanupPlanItem};
use crate::scanner::ScanCandidate;

const FORMS: &str =
    "Use \"proceed\", \"only 1, 2\" or \"keep 1, 2\". Ranges such as \"only 3-7\" also work.";
/// How long an approval stays valid, matching C# `CleanupPlan` (15 minutes).
const PLAN_LIFETIME: Duration = Duration::from_mins(15);
static NEXT_PLAN_ID: AtomicU64 = AtomicU64::new(1);

/// Outcome of the approval parser; mirrors C# `CleanupCommandKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalKind {
    /// A plan was approved.
    Approved,
    /// No plan was made; the message explains what to type.
    Clarification,
}

/// Parser output; mirrors C# `CleanupCommandResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalResult {
    /// Whether the command produced a plan.
    pub kind: ApprovalKind,
    /// Approved plan, present only when `kind` is [`ApprovalKind::Approved`].
    pub plan: Option<ApprovedPlan>,
    /// Confirmation text or the clarification that explains the three valid forms.
    pub message: String,
}

/// Typestate for an explicitly approved cleanup plan.
///
/// The inner plan is private to this module. Only [`parse`] and [`parse_at`] construct it, so
/// the executor accepts no other type (skill fpm-rust-cleanup-safety rule 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovedPlan {
    plan: CleanupPlan,
}

impl ApprovedPlan {
    /// The immutable plan an explicit approval produced.
    #[must_use]
    pub fn plan(&self) -> &CleanupPlan {
        &self.plan
    }
}

/// Parses `command` against the rows of `scan` as of `now`.
#[must_use]
pub fn parse_at(command: &str, rows: &[ScanCandidate], now: SystemTime) -> ApprovalResult {
    if rows.is_empty() {
        return clarify("There is nothing to approve. Scan first.");
    }

    let text = command.trim().to_lowercase();
    if text.is_empty() {
        return clarify(FORMS);
    }

    if text == "proceed" {
        let ticked: Vec<&ScanCandidate> = rows
            .iter()
            .filter(|item| item.is_selected && item.bytes > 0)
            .collect();
        if ticked.is_empty() {
            return clarify("Nothing is ticked. Tick the rows you want, or use \"only 1, 2\".");
        }
        return approve(&ticked, now);
    }

    if let Some(body) = text.strip_prefix("only ") {
        return parse_selection(body, rows, true, now);
    }
    if let Some(body) = text.strip_prefix("keep ") {
        return parse_selection(body, rows, false, now);
    }

    clarify(&format!(
        "\"{command}\" is not one of the three approval commands. {FORMS}"
    ))
}

/// Parses `command` against the rows of `scan` using the current clock.
#[must_use]
pub fn parse(command: &str, rows: &[ScanCandidate]) -> ApprovalResult {
    parse_at(command, rows, SystemTime::now())
}

fn parse_selection(
    body: &str,
    rows: &[ScanCandidate],
    only: bool,
    now: SystemTime,
) -> ApprovalResult {
    let numbers = match parse_numbers(body.trim(), rows.len()) {
        Ok(numbers) => numbers,
        Err(error) => return clarify(&error),
    };

    let chosen: Vec<&ScanCandidate> = if only {
        rows.iter()
            .filter(|item| numbers.contains(&item.number))
            .collect()
    } else {
        rows.iter()
            .filter(|item| {
                !numbers.contains(&item.number)
                    && item.bytes > 0
                    && (!item.is_opt_in() || item.is_selected)
            })
            .collect()
    };

    if chosen.is_empty() {
        return clarify(if only {
            "That command selects no rows."
        } else {
            "That command would leave nothing to delete."
        });
    }
    approve(&chosen, now)
}

fn approve(candidates: &[&ScanCandidate], now: SystemTime) -> ApprovalResult {
    let mut items: Vec<CleanupPlanItem> = candidates
        .iter()
        .map(|candidate| CleanupPlanItem::from_candidate(candidate))
        .collect();
    items.sort_by_key(|item| item.number);

    let plan = CleanupPlan {
        plan_id: next_plan_id(now),
        items,
        created_utc: now,
        expires_utc: now + PLAN_LIFETIME,
    };
    let message = format!(
        "You are about to delete {} item(s), {}.",
        plan.items.len(),
        format_bytes(i64::try_from(plan.total_bytes()).unwrap_or(i64::MAX))
    );
    ApprovalResult {
        kind: ApprovalKind::Approved,
        plan: Some(ApprovedPlan { plan }),
        message,
    }
}

fn clarify(message: &str) -> ApprovalResult {
    ApprovalResult {
        kind: ApprovalKind::Clarification,
        plan: None,
        message: message.to_owned(),
    }
}

fn next_plan_id(now: SystemTime) -> String {
    let nanos = now
        .duration_since(UNIX_EPOCH)
        .map_or(0, |value| value.as_nanos());
    let sequence = NEXT_PLAN_ID.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}{sequence:08x}")
}

/// Mirrors C# `TryParseNumbers`; returns the error text on failure.
fn parse_numbers(body: &str, maximum: usize) -> Result<Vec<usize>, String> {
    if body.trim().is_empty() {
        return Err(FORMS.to_owned());
    }

    let maximum = i64::try_from(maximum).unwrap_or(i64::MAX);
    let mut seen = std::collections::HashSet::new();
    let mut numbers = Vec::new();

    for token in body
        .split([',', ' ', ';', '\t'])
        .filter(|part| !part.is_empty())
    {
        if token.contains('-') {
            let bounds: Vec<&str> = token.split('-').filter(|part| !part.is_empty()).collect();
            let (Ok(from), Ok(to)) = (
                bounds
                    .first()
                    .map_or(Err(()), |v| v.parse::<i64>().map_err(|_| ())),
                if bounds.len() == 2 {
                    bounds[1].parse::<i64>().map_err(|_| ())
                } else {
                    Err(())
                },
            ) else {
                return Err(format!("\"{token}\" is not a number or range. {FORMS}"));
            };
            if from < 1 || to < 1 || from > maximum || to > maximum {
                return Err(format!("Numbers must be between 1 and {maximum}."));
            }
            if to < from {
                return Err(format!("The range \"{token}\" is backwards."));
            }
            for value in from..=to {
                if !seen.insert(value) {
                    return Err(format!("Number {value} appears twice. {FORMS}"));
                }
                numbers.push(usize::try_from(value).unwrap_or(0));
            }
            continue;
        }

        let Ok(number) = token.parse::<i64>() else {
            return Err(format!("\"{token}\" is not a number. {FORMS}"));
        };
        if number < 1 || number > maximum {
            return Err(format!("Numbers must be between 1 and {maximum}."));
        }
        if !seen.insert(number) {
            return Err(format!("Number {number} appears twice. {FORMS}"));
        }
        numbers.push(usize::try_from(number).unwrap_or(0));
    }

    if numbers.is_empty() {
        return Err(FORMS.to_owned());
    }
    Ok(numbers)
}
