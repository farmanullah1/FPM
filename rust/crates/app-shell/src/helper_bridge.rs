// SPDX-License-Identifier: GPL-3.0-or-later
//! Live elevated-helper bridge for Protection, Restore, Troubleshoot, Agents and cleanup.
//! Uses the same one-shot `fpm-helper.exe` pipe exchange as the Debloat page. Every request is
//! one of the closed [`HelperCommand`] values; no command is invented here.

use std::path::PathBuf;

use fpm_cleanup::{ElevatedCleaner, ElevationOutcome};
use fpm_helper::protocol::{HelperCommand, HelperRequest, HelperResponse, TroubleshootRequest};
use fpm_system::{
    TROUBLESHOOT_FAILED_PREFIX, TROUBLESHOOT_SKIPPED_ELEVATION, TROUBLESHOOT_VERIFIED_PREFIX,
};

use crate::debloat_helper::{
    HelperExchange, HelperExchangeError, WindowsHelperExchange, empty_request, next_request_id,
};

/// Builds one request for a closed helper command.
#[must_use]
pub(crate) fn request(command: HelperCommand) -> HelperRequest {
    empty_request(command, next_request_id())
}

/// Runs one request through the live helper exchange.
///
/// # Errors
///
/// Returns [`HelperExchangeError::Cancelled`] when UAC is declined, or a failure message.
pub(crate) fn exchange(request: &HelperRequest) -> Result<HelperResponse, HelperExchangeError> {
    let mut live = WindowsHelperExchange::new();
    live.exchange(request)
}

/// True when `fpm-helper.exe` sits beside this app.
#[must_use]
pub(crate) fn available() -> bool {
    if !cfg!(windows) {
        return false;
    }
    helper_path().is_some_and(|path| path.is_file())
}

fn helper_path() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(PathBuf::from))
        .map(|dir| dir.join("fpm-helper.exe"))
}

/// Text for an exchange error, shared by callers that show a status line.
#[must_use]
pub(crate) fn error_text(error: &HelperExchangeError) -> String {
    match error {
        HelperExchangeError::Cancelled => "Administrator permission was declined.".to_owned(),
        HelperExchangeError::Failed(message) => message.clone(),
    }
}

/// Elevated cleaner that sends the fixed `CleanRule` command for machine-wide cleanup rows.
pub(crate) struct HelperElevatedCleaner;

impl ElevatedCleaner for HelperElevatedCleaner {
    fn is_available(&self) -> bool {
        available()
    }

    fn clean_rule(&self, rule_id: &str) -> Result<ElevationOutcome, String> {
        let mut request = request(HelperCommand::CleanRule);
        rule_id.clone_into(&mut request.rule_id);
        match exchange(&request) {
            Ok(response) => Ok(ElevationOutcome {
                success: response.success,
                cancelled: response.cancelled,
                bytes_freed: response.bytes_freed,
                files_deleted: response.files_deleted,
                files_skipped: response.files_skipped,
                message: response.message,
            }),
            Err(HelperExchangeError::Cancelled) => Ok(ElevationOutcome {
                success: false,
                cancelled: true,
                bytes_freed: 0,
                files_deleted: 0,
                files_skipped: 0,
                message: "Administrator permission was declined.".to_owned(),
            }),
            Err(HelperExchangeError::Failed(message)) => Err(message),
        }
    }
}

fn format_result(result: Result<HelperResponse, HelperExchangeError>) -> String {
    match result {
        Ok(response) if response.success => {
            format!("{TROUBLESHOOT_VERIFIED_PREFIX}{}", response.message)
        }
        Ok(response) if response.cancelled => {
            format!("{TROUBLESHOOT_SKIPPED_ELEVATION} — {}", response.message)
        }
        Ok(response) => format!("{TROUBLESHOOT_FAILED_PREFIX}{}", response.message),
        Err(HelperExchangeError::Cancelled) => {
            format!("{TROUBLESHOOT_SKIPPED_ELEVATION} — Administrator permission was declined.")
        }
        Err(HelperExchangeError::Failed(message)) => {
            format!("{TROUBLESHOOT_FAILED_PREFIX}{message}")
        }
    }
}

fn troubleshoot_request(
    command: HelperCommand,
    action: &str,
    service_name: &str,
    volume: &str,
) -> HelperRequest {
    let mut helper_request = request(command);
    helper_request.troubleshoot = TroubleshootRequest {
        action: action.to_owned(),
        service_name: service_name.to_owned(),
        volume: volume.to_owned(),
    };
    helper_request
}

/// Runs one elevated Troubleshoot fix through the helper. `None` means the fix id is not an
/// elevated helper action and stays with the direct runner.
#[must_use]
pub(crate) fn troubleshoot_result(id: &str) -> Option<String> {
    let result = match id {
        "update-restart-services" => {
            let mut messages = Vec::new();
            let mut ok = true;
            for service in ["wuauserv", "bits"] {
                let request = troubleshoot_request(HelperCommand::RestartService, "", service, "");
                match exchange(&request) {
                    Ok(response) if response.success => messages.push(response.message),
                    Ok(response) => {
                        ok = false;
                        messages.push(response.message);
                    }
                    Err(error) => {
                        ok = false;
                        messages.push(error_text(&error));
                    }
                }
            }
            if ok {
                format!("{TROUBLESHOOT_VERIFIED_PREFIX}{}", messages.join(" "))
            } else {
                format!("{TROUBLESHOOT_FAILED_PREFIX}{}", messages.join(" "))
            }
        }
        "sfc-verify" => format_result(exchange(&troubleshoot_request(
            HelperCommand::RunSfc,
            "VerifyOnly",
            "",
            "",
        ))),
        "sfc-repair" => format_result(exchange(&troubleshoot_request(
            HelperCommand::RunSfc,
            "ScanNow",
            "",
            "",
        ))),
        "dism-scan" => format_result(exchange(&troubleshoot_request(
            HelperCommand::RunDism,
            "ScanHealth",
            "",
            "",
        ))),
        "dism-restore" => format_result(exchange(&troubleshoot_request(
            HelperCommand::RunDism,
            "RestoreHealth",
            "",
            "",
        ))),
        "audio-restart" => format_result(exchange(&troubleshoot_request(
            HelperCommand::RestartService,
            "",
            "audiosrv",
            "",
        ))),
        "bluetooth-restart" => format_result(exchange(&troubleshoot_request(
            HelperCommand::RestartService,
            "",
            "bthserv",
            "",
        ))),
        "printer-restart" => format_result(exchange(&troubleshoot_request(
            HelperCommand::RestartService,
            "",
            "spooler",
            "",
        ))),
        "disk-chkdsk" => format_result(exchange(&troubleshoot_request(
            HelperCommand::ChkdskScan,
            "",
            "",
            "C:\\",
        ))),
        _ => return None,
    };
    Some(result)
}
