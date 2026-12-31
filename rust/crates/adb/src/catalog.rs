// SPDX-License-Identifier: GPL-3.0-or-later
//! First-party package catalog models and loader
//! (C# `Core/Android/FpmPackageModels.cs`, `FpmPackageCatalogLoader.cs`).

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::catalog_parse::load_from_json;

pub use crate::catalog_parse::{try_parse, try_parse_any, try_parse_uad_list};

/// Source of a catalog entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FpmPackageListSource {
    /// Built-in FPM starter list.
    BuiltIn,
    /// User-imported list.
    Imported,
    /// Discovered on the device.
    Device,
}

/// Safety tier for package removal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FpmRemovalTier {
    /// Known safe for most users.
    Safe,
    /// Advanced, review before acting.
    Advanced,
    /// Expert only, needs typed confirmation.
    Expert,
    /// Critical system package, never offered.
    Critical,
    /// No recommendation available.
    Unlisted,
}

/// One package entry in the catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FpmPackageEntry {
    /// Package id.
    pub id: String,
    /// Description text.
    pub description: String,
    /// Safety tier.
    pub tier: FpmRemovalTier,
    /// Entry source.
    pub source: FpmPackageListSource,
    /// Dependencies.
    pub dependencies: Vec<String>,
    /// Packages that need this entry.
    pub needed_by: Vec<String>,
    /// Labels.
    pub labels: Vec<String>,
}

impl FpmPackageEntry {
    /// Tier label.
    #[must_use]
    pub fn tier_text(&self) -> &'static str {
        tier_text(self.tier)
    }

    /// Source label.
    #[must_use]
    pub fn source_text(&self) -> &'static str {
        source_text(self.source)
    }
}

/// A package catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FpmPackageCatalog {
    /// Entries in catalog order.
    pub packages: Vec<FpmPackageEntry>,
    /// Catalog version.
    pub version: String,
    /// Catalog SHA-256.
    pub sha256: String,
}

impl FpmPackageCatalog {
    /// Lookup by exact package id.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&FpmPackageEntry> {
        self.packages.iter().find(|entry| entry.id == id)
    }

    /// Number of entries in a tier.
    #[must_use]
    pub fn count_tier(&self, tier: FpmRemovalTier) -> usize {
        self.packages
            .iter()
            .filter(|entry| entry.tier == tier)
            .count()
    }

    /// Number of entries from a source.
    #[must_use]
    pub fn count_source(&self, source: FpmPackageListSource) -> usize {
        self.packages
            .iter()
            .filter(|entry| entry.source == source)
            .count()
    }
}

/// Status of loading a catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FpmPackageLoadStatus {
    /// Loaded.
    Ready,
    /// Input was invalid.
    Invalid,
    /// File or resource failed.
    Failed,
}

/// Result of loading a catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FpmPackageLoadResult {
    /// Status.
    pub status: FpmPackageLoadStatus,
    /// Message.
    pub message: String,
    /// Catalog when ready.
    pub catalog: Option<FpmPackageCatalog>,
}

/// Description used when an entry has no text.
pub const MISSING_DESCRIPTION: &str = "No description yet";

fn tier_text(tier: FpmRemovalTier) -> &'static str {
    match tier {
        FpmRemovalTier::Safe => "Safe",
        FpmRemovalTier::Advanced => "Advanced",
        FpmRemovalTier::Expert => "Expert",
        FpmRemovalTier::Critical => "Critical",
        FpmRemovalTier::Unlisted => "Unlisted",
    }
}

fn source_text(source: FpmPackageListSource) -> &'static str {
    match source {
        FpmPackageListSource::BuiltIn => "BuiltIn",
        FpmPackageListSource::Imported => "Imported",
        FpmPackageListSource::Device => "Device",
    }
}

/// Loads the embedded first-party starter list.
#[must_use]
pub fn load_embedded() -> FpmPackageLoadResult {
    load_from_json(include_str!("../data/fpm_packages.json"))
}

/// Loads a package list from a user file and marks every entry as imported.
#[must_use]
pub fn load_from_file(path: &Path) -> FpmPackageLoadResult {
    if path.as_os_str().is_empty() || !path.is_file() {
        return FpmPackageLoadResult {
            status: FpmPackageLoadStatus::Failed,
            message: "Package list file not found".to_owned(),
            catalog: None,
        };
    }
    let Ok(json) = fs::read_to_string(path) else {
        return FpmPackageLoadResult {
            status: FpmPackageLoadStatus::Failed,
            message: "Failed to load package list from file: the file could not be read".to_owned(),
            catalog: None,
        };
    };
    let result = load_from_json(&json);
    if result.status == FpmPackageLoadStatus::Ready
        && let Some(mut catalog) = result.catalog
    {
        for entry in &mut catalog.packages {
            entry.source = FpmPackageListSource::Imported;
        }
        let message = format!(
            "Loaded {} package(s) from user file",
            catalog.packages.len()
        );
        return FpmPackageLoadResult {
            status: FpmPackageLoadStatus::Ready,
            message,
            catalog: Some(catalog),
        };
    }
    result
}

/// Creates a discovery-only catalog from device package ids.
#[must_use]
pub fn create_from_device_packages(package_ids: &[String]) -> FpmPackageCatalog {
    let mut seen = HashSet::new();
    let mut packages: Vec<FpmPackageEntry> = package_ids
        .iter()
        .filter(|id| !id.trim().is_empty() && seen.insert((*id).clone()))
        .map(|id| FpmPackageEntry {
            id: id.clone(),
            description: "Discovered on device".to_owned(),
            tier: FpmRemovalTier::Unlisted,
            source: FpmPackageListSource::Device,
            dependencies: Vec::new(),
            needed_by: Vec::new(),
            labels: Vec::new(),
        })
        .collect();
    packages.sort_by(|left, right| {
        left.id
            .to_ascii_lowercase()
            .cmp(&right.id.to_ascii_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });
    FpmPackageCatalog {
        packages,
        version: "device".to_owned(),
        sha256: "device".to_owned(),
    }
}
