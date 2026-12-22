// SPDX-License-Identifier: GPL-3.0-or-later
//! FPM rule engine, fact catalog, rule files, overrides and starter rules (port of
//! `PCManager.Core.Rules`).
//!
//! The crate is pure: it performs no input or output and reads no machine state. Callers supply
//! typed facts from real producers; rules only advise and can never widen a `SafetyGuard` limit.

#![forbid(unsafe_code)]

pub mod catalog;
mod condition;
pub mod engine;
pub mod error;
pub mod fact;
pub mod loader;
pub mod matcher;
pub mod model;
pub mod outcome;
pub mod overrides;
pub mod overrides_file;
pub mod snapshot;

pub use catalog::RuleFactDefinition;
pub use engine::RuleEngine;
pub use error::Error;
pub use fact::{FactKind, FactValue};
pub use loader::{SUPPORTED_SCHEMA_VERSION, parse_rule_file};
pub use model::{
    Rule, RuleAudioAction, RuleCondition, RuleDocument, RuleExpression, RuleOperator, RuleScope,
    RuleSeverity, RuleSuggestedAction,
};
pub use outcome::{RuleEvaluationStatus, RuleEvidence, RuleOutcome};
pub use overrides::apply_overrides;
pub use overrides_file::{
    OVERRIDES_FILE_NAME, RuleOverrideEntry, load_overrides_file, overrides_path_for,
    save_overrides_file,
};
pub use snapshot::{AudioFacts, MemorySnapshot, RuleFactSnapshot};

/// The shipped starter rule file, byte-for-byte the C# `starter.rules.json` asset.
pub const STARTER_RULES_JSON: &str = include_str!("../assets/starter.rules.json");

/// Parses the shipped starter rules.
///
/// # Errors
///
/// Returns [`Error`] if the embedded starter file is invalid.
pub fn starter_document() -> Result<RuleDocument, Error> {
    parse_rule_file(STARTER_RULES_JSON)
}
