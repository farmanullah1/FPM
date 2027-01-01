// SPDX-License-Identifier: GPL-3.0-or-later
//! Elevated helper exchange backend for the Debloat page and CLI (card V10-R4-06).
//!
//! Mirrors `ElevationService`: checks for the helper beside the app, launches it with `runas`
//! and a fresh per-launch pipe name, connects, writes one JSON request line, reads one response
//! line, verifies the request id and waits for the helper to exit. Tests use a fake exchange and
//! never launch a process or touch the real registry.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fpm_debloat_win::engine::{DebloatExecutor, RestorePointResult, RestorePointService};
use fpm_debloat_win::model::{DebloatHelperOutcome, DebloatTweak, RegistryValueState};
use fpm_helper::protocol::{HelperCommand, HelperRequest, HelperResponse, request_to_wire};

const CONNECT_TIMEOUT_SECONDS: u64 = 45;
const RESPONSE_TIMEOUT_SECONDS: u64 = 180;
const MAX_RESPONSE_BYTES: usize = 1_048_576;
const DECLINED_MESSAGE: &str = "Administrator permission was declined.";
const MISSING_HELPER_MESSAGE: &str =
    "The elevated helper is missing from the application folder. Rebuild or reinstall the app.";

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Error from one helper exchange.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HelperExchangeError {
    /// The user declined the UAC prompt.
    Cancelled,
    /// Another failure with the text to show the user.
    Failed(String),
}

/// One typed request/response exchange with the elevated helper.
pub trait HelperExchange {
    /// Sends one request and returns one response, or an error.
    fn exchange(&mut self, request: &HelperRequest) -> Result<HelperResponse, HelperExchangeError>;
}

pub(crate) fn next_request_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let counter = REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}{:x}{counter:x}", std::process::id())
}

pub(crate) fn empty_request(command: HelperCommand, request_id: String) -> HelperRequest {
    HelperRequest {
        command,
        rule_id: String::new(),
        request_id,
        domains: Vec::new(),
        tweak_id: String::new(),
        restore: Vec::new(),
        target_user: String::new(),
        troubleshoot: fpm_helper::protocol::TroubleshootRequest::default(),
    }
}

/// Backend that implements both the debloat executor and restore-point service seams.
#[derive(Clone)]
pub struct HelperBackend {
    exchange: Rc<RefCell<dyn HelperExchange>>,
}

impl HelperBackend {
    /// Creates a backend from an exchange (live or fake).
    #[must_use]
    pub fn from_exchange(exchange: Rc<RefCell<dyn HelperExchange>>) -> Self {
        Self { exchange }
    }

    /// Creates the live Windows helper backend.
    #[must_use]
    pub fn live() -> Self {
        Self::from_exchange(Rc::new(RefCell::new(WindowsHelperExchange::new())))
    }

    fn call(
        &mut self,
        command: HelperCommand,
        tweak_id: &str,
        restore: &[RegistryValueState],
        target_user: &str,
    ) -> DebloatHelperOutcome {
        let mut request = empty_request(command, next_request_id());
        tweak_id.clone_into(&mut request.tweak_id);
        request.restore = restore.to_vec();
        target_user.clone_into(&mut request.target_user);
        outcome_from_exchange(self.exchange.borrow_mut().exchange(&request))
    }
}

fn outcome_from_exchange(
    result: Result<HelperResponse, HelperExchangeError>,
) -> DebloatHelperOutcome {
    match result {
        Ok(response) => DebloatHelperOutcome {
            success: response.success,
            cancelled: response.cancelled,
            rolled_back: response.rolled_back,
            detected: response.detected,
            message: response.message,
            values: response.values,
            target_user: response.target_user,
        },
        Err(HelperExchangeError::Cancelled) => DebloatHelperOutcome {
            cancelled: true,
            message: DECLINED_MESSAGE.to_owned(),
            ..DebloatHelperOutcome::default()
        },
        Err(HelperExchangeError::Failed(message)) => DebloatHelperOutcome::failed(message),
    }
}

impl DebloatExecutor for HelperBackend {
    fn detect(&mut self, tweak: &DebloatTweak, target_user: &str) -> DebloatHelperOutcome {
        self.call(HelperCommand::DetectTweak, &tweak.id, &[], target_user)
    }

    fn apply(&mut self, tweak: &DebloatTweak, target_user: &str) -> DebloatHelperOutcome {
        self.call(HelperCommand::ApplyTweak, &tweak.id, &[], target_user)
    }

    fn revert(
        &mut self,
        tweak: &DebloatTweak,
        before: &[RegistryValueState],
        target_user: &str,
    ) -> DebloatHelperOutcome {
        self.call(HelperCommand::RevertTweak, &tweak.id, before, target_user)
    }
}

impl RestorePointService for HelperBackend {
    fn create(&mut self) -> Result<RestorePointResult, String> {
        let request = empty_request(HelperCommand::CreateRestorePoint, next_request_id());
        match self.exchange.borrow_mut().exchange(&request) {
            Ok(response) => Ok(RestorePointResult {
                success: response.success,
                message: response.message,
            }),
            Err(HelperExchangeError::Cancelled) => Ok(RestorePointResult {
                success: false,
                message: DECLINED_MESSAGE.to_owned(),
            }),
            Err(HelperExchangeError::Failed(message)) => Err(message),
        }
    }
}

/// Live exchange that launches `fpm-helper.exe` and talks over one fresh pipe.
#[derive(Default)]
pub struct WindowsHelperExchange {
    helper_path: Option<std::path::PathBuf>,
    working_dir: Option<std::path::PathBuf>,
    pipe_prefix: Option<String>,
}

impl WindowsHelperExchange {
    /// Creates the default live exchange.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[cfg(windows)]
    #[allow(clippy::too_many_lines)]
    fn next_request(
        &mut self,
        request: &HelperRequest,
    ) -> Result<HelperResponse, HelperExchangeError> {
        use fpm_win::{PipeClient, launch_elevated_process, random_hex};
        use std::path::PathBuf;
        use std::sync::mpsc;
        use std::thread;

        let default_dir = std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        let helper_path = self
            .helper_path
            .clone()
            .unwrap_or_else(|| default_dir.join("fpm-helper.exe"));
        if !helper_path.is_file() {
            return Err(HelperExchangeError::Failed(
                MISSING_HELPER_MESSAGE.to_owned(),
            ));
        }
        let working_dir = self.working_dir.clone().unwrap_or(default_dir);
        let prefix = self.pipe_prefix.clone().unwrap_or_else(|| {
            let sid = fpm_win::current_user_sid()
                .ok()
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| std::env::var("USERNAME").unwrap_or_default());
            format!("FPM.Helper.{sid}")
        });
        let suffix = random_hex(16).map_err(|error| {
            HelperExchangeError::Failed(format!("The elevated helper call failed: {error}"))
        })?;
        let pipe_name = format!("{prefix}.{suffix}");
        let full_pipe = format!(r"\\.\pipe\{pipe_name}");

        let mut process =
            launch_elevated_process(&helper_path, &format!("\"{pipe_name}\""), &working_dir)
                .map_err(|error| {
                    if error.is_cancelled() {
                        HelperExchangeError::Cancelled
                    } else {
                        HelperExchangeError::Failed(format!(
                            "The elevated helper call failed: {error}"
                        ))
                    }
                })?;

        let result = (|| {
            let pipe = PipeClient::connect(
                &full_pipe,
                Duration::from_secs(CONNECT_TIMEOUT_SECONDS),
            )
            .map_err(|error| match error {
                fpm_win::WinError::Timeout => HelperExchangeError::Failed(format!(
                    "The elevated helper did not connect within {CONNECT_TIMEOUT_SECONDS} seconds."
                )),
                other => {
                    HelperExchangeError::Failed(format!("The elevated helper call failed: {other}"))
                }
            })?;
            let wire = request_to_wire(request).map_err(|error| {
                HelperExchangeError::Failed(format!("The elevated helper call failed: {error}"))
            })?;
            pipe.write_all(format!("{wire}\n").as_bytes())
                .map_err(|error| {
                    HelperExchangeError::Failed(format!("The elevated helper call failed: {error}"))
                })?;

            let (sender, receiver) = mpsc::channel();
            thread::spawn(move || {
                let _ = sender.send(pipe.read_line(MAX_RESPONSE_BYTES));
            });
            let line = match receiver.recv_timeout(Duration::from_secs(RESPONSE_TIMEOUT_SECONDS)) {
                Ok(Ok(Some(line))) => line,
                Ok(Ok(None)) => {
                    return Err(HelperExchangeError::Failed(
                        "The elevated helper closed the connection without a reply.".to_owned(),
                    ));
                }
                Ok(Err(error)) => {
                    return Err(HelperExchangeError::Failed(format!(
                        "The elevated helper call failed: {error}"
                    )));
                }
                Err(_) => {
                    return Err(HelperExchangeError::Failed(format!(
                        "The elevated helper did not answer within {RESPONSE_TIMEOUT_SECONDS} seconds."
                    )));
                }
            };
            if line.iter().all(u8::is_ascii_whitespace) {
                return Err(HelperExchangeError::Failed(
                    "The elevated helper closed the connection without a reply.".to_owned(),
                ));
            }
            let response: HelperResponse = serde_json::from_slice(&line).map_err(|_| {
                HelperExchangeError::Failed(
                    "The elevated helper returned an unexpected reply.".to_owned(),
                )
            })?;
            if response.request_id != request.request_id {
                return Err(HelperExchangeError::Failed(
                    "The elevated helper returned an unexpected reply.".to_owned(),
                ));
            }
            Ok(response)
        })();

        process.finish(3000);
        result
    }

    #[cfg(not(windows))]
    fn next_request(
        &mut self,
        _request: &HelperRequest,
    ) -> Result<HelperResponse, HelperExchangeError> {
        Err(HelperExchangeError::Failed(
            "The elevated helper is only available on Windows.".to_owned(),
        ))
    }
}

impl HelperExchange for WindowsHelperExchange {
    fn exchange(&mut self, request: &HelperRequest) -> Result<HelperResponse, HelperExchangeError> {
        self.next_request(request)
    }
}
