// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure Downloads view/request/discovery logic ported from C#
//! (`DownloadModels.cs`, `DownloadsRequest.cs`, `DownloadsDiscovery.cs`,
//! `DownloadsFeatureGate.cs`, `DownloadsViewModel.cs`).
#![allow(dead_code)]

use fpm_settings::AppSettings;
use serde::{Deserialize, Serialize};

/// Protocol version supported by this build (`fpm-dl-ipc::PROTOCOL_VERSION`).
pub const SUPPORTED_PROTOCOL: u32 = 1;

/// Exact C# disabled message for Downloads sub-features (V9-84).
pub const FEATURES_DISABLED_MESSAGE: &str =
    "Downloads features are turned off in Settings → Features → Downloads.";

/// Exit code when Downloads sub-features are disabled.
pub const FEATURES_DISABLED_EXIT_CODE: i32 = 3;

/// Allowed URL schemes (`file:` and `ftp:` are refused by design).
pub const ALLOWED_SCHEMES: [&str; 3] = ["http", "https", "magnet"];

/// Download item kind matching `PCManager.Core.Downloads.DownloadKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DownloadKind {
    /// A plain `http`/`https` file.
    Http,
    /// A torrent.
    Torrent,
    /// A video via user's `yt-dlp`.
    Video,
    /// A gallery via user's `gallery-dl`.
    Gallery,
    /// Unknown kind.
    Other,
}

/// Download item state matching `PCManager.Core.Downloads.DownloadState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DownloadState {
    /// Accepted, waiting for a worker.
    Queued,
    /// Transferring.
    Running,
    /// Stopped by user, resume data kept.
    Paused,
    /// Finished and written.
    Done,
    /// Failed transfer.
    Failed,
    /// Cancelled by user.
    Cancelled,
    /// Unknown state.
    Unknown,
}

impl DownloadState {
    /// Human-readable label from `DownloadRowViewModel.StateText`.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Running => "Downloading",
            Self::Paused => "Paused",
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
            Self::Unknown => "Unknown",
        }
    }

    /// True when the engine accepts a pause request.
    #[must_use]
    pub const fn can_pause(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }

    /// True when the engine accepts a resume request.
    #[must_use]
    pub const fn can_resume(self) -> bool {
        matches!(self, Self::Paused)
    }

    /// True when the item can still be cancelled.
    #[must_use]
    pub const fn can_cancel(self) -> bool {
        !matches!(self, Self::Done | Self::Cancelled)
    }
}

/// Formats bytes with one decimal place and IEC 1024 units, matching `DownloadItem.FormatBytes`.
#[must_use]
pub fn format_bytes(bytes: i64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes < 0 {
        return "Unavailable".to_owned();
    }
    #[allow(clippy::cast_precision_loss)]
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Row display name: requested name, else decoded last URL path segment, else raw URL.
#[must_use]
pub fn display_name(name: Option<&str>, url: &str) -> String {
    if let Some(name) = name
        && !name.trim().is_empty()
    {
        return name.to_owned();
    }
    if let Some(segment) = last_url_segment(url) {
        let decoded = percent_decode(&segment);
        let trimmed = decoded.trim_matches('/');
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    url.to_owned()
}

fn last_url_segment(url: &str) -> Option<String> {
    let (_scheme, rest) = url.split_once("://")?;
    let path_start = rest.find('/')?;
    let after_host = &rest[path_start..];
    let path = after_host.split(['?', '#']).next().unwrap_or(after_host);
    let last = path.rsplit('/').next().unwrap_or("");
    if last.is_empty() {
        None
    } else {
        Some(last.to_owned())
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

const fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Share of the file already written, or `None` when total is missing or zero.
#[must_use]
pub fn fraction(received: i64, total: Option<i64>) -> Option<f64> {
    match total {
        Some(t) if t > 0 =>
        {
            #[allow(clippy::cast_precision_loss)]
            Some(received as f64 / t as f64)
        }
        _ => None,
    }
}

/// Size text matching `DownloadItem.SizeText`.
#[must_use]
pub fn size_text(state: DownloadState, received: i64, total: Option<i64>) -> String {
    match total {
        Some(t) if state == DownloadState::Done || received >= t => format_bytes(t),
        Some(t) => format!("{} of {}", format_bytes(received), format_bytes(t)),
        None => format!("Unavailable ({} so far)", format_bytes(received)),
    }
}

/// Client-side request validation matching `DownloadsRequest.Check`.
#[must_use]
pub fn check_request(url: Option<&str>, dir: Option<&str>) -> Option<String> {
    let url = url.unwrap_or_default();
    if url.trim().is_empty() {
        return Some("Enter the address of the file to download.".to_owned());
    }
    let trimmed = url.trim();
    if trimmed.chars().any(char::is_control) {
        return Some("That address contains a character a link cannot contain.".to_owned());
    }
    let Some((scheme, _rest)) = trimmed.split_once(':') else {
        return Some(
            "That address is not a complete link. It starts with http://, https:// or magnet:."
                .to_owned(),
        );
    };
    if scheme.is_empty()
        || !scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        || !scheme.as_bytes()[0].is_ascii_alphabetic()
    {
        return Some(
            "That address is not a complete link. It starts with http://, https:// or magnet:."
                .to_owned(),
        );
    }
    let lower_scheme = scheme.to_ascii_lowercase();
    if !ALLOWED_SCHEMES.contains(&lower_scheme.as_str()) {
        return Some(format!(
            "{lower_scheme}: links are not downloaded. Use http, https or magnet."
        ));
    }
    let dir = dir.unwrap_or_default();
    if dir.trim().is_empty() {
        return Some("Choose the folder to save into.".to_owned());
    }
    if !is_fully_qualified_windows_path(dir.trim()) {
        return Some("The save folder must be a full path.".to_owned());
    }
    None
}

fn is_fully_qualified_windows_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
    {
        return true;
    }
    path.starts_with(r"\\")
}

/// Parsed sidecar discovery entry (`ipc.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryEntry {
    /// Named pipe path.
    pub pipe: String,
    /// Per-launch token.
    pub token: String,
    /// Sidecar process id.
    pub pid: i32,
    /// IPC protocol version.
    pub protocol: i32,
}

impl DiscoveryEntry {
    /// True when the sidecar speaks [`SUPPORTED_PROTOCOL`].
    #[must_use]
    pub fn speaks_supported_protocol(&self) -> bool {
        u32::try_from(self.protocol).ok() == Some(SUPPORTED_PROTOCOL)
    }
}

/// Strict parser mirroring `DownloadsDiscovery.TryParse`.
#[must_use]
pub fn parse_discovery(text: &str) -> Option<DiscoveryEntry> {
    if text.trim().is_empty() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let obj = value.as_object()?;
    let pipe = obj.get("pipe")?.as_str()?;
    let token = obj.get("token")?.as_str()?;
    let pid_i64 = obj.get("pid")?.as_i64()?;
    let protocol_i64 = obj.get("protocol")?.as_i64()?;
    let pid = i32::try_from(pid_i64).ok()?;
    let protocol = i32::try_from(protocol_i64).ok()?;
    if pipe.is_empty() || token.is_empty() {
        return None;
    }
    Some(DiscoveryEntry {
        pipe: pipe.to_owned(),
        token: token.to_owned(),
        pid,
        protocol,
    })
}

/// Feature gate summary matching `DownloadsFeatureGate`.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureGateStatus {
    /// Video downloads enabled.
    pub videos: bool,
    /// Torrent downloads enabled.
    pub torrents: bool,
    /// Local HTTP API enabled.
    pub local_api: bool,
    /// MCP server enabled.
    pub mcp: bool,
    /// True if any sub-feature is enabled.
    pub any_enabled: bool,
}

impl FeatureGateStatus {
    /// Reads sub-feature toggles from `AppSettings`.
    #[must_use]
    pub fn from_settings(settings: &AppSettings) -> Self {
        let videos = settings.downloads_videos_enabled;
        let torrents = settings.downloads_torrents_enabled;
        let local_api = settings.downloads_local_api_enabled;
        let mcp = settings.downloads_mcp_enabled;
        Self {
            videos,
            torrents,
            local_api,
            mcp,
            any_enabled: videos || torrents || local_api || mcp,
        }
    }
}
