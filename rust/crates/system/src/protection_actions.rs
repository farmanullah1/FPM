// SPDX-License-Identifier: GPL-3.0-or-later
//! Card V10-R3-06: Protection hosts, network speed and quick-scan texts ported from
//! `HostsBlockService`, `NetworkSpeedTestService`, `DefaultBrowserService` and
//! `ProtectionViewModel`.

use fpm_core::HostsDomainValidator;

/// Maximum domains accepted in one hosts block request.
pub const MAX_HOSTS_DOMAINS: usize = 100;

/// Parse the hosts domain box exactly as `HostsBlockService.TryParseDomains`.
///
/// # Errors
///
/// Returns the oracle error text for an empty list, too many entries or the first
/// invalid domain name.
pub fn parse_hosts_domains(input: &str) -> Result<Vec<String>, String> {
    let mut domains: Vec<String> = Vec::new();
    for raw in input.split([',', ';', ' ', '\r', '\n', '\t']) {
        let trimmed = raw.trim().trim_matches('.').to_ascii_lowercase();
        if trimmed.is_empty() {
            continue;
        }
        if !domains
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(&trimmed))
        {
            domains.push(trimmed);
        }
    }
    if domains.is_empty() {
        return Err("Enter at least one domain to block.".into());
    }
    if domains.len() > MAX_HOSTS_DOMAINS {
        return Err(format!(
            "Block at most {MAX_HOSTS_DOMAINS} domains at a time."
        ));
    }
    for domain in &domains {
        if !is_valid_hosts_domain(domain) {
            return Err(format!("'{domain}' is not a valid domain name."));
        }
    }
    Ok(domains)
}

fn is_valid_hosts_domain(domain: &str) -> bool {
    let len = domain.len();
    if len == 0 || len > 253 {
        return false;
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    for (index, label) in labels.iter().enumerate() {
        if label.is_empty() || label.len() > 63 {
            return false;
        }
        let is_last = index + 1 == labels.len();
        if is_last {
            if label.len() < 2 || !label.bytes().all(|byte| byte.is_ascii_lowercase()) {
                return false;
            }
            continue;
        }
        let bytes = label.as_bytes();
        if !bytes[0].is_ascii_alphanumeric() || !bytes[bytes.len() - 1].is_ascii_alphanumeric() {
            return false;
        }
        if !bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
        {
            return false;
        }
    }
    HostsDomainValidator::is_valid(Some(domain))
}

/// Hosts block state text shown under the hosts card.
#[must_use]
pub fn hosts_state_detail(state: HostsFileState) -> String {
    match state {
        HostsFileState::Missing => "The Windows hosts file was not found.".into(),
        HostsFileState::Count(0) => "No FPM hosts block is active.".into(),
        HostsFileState::Count(count) => {
            format!("FPM is blocking {count} domain(s) in the hosts file.")
        }
        HostsFileState::ReadError(message) => {
            format!("Could not read the hosts file: {message}")
        }
    }
}

/// Result of reading the hosts file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostsFileState {
    /// The hosts file does not exist.
    Missing,
    /// Number of domains in the FPM hosts block.
    Count(usize),
    /// The hosts file could not be read.
    ReadError(String),
}

/// Message when the hosts apply request is validated but the elevated helper is absent.
pub const HOSTS_APPLY_UNAVAILABLE: &str = "Unavailable: the elevated helper is not built in the Rust app yet, so the hosts file was not changed.";

/// Validate a speed-test endpoint (`NetworkSpeedTestService.TryValidateEndpoint`).
///
/// # Errors
///
/// Returns the oracle error text for an empty or non-http(s)/hostless URL.
pub fn validate_speed_endpoint(endpoint: &str) -> Result<String, String> {
    if endpoint.trim().is_empty() {
        return Err("Enter a speed-test endpoint URL.".into());
    }
    let trimmed = endpoint.trim();
    let invalid = || "The speed-test endpoint must be an absolute http(s) URL.".to_owned();
    let Some((scheme, rest)) = trimmed.split_once("://") else {
        return Err(invalid());
    };
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return Err(invalid());
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty()
        || authority.chars().any(char::is_whitespace)
        || authority.starts_with(':')
    {
        return Err(invalid());
    }
    Ok(trimmed.to_owned())
}

/// Friendly browser name from a `ProgId` and executable (`DefaultBrowserService.FriendlyName`).
#[must_use]
pub fn friendly_browser_name(prog_id: &str, executable: &str) -> String {
    let file_name = std::path::Path::new(executable)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    let haystack = format!("{prog_id} {file_name}").to_ascii_uppercase();
    for (needle, name) in [
        ("MSEDGE", "Microsoft Edge"),
        ("MICROSOFTEDGE", "Microsoft Edge"),
        ("CHROME", "Google Chrome"),
        ("FIREFOX", "Mozilla Firefox"),
        ("BRAVE", "Brave"),
        ("OPERA", "Opera"),
        ("VIVALDI", "Vivaldi"),
    ] {
        if haystack.contains(needle) {
            return name.into();
        }
    }
    if file_name.is_empty() {
        if prog_id.is_empty() {
            "Not detected".into()
        } else {
            prog_id.to_owned()
        }
    } else {
        file_name.to_owned()
    }
}

/// Extract executable from a registry open command (`DefaultBrowserService.ExtractExecutable`).
#[must_use]
pub fn extract_command_executable(command: &str) -> String {
    let trimmed = command.trim();
    if let Some(rest) = trimmed.strip_prefix('"') {
        return rest.split_once('"').map_or_else(
            || trimmed.trim_matches('"').to_owned(),
            |(path, _)| path.to_owned(),
        );
    }
    trimmed
        .split_once(' ')
        .map_or_else(|| trimmed.to_owned(), |(path, _)| path.to_owned())
}

/// Quick scan start warning text.
pub const QUICK_SCAN_STARTING: &str = "Initiating Windows Defender Quick Scan...";
/// Quick scan start success text.
pub const QUICK_SCAN_STARTED: &str =
    "Windows Defender Quick Scan has been initiated in the background.";
/// Quick scan fallback text when the Defender module is not available.
pub const QUICK_SCAN_DISPATCHED: &str = "Quick scan command dispatched to Windows Security.";
/// Quick scan cancel warning text.
pub const QUICK_SCAN_CANCELLING: &str = "Requesting Windows Defender scan cancellation...";
/// Quick scan cancel success text.
pub const QUICK_SCAN_CANCELLED: &str = "Windows Defender scan cancellation was requested.";
/// Maximum quick scan history entries.
pub const QUICK_SCAN_HISTORY_LIMIT: usize = 5;

/// Quick scan failure text.
#[must_use]
pub fn quick_scan_error(error: &str) -> String {
    format!("Could not trigger Defender scan: {error}")
}

/// Format a quick scan history line.
#[must_use]
pub fn quick_scan_history_line(hour_minute: &str, message: &str) -> String {
    format!("{hour_minute} · {message}")
}

/// Insert a history line at the top and keep at most 5 entries.
pub fn push_quick_scan_history(history: &mut Vec<String>, line: String) {
    history.insert(0, line);
    history.truncate(QUICK_SCAN_HISTORY_LIMIT);
}

/// Elapsed quick scan label.
#[must_use]
pub fn quick_scan_elapsed(seconds: u64) -> String {
    format!("Elapsed: {seconds} s")
}

/// Network diagnostics unavailable message (L26: no network probe).
pub const NETWORK_DIAGNOSTICS_UNAVAILABLE: &str = "Unavailable: Network diagnostics are not available in this build because the network allow-list allows no network probe.";
/// Speed test unavailable message (L26: no external download).
pub const SPEED_TEST_UNAVAILABLE: &str = "Unavailable: the speed test downloads from the internet, and the network allow-list allows no speed test.";
/// DNS flush texts.
pub const DNS_FLUSHING: &str = "Flushing DNS resolver cache...";
/// DNS flush success text.
pub const DNS_FLUSH_OK: &str = "DNS Resolver Cache was successfully flushed.";
/// DNS flush failure text.
#[must_use]
pub fn dns_flush_failed(detail: &str) -> String {
    format!("Failed to flush DNS cache: {detail}")
}
