// SPDX-License-Identifier: GPL-3.0-or-later
//! Android ADB engine (card V10-R4-07).
//!
//! Ports the pure C# oracle: ADB models and onboarding, typed command line, output parsers,
//! the first-party package catalog and UAD-import parser, package denylist and dependency
//! warnings, the package scan/apply engine, ADB locate/service flow, the consent-gated
//! provisioner with injected package source, and snapshots/selections/log.
//!
//! The crate contains no `unsafe` code and no network client. Platform processes, Authenticode
//! and downloads stay behind traits (`AdbRunner`, `AdbSignatureVerifier`, `AdbPackageSource`);
//! production adapters belong to later cards or an approved allow-list entry.

#![forbid(unsafe_code)]

pub mod backup;
pub mod catalog;
mod catalog_parse;
pub mod command;
mod command_validate;
pub mod engine;
mod hex;
pub mod model;
pub mod package;
mod package_rules;
pub mod parsers;
mod path;
mod process;
pub mod provisioner;
mod selection;
pub mod service;
mod snapshot;
pub mod view;
mod view_actions;

pub use model::{
    AdbConnectionKind, AdbDevice, AdbDeviceInfo, AdbDeviceState, AdbHealthStatus, AdbLocateResult,
    AdbOnboarding, AdbPackage, AdbProvisionResult, AdbSnapshot, AdbStatusKind, AdbUser,
};
pub use package::{
    AndroidPackage, PackageAction, PackageActionRequest, PackageActionResult, PackageApplyOptions,
    PackageBatchResult, PackageBatchStatus, PackageDependencyWarning, PackageResultStatus,
    PackageScan, PackageScanResult, PackageScanStatus, PackageState,
};
