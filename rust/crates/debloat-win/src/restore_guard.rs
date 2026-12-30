// SPDX-License-Identifier: GPL-3.0-or-later
//! Restore pre-state validation matching `DebloatRestoreGuard`.

use std::collections::HashSet;

use crate::catalog::ALLOWED_HIVES;
use crate::model::{DebloatAction, DebloatTweak, RegistryValueState};

/// Validates restore states against the tweak's own targets and the hive allow-list.
/// Returns `None` when accepted, or the refusal message.
#[must_use]
pub fn validate(tweak: &DebloatTweak, restore: &[RegistryValueState]) -> Option<String> {
    let mut allowed = HashSet::new();
    for action in &tweak.actions {
        if let Some(key) = action_target(action) {
            allowed.insert(key.to_lowercase());
        }
    }

    for state in restore {
        let key = format!("{}\\{}\\{}", state.hive, state.path, state.name).to_lowercase();
        if !allowed.contains(&key) {
            return Some(format!(
                "Restore value '{}' is not a target of '{}'.",
                state.name, tweak.id
            ));
        }
        if !ALLOWED_HIVES.contains(&state.hive.as_str())
            || (state.hive == "HKU" && !state.path.to_ascii_lowercase().starts_with("default"))
        {
            return Some("Restore state uses a hive outside the allow-list.".to_owned());
        }
    }
    None
}

fn action_target(action: &DebloatAction) -> Option<String> {
    match action {
        DebloatAction::RegistrySet {
            hive, path, name, ..
        }
        | DebloatAction::RegistryDelete {
            hive, path, name, ..
        } => Some(format!("{hive}\\{path}\\{name}")),
        _ => None,
    }
}
