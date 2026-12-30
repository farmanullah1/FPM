// SPDX-License-Identifier: GPL-3.0-or-later
//! Catalog-scoped helper debloat commands matching `DebloatCommands.cs` and `HelperHive.cs`.

use serde_json::Value;

use crate::helper_registry::{DebloatRegistry, FeatureBackend, RegistryBackend};
use crate::model::{
    DebloatAction, DebloatCatalog, DebloatHelperOutcome, DebloatProbe, DebloatTarget, DebloatTweak,
    RegistryValueState,
};
use crate::restore_guard::validate as validate_restore;
use crate::targets::{DebloatHiveApi, DebloatHiveScope};

/// Maximum restore states accepted by `RevertTweak`.
pub const MAX_RESTORE_ENTRIES: usize = 128;

/// Closed debloat helper command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HelperDebloatCommand {
    /// Detect and capture pre-state.
    Detect,
    /// Apply one tweak.
    Apply,
    /// Revert one tweak.
    Revert,
}

/// Request fields needed by the debloat helper commands.
#[derive(Clone, Debug, PartialEq)]
pub struct HelperDebloatRequest<'a> {
    /// Command to execute.
    pub command: HelperDebloatCommand,
    /// Catalog tweak id.
    pub tweak_id: &'a str,
    /// Pre-state for revert.
    pub restore: &'a [RegistryValueState],
}

/// Handles one debloat helper command with the C# flow: catalog lookup, target resolution,
/// hive scope, command execution, scope unload, then target display assignment.
///
/// # Errors-free contract
///
/// All failures are returned as a failed outcome. `target_resolver` returns the target or the
/// resolver failure message; `log` receives the same diagnostic text the C# helper logs.
#[allow(clippy::too_many_arguments)]
pub fn handle_debloat<B, F, H, R>(
    catalog: &DebloatCatalog,
    request: &HelperDebloatRequest<'_>,
    target_resolver: R,
    backend: &mut B,
    features: &mut F,
    hive_api: &mut H,
    log: &mut dyn FnMut(&str),
) -> DebloatHelperOutcome
where
    B: RegistryBackend,
    F: FeatureBackend,
    H: DebloatHiveApi,
    R: FnOnce() -> Result<DebloatTarget, String>,
{
    let Some(tweak) = catalog
        .tweaks
        .iter()
        .find(|candidate| candidate.id == request.tweak_id)
    else {
        return DebloatHelperOutcome::failed(format!("Unknown tweak '{}'.", request.tweak_id));
    };

    let target = match target_resolver() {
        Ok(target) => target,
        Err(message) => return DebloatHelperOutcome::failed(message),
    };

    let mut scope = match DebloatHiveScope::acquire(hive_api, &target) {
        Ok(scope) => scope,
        Err(error) => return fail_and_log(request, &error, log),
    };

    let mut registry = DebloatRegistry::new(&target, backend);
    let result = match request.command {
        HelperDebloatCommand::Detect => detect(tweak, &mut registry, features),
        HelperDebloatCommand::Apply => apply(tweak, &mut registry, features, log),
        HelperDebloatCommand::Revert => Ok(revert(request, tweak, &mut registry, features, log)),
    };

    let unload_error = scope.as_mut().and_then(DebloatHiveScope::dispose);
    let mut outcome = match result {
        Ok(outcome) => outcome,
        Err(error) => return fail_and_log(request, &error, log),
    };
    if let Some(error) = unload_error {
        return DebloatHelperOutcome::failed(format!(
            "The target hive could not be unloaded: {error}. The run's journal still records exactly what was changed."
        ));
    }
    outcome.target_user = target.display_name;
    outcome
}

fn fail_and_log(
    request: &HelperDebloatRequest<'_>,
    error: &str,
    log: &mut dyn FnMut(&str),
) -> DebloatHelperOutcome {
    log(&format!(
        "Debloat {:?} {} failed: {error}",
        request.command, request.tweak_id
    ));
    DebloatHelperOutcome::failed(error)
}

fn detect(
    tweak: &DebloatTweak,
    registry: &mut DebloatRegistry<'_>,
    features: &mut dyn FeatureBackend,
) -> Result<DebloatHelperOutcome, String> {
    let values = registry.capture(&tweak.actions)?;
    let mut detected = true;
    for probe in &tweak.detect {
        if !evaluate(probe, &values, features)? {
            detected = false;
            break;
        }
    }
    Ok(DebloatHelperOutcome {
        success: true,
        detected: Some(detected),
        message: if detected {
            "Already applied.".to_owned()
        } else {
            "Not applied.".to_owned()
        },
        values,
        ..DebloatHelperOutcome::default()
    })
}

fn apply(
    tweak: &DebloatTweak,
    registry: &mut DebloatRegistry<'_>,
    features: &mut dyn FeatureBackend,
    log: &mut dyn FnMut(&str),
) -> Result<DebloatHelperOutcome, String> {
    if tweak.actions.iter().any(|action| {
        matches!(
            action,
            DebloatAction::RegistryKeyDelete { .. } | DebloatAction::AppxRemove { .. }
        )
    }) {
        return Ok(DebloatHelperOutcome::failed(
            "This tweak's action type is not supported by the registry executor.",
        ));
    }
    let before = registry.capture(&tweak.actions)?;
    let result = run_actions(&tweak.actions, registry, features);
    match result {
        Ok(()) => Ok(DebloatHelperOutcome {
            success: true,
            message: format!("Applied '{}'.", tweak.title),
            values: before,
            ..DebloatHelperOutcome::default()
        }),
        Err(error) => {
            let rolled_back = registry.try_restore(&before, log);
            log(&format!(
                "Apply {} failed: {error}; rolledBack={rolled_back}",
                tweak.id
            ));
            Ok(DebloatHelperOutcome {
                success: false,
                rolled_back,
                message: format!("'{}' failed: {error}", tweak.title),
                ..DebloatHelperOutcome::default()
            })
        }
    }
}

fn revert(
    request: &HelperDebloatRequest<'_>,
    tweak: &DebloatTweak,
    registry: &mut DebloatRegistry<'_>,
    features: &mut dyn FeatureBackend,
    log: &mut dyn FnMut(&str),
) -> DebloatHelperOutcome {
    if request.restore.len() > MAX_RESTORE_ENTRIES {
        return DebloatHelperOutcome::failed("The restore state is larger than the allowed limit.");
    }
    if !request.restore.is_empty() {
        if let Some(refusal) = validate_restore(tweak, request.restore) {
            return DebloatHelperOutcome::failed(refusal);
        }
        return if registry.try_restore(request.restore, log) {
            DebloatHelperOutcome {
                success: true,
                message: format!("Restored '{}' to its previous state.", tweak.title),
                ..DebloatHelperOutcome::default()
            }
        } else {
            DebloatHelperOutcome::failed(format!("Could not fully restore '{}'.", tweak.title))
        };
    }
    match run_actions(&tweak.revert, registry, features) {
        Ok(()) => DebloatHelperOutcome {
            success: true,
            message: format!("Applied the reference undo for '{}'.", tweak.title),
            ..DebloatHelperOutcome::default()
        },
        Err(error) => DebloatHelperOutcome::failed(format!("Revert failed: {error}")),
    }
}

fn run_actions(
    actions: &[DebloatAction],
    registry: &mut DebloatRegistry<'_>,
    features: &mut dyn FeatureBackend,
) -> Result<(), String> {
    for action in actions {
        if let DebloatAction::OptionalFeature {
            feature_name,
            enable,
        } = action
        {
            features.set_enabled(feature_name, *enable)?;
        } else {
            registry.execute(action)?;
        }
    }
    Ok(())
}

fn evaluate(
    probe: &DebloatProbe,
    values: &[RegistryValueState],
    features: &mut dyn FeatureBackend,
) -> Result<bool, String> {
    match probe {
        DebloatProbe::RegistryEquals {
            hive,
            path,
            name,
            value_type,
            value,
        } => Ok(values.iter().any(|state| {
            state.hive == *hive
                && state.path == *path
                && state.name == *name
                && state.existed
                && state.value_type == *value_type
                && same_json(state.value.as_ref(), value)
        })),
        DebloatProbe::RegistryAbsent {
            hive, path, name, ..
        } => Ok(values.iter().any(|state| {
            state.hive == *hive && state.path == *path && state.name == *name && !state.existed
        })),
        DebloatProbe::OptionalFeature {
            feature_name,
            expect_enabled,
        } => Ok(features.is_enabled(feature_name)? == *expect_enabled),
        DebloatProbe::RegistryKeyAbsent { .. } | DebloatProbe::AppxAbsent { .. } => Ok(false),
    }
}

fn same_json(left: Option<&Value>, right: &Value) -> bool {
    let Some(left) = left else {
        return false;
    };
    match (serde_json::to_string(left), serde_json::to_string(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}
