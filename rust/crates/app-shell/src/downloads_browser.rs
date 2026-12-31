// SPDX-License-Identifier: GPL-3.0-or-later
//! Native-messaging browser integration catalog and manifest helpers ported from
//! `PCManager.Core.Downloads.BrowserIntegration` (card V10-R5-01; live HKCU install/remove
//! parity is card V10-R5-03).
#![cfg_attr(not(test), allow(dead_code))]

use serde::Serialize;
use std::path::{Path, PathBuf};

/// Native messaging host name every browser looks up.
pub const HOST_NAME: &str = "com.farmanullah.fpm.downloads";
/// Allowed Firefox add-on id.
pub const FIREFOX_EXTENSION_ID: &str = "fpm-downloads@farmanullah.local";
/// Required length of a Chromium extension id.
pub const CHROMIUM_EXTENSION_ID_LEN: usize = 32;
/// Native messaging host executable expected beside the app binary.
pub const HOST_EXECUTABLE_NAME: &str = "fpm-nmhost.exe";

const CHROMIUM_PREFIX: &str = "chrome-extension://";

/// Manifest family a browser reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BrowserFamily {
    /// Chrome, Edge, Brave, Opera and Vivaldi (`allowed_origins`).
    Chromium,
    /// Firefox (`allowed_extensions`).
    Firefox,
}

/// One browser target row in the exact oracle order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrowserTarget {
    /// Display name.
    pub browser: &'static str,
    /// Manifest family.
    pub family: BrowserFamily,
    /// Per-user HKCU registry key path.
    pub registry_key_path: &'static str,
}

/// The six supported browsers in exact oracle order.
pub const TARGETS: [BrowserTarget; 6] = [
    BrowserTarget {
        browser: "Google Chrome",
        family: BrowserFamily::Chromium,
        registry_key_path: r"HKCU\Software\Google\Chrome\NativeMessagingHosts\com.farmanullah.fpm.downloads",
    },
    BrowserTarget {
        browser: "Microsoft Edge",
        family: BrowserFamily::Chromium,
        registry_key_path: r"HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.farmanullah.fpm.downloads",
    },
    BrowserTarget {
        browser: "Brave",
        family: BrowserFamily::Chromium,
        registry_key_path: r"HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.farmanullah.fpm.downloads",
    },
    BrowserTarget {
        browser: "Opera",
        family: BrowserFamily::Chromium,
        registry_key_path: r"HKCU\Software\Opera Software\NativeMessagingHosts\com.farmanullah.fpm.downloads",
    },
    BrowserTarget {
        browser: "Vivaldi",
        family: BrowserFamily::Chromium,
        registry_key_path: r"HKCU\Software\Vivaldi\NativeMessagingHosts\com.farmanullah.fpm.downloads",
    },
    BrowserTarget {
        browser: "Firefox",
        family: BrowserFamily::Firefox,
        registry_key_path: r"HKCU\Software\Mozilla\NativeMessagingHosts\com.farmanullah.fpm.downloads",
    },
];

/// Returns `<local_app_data>\FPM\nmhost`.
#[must_use]
pub fn manifest_folder(local_app_data: &Path) -> PathBuf {
    local_app_data.join("FPM").join("nmhost")
}

/// Returns the manifest file path for a browser family.
#[must_use]
pub fn manifest_path(local_app_data: &Path, family: BrowserFamily) -> PathBuf {
    let file = match family {
        BrowserFamily::Firefox => format!("{HOST_NAME}.firefox.json"),
        BrowserFamily::Chromium => format!("{HOST_NAME}.chromium.json"),
    };
    manifest_folder(local_app_data).join(file)
}

/// True for exactly 32 ASCII lowercase letters in `a..=p`.
#[must_use]
pub fn is_chromium_extension_id(value: &str) -> bool {
    value.len() == CHROMIUM_EXTENSION_ID_LEN
        && value.bytes().all(|byte| (b'a'..=b'p').contains(&byte))
}

#[derive(Serialize)]
struct ChromiumManifest<'a> {
    name: &'a str,
    description: &'a str,
    path: &'a str,
    #[serde(rename = "type")]
    kind: &'a str,
    allowed_origins: [&'a str; 1],
}

#[derive(Serialize)]
struct FirefoxManifest<'a> {
    name: &'a str,
    description: &'a str,
    path: &'a str,
    #[serde(rename = "type")]
    kind: &'a str,
    allowed_extensions: [&'a str; 1],
}

/// Builds the Chromium native-messaging manifest JSON with a single `allowed_origins` entry.
///
/// # Errors
/// Returns an error when `extension_id` is not 32 letters from `a` to `p`.
pub fn build_chromium_manifest(host_path: &str, extension_id: &str) -> Result<String, String> {
    if !is_chromium_extension_id(extension_id) {
        return Err("A Chromium extension id is 32 letters from a to p.".to_owned());
    }
    let origin = format!("{CHROMIUM_PREFIX}{extension_id}/");
    let body = ChromiumManifest {
        name: HOST_NAME,
        description: "Farmanullah PC Manager Downloads native messaging host",
        path: host_path,
        kind: "stdio",
        allowed_origins: [&origin],
    };
    let json = serde_json::to_string_pretty(&body).map_err(|error| error.to_string())?;
    Ok(format!("{json}\n"))
}

/// Builds the Firefox native-messaging manifest JSON with the single allowed add-on id.
///
/// # Errors
/// Returns an error if serialization fails.
pub fn build_firefox_manifest(host_path: &str) -> Result<String, String> {
    let body = FirefoxManifest {
        name: HOST_NAME,
        description: "Farmanullah PC Manager Downloads native messaging host",
        path: host_path,
        kind: "stdio",
        allowed_extensions: [FIREFOX_EXTENSION_ID],
    };
    let json = serde_json::to_string_pretty(&body).map_err(|error| error.to_string())?;
    Ok(format!("{json}\n"))
}

/// Reads back the Chromium extension id from a manifest written by FPM.
#[must_use]
pub fn read_chromium_extension_id(manifest: &str) -> Option<String> {
    if manifest.trim().is_empty() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(manifest).ok()?;
    let origins = value.get("allowed_origins")?.as_array()?;
    if origins.len() != 1 {
        return None;
    }
    let origin = origins[0].as_str()?;
    let stripped = origin.strip_prefix(CHROMIUM_PREFIX)?.strip_suffix('/')?;
    is_chromium_extension_id(stripped).then(|| stripped.to_owned())
}

/// Browser integration status row sent to the `WebView` UI.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserRowPayload {
    /// Browser display name.
    pub browser: &'static str,
    /// Family name (`Chromium` or `Firefox`).
    pub family: &'static str,
    /// HKCU registry key path.
    pub registry_key_path: &'static str,
    /// Target manifest path.
    pub manifest_path: String,
    /// Currently registered value, if any.
    pub registered_value: Option<String>,
    /// True when the registered value matches `manifest_path`.
    pub is_registered: bool,
}

/// Builds the read-only browser integration rows for the current app folder.
#[must_use]
pub fn build_rows(local_app_data: &Path) -> Vec<BrowserRowPayload> {
    TARGETS
        .iter()
        .map(|target| {
            let path = manifest_path(local_app_data, target.family);
            let path_text = path.to_string_lossy().into_owned();
            let family = match target.family {
                BrowserFamily::Chromium => "Chromium",
                BrowserFamily::Firefox => "Firefox",
            };
            BrowserRowPayload {
                browser: target.browser,
                family,
                registry_key_path: target.registry_key_path,
                manifest_path: path_text,
                registered_value: None,
                is_registered: false,
            }
        })
        .collect()
}
