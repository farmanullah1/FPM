// SPDX-License-Identifier: GPL-3.0-or-later
//! Loader and validator for `data/features/registry.json` (mirrors `tools/registry-check.py`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

/// The embedded registry shipped with the binary.
pub const REGISTRY_JSON: &str = include_str!("../../../../data/features/registry.json");

/// Registry schema version this crate understands.
pub const REGISTRY_SCHEMA: i32 = 1;

/// Network feature allowed to be on by default (same list as `tools/registry-check.py`).
pub const ALLOW_ON_NET: &[&str] = &["tools.downloads"];

/// Feature group shown in the chooser and Settings → Features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FeatureGroup {
    /// Cleaning features.
    Clean,
    /// Speed and system features.
    Speed,
    /// Protection features.
    Protect,
    /// Tools.
    Tools,
    /// Downloads media features.
    Media,
    /// Advanced features.
    Advanced,
    /// App-level features.
    App,
}

impl FeatureGroup {
    /// Groups in chooser display order.
    pub const ORDER: [Self; 7] = [
        Self::Clean,
        Self::Speed,
        Self::Protect,
        Self::Tools,
        Self::Media,
        Self::Advanced,
        Self::App,
    ];

    /// Plain display name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Clean => "Clean",
            Self::Speed => "Speed",
            Self::Protect => "Protect",
            Self::Tools => "Tools",
            Self::Media => "Media",
            Self::Advanced => "Advanced",
            Self::App => "App",
        }
    }
}

/// Feature risk level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel {
    /// No risk.
    None,
    /// Low risk.
    Low,
    /// Medium risk.
    Medium,
    /// High risk.
    High,
}

/// One registry feature.
#[allow(clippy::struct_excessive_bools)] // Mirrors the registry JSON fields one to one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feature {
    /// Stable feature id, for example `clean.deep`.
    pub id: String,
    /// Short title.
    pub title: String,
    /// One-line plain description.
    pub plain_description: String,
    /// Group.
    pub group: FeatureGroup,
    /// On by default in the Recommended preset.
    pub default_on: bool,
    /// Core feature that cannot be disabled.
    pub core: bool,
    /// Risk level.
    pub risk: RiskLevel,
    /// Needs administrator rights.
    pub needs_admin: bool,
    /// Uses the network.
    pub needs_network: bool,
    /// Feature ids that must be enabled with this feature.
    pub requires: Vec<String>,
    /// C# `AppSettings` field that held this feature's choice before the registry existed.
    #[serde(default)]
    pub legacy_setting: Option<String>,
    /// Page keys this feature owns (C# `PageKeys` values).
    #[serde(default)]
    pub pages: Vec<String>,
    /// False when the Rust build does not offer this feature yet; chooser, search and Settings hide it.
    #[serde(default = "default_available")]
    pub available: bool,
}

fn default_available() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistryFile {
    schema: i32,
    features: Vec<Feature>,
}

/// Registry load or validation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeatureError {
    /// JSON parse error or schema version mismatch.
    Parse(String),
    /// A registry rule failed.
    Invalid(Vec<String>),
    /// A choice refers to an unknown feature or tries to turn off a core feature.
    Choice(String),
}

impl fmt::Display for FeatureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(message) => write!(formatter, "feature registry is invalid: {message}"),
            Self::Invalid(list) => write!(
                formatter,
                "feature registry rule failed: {}",
                list.join("; ")
            ),
            Self::Choice(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for FeatureError {}

/// Loaded and validated feature registry.
#[derive(Debug, Clone)]
pub struct Registry {
    features: Vec<Feature>,
    index: BTreeMap<String, usize>,
}

impl Registry {
    /// Loads and validates the embedded `data/features/registry.json`.
    ///
    /// # Errors
    ///
    /// Returns a parse or rule error when the shipped file is not valid.
    pub fn embedded() -> Result<Self, FeatureError> {
        Self::parse(REGISTRY_JSON)
    }

    /// Parses and validates registry JSON.
    ///
    /// # Errors
    ///
    /// Returns [`FeatureError::Parse`] for bad JSON/schema and [`FeatureError::Invalid`] for rule
    /// violations.
    pub fn parse(json: &str) -> Result<Self, FeatureError> {
        let file: RegistryFile =
            serde_json::from_str(json).map_err(|error| FeatureError::Parse(error.to_string()))?;
        if file.schema != REGISTRY_SCHEMA {
            return Err(FeatureError::Parse(format!(
                "unsupported schema {} (expected {REGISTRY_SCHEMA})",
                file.schema
            )));
        }
        let registry = Self {
            features: file.features,
            index: BTreeMap::new(),
        };
        let mut registry = registry;
        for (position, feature) in registry.features.iter().enumerate() {
            if registry
                .index
                .insert(feature.id.clone(), position)
                .is_some()
            {
                return Err(FeatureError::Invalid(vec![format!(
                    "duplicate id {}",
                    feature.id
                )]));
            }
        }
        registry.validate()?;
        Ok(registry)
    }

    /// Every feature in file order.
    #[must_use]
    pub fn features(&self) -> &[Feature] {
        &self.features
    }

    /// Looks a feature up by id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Feature> {
        self.index.get(id).map(|position| &self.features[*position])
    }

    /// Number of core features.
    #[must_use]
    pub fn core_count(&self) -> usize {
        self.features.iter().filter(|feature| feature.core).count()
    }

    /// Features that directly require `id`.
    #[must_use]
    pub fn direct_dependents(&self, id: &str) -> Vec<&Feature> {
        self.features
            .iter()
            .filter(|feature| feature.requires.iter().any(|required| required == id))
            .collect()
    }

    /// Features that claim `page` as a page key.
    #[must_use]
    pub fn features_for_page(&self, page: &str) -> Vec<&Feature> {
        self.features
            .iter()
            .filter(|feature| feature.pages.iter().any(|claimed| claimed == page))
            .collect()
    }

    fn validate(&self) -> Result<(), FeatureError> {
        let mut errors = Vec::new();
        for feature in &self.features {
            for required in &feature.requires {
                if !self.index.contains_key(required) {
                    errors.push(format!("{} requires unknown {required}", feature.id));
                } else if feature.default_on && !self.features[self.index[required]].default_on {
                    errors.push(format!(
                        "{} is on by default but requires {required} which is off",
                        feature.id
                    ));
                }
            }
            if feature.core {
                if !feature.default_on {
                    errors.push(format!("core feature {} must be on", feature.id));
                }
                if !feature.requires.is_empty() {
                    errors.push(format!(
                        "core feature {} must not require others",
                        feature.id
                    ));
                }
            }
            if feature.group == FeatureGroup::Advanced
                && feature.id.starts_with("advanced.debloat")
                && feature.default_on
            {
                errors.push(format!("{} debloat must be off by default", feature.id));
            }
            if feature.needs_network
                && feature.default_on
                && !ALLOW_ON_NET.contains(&feature.id.as_str())
            {
                errors.push(format!(
                    "{} uses the network and is on by default",
                    feature.id
                ));
            }
        }
        let mut state: BTreeMap<&str, u8> = BTreeMap::new();
        for feature in &self.features {
            let mut stack = Vec::new();
            self.visit_cycle(&feature.id, &mut state, &mut stack, &mut errors);
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(FeatureError::Invalid(errors))
        }
    }

    fn visit_cycle<'a>(
        &'a self,
        id: &'a str,
        state: &mut BTreeMap<&'a str, u8>,
        stack: &mut Vec<&'a str>,
        errors: &mut Vec<String>,
    ) {
        match state.get(id) {
            Some(2) => return,
            Some(1) => {
                let mut chain: Vec<&str> = stack.clone();
                chain.push(id);
                errors.push(format!("dependency cycle: {}", chain.join(" -> ")));
                return;
            }
            _ => {}
        }
        state.insert(id, 1);
        if let Some(feature) = self.get(id) {
            for required in &feature.requires {
                if let Some(required_feature) = self.get(required) {
                    stack.push(id);
                    self.visit_cycle(&required_feature.id, state, stack, errors);
                    stack.pop();
                }
            }
        }
        state.insert(id, 2);
    }

    /// All ids claimed as page keys by features for `id`, including missing ones.
    #[must_use]
    pub fn claimed_pages(&self, id: &str) -> BTreeSet<&str> {
        self.get(id).map_or_else(BTreeSet::new, |feature| {
            feature.pages.iter().map(String::as_str).collect()
        })
    }
}
