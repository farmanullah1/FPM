// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only Windows boot-time reader (card V10-R3-02). Uses the built-in `wevtutil` tool with
//! fixed arguments to read event ID 100 from the Diagnostics-Performance operational log, then
//! parses the XML with the pure parser in `boot_time`. A missing, empty or restricted log returns
//! an honest unavailable/empty result, never a guessed duration.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, UNIX_EPOCH};

use crate::boot_time::{BootPerformanceSample, parse_boot_events, parse_iso_utc_seconds};

const LOG_NAME: &str = "Microsoft-Windows-Diagnostics-Performance/Operational";
const READ_TIMEOUT: Duration = Duration::from_secs(15);

/// Result of one boot-time read: parsed samples plus an optional error message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootTimeRead {
    /// Parsed samples, in the order the log returned them.
    pub samples: Vec<BootPerformanceSample>,
    /// Message starting `Windows did not expose boot diagnostics events:` on failure.
    pub error: Option<String>,
}

/// Reads recent boot events. `maximum` will be capped by the analyzer as well; the query asks for
/// more rows than needed so invalid samples cannot hide valid ones.
#[must_use]
pub fn read_boot_time() -> BootTimeRead {
    match run_query() {
        Ok(xml) => BootTimeRead {
            samples: to_samples(&xml),
            error: None,
        },
        Err(detail) => BootTimeRead {
            samples: Vec::new(),
            error: Some(format!(
                "Windows did not expose boot diagnostics events: {detail}"
            )),
        },
    }
}

fn run_query() -> Result<String, String> {
    let mut child = Command::new("wevtutil")
        .args([
            "qe",
            LOG_NAME,
            "/q:*[System[(EventID=100)]]",
            "/f:xml",
            "/rd:true",
            "/c:20",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    let deadline = Instant::now() + READ_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("the event log query timed out.".to_owned());
            }
            Err(error) => return Err(error.to_string()),
        }
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_string(&mut stdout);
    }
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr);
    }
    if status.success() {
        Ok(stdout)
    } else {
        let detail = stderr
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map_or_else(|| format!("wevtutil exited with {status}"), str::to_owned);
        Err(detail)
    }
}

fn to_samples(xml: &str) -> Vec<BootPerformanceSample> {
    let mut samples = Vec::new();
    for event in parse_boot_events(xml) {
        let Some(seconds) = parse_iso_utc_seconds(&event.system_time) else {
            continue;
        };
        let Ok(seconds) = u64::try_from(seconds) else {
            continue;
        };
        let Some(time) = UNIX_EPOCH.checked_add(Duration::from_secs(seconds)) else {
            continue;
        };
        let Ok(local) = fpm_win::local_timestamp(time) else {
            continue;
        };
        let timestamp: String = local.chars().take(16).collect();
        samples.push(BootPerformanceSample {
            timestamp,
            boot_milliseconds: event.boot_milliseconds,
        });
    }
    samples
}
