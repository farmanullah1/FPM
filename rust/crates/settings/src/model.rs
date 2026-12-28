// SPDX-License-Identifier: GPL-3.0-or-later
//! Settings data model compatible with C# `PCManager.Core.Models.AppSettings`.
//!
//! Unknown JSON fields are preserved verbatim via `#[serde(flatten)]` so neither C# nor future
//! Rust builds lose data on round trip.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::CURRENT_SCHEMA_VERSION;

/// Theme mode stored in `settings.json` (matches C# `ThemeOption` integer values).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemeMode {
    /// Product default theme (`0`).
    Default = 0,
    /// Light theme (`1`).
    Light = 1,
    /// Dark theme (`2`).
    Dark = 2,
    /// Follow the operating system (`3`).
    #[default]
    System = 3,
}

impl Serialize for ThemeMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for ThemeMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::Number(num) => match num.as_i64() {
                Some(0) => Ok(Self::Default),
                Some(1) => Ok(Self::Light),
                Some(2) => Ok(Self::Dark),
                _ => Ok(Self::System),
            },
            Value::String(s) => match s.to_ascii_lowercase().as_str() {
                "default" => Ok(Self::Default),
                "light" => Ok(Self::Light),
                "dark" => Ok(Self::Dark),
                _ => Ok(Self::System),
            },
            _ => Ok(Self::System),
        }
    }
}

/// Temperature display unit stored in settings (C# `TemperatureUnit`: 0 Celsius, 1 Fahrenheit).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TemperatureUnit {
    /// Degrees Celsius (`0`).
    #[default]
    Celsius = 0,
    /// Degrees Fahrenheit (`1`).
    Fahrenheit = 1,
}

impl TemperatureUnit {
    /// Returns true when Fahrenheit is selected.
    #[must_use]
    pub const fn is_fahrenheit(self) -> bool {
        matches!(self, Self::Fahrenheit)
    }
}

impl Serialize for TemperatureUnit {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for TemperatureUnit {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::Number(num) => Ok(match num.as_i64() {
                Some(1) => Self::Fahrenheit,
                _ => Self::Celsius,
            }),
            Value::String(text) => Ok(match text.to_ascii_lowercase().as_str() {
                "fahrenheit" | "f" => Self::Fahrenheit,
                _ => Self::Celsius,
            }),
            _ => Ok(Self::Celsius),
        }
    }
}

/// UI spacing density stored in settings (C# `UiDensity`: 0 Standard, 1 Compact, 2 Roomy).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Density {
    /// Standard spacing (`0`).
    #[default]
    Standard = 0,
    /// Compact spacing (`1`).
    Compact = 1,
    /// Roomy spacing (`2`, Rust port v2.0.0).
    Roomy = 2,
}

impl Density {
    /// Lower-case token name (`compact`, `standard`, `roomy`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Compact => "compact",
            Self::Roomy => "roomy",
        }
    }

    /// Parses a lower-case density name; `None` for an unknown value.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "standard" => Some(Self::Standard),
            "compact" => Some(Self::Compact),
            "roomy" => Some(Self::Roomy),
            _ => None,
        }
    }
}

impl Serialize for Density {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for Density {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::Number(num) => match num.as_i64() {
                Some(1) => Ok(Self::Compact),
                Some(2) => Ok(Self::Roomy),
                _ => Ok(Self::Standard),
            },
            Value::String(text) => Ok(Self::parse(&text.to_ascii_lowercase()).unwrap_or_default()),
            _ => Ok(Self::Standard),
        }
    }
}

/// How Boost treats temporary files, matching C# `TempConsentChoice` (`Ask=0`, `SafeOnly=1`,
/// `Never=2`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BoostTempConsent {
    /// Ask inline on the next Boost that could release files (`0`).
    #[default]
    Ask = 0,
    /// Release Safe-tier user temp files without asking (`1`).
    SafeOnly = 1,
    /// Never release temporary files from Boost (`2`).
    Never = 2,
}

impl BoostTempConsent {
    /// Parses a C# enum name; `None` for an unknown value.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "Ask" => Some(Self::Ask),
            "SafeOnly" => Some(Self::SafeOnly),
            "Never" => Some(Self::Never),
            _ => None,
        }
    }
}

impl Serialize for BoostTempConsent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for BoostTempConsent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::Number(num) => match num.as_i64() {
                Some(1) => Ok(Self::SafeOnly),
                Some(2) => Ok(Self::Never),
                _ => Ok(Self::Ask),
            },
            Value::String(text) => Ok(Self::parse(&text).unwrap_or_default()),
            _ => Ok(Self::Ask),
        }
    }
}

/// Persistent user settings matching C# `AppSettings` (`PascalCase` JSON keys).
///
/// Any keys not modeled here are stored in [`Self::extra`] and written back unchanged.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct AppSettings {
    /// Schema version of the settings document (`1` for the current shape).
    pub schema_version: i32,
    /// Selected visual theme.
    pub theme: ThemeMode,
    /// Automatically refresh the process list.
    pub auto_refresh_process_list: bool,
    /// Large-file scan threshold in bytes.
    pub large_file_threshold_bytes: i64,
    /// Mirror of the HKCU Run value.
    pub start_with_windows: bool,
    /// Automatically trim memory when load passes the threshold.
    pub smart_boost_enabled: bool,
    /// How Boost treats temporary files after the first inline answer.
    pub boost_temp_consent: BoostTempConsent,
    /// Memory load percentage that triggers Smart Boost.
    pub smart_boost_threshold_percent: i32,
    /// Show the always-on-top floating toolbar pill.
    pub show_floating_toolbar: bool,
    /// Show the tip card on Home.
    pub show_home_tips: bool,
    /// Reopen the last page on launch.
    pub remember_last_page: bool,
    /// Navigation key of the last open page.
    pub last_page_key: String,
    /// Closing the main window hides it to the tray.
    pub close_to_tray: bool,
    /// Restore toolbar-only mode at sign-in.
    pub restore_toolbar_at_sign_in: bool,
    /// Follow the main window across virtual desktops.
    pub main_window_follow_desktops: bool,
    /// Keep the floating toolbar on the active virtual desktop.
    pub toolbar_follow_desktops: bool,
    /// Floating toolbar opacity (`0.6..=1.0`).
    pub toolbar_opacity: f64,
    /// Keep the floating toolbar always on top.
    pub toolbar_topmost: bool,
    /// Days a quarantined file is kept before eviction.
    pub quarantine_retention_days: i32,
    /// Maximum total quarantine size in bytes.
    pub quarantine_max_bytes: i64,
    /// Quarantine cleaned files by default.
    pub cleanup_quarantine_by_default: bool,
    /// Request a System Restore point before cleaning.
    pub cleanup_create_restore_point: bool,
    /// Alert threshold for AI agent caches in bytes.
    pub agent_cache_budget_bytes: i64,
    /// Active UI language code.
    pub language: String,
    /// Local usage tracking toggle.
    pub usage_tracking_enabled: bool,
    /// Reduced-motion preference.
    pub reduce_motion: bool,
    /// Temperature display unit (°C or °F).
    pub temperature_unit: TemperatureUnit,
    /// Global hotkey toggle.
    pub global_hotkey_enabled: bool,
    /// Show startup splash screen.
    pub show_splash: bool,
    /// First-run onboarding completion flag.
    pub onboarding_completed: bool,
    /// Audio Guard feature gate (off by default).
    pub audio_guard_enabled: bool,
    /// Windows debloat feature gate (off by default).
    pub windows_debloat_enabled: bool,
    /// Android debloat feature gate (off by default).
    pub android_debloat_enabled: bool,
    /// Downloads Videos feature gate (off by default).
    pub downloads_videos_enabled: bool,
    /// Downloads Torrents feature gate (off by default).
    pub downloads_torrents_enabled: bool,
    /// Downloads Local API feature gate (off by default).
    pub downloads_local_api_enabled: bool,
    /// Downloads MCP server feature gate (off by default).
    pub downloads_mcp_enabled: bool,
    /// Text selection toolbar feature gate (off by default).
    pub text_selection_toolbar_enabled: bool,
    /// Explicit feature-registry choices (`fpm-features`), keyed by feature id.
    pub feature_choices: BTreeMap<String, bool>,
    /// True after the first-run feature chooser was completed or skipped.
    pub feature_chooser_seen: bool,
    /// Accent colour as `#RRGGBB` (Appearance page, gate-checked before saving).
    pub accent_color: String,
    /// Spacing density (compact, standard, roomy).
    pub density: Density,
    /// Font scale percentage (`80..=150`, default `100`).
    pub font_scale_percent: u16,
    /// Default/last main-window width in logical pixels.
    pub main_window_width: f64,
    /// Default/last main-window height in logical pixels.
    pub main_window_height: f64,
    /// Last main-window X position in logical pixels (`None` = centered).
    pub main_window_left: Option<f64>,
    /// Last main-window Y position in logical pixels (`None` = centered).
    pub main_window_top: Option<f64>,
    /// Start (or last was) maximised.
    pub main_window_maximized: bool,
    /// Restore the last window size and position on launch.
    pub remember_window_position: bool,
    /// True after the Startup page recorded its first startup-entry baseline.
    pub startup_baseline_initialized: bool,
    /// Startup entry ids recorded in the baseline; entries added later are marked New.
    pub startup_baseline_ids: Vec<String>,
    /// UTC timestamp of the last completed health check (ISO 8601), when one finished.
    pub last_health_check_utc: Option<String>,
    /// Verdict title of the last completed health check.
    pub last_health_check_title: String,
    /// Verdict badge/status of the last completed health check.
    pub last_health_check_status: String,
    /// Speed-test endpoint URL (`NetworkSpeedTestService` validation).
    pub speed_test_endpoint: String,
    /// Unknown or future fields preserved verbatim across round trips.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            theme: ThemeMode::System,
            auto_refresh_process_list: true,
            large_file_threshold_bytes: 100 * 1024 * 1024,
            start_with_windows: false,
            smart_boost_enabled: true,
            boost_temp_consent: BoostTempConsent::Ask,
            smart_boost_threshold_percent: 75,
            show_floating_toolbar: false,
            show_home_tips: true,
            remember_last_page: true,
            last_page_key: "home".to_owned(),
            close_to_tray: true,
            restore_toolbar_at_sign_in: true,
            main_window_follow_desktops: false,
            toolbar_follow_desktops: true,
            toolbar_opacity: 1.0,
            toolbar_topmost: true,
            quarantine_retention_days: 7,
            quarantine_max_bytes: 2 * 1024 * 1024 * 1024,
            cleanup_quarantine_by_default: true,
            cleanup_create_restore_point: true,
            agent_cache_budget_bytes: 2 * 1024 * 1024 * 1024,
            language: "en".to_owned(),
            usage_tracking_enabled: true,
            reduce_motion: false,
            temperature_unit: TemperatureUnit::Celsius,
            global_hotkey_enabled: true,
            show_splash: true,
            onboarding_completed: true,
            audio_guard_enabled: false,
            windows_debloat_enabled: false,
            android_debloat_enabled: false,
            downloads_videos_enabled: false,
            downloads_torrents_enabled: false,
            downloads_local_api_enabled: false,
            downloads_mcp_enabled: false,
            text_selection_toolbar_enabled: false,
            feature_choices: BTreeMap::new(),
            feature_chooser_seen: false,
            accent_color: "#F5A300".to_owned(),
            density: Density::Standard,
            font_scale_percent: 100,
            main_window_width: 1100.0,
            main_window_height: 720.0,
            main_window_left: None,
            main_window_top: None,
            main_window_maximized: false,
            remember_window_position: true,
            startup_baseline_initialized: false,
            startup_baseline_ids: Vec::new(),
            last_health_check_utc: None,
            last_health_check_title: String::new(),
            last_health_check_status: String::new(),
            speed_test_endpoint: "https://speed.cloudflare.com/__down?bytes=10000000".to_owned(),
            extra: BTreeMap::new(),
        }
    }
}

/// Non-fatal notice produced while loading `settings.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LoadNotice {
    /// The file on disk was written by a newer schema version and was left untouched.
    NewerSchema {
        /// Schema version found in the file.
        found: i32,
    },
    /// A legacy file was read, but upgrading it on disk failed.
    UpgradeFailed,
    /// The file could not be read or parsed; defaults are in use and the file was left untouched.
    CorruptFile,
}

/// Result of loading settings from a [`crate::SettingsStore`].
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedSettings {
    /// Loaded settings, or defaults on missing/newer/corrupt files.
    pub settings: AppSettings,
    /// True when `settings.json` did not exist yet.
    pub is_first_run: bool,
    /// Optional non-fatal notice to surface in Settings.
    pub notice: Option<LoadNotice>,
}
