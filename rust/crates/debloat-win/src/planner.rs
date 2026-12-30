// SPDX-License-Identifier: GPL-3.0-or-later
//! Tweak planner and conflict detector, matching `DebloatPlanner` and `DebloatConflictDetector`.

use std::collections::HashSet;

use serde_json::Value;

use crate::catalog::is_protected_package;
use crate::model::{
    DebloatAction, DebloatCatalog, DebloatPlan, DebloatPlanItem, DebloatPlanStatus, DebloatTweak,
};

/// One contradictory target shared by at least two tweaks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebloatConflict {
    /// Target text (`Hive\Path\Name` or `feature:<Name>`).
    pub target: String,
    /// Tweak ids in insertion order.
    pub tweak_ids: Vec<String>,
}

/// Plans tweak ids in category order with OS gates, unsupported actions and conflicts refused.
#[must_use]
pub fn plan(
    catalog: &DebloatCatalog,
    tweak_ids: &[String],
    os_build: i64,
    is_windows11: bool,
) -> DebloatPlan {
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    for requested_id in tweak_ids {
        if !seen.insert(requested_id.as_str()) {
            continue;
        }
        if let Some(tweak) = catalog
            .tweaks
            .iter()
            .find(|candidate| candidate.id == *requested_id)
        {
            items.push(evaluate(tweak, os_build, is_windows11));
        } else {
            items.push(DebloatPlanItem {
                tweak: DebloatTweak {
                    id: requested_id.clone(),
                    ..DebloatTweak::default()
                },
                status: DebloatPlanStatus::SkippedUnsupported,
                reason: "Unknown tweak id.".to_owned(),
            });
        }
    }

    items.sort_by(|left, right| {
        let left_category = category_index(catalog, &left.tweak.category);
        let right_category = category_index(catalog, &right.tweak.category);
        left_category
            .cmp(&right_category)
            .then_with(|| left.tweak.id.cmp(&right.tweak.id))
    });

    let mut plan = DebloatPlan { items };
    refuse_conflicts(&mut plan);
    plan
}

fn category_index(catalog: &DebloatCatalog, name: &str) -> usize {
    catalog
        .categories
        .iter()
        .position(|category| category.name.eq_ignore_ascii_case(name))
        .unwrap_or(usize::MAX)
}

fn evaluate(tweak: &DebloatTweak, os_build: i64, is_windows11: bool) -> DebloatPlanItem {
    if tweak.actions.iter().any(|action| {
        matches!(action, DebloatAction::AppxRemove { package_id } if is_protected_package(package_id))
    }) {
        return skip(
            tweak,
            DebloatPlanStatus::SkippedProtected,
            "The tweak targets a protected package.",
        );
    }
    if tweak
        .actions
        .iter()
        .any(|action| matches!(action, DebloatAction::RegistryKeyDelete { .. }))
    {
        return skip(
            tweak,
            DebloatPlanStatus::SkippedUnsupported,
            "Key deletion needs a typed key snapshot; not supported by this engine yet.",
        );
    }
    if tweak
        .actions
        .iter()
        .any(|action| matches!(action, DebloatAction::AppxRemove { .. }))
    {
        return skip(
            tweak,
            DebloatPlanStatus::SkippedUnsupported,
            "App package removal is handled by the Apps flow, not the registry executor.",
        );
    }
    if !tweak.os.is_empty() {
        let key = if is_windows11 { "win11" } else { "win10" };
        let Some(gate) = tweak.os.get(key) else {
            let only = if is_windows11 {
                "Windows 10"
            } else {
                "Windows 11"
            };
            return skip(
                tweak,
                DebloatPlanStatus::SkippedOs,
                format!("Only applies to {only}."),
            );
        };
        if let Some(min) = gate.min_build
            && os_build < min
        {
            return skip(
                tweak,
                DebloatPlanStatus::SkippedOs,
                format!("Needs build {min} or newer."),
            );
        }
        if let Some(max) = gate.max_build
            && os_build > max
        {
            return skip(
                tweak,
                DebloatPlanStatus::SkippedOs,
                format!("Only applies up to build {max}."),
            );
        }
    }
    DebloatPlanItem {
        tweak: tweak.clone(),
        status: DebloatPlanStatus::Ready,
        reason: String::new(),
    }
}

fn skip(
    tweak: &DebloatTweak,
    status: DebloatPlanStatus,
    reason: impl Into<String>,
) -> DebloatPlanItem {
    DebloatPlanItem {
        tweak: tweak.clone(),
        status,
        reason: reason.into(),
    }
}

struct TargetGroup {
    target: String,
    signatures: HashSet<String>,
    tweak_ids: Vec<String>,
}

/// Finds contradictory targets among the supplied tweaks.
#[must_use]
pub fn find_conflicts(tweaks: &[&DebloatTweak]) -> Vec<DebloatConflict> {
    let mut groups: Vec<TargetGroup> = Vec::new();
    for tweak in tweaks {
        for action in &tweak.actions {
            let (target, signature) = match action {
                DebloatAction::RegistrySet {
                    hive,
                    path,
                    name,
                    value_type,
                    value,
                } => (
                    format!("{hive}\\{path}\\{name}"),
                    format!("{value_type}:{}", raw_json(value)),
                ),
                DebloatAction::RegistryDelete { hive, path, name } => {
                    (format!("{hive}\\{path}\\{name}"), "absent".to_owned())
                }
                DebloatAction::OptionalFeature {
                    feature_name,
                    enable,
                } => (
                    format!("feature:{feature_name}"),
                    if *enable { "enabled" } else { "disabled" }.to_owned(),
                ),
                DebloatAction::RegistryKeyDelete { .. } | DebloatAction::AppxRemove { .. } => {
                    continue;
                }
            };
            add(&mut groups, target, signature, &tweak.id);
        }
    }

    let mut conflicts: Vec<DebloatConflict> = groups
        .into_iter()
        .filter(|group| group.tweak_ids.len() > 1 && group.signatures.len() > 1)
        .map(|group| DebloatConflict {
            target: group.target,
            tweak_ids: group.tweak_ids,
        })
        .collect();
    conflicts.sort_by(|left, right| {
        left.target
            .to_ascii_lowercase()
            .cmp(&right.target.to_ascii_lowercase())
    });
    conflicts
}

fn add(groups: &mut Vec<TargetGroup>, target: String, signature: String, tweak_id: &str) {
    let index = groups
        .iter()
        .position(|group| group.target.eq_ignore_ascii_case(&target));
    let group = if let Some(index) = index {
        &mut groups[index]
    } else {
        groups.push(TargetGroup {
            target,
            signatures: HashSet::new(),
            tweak_ids: Vec::new(),
        });
        groups.last_mut().expect("group was just inserted")
    };
    group.signatures.insert(signature);
    if !group.tweak_ids.iter().any(|id| id == tweak_id) {
        group.tweak_ids.push(tweak_id.to_owned());
    }
}

fn raw_json(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

fn refuse_conflicts(plan: &mut DebloatPlan) {
    let runnable: Vec<DebloatTweak> = plan.runnable().cloned().collect();
    let refs: Vec<&DebloatTweak> = runnable.iter().collect();
    let conflicts = find_conflicts(&refs);
    if conflicts.is_empty() {
        return;
    }

    for item in &mut plan.items {
        let mut parts = Vec::new();
        for conflict in &conflicts {
            if !conflict.tweak_ids.iter().any(|id| id == &item.tweak.id) {
                continue;
            }
            let others: Vec<&str> = conflict
                .tweak_ids
                .iter()
                .filter(|id| **id != item.tweak.id)
                .map(String::as_str)
                .collect();
            parts.push(format!("{} (with {})", conflict.target, others.join(", ")));
        }
        if !parts.is_empty() {
            item.status = DebloatPlanStatus::SkippedConflict;
            item.reason = format!(
                "Conflicts with another selected tweak: {}. Choose one alternative.",
                parts.join("; ")
            );
        }
    }
}
