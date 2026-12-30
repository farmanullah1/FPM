// SPDX-License-Identifier: GPL-3.0-or-later
//! Page text helpers matching `DebloatPageCatalog`, `DebloatRunReport` and `DebloatDrift`.

use serde_json::Value;

use crate::model::{DebloatAction, DebloatCatalog, DebloatPlan, DebloatRunRecord, DebloatTweak};

/// Filters tweaks by category and search text, sorted by category then title.
#[must_use]
pub fn filter(
    catalog: &DebloatCatalog,
    category_name: Option<&str>,
    search: Option<&str>,
) -> Vec<DebloatTweak> {
    let mut tweaks: Vec<DebloatTweak> = catalog
        .tweaks
        .iter()
        .filter(|tweak| {
            category_name
                .filter(|name| !name.trim().is_empty())
                .is_none_or(|name| tweak.category.eq_ignore_ascii_case(name))
        })
        .filter(|tweak| {
            let query = search.unwrap_or("").trim().to_lowercase();
            query.is_empty()
                || tweak.title.to_lowercase().contains(&query)
                || tweak.description.to_lowercase().contains(&query)
                || tweak.id.to_lowercase().contains(&query)
        })
        .cloned()
        .collect();
    tweaks.sort_by(|left, right| {
        left.category
            .cmp(&right.category)
            .then_with(|| left.title.cmp(&right.title))
    });
    tweaks
}

/// Typed "what will change" review text; first six actions then a count.
#[must_use]
pub fn describe_actions(tweak: &DebloatTweak) -> String {
    let mut lines = Vec::new();
    for action in tweak.actions.iter().take(6) {
        lines.push(match action {
            DebloatAction::RegistrySet {
                hive,
                path,
                name,
                value_type,
                value,
            } => format!(
                "{hive}\\{path} · {name} → {}",
                format_value(value_type, value)
            ),
            DebloatAction::RegistryDelete {
                hive, path, name, ..
            } => format!("{hive}\\{path} · {name} → removed"),
            DebloatAction::OptionalFeature {
                feature_name,
                enable,
            } => format!(
                "Optional feature {feature_name} → {}",
                if *enable { "enabled" } else { "disabled" }
            ),
            DebloatAction::AppxRemove { package_id } => {
                format!("Package {package_id} → removal is not wired")
            }
            DebloatAction::RegistryKeyDelete { .. } => "Key deletion is not wired".to_owned(),
        });
    }
    if tweak.actions.len() > 6 {
        lines.push(format!("… and {} more change(s)", tweak.actions.len() - 6));
    }
    lines.join("\n").trim_end().to_owned()
}

fn format_value(value_type: &str, value: &Value) -> String {
    match value_type {
        "DWord" | "QWord" => value.to_string(),
        "MultiString" => value.as_array().map_or_else(String::new, |items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap_or("").to_owned())
                .collect::<Vec<_>>()
                .join("; ")
        }),
        _ => match value {
            Value::String(text) => text.clone(),
            _ => value.to_string(),
        },
    }
}

/// Impact summary line for the plan preview.
#[must_use]
pub fn build_impact_summary(plan: &DebloatPlan) -> String {
    if plan.items.is_empty() {
        return "No tweaks selected.".to_owned();
    }
    let total = plan.items.len();
    let ready = plan.items.iter().filter(|item| item.is_runnable()).count();
    let skipped = total - ready;
    let low = count_risk(plan, "Low");
    let medium = count_risk(plan, "Medium");
    let high = count_risk(plan, "High");
    let mut risks = Vec::new();
    if low > 0 {
        risks.push(format!("{low} Low"));
    }
    if medium > 0 {
        risks.push(format!("{medium} Medium"));
    }
    if high > 0 {
        risks.push(format!("{high} High"));
    }
    let mut summary = format!(
        "{total} selected · {ready} ready · {skipped} skipped · risk {}",
        risks.join(", ")
    );
    if plan.requires_reboot() {
        summary.push_str(" · reboot required");
    }
    if plan.requires_explorer_restart() {
        summary.push_str(" · Explorer restart");
    }
    summary
}

fn count_risk(plan: &DebloatPlan, risk: &str) -> usize {
    plan.items
        .iter()
        .filter(|item| item.is_runnable() && item.tweak.risk == risk)
        .count()
}

/// Report card after an apply.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DebloatRunReport {
    /// True when the run failed.
    pub is_failure: bool,
    /// True when the run was rolled back.
    pub rolled_back: bool,
    /// True when the plan needs a reboot.
    pub requires_reboot: bool,
    /// True when undo is available.
    pub can_undo: bool,
    /// Report headline.
    pub headline: String,
    /// Report detail.
    pub detail: String,
}

impl DebloatRunReport {
    /// Builds the report card for a record and selected tweak count.
    #[must_use]
    pub fn from_record(record: &DebloatRunRecord, selected: usize) -> Self {
        let applied = record.entries.len();
        let skipped = selected.saturating_sub(applied);
        if record.rolled_back {
            return Self {
                is_failure: true,
                rolled_back: true,
                requires_reboot: record.requires_reboot,
                can_undo: false,
                headline: "The run was partially rolled back".to_owned(),
                detail: format!(
                    "{} {applied} tweak(s) had been applied; the engine restored them in reverse order and the journal records the rollback. Nothing from this run is left applied.",
                    record.failure_message
                ),
            };
        }
        if !record.completed {
            return Self {
                is_failure: true,
                rolled_back: false,
                requires_reboot: record.requires_reboot,
                can_undo: false,
                headline: "The run stopped".to_owned(),
                detail: record.failure_message.clone(),
            };
        }
        if applied == 0 {
            return Self {
                is_failure: false,
                rolled_back: false,
                requires_reboot: false,
                can_undo: false,
                headline: "Nothing to apply".to_owned(),
                detail: record.failure_message.clone(),
            };
        }
        let mut detail = format!(
            "{skipped} selected tweak(s) were already applied or skipped. Restore point: {}. Backup: {}.",
            record.restore_point_status, record.backup_path
        );
        if record.requires_reboot {
            detail.push_str(" Restart Windows to finish.");
        }
        Self {
            is_failure: false,
            rolled_back: false,
            requires_reboot: record.requires_reboot,
            can_undo: true,
            headline: format!("Applied {applied} tweak(s)"),
            detail,
        }
    }
}

/// One journaled tweak's current drift state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebloatDriftItem {
    /// Tweak id.
    pub tweak_id: String,
    /// Display title.
    pub title: String,
    /// True when still applied.
    pub still_applied: bool,
}

/// Report-only drift summary; never reapplies anything.
#[must_use]
pub fn summarize_drift(items: &[DebloatDriftItem]) -> String {
    let drifted = items.iter().filter(|item| !item.still_applied).count();
    let applied = items.len() - drifted;
    let names = items
        .iter()
        .filter(|item| !item.still_applied)
        .map(|item| item.title.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    if drifted == 0 {
        format!("Drift check: all {applied} journaled tweak(s) are still applied.")
    } else {
        format!(
            "Drift check: {applied} still applied, {drifted} reverted or changed: {names}. Nothing was reapplied."
        )
    }
}
