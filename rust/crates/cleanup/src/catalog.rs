// SPDX-License-Identifier: GPL-3.0-or-later
//! Cleanup rule catalog (card V10-R2-02): the shared rule document, its validation and the
//! emitted [`Rule`] type.
//!
//! The C# oracle is `app/src/Services/Cleanup/CleanupRuleCatalog.cs`. This crate embeds the
//! same rule set from `data/cleanup/rules.json` so one data file drives the Rust engine, and
//! `contracts/golden/fpm-cleanup/rule-catalog.json` proves the discovered rules match C#.

use serde::{Deserialize, Serialize};

use crate::Error;
use crate::discovery::build_catalog;
use crate::environment::{CatalogRoots, FsProbe, ProcessFs};
use crate::validate::validate_document;

/// Embedded rule document shipped with the binary.
pub(crate) const RULES_JSON: &str = include_str!("../../../../data/cleanup/rules.json");

/// Schema version the loader understands.
pub(crate) const RULES_SCHEMA_VERSION: u32 = 1;

/// How risky a cleanup target is. Mirrors C# `CleanupTier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Tier {
    /// Safe rows are ticked after a scan.
    Safe,
    /// Caution rows need a conscious choice.
    Caution,
    /// Opt-in rows are never ticked automatically.
    OptIn,
}

/// How well the application behind a rule was identified. Mirrors C# `DetectionConfidence`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Confidence {
    /// A marker or profile proved the folder belongs to the application.
    Verified,
    /// A known application folder exists without a profile marker.
    Probable,
    /// Not enough evidence.
    Unverified,
}

/// What the cleaner is allowed to do for one rule. Mirrors C# `CleanupActionKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    /// Remove the contents of the listed roots.
    DeleteContents,
    /// Empty the Recycle Bin through the shell API.
    EmptyRecycleBin,
}

/// How a rule row discovers its roots. Mirrors the C# catalog branches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Discovery {
    Static,
    RecycleBin,
    ChromiumProfiles,
    FirefoxProfiles,
    ExistingRoots,
    AiAppCaches,
}

/// One resolved cleanup rule, identical in shape to C# `CleanupRule` for golden comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    /// Stable rule id, e.g. `windows.user-temp`.
    pub id: String,
    /// UI category, e.g. `Windows cleanup`.
    pub category: String,
    /// Application name shown in the review.
    pub application: String,
    /// Row title.
    pub name: String,
    /// What the rule touches.
    pub description: String,
    /// What is deliberately left alone.
    pub safety_note: String,
    /// What happens after cleaning.
    pub rebuild_impact: String,
    /// Risk tier.
    pub tier: Tier,
    /// Detection confidence.
    pub confidence: Confidence,
    /// Evidence text (path, counts or marker reason).
    pub evidence: String,
    /// Action kind.
    pub action: Action,
    /// Folder roots the rule may touch.
    pub roots: Vec<String>,
    /// Extension filter; empty means all files.
    pub extensions: Vec<String>,
    /// Minimum file age in minutes.
    pub minimum_age_minutes: u32,
    /// True when removing files needs administrator rights.
    pub requires_elevation: bool,
    /// True when the application should be closed first.
    pub requires_app_closed: bool,
    /// Process name checked before ticking the row.
    pub process_name: Option<String>,
}

/// One rule template in `data/cleanup/rules.json` before discovery expands it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RuleTemplate {
    pub(crate) id: String,
    pub(crate) discovery: Discovery,
    pub(crate) category: String,
    pub(crate) application: String,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) safety_note: String,
    pub(crate) rebuild_impact: String,
    pub(crate) tier: Tier,
    pub(crate) action: Action,
    pub(crate) roots: Vec<String>,
    pub(crate) extensions: Vec<String>,
    pub(crate) minimum_age_minutes: u32,
    pub(crate) requires_elevation: bool,
    pub(crate) requires_app_closed: bool,
    #[serde(default)]
    pub(crate) confidence: Option<Confidence>,
    #[serde(default)]
    pub(crate) process_name: Option<String>,
    #[serde(default)]
    pub(crate) evidence: String,
    #[serde(default)]
    pub(crate) marker: Option<String>,
}

/// Parsed `data/cleanup/rules.json` document.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RulesDocument {
    pub(crate) schema_version: u32,
    pub(crate) ai_junk_folders: Vec<String>,
    pub(crate) chromium_cache_folders: Vec<String>,
    pub(crate) chromium_profile_folders: Vec<String>,
    pub(crate) chromium_profile_prefixes: Vec<String>,
    pub(crate) firefox_profile_cache_folder: String,
    pub(crate) ai_profile_markers: Vec<String>,
    pub(crate) omnirush_roots: Vec<String>,
    pub(crate) omnirush_note: String,
    pub(crate) debug_note: String,
    pub(crate) rules: Vec<RuleTemplate>,
}

/// Resolved rules and discovery notes for one environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleCatalog {
    rules: Vec<Rule>,
    notes: Vec<String>,
}

impl RuleCatalog {
    /// Builds the catalog for the current process environment and real disk.
    ///
    /// The `Debugger.IsAttached` debug note of the C# oracle is never emitted here; see
    /// `docs/dev/PORT_DIFFERENCES.md`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::EnvironmentMissing`], [`Error::InvalidEnvironment`],
    /// [`Error::InvalidRulesJson`] or [`Error::InvalidRulesData`] when the environment or the
    /// embedded rule document cannot be used.
    pub fn from_environment() -> Result<Self, Error> {
        let roots = CatalogRoots::from_environment()?;
        Self::build(&roots, &ProcessFs, false)
    }

    /// Builds the catalog from explicit roots, a probe and the debug-note flag.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRulesJson`] or [`Error::InvalidRulesData`] when the embedded
    /// rule document is invalid.
    pub fn build<P: FsProbe + ?Sized>(
        roots: &CatalogRoots,
        probe: &P,
        debug_attached: bool,
    ) -> Result<Self, Error> {
        let document: RulesDocument = serde_json::from_str(RULES_JSON)
            .map_err(|source| Error::InvalidRulesJson { source })?;
        if let Err(reason) = validate_document(&document) {
            return Err(Error::InvalidRulesData { reason });
        }
        let (rules, notes) = build_catalog(&document, roots, probe, debug_attached);
        Ok(Self { rules, notes })
    }

    /// Builds a catalog from already-resolved rules and notes (used by vector replay and
    /// callers that filter or override the embedded catalog).
    #[must_use]
    pub fn from_rules(rules: Vec<Rule>, notes: Vec<String>) -> Self {
        Self { rules, notes }
    }

    /// Rules in catalog order.
    #[must_use]
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// Discovery notes (for example the Omnirush note).
    #[must_use]
    pub fn notes(&self) -> &[String] {
        &self.notes
    }
}
