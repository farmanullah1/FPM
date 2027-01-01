// SPDX-License-Identifier: GPL-3.0-or-later
//! Default-settings baseline storage, capture and restore helpers.

use std::time::SystemTime;

use fpm_cleanup::format_utc_time;
use fpm_system::HostsFileState;
use serde::{Deserialize, Serialize};

pub(crate) const HTTP_CHOICE: &str =
    r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\http\UserChoice";
pub(crate) const MAIL_CHOICE: &str =
    r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\mailto\UserChoice";
pub(crate) const PDF_CHOICE: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.pdf\UserChoice";
pub(crate) const IMAGE_CHOICE: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.png\UserChoice";
pub(crate) const INTERNET_SETTINGS: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
const BASELINE_KEY: &str = "DefaultSettingsBaseline";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub(crate) struct Baseline {
    pub(crate) browser_prog_id: String,
    pub(crate) pdf_prog_id: String,
    pub(crate) image_prog_id: String,
    pub(crate) mail_prog_id: String,
    pub(crate) proxy_enabled: bool,
    pub(crate) proxy_server: String,
    pub(crate) startup_initialized: bool,
    pub(crate) startup_ids: Vec<String>,
    pub(crate) explorer_tweak_ids: Vec<String>,
    pub(crate) hosts_blocked_domains: i64,
    pub(crate) captured_utc: String,
}

pub(crate) fn load_baseline(settings: &fpm_settings::AppSettings) -> Option<Baseline> {
    settings
        .extra
        .get(BASELINE_KEY)
        .and_then(|value| serde_json::from_value(value.clone()).ok())
}

fn save_baseline(baseline: &Baseline) -> Result<(), String> {
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    let value = serde_json::to_value(baseline).map_err(|error| error.to_string())?;
    settings.extra.insert(BASELINE_KEY.to_owned(), value);
    store.save(&settings).map_err(|error| error.to_string())
}

#[cfg(windows)]
pub(crate) fn read_string(key_path: &str, name: &str) -> String {
    use fpm_win::RegHive;
    fpm_win::registry_string(RegHive::CurrentUser, key_path, name)
        .ok()
        .flatten()
        .unwrap_or_default()
}

#[cfg(not(windows))]
pub(crate) fn read_string(_key_path: &str, _name: &str) -> String {
    String::new()
}

#[cfg(windows)]
pub(crate) fn read_dword(key_path: &str, name: &str) -> u32 {
    use fpm_win::RegHive;
    fpm_win::registry_dword(RegHive::CurrentUser, key_path, name)
        .ok()
        .flatten()
        .unwrap_or(0)
}

#[cfg(not(windows))]
pub(crate) fn read_dword(_key_path: &str, _name: &str) -> u32 {
    0
}

pub(crate) fn read_prog_id(key_path: &str) -> String {
    read_string(key_path, "ProgId")
}

pub(crate) fn startup_ids() -> Vec<String> {
    #[cfg(windows)]
    {
        let mut ids: Vec<String> = Vec::new();
        for app in fpm_system::read_startup_apps() {
            if !ids.contains(&app.id) {
                ids.push(app.id);
            }
        }
        ids
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

pub(crate) fn hosts_blocked_count() -> Result<i64, String> {
    match crate::protection_win::read_hosts() {
        HostsFileState::Count(count) => i64::try_from(count).map_err(|error| error.to_string()),
        HostsFileState::Missing => Ok(0),
        HostsFileState::ReadError(reason) => {
            Err(format!("The hosts file could not be read: {reason}"))
        }
    }
}

pub(crate) fn explorer_changes() -> Vec<(String, String)> {
    let mut store = crate::debloat_state::journal_store(&crate::shell::data_dir());
    let mut latest: Vec<(String, String, String)> = Vec::new();
    for run in store.load_all(20) {
        if run.undone || run.rolled_back {
            continue;
        }
        for entry in run.entries {
            let id_lower = entry.tweak_id.to_ascii_lowercase();
            let title_lower = entry.title.to_ascii_lowercase();
            let matches = id_lower.contains("explorer")
                || id_lower.contains("taskbar")
                || title_lower.contains("explorer")
                || title_lower.contains("taskbar");
            if !matches {
                continue;
            }
            let replace = latest
                .iter()
                .position(|(known, _, _)| known == &entry.tweak_id)
                .is_none_or(|index| latest[index].2 < entry.applied_at_utc);
            if replace {
                latest.retain(|(known, _, _)| known != &entry.tweak_id);
                latest.push((entry.tweak_id, entry.title, entry.applied_at_utc));
            }
        }
    }
    latest
        .into_iter()
        .map(|(id, title, _)| (id, title))
        .collect()
}

pub(crate) fn capture() -> Baseline {
    Baseline {
        browser_prog_id: read_prog_id(HTTP_CHOICE),
        pdf_prog_id: read_prog_id(PDF_CHOICE),
        image_prog_id: read_prog_id(IMAGE_CHOICE),
        mail_prog_id: read_prog_id(MAIL_CHOICE),
        proxy_enabled: read_dword(INTERNET_SETTINGS, "ProxyEnable") != 0,
        proxy_server: read_string(INTERNET_SETTINGS, "ProxyServer"),
        startup_initialized: true,
        startup_ids: startup_ids(),
        explorer_tweak_ids: explorer_changes().into_iter().map(|(id, _)| id).collect(),
        hosts_blocked_domains: hosts_blocked_count().unwrap_or(0),
        captured_utc: format_utc_time(SystemTime::now()),
    }
}

/// Stores the current value of one row as the accepted baseline.
///
/// # Errors
///
/// Returns a message for an unknown row or a failed read or settings save.
pub fn accept(setting_id: &str) -> Result<String, String> {
    let store = crate::shell::settings_store();
    let settings = store.load().settings;
    let mut baseline = load_baseline(&settings).unwrap_or_else(capture);
    let title = match setting_id {
        "browser" => "Default browser",
        "pdf" => "PDF handler",
        "image" => "Image handler",
        "mail" => "Mail handler",
        "proxy" => "Proxy",
        "startup" => "Startup entries",
        "hosts" => "Hosts block",
        "explorer" => "Explorer and taskbar",
        _ => "",
    };
    match setting_id {
        "browser" => baseline.browser_prog_id = read_prog_id(HTTP_CHOICE),
        "pdf" => baseline.pdf_prog_id = read_prog_id(PDF_CHOICE),
        "image" => baseline.image_prog_id = read_prog_id(IMAGE_CHOICE),
        "mail" => baseline.mail_prog_id = read_prog_id(MAIL_CHOICE),
        "proxy" => {
            baseline.proxy_enabled = read_dword(INTERNET_SETTINGS, "ProxyEnable") != 0;
            baseline.proxy_server = read_string(INTERNET_SETTINGS, "ProxyServer");
        }
        "startup" => {
            baseline.startup_ids = startup_ids();
            baseline.startup_initialized = true;
        }
        "hosts" => baseline.hosts_blocked_domains = hosts_blocked_count()?,
        "explorer" => {
            baseline.explorer_tweak_ids =
                explorer_changes().into_iter().map(|(id, _)| id).collect();
        }
        _ => return Err("Unknown default-setting row.".to_owned()),
    }
    baseline.captured_utc = format_utc_time(SystemTime::now());
    save_baseline(&baseline)?;
    Ok(format!("{title} accepted as the current baseline."))
}

/// Restores the current-user proxy values from the accepted baseline.
///
/// # Errors
///
/// Returns a message when no baseline exists or Windows refuses the write.
pub fn restore_proxy() -> Result<String, String> {
    let settings = crate::shell::settings_store().load().settings;
    let Some(baseline) = load_baseline(&settings) else {
        return Err("No accepted baseline exists yet.".to_owned());
    };
    #[cfg(windows)]
    {
        use fpm_win::{RegHive, RegistryData};
        let enable = u32::from(baseline.proxy_enabled);
        fpm_win::registry_write_value(
            RegHive::CurrentUser,
            INTERNET_SETTINGS,
            "ProxyEnable",
            &RegistryData::DWord(enable),
        )
        .map_err(|error| format!("Could not restore the proxy setting: {error}"))?;
        if baseline.proxy_server.trim().is_empty() {
            fpm_win::registry_delete_value(RegHive::CurrentUser, INTERNET_SETTINGS, "ProxyServer")
                .map_err(|error| format!("Could not restore the proxy setting: {error}"))?;
        } else {
            fpm_win::registry_write_value(
                RegHive::CurrentUser,
                INTERNET_SETTINGS,
                "ProxyServer",
                &RegistryData::String(baseline.proxy_server.clone()),
            )
            .map_err(|error| format!("Could not restore the proxy setting: {error}"))?;
        }
        Ok("Proxy settings restored to the accepted baseline.".to_owned())
    }
    #[cfg(not(windows))]
    {
        let _ = baseline;
        Err("Could not restore the proxy setting: only available on Windows.".to_owned())
    }
}
