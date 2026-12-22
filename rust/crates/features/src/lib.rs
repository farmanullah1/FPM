// SPDX-License-Identifier: GPL-3.0-or-later
//! Feature registry and choices for the Rust port (card V10-R1-08, plan §22).
//!
//! `data/features/registry.json` is the single source of truth. This crate loads and validates it,
//! resolves the enabled state from saved choices or the legacy C# settings, applies dependency
//! rules, and filters navigation and command-palette surfaces so a disabled feature has none.

#![forbid(unsafe_code)]

mod registry;
mod state;

pub use registry::{Feature, FeatureError, FeatureGroup, REGISTRY_JSON, Registry, RiskLevel};
pub use state::{
    FeatureState, Preset, dependents_to_disable, legacy_default, palette_for,
    requirements_to_enable, surface_leaks, visible_pages, write_legacy_values,
};
