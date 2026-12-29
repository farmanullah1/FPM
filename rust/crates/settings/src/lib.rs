// SPDX-License-Identifier: GPL-3.0-or-later
//! Schema-aware settings store for the Rust port (card V10-R1-03).
//!
//! Reads and writes `%LOCALAPPDATA%\FarmanullahPCManager\settings.json` (or the isolated
//! `FPM Alpha` folder for alpha builds), preserves unknown JSON fields across round trips,
//! creates a `.v<from>.bak` backup before upgrading legacy files, and never overwrites a file
//! written by a newer schema version.

#![forbid(unsafe_code)]

mod enums;
mod error;
mod model;
mod schema;
mod store;

pub use error::SettingsError;
pub use model::{
    AppSettings, BoostTempConsent, Density, LoadNotice, LoadedSettings, TemperatureUnit, ThemeMode,
};
pub use schema::{CURRENT_SCHEMA_VERSION, read_schema_version, try_upgrade_file};
pub use store::{SETTINGS_FILE_NAME, SettingsStore, SettingsTarget};
