// SPDX-License-Identifier: GPL-3.0-or-later
//! Typed catalog, plan, target and journal data matching the C# oracle JSON shapes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The embedded debloat catalog.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebloatCatalog {
    /// Catalog format version.
    pub version: String,
    /// Upstream data source text.
    pub source: String,
    /// Generator script path.
    pub generated_by: String,
    /// Ordered category list.
    pub categories: Vec<DebloatCategory>,
    /// Tweak definitions.
    pub tweaks: Vec<DebloatTweak>,
    /// App removal entries (not executed by this engine).
    pub apps: Vec<DebloatApp>,
    /// Named app presets.
    pub app_presets: Vec<DebloatAppPreset>,
    /// Upstream features deliberately excluded.
    pub excluded_features: Vec<ExcludedFeature>,
}

/// One catalog category.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebloatCategory {
    /// Category id.
    pub id: String,
    /// Display name.
    pub name: String,
}

/// One catalog tweak.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebloatTweak {
    /// Tweak id.
    pub id: String,
    /// Category name.
    pub category: String,
    /// Display title.
    pub title: String,
    /// Display description.
    pub description: String,
    /// Risk label (`Low`, `Medium`, `High`).
    pub risk: String,
    /// OS gates keyed by `win10`/`win11`.
    pub os: BTreeMap<String, DebloatOsGate>,
    /// True when the tweak needs a reboot.
    pub requires_reboot: bool,
    /// True when Explorer must restart.
    pub requires_explorer_restart: bool,
    /// Target scope label.
    pub applies_to: String,
    /// Typed actions to apply.
    pub actions: Vec<DebloatAction>,
    /// Reference undo actions.
    pub revert: Vec<DebloatAction>,
    /// Optional revert note when no revert actions exist.
    pub revert_note: String,
    /// Detection probes.
    pub detect: Vec<DebloatProbe>,
    /// Search tags.
    pub tags: Vec<String>,
    /// Upstream reference file.
    pub reference_file: String,
}

/// OS build gate for one Windows version.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebloatOsGate {
    /// Minimum build.
    pub min_build: Option<i64>,
    /// Maximum build.
    pub max_build: Option<i64>,
}

/// One app entry in the catalog.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebloatApp {
    /// App id.
    pub id: String,
    /// Package ids removed with the app.
    pub package_ids: Vec<String>,
    /// Recommendation label.
    pub recommendation: String,
    /// Selected by default.
    pub selected_by_default: bool,
    /// Removal method.
    pub removal_method: String,
    /// Display title.
    pub title: String,
    /// Upstream reference file.
    pub reference_file: String,
}

/// Named app preset.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebloatAppPreset {
    /// Preset name.
    pub name: String,
    /// App ids.
    pub app_ids: Vec<String>,
}

/// Upstream feature excluded from the catalog.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ExcludedFeature {
    /// Feature id.
    pub feature_id: String,
    /// Exclusion reason.
    pub reason: String,
}

/// Typed debloat action.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DebloatAction {
    /// Write a registry value.
    RegistrySet {
        /// Logical hive.
        hive: String,
        /// Key path.
        path: String,
        /// Value name.
        name: String,
        /// Value type label.
        #[serde(rename = "valueType")]
        value_type: String,
        /// JSON value data.
        value: Value,
    },
    /// Delete a registry value.
    RegistryDelete {
        /// Logical hive.
        hive: String,
        /// Key path.
        path: String,
        /// Value name.
        name: String,
    },
    /// Delete a registry key.
    RegistryKeyDelete {
        /// Logical hive.
        hive: String,
        /// Key path.
        path: String,
    },
    /// Enable or disable an optional Windows feature.
    OptionalFeature {
        /// Feature name.
        #[serde(rename = "name")]
        feature_name: String,
        /// True to enable.
        enable: bool,
    },
    /// Remove an app package.
    AppxRemove {
        /// Package id.
        #[serde(rename = "packageId")]
        package_id: String,
    },
}

impl DebloatAction {
    /// Registry hive for value or key actions.
    #[must_use]
    pub fn hive(&self) -> Option<&str> {
        match self {
            Self::RegistrySet { hive, .. }
            | Self::RegistryDelete { hive, .. }
            | Self::RegistryKeyDelete { hive, .. } => Some(hive),
            Self::OptionalFeature { .. } | Self::AppxRemove { .. } => None,
        }
    }

    /// Registry key path for value or key actions.
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        match self {
            Self::RegistrySet { path, .. }
            | Self::RegistryDelete { path, .. }
            | Self::RegistryKeyDelete { path, .. } => Some(path),
            Self::OptionalFeature { .. } | Self::AppxRemove { .. } => None,
        }
    }

    /// Registry value name for set/delete actions.
    #[must_use]
    pub fn value_name(&self) -> Option<&str> {
        match self {
            Self::RegistrySet { name, .. } | Self::RegistryDelete { name, .. } => Some(name),
            _ => None,
        }
    }
}

/// Typed detection probe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DebloatProbe {
    /// Value exists with exact type and data.
    RegistryEquals {
        /// Logical hive.
        hive: String,
        /// Key path.
        path: String,
        /// Value name.
        name: String,
        /// Value type label.
        #[serde(rename = "valueType")]
        value_type: String,
        /// Expected JSON value.
        value: Value,
    },
    /// Value is absent (key or value missing).
    RegistryAbsent {
        /// Logical hive.
        hive: String,
        /// Key path.
        path: String,
        /// Value name.
        name: String,
    },
    /// Key is absent.
    RegistryKeyAbsent {
        /// Logical hive.
        hive: String,
        /// Key path.
        path: String,
    },
    /// Optional feature state matches.
    OptionalFeature {
        /// Feature name.
        #[serde(rename = "name")]
        feature_name: String,
        /// Expected enabled state.
        #[serde(rename = "expectEnabled")]
        expect_enabled: bool,
    },
    /// App package is absent.
    AppxAbsent {
        /// Package id.
        #[serde(rename = "packageId")]
        package_id: String,
    },
}

/// Exact state of one registry value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RegistryValueState {
    /// Logical hive name.
    pub hive: String,
    /// Registry key path.
    pub path: String,
    /// Value name.
    pub name: String,
    /// True when the value existed before the change.
    pub existed: bool,
    /// Value type label.
    pub value_type: String,
    /// JSON value data.
    pub value: Option<Value>,
}

pub use crate::state::{
    DebloatHelperOutcome, DebloatJournalEntry, DebloatPlan, DebloatPlanItem, DebloatPlanStatus,
    DebloatRunRecord, DebloatTarget, DebloatTargetKind, DebloatTargetResolution,
    DebloatUserProfile,
};
