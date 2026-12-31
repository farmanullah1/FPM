// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows debloat engine (card V10-R4-05).
//!
//! Ports the pure C# oracle: catalog loading and validation, planning and conflict refusal,
//! presets, target resolution, restore guard, journal and `.reg` backup, command line, page text,
//! engine orchestration, and the helper's catalog-scoped debloat commands. Platform access is
//! behind traits; this crate contains no `unsafe` code and never touches the real registry.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod cli_text;
mod clock;
pub mod command_line;
pub mod engine;
pub mod helper;
pub mod helper_registry;
pub mod journal;
pub mod model;
pub mod page;
pub mod planner;
pub mod preset_file;
pub mod presets;
pub mod restore_guard;
pub mod state;
pub mod targets;
pub mod view;

pub use model::RegistryValueState;
