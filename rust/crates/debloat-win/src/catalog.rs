// SPDX-License-Identifier: GPL-3.0-or-later
//! Embedded catalog loader and safety validation, matching `DebloatCatalogLoader` and
//! `DebloatCatalogValidator`.

use std::collections::HashSet;

use crate::model::{DebloatAction, DebloatCatalog, DebloatProbe};

const CATALOG_JSON: &str = include_str!("../../../../data/debloat/windows/catalog.json");

/// Allowed registry hives.
pub const ALLOWED_HIVES: [&str; 3] = ["HKCU", "HKLM", "HKU"];
/// Allowed registry path roots (lower-case for case-insensitive comparison).
pub const ALLOWED_PATH_ROOTS: [&str; 3] = ["software", "system", "control panel"];
/// Allowed risk labels.
pub const ALLOWED_RISKS: [&str; 3] = ["Low", "Medium", "High"];
/// Allowed applies-to labels.
pub const ALLOWED_APPLIES_TO: [&str; 3] = ["CurrentUser", "AllUsers", "DefaultUser"];
/// Allowed registry value type labels.
pub const ALLOWED_VALUE_TYPES: [&str; 6] = [
    "DWord",
    "QWord",
    "String",
    "ExpandString",
    "MultiString",
    "Binary",
];
/// Allowed app recommendations.
pub const ALLOWED_RECOMMENDATIONS: [&str; 3] = ["safe", "optional", "unsafe"];
/// Packages FPM must never offer for removal.
pub const PROTECTED_PACKAGES: [&str; 7] = [
    "Microsoft.WindowsStore",
    "Microsoft.SecHealthUI",
    "Microsoft.Windows.ShellExperienceHost",
    "Microsoft.Windows.StartMenuExperienceHost",
    "Microsoft.DesktopAppInstaller",
    "Microsoft.VCLibs.140.00",
    "Microsoft.UI.Xaml",
];

/// Parses and validates the embedded catalog.
///
/// # Errors
///
/// Returns a JSON error or the validation errors when the catalog is not safe to use.
pub fn load_embedded() -> Result<DebloatCatalog, String> {
    let catalog: DebloatCatalog =
        serde_json::from_str(CATALOG_JSON).map_err(|error| error.to_string())?;
    let errors = validate(&catalog);
    if errors.is_empty() {
        Ok(catalog)
    } else {
        Err(format!(
            "The embedded debloat catalog is invalid: {}",
            errors.join("; ")
        ))
    }
}

/// Returns true when `package_id` matches a protected package or a child package (`Id.*`).
#[must_use]
pub fn is_protected_package(package_id: &str) -> bool {
    PROTECTED_PACKAGES.iter().any(|protected| {
        package_id.eq_ignore_ascii_case(protected)
            || package_id
                .to_ascii_lowercase()
                .starts_with(&format!("{}.", protected.to_ascii_lowercase()))
    })
}

/// Structural and safety validation matching the C# oracle error order.
#[must_use]
pub fn validate(catalog: &DebloatCatalog) -> Vec<String> {
    let mut errors = Vec::new();
    if catalog.version.trim().is_empty() {
        errors.push("catalog.version is required".to_owned());
    }
    if catalog.tweaks.is_empty() {
        errors.push("catalog.tweaks is empty".to_owned());
    }

    let mut ids = HashSet::new();
    for tweak in &catalog.tweaks {
        if !ids.insert(tweak.id.as_str()) {
            errors.push(format!("duplicate tweak id '{}'", tweak.id));
        }
        validate_tweak(tweak, &mut errors);
    }

    let mut app_ids = HashSet::new();
    for app in &catalog.apps {
        if !app_ids.insert(app.id.as_str()) {
            errors.push(format!("duplicate app id '{}'", app.id));
        }
        if !ALLOWED_RECOMMENDATIONS.contains(&app.recommendation.as_str()) {
            errors.push(format!("app '{}' has an unknown recommendation", app.id));
        }
        for package_id in
            std::iter::once(app.id.as_str()).chain(app.package_ids.iter().map(String::as_str))
        {
            if is_protected_package(package_id) {
                errors.push(format!(
                    "protected package '{package_id}' must never be offered"
                ));
            }
        }
    }

    for preset in &catalog.app_presets {
        for app_id in preset
            .app_ids
            .iter()
            .filter(|id| !app_ids.contains(id.as_str()))
        {
            errors.push(format!(
                "preset '{}' references unknown app '{app_id}'",
                preset.name
            ));
        }
    }
    errors
}

fn validate_tweak(tweak: &crate::model::DebloatTweak, errors: &mut Vec<String>) {
    if tweak.id.trim().is_empty() || !tweak.id.starts_with("win11debloat.") {
        errors.push(format!(
            "tweak id '{}' must use the win11debloat. prefix",
            tweak.id
        ));
    }
    if !ALLOWED_RISKS.contains(&tweak.risk.as_str()) {
        errors.push(format!("tweak '{}' has risk '{}'", tweak.id, tweak.risk));
    }
    if !ALLOWED_APPLIES_TO.contains(&tweak.applies_to.as_str()) {
        errors.push(format!(
            "tweak '{}' has appliesTo '{}'",
            tweak.id, tweak.applies_to
        ));
    }
    if tweak.actions.is_empty() {
        errors.push(format!("tweak '{}' has no actions", tweak.id));
    }
    if tweak.detect.is_empty() {
        errors.push(format!("tweak '{}' has no detect probe", tweak.id));
    }
    if tweak.revert.is_empty() && tweak.revert_note.trim().is_empty() {
        errors.push(format!(
            "tweak '{}' needs a revert or a revert note",
            tweak.id
        ));
    }
    if tweak.reference_file.is_empty() {
        errors.push(format!("tweak '{}' has no referenceFile", tweak.id));
    }

    for (os, gate) in &tweak.os {
        if os != "win10" && os != "win11" {
            errors.push(format!("tweak '{}' has unknown os key '{os}'", tweak.id));
        }
        if let Some(min) = gate.min_build
            && !(10240..=40000).contains(&min)
        {
            errors.push(format!(
                "tweak '{}' has an implausible minBuild {min}",
                tweak.id
            ));
        }
        if let (Some(low), Some(high)) = (gate.min_build, gate.max_build)
            && low > high
        {
            errors.push(format!(
                "tweak '{}' minBuild {low} exceeds maxBuild {high}",
                tweak.id
            ));
        }
    }

    for action in tweak.actions.iter().chain(&tweak.revert) {
        validate_action(&tweak.id, action, errors);
    }
    for probe in &tweak.detect {
        validate_probe(&tweak.id, probe, errors);
    }
}

fn validate_action(tweak_id: &str, action: &DebloatAction, errors: &mut Vec<String>) {
    match action {
        DebloatAction::OptionalFeature { feature_name, .. } => {
            if feature_name.trim().is_empty() {
                errors.push(format!(
                    "tweak '{tweak_id}' has an optional feature without a name"
                ));
            }
            return;
        }
        DebloatAction::AppxRemove { package_id } => {
            if is_protected_package(package_id) {
                errors.push(format!(
                    "tweak '{tweak_id}' removes protected package '{package_id}'"
                ));
            }
            return;
        }
        _ => {}
    }

    if let (Some(hive), Some(path)) = (action.hive(), action.path()) {
        validate_registry_path(tweak_id, hive, path, errors);
    }
    if let DebloatAction::RegistrySet {
        value_type, value, ..
    } = action
    {
        if !ALLOWED_VALUE_TYPES.contains(&value_type.as_str()) {
            errors.push(format!("tweak '{tweak_id}' has value type '{value_type}'"));
        }
        if value.is_null() {
            errors.push(format!(
                "tweak '{tweak_id}' has a registry value without data"
            ));
        }
    }
}

fn validate_probe(tweak_id: &str, probe: &DebloatProbe, errors: &mut Vec<String>) {
    match probe {
        DebloatProbe::OptionalFeature { feature_name, .. } => {
            if feature_name.trim().is_empty() {
                errors.push(format!(
                    "tweak '{tweak_id}' has a feature probe without a name"
                ));
            }
            return;
        }
        DebloatProbe::AppxAbsent { package_id } => {
            if package_id.trim().is_empty() {
                errors.push(format!(
                    "tweak '{tweak_id}' has an appx probe without a package id"
                ));
            }
            return;
        }
        _ => {}
    }

    let (hive, path) = match probe {
        DebloatProbe::RegistryEquals { hive, path, .. }
        | DebloatProbe::RegistryAbsent { hive, path, .. }
        | DebloatProbe::RegistryKeyAbsent { hive, path } => (hive.as_str(), path.as_str()),
        DebloatProbe::OptionalFeature { .. } | DebloatProbe::AppxAbsent { .. } => return,
    };
    validate_registry_path(tweak_id, hive, path, errors);
}

fn validate_registry_path(tweak_id: &str, hive: &str, path: &str, errors: &mut Vec<String>) {
    if !ALLOWED_HIVES.contains(&hive) {
        errors.push(format!("tweak '{tweak_id}' uses hive '{hive}'"));
        return;
    }
    if hive == "HKU" && !path.to_ascii_lowercase().starts_with("default") {
        errors.push(format!(
            "tweak '{tweak_id}' touches HKU outside the Default profile"
        ));
        return;
    }
    let root = path.split('\\').next().unwrap_or("");
    if !ALLOWED_PATH_ROOTS
        .iter()
        .any(|allowed| root.eq_ignore_ascii_case(allowed))
    {
        errors.push(format!(
            "tweak '{tweak_id}' path root '{root}' is outside the allow-list"
        ));
    }
}
