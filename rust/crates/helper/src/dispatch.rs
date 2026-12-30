// SPDX-License-Identifier: GPL-3.0-or-later
//! Request dispatch for one helper launch.

use std::path::Path;
use std::time::SystemTime;

use crate::clean::{ServiceControl, handle_clean_rule};
use crate::hosts::handle_manage_hosts_block;
use crate::process_runner::{
    handle_chkdsk_scan, handle_enable_sandbox, handle_restart_service, handle_restore_point,
    handle_run_dism, handle_run_sfc,
};
use crate::protocol::{HelperCommand, HelperRequest, HelperResponse};

/// Paths and backup stamp supplied by the server for one launch.
pub struct HelperEnvironment<'a> {
    /// Windows folder for the fixed cleanup roots.
    pub windows_folder: &'a str,
    /// Windows hosts file path.
    pub hosts_path: &'a Path,
    /// Directory for timestamped hosts backups.
    pub backups_dir: &'a Path,
    /// Local backup file stamp (`YYYYMMDD-HHMMSS`).
    pub stamp: &'a str,
}

/// Dispatches one parsed request against the supplied environment.
pub fn dispatch(
    request: &HelperRequest,
    environment: &HelperEnvironment<'_>,
    now: SystemTime,
    services: &mut dyn ServiceControl,
    log: &mut dyn FnMut(&str),
) -> HelperResponse {
    let HelperEnvironment {
        windows_folder,
        hosts_path,
        backups_dir,
        stamp,
    } = *environment;
    match request.command {
        HelperCommand::CleanRule => handle_clean_rule(request, windows_folder, now, services, log),
        HelperCommand::CreateRestorePoint => handle_restore_point(request),
        HelperCommand::ManageHostsBlock => {
            handle_manage_hosts_block(request, hosts_path, backups_dir, stamp, log)
        }
        HelperCommand::RunSfc => handle_run_sfc(request),
        HelperCommand::RunDism => handle_run_dism(request),
        HelperCommand::RestartService => handle_restart_service(request),
        HelperCommand::ChkdskScan => handle_chkdsk_scan(request),
        HelperCommand::EnableSandboxFeature => handle_enable_sandbox(request),
        HelperCommand::ApplyTweak | HelperCommand::RevertTweak | HelperCommand::DetectTweak => {
            HelperResponse::failure(
                request,
                "The Windows debloat engine is not available in this helper yet.",
            )
        }
    }
}
