// SPDX-License-Identifier: GPL-3.0-or-later
//! Page view text and row labels matching `DebloatViewModel` and `DebloatPageModels` (card
//! V10-R4-06). These helpers are pure: they format catalog data and journal records only.

use crate::model::{
    DebloatCatalog, DebloatPlan, DebloatRunRecord, DebloatTweak, DebloatUserProfile,
};
use crate::page::describe_actions;
use crate::state::{DebloatPlanItem, DebloatTarget};
use std::collections::BTreeSet;

/// Default warning shown for the signed-in target.
pub const DEFAULT_TARGET_WARNING: &str = "Changes apply to your signed-in account.";
/// Default drift result text before a check runs.
pub const DEFAULT_DRIFT_TEXT: &str =
    "Run a drift check to re-detect the last journaled run. It never reapplies anything.";
/// Default preset-file status text.
pub const DEFAULT_PRESET_FILE_TEXT: &str = "Preset files contain tweak and app ids only.";
/// Default history summary when no journal exists.
pub const NO_HISTORY_TEXT: &str = "No debloat runs recorded yet.";
/// Off-page note shown when both debloat features are disabled.
pub const FEATURE_OFF_DETAIL: &str = "Turn Windows or Android debloat on in Settings → Features. Existing debloat journals and history stay readable in Restore → Undo.";
/// Sysprep target warning shown in the target picker.
pub const SYSPREP_TARGET_WARNING: &str = "SYSPREP TARGET: changes the profile copied to every new account. Use only while preparing an image.";
/// Warning for a signed-in other profile.
pub const LIVE_OTHER_PROFILE_WARNING: &str = "This account is signed in; FPM uses its live hive.";

/// One target option shown in the user picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetOption {
    /// Typed token passed to the helper.
    pub token: String,
    /// Display label.
    pub display_name: String,
    /// Warning text under the picker.
    pub warning: String,
}

/// Builds the target picker rows in C# order: current, default, other profiles.
#[must_use]
pub fn target_options(profiles: &[DebloatUserProfile]) -> Vec<TargetOption> {
    let mut options = vec![
        TargetOption {
            token: "current".to_owned(),
            display_name: "This account".to_owned(),
            warning: DEFAULT_TARGET_WARNING.to_owned(),
        },
        TargetOption {
            token: "default".to_owned(),
            display_name: "Default user (sysprep)".to_owned(),
            warning: SYSPREP_TARGET_WARNING.to_owned(),
        },
    ];
    for profile in profiles.iter().filter(|profile| !profile.is_current_user) {
        options.push(TargetOption {
            token: format!("sid:{}", profile.sid),
            display_name: if profile.is_loaded {
                format!("{} (signed in, live hive)", profile.name)
            } else {
                profile.name.clone()
            },
            warning: if profile.is_loaded {
                LIVE_OTHER_PROFILE_WARNING.to_owned()
            } else {
                format!(
                    "Offline profile: the helper loads and always unloads {}'s NTUSER.DAT.",
                    profile.name
                )
            },
        });
    }
    options
}

/// Formats a target token for history rows.
#[must_use]
pub fn target_label(token: &str) -> String {
    let value = token.trim();
    if value.is_empty() || value == "current" {
        "this account".to_owned()
    } else if value == "default" {
        "Default user (sysprep)".to_owned()
    } else if value.len() >= 4 && value[..4].eq_ignore_ascii_case("sid:") {
        value[4..].to_owned()
    } else {
        value.to_owned()
    }
}

/// Icon key for a catalog category, matching `DebloatTweakRow.IconKey`.
#[must_use]
pub fn icon_key(category: &str) -> &'static str {
    match category {
        "Privacy & Suggested Content" => "Privacy",
        "AI" => "Ai",
        "Start Menu & Search" => "StartMenu",
        "Taskbar" => "TaskbarTweaks",
        "File Explorer" => "FileExplorer",
        "Multi-tasking" => "Multitasking",
        "Optional Windows Features" => "OptionalFeatures",
        _ => "WindowsDebloat",
    }
}

/// Risk label with the word `risk`.
#[must_use]
pub fn risk_text(risk: &str) -> String {
    format!("{risk} risk")
}

/// Risk impact explanation, matching `DebloatTweakRow.ImpactText`.
#[must_use]
pub fn impact_text(risk: &str) -> &'static str {
    match risk {
        "High" => "High risk · changes system behaviour; review before applying",
        "Medium" => "Medium risk · may change how Windows behaves",
        _ => "Low risk · reversible from the journal",
    }
}

/// State text for a tweak row; unsupported tweaks say why.
#[must_use]
pub fn state_text(selectable: bool, risk: &str, reason: &str) -> String {
    if selectable {
        impact_text(risk).to_owned()
    } else {
        format!("Not supported yet · {reason}")
    }
}

/// Accessible name for a tweak row.
#[must_use]
pub fn automation_name(title: &str, risk: &str) -> String {
    format!("{title}, {}", risk_text(risk))
}

/// One computed plan row shown in review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanRow {
    /// Tweak title.
    pub title: String,
    /// Ready or skipped reason.
    pub status_text: String,
    /// Risk label when ready.
    pub risk_text: String,
    /// True when runnable.
    pub is_ready: bool,
}

/// Builds plan rows matching `DebloatPlanRow`.
#[must_use]
pub fn plan_rows(plan: &DebloatPlan) -> Vec<PlanRow> {
    plan.items.iter().map(plan_row).collect()
}

fn plan_row(item: &DebloatPlanItem) -> PlanRow {
    PlanRow {
        title: item.tweak.title.clone(),
        status_text: if item.is_runnable() {
            "Ready".to_owned()
        } else {
            format!("Skipped · {}", item.reason)
        },
        risk_text: if item.is_runnable() {
            format!("{} risk", item.tweak.risk)
        } else {
            String::new()
        },
        is_ready: item.is_runnable(),
    }
}

/// Summary line for the Apps tab.
#[must_use]
pub fn apps_summary(catalog: &DebloatCatalog) -> String {
    format!(
        "{} catalog app(s) · live installed detection is not wired yet",
        catalog.apps.len()
    )
}

/// Removal label for an app row, preserving non-Appx method text.
#[must_use]
pub fn removal_label(method: &str) -> String {
    if method == "Appx" {
        "Package removal waits for a journaled Apps flow".to_owned()
    } else {
        method.to_owned()
    }
}

/// Review lines: title with risk, then the typed action description.
#[must_use]
pub fn review_lines(tweaks: &[&DebloatTweak]) -> Vec<String> {
    let mut lines = Vec::new();
    for tweak in tweaks {
        lines.push(format!("{} · {}", tweak.title, risk_text(&tweak.risk)));
        lines.push(describe_actions(tweak));
    }
    lines
}

/// History state word for a record.
#[must_use]
pub fn history_status(record: &DebloatRunRecord) -> &'static str {
    if record.rolled_back {
        "partially rolled back"
    } else if record.undone {
        "undone"
    } else {
        "journaled"
    }
}

/// One journal history row. The Rust port prints the stored UTC timestamp; the C# oracle
/// formats the same instant in local time (`g`).
#[must_use]
pub fn history_row(record: &DebloatRunRecord) -> String {
    format!(
        "{} · {} applied · {} · {}",
        record.started_at_utc,
        record.entries.len(),
        history_status(record),
        record.run_id
    )
}

/// Latest-run summary line.
#[must_use]
pub fn latest_history_text(latest: Option<&DebloatRunRecord>) -> String {
    match latest {
        None => NO_HISTORY_TEXT.to_owned(),
        Some(record) => format!(
            "Latest run {} · target {} · restore point {}",
            record.run_id,
            target_label(&record.target_user),
            record.restore_point_status
        ),
    }
}

/// True when the latest run can be undone from the history card.
#[must_use]
pub fn history_can_undo(latest: Option<&DebloatRunRecord>) -> bool {
    latest.is_some_and(|record| {
        record.completed && !record.undone && !record.rolled_back && !record.entries.is_empty()
    })
}

/// Selected tweak ids in catalog order that are currently selected and selectable.
#[must_use]
pub fn selected_ids(
    catalog: &DebloatCatalog,
    selected: &BTreeSet<String>,
    selectable: &BTreeSet<String>,
) -> Vec<String> {
    catalog
        .tweaks
        .iter()
        .filter(|tweak| selected.contains(&tweak.id) && selectable.contains(&tweak.id))
        .map(|tweak| tweak.id.clone())
        .collect()
}

/// Finds a target option by token.
#[must_use]
pub fn find_target<'a>(options: &'a [TargetOption], token: &str) -> Option<&'a TargetOption> {
    options
        .iter()
        .find(|option| option.token.eq_ignore_ascii_case(token))
}

/// Returns the warning for a resolved target, or the default current warning.
#[must_use]
pub fn warning_for(target: &DebloatTarget) -> String {
    if target.warning.trim().is_empty() {
        DEFAULT_TARGET_WARNING.to_owned()
    } else {
        target.warning.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(name: &str, sid: &str, loaded: bool, current: bool) -> DebloatUserProfile {
        DebloatUserProfile {
            name: name.to_owned(),
            sid: sid.to_owned(),
            profile_path: format!(r"C:\Users\{name}"),
            is_loaded: loaded,
            is_current_user: current,
        }
    }

    #[test]
    fn target_options_follow_oracle_order_and_warnings() {
        let profiles = vec![
            profile("Alice", "S-1-5-21-1", false, true),
            profile("Bob", "S-1-5-21-2", true, false),
            profile("Carol", "S-1-5-21-3", false, false),
        ];
        let options = target_options(&profiles);
        assert_eq!(options.len(), 4);
        assert_eq!(options[0].token, "current");
        assert_eq!(options[1].display_name, "Default user (sysprep)");
        assert_eq!(options[2].token, "sid:S-1-5-21-2");
        assert_eq!(options[2].display_name, "Bob (signed in, live hive)");
        assert_eq!(
            options[3].warning,
            "Offline profile: the helper loads and always unloads Carol's NTUSER.DAT."
        );
        assert_eq!(target_label("sid:S-1-5-21-3"), "S-1-5-21-3");
        assert_eq!(target_label("default"), "Default user (sysprep)");
    }

    #[test]
    fn row_text_matches_oracle_labels() {
        assert_eq!(risk_text("Low"), "Low risk");
        assert_eq!(
            automation_name("Taskbar search", "Medium"),
            "Taskbar search, Medium risk"
        );
        assert_eq!(
            state_text(false, "Low", "unsupported action"),
            "Not supported yet · unsupported action"
        );
        assert_eq!(icon_key("Taskbar"), "TaskbarTweaks");
        assert_eq!(
            removal_label("Appx"),
            "Package removal waits for a journaled Apps flow"
        );
    }
}
