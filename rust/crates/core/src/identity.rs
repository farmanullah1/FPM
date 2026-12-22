// SPDX-License-Identifier: GPL-3.0-or-later
//! Product identity, author details and the `--dev` instance options.

use std::path::{Path, PathBuf};

/// Product identity constants and pure helpers (port of C# `AppInfo`).
///
/// The Rust build keeps the same names as v1 so both builds can be installed side by side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppInfo;

impl AppInfo {
    /// Name shown for the production app.
    pub const PRODUCT_NAME: &'static str = "FPM";
    /// Name shown for `--dev`.
    pub const DEV_PRODUCT_NAME: &'static str = "FPM DEV";
    /// Short product description.
    pub const PRODUCT_SUBTITLE: &'static str = "Windows PC Manager";
    /// Production `AppUserModelID`.
    pub const APP_USER_MODEL_ID: &'static str = "FPM.Desktop.8A4F2C1E";
    /// Dev `AppUserModelID`.
    pub const DEV_APP_USER_MODEL_ID: &'static str = "FPM.Dev.Desktop.8A4F2C1E";
    /// Production single-instance mutex name.
    pub const SINGLE_INSTANCE_MUTEX_NAME: &'static str = "Global\\FPM_SingleInstance_8A4F2C1E";
    /// Dev single-instance mutex name.
    pub const DEV_SINGLE_INSTANCE_MUTEX_NAME: &'static str = "FPM_SingleInstance_DEV_8A4F2C1E";
    /// Data folder name under `%LOCALAPPDATA%`.
    pub const DATA_FOLDER_NAME: &'static str = "FPM";
    /// Value name under the per-user Run key.
    pub const RUN_VALUE_NAME: &'static str = "FPM";
    /// HKCU Run key path.
    pub const RUN_KEY_PATH: &'static str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    /// Registry root path for FPM in HKCU.
    pub const REGISTRY_ROOT_KEY: &'static str = "Software\\FPM";
    /// Legacy data folder name kept for migration.
    pub const LEGACY_DATA_FOLDER_NAME: &'static str = "FarmanullahPCManager";
    /// Legacy mutex name kept for identification.
    pub const LEGACY_SINGLE_INSTANCE_MUTEX_NAME: &'static str =
        "Global\\FarmanullahPCManager_SingleInstance_8A4F2C1E";

    /// Process names FPM must never close or trim.
    pub const PROTECTED_PROCESS_NAMES: &'static [&'static str] = &[
        "MSPCManager",
        "MSPCManagerService",
        "MPCMDRUN",
        "FarmanullahPCManager",
        "FarmanullahPCManager.Helper",
        "FPM",
        "FPM.Helper",
        "System",
        "Idle",
        "Registry",
        "smss",
        "csrss",
        "wininit",
        "winlogon",
        "services",
        "lsass",
        "svchost",
        "dwm",
        "explorer",
        "fontdrvhost",
        "MsMpEng",
        "SecurityHealthService",
        "audiodg",
    ];

    /// Product name for the selected instance mode.
    #[must_use]
    pub const fn product_name(is_dev: bool) -> &'static str {
        if is_dev {
            Self::DEV_PRODUCT_NAME
        } else {
            Self::PRODUCT_NAME
        }
    }

    /// `AppUserModelID` for the selected instance mode.
    #[must_use]
    pub const fn app_user_model_id(is_dev: bool) -> &'static str {
        if is_dev {
            Self::DEV_APP_USER_MODEL_ID
        } else {
            Self::APP_USER_MODEL_ID
        }
    }

    /// Single-instance mutex name for the selected instance mode.
    #[must_use]
    pub const fn single_instance_mutex_name(is_dev: bool) -> &'static str {
        if is_dev {
            Self::DEV_SINGLE_INSTANCE_MUTEX_NAME
        } else {
            Self::SINGLE_INSTANCE_MUTEX_NAME
        }
    }

    /// True for FPM itself, Microsoft PC Manager processes and Windows critical processes.
    ///
    /// Matches C# `AppInfo.IsProtectedProcessName`: empty or blank names return false, FPM
    /// prefixes and `MSPCManager` prefixes are case-insensitive matches, and the fixed list is
    /// compared case-insensitively.
    #[must_use]
    pub fn is_protected_process_name(process_name: Option<&str>) -> bool {
        let Some(name) = process_name.map(str::trim).filter(|name| !name.is_empty()) else {
            return false;
        };
        Self::PROTECTED_PROCESS_NAMES.iter().any(|protected| {
            name.eq_ignore_ascii_case(protected)
                || (protected.starts_with("MSPCManager")
                    && starts_with_ignore_ascii_case(name, "MSPCManager"))
                || (protected.starts_with("FPM") && starts_with_ignore_ascii_case(name, "FPM"))
        })
    }
}

fn starts_with_ignore_ascii_case(value: &str, prefix: &str) -> bool {
    value.len() >= prefix.len()
        && value.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
}

/// Single source of truth for the About page and author links (port of C# `AuthorInfo`).
///
/// [`Self::EMAIL`] is the owner-supplied address; the About page shows the row only when
/// [`Self::is_email_visible`] is true.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthorInfo;

impl AuthorInfo {
    /// Author name.
    pub const NAME: &'static str = "Farmanullah A.";
    /// Author title.
    pub const TITLE: &'static str = "Software Engineer · .NET, React.js & Docker";
    /// Portfolio URL.
    pub const PORTFOLIO: &'static str = "https://farmanullah1.github.io/My-Portfolio";
    /// `LinkedIn` URL.
    pub const LINKEDIN: &'static str = "https://linkedin.com/in/farmanullah-ansari";
    /// GitHub profile URL.
    pub const GITHUB: &'static str = "https://github.com/farmanullah1";
    /// Repository URL.
    pub const REPOSITORY: &'static str = "https://github.com/farmanullah1/FPM";
    /// Public email address supplied by the owner; `None` means the About row is hidden.
    pub const EMAIL: Option<&'static str> = Some("farmanullahansari999@gmail.com");

    /// True when the address is not null or blank; mirrors C# `AuthorInfo.IsEmailVisible`.
    #[must_use]
    pub fn is_email_visible(email: Option<&str>) -> bool {
        email.is_some_and(|value| !value.trim().is_empty())
    }
}

/// Theme forced by `--dev --theme <value>`, without writing settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeOption {
    /// Light theme.
    Light,
    /// Dark theme.
    Dark,
}

/// Options for the separate `--dev` instance (port of C# `DevInstanceOptions`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevInstanceOptions {
    /// Whether `--dev` was present.
    pub is_dev: bool,
    /// Data root for this instance.
    pub data_root: PathBuf,
    /// Mutex name this instance uses.
    pub mutex_name: String,
    /// Pipe suffix this instance uses.
    pub pipe_suffix: String,
    /// `AppUserModelID` this instance uses.
    pub app_user_model_id: String,
    /// Product name this instance uses.
    pub product_name: String,
    /// Optional theme forced by `--theme`, only together with `--dev`.
    pub theme_override: Option<ThemeOption>,
}

impl DevInstanceOptions {
    /// Command-line switch that selects the dev identity.
    pub const SWITCH: &'static str = "--dev";
    /// Command-line switch that selects a theme for a dev instance.
    pub const THEME_SWITCH: &'static str = "--theme";
    /// Suffix added to the production data folder for dev mode.
    pub const DATA_FOLDER_SUFFIX: &'static str = "-dev";
    /// Dev mutex name.
    pub const DEV_MUTEX_NAME: &'static str = "FPM_SingleInstance_DEV_8A4F2C1E";
    /// Dev pipe suffix.
    pub const DEV_PIPE_SUFFIX: &'static str = ".Dev";
    /// Dev `AppUserModelID`.
    pub const DEV_APP_USER_MODEL_ID: &'static str = "FPM.Dev.Desktop.8A4F2C1E";
    /// Dev product name.
    pub const DEV_PRODUCT_NAME: &'static str = "FPM DEV";

    /// Parses the command line using the same rules as the C# oracle.
    #[must_use]
    pub fn parse(args: &[String], default_data_root: &Path) -> Self {
        let is_dev = args
            .iter()
            .any(|argument| argument.eq_ignore_ascii_case(Self::SWITCH));
        if !is_dev {
            return Self {
                is_dev: false,
                data_root: default_data_root.to_path_buf(),
                mutex_name: AppInfo::SINGLE_INSTANCE_MUTEX_NAME.to_owned(),
                pipe_suffix: String::new(),
                app_user_model_id: AppInfo::APP_USER_MODEL_ID.to_owned(),
                product_name: AppInfo::PRODUCT_NAME.to_owned(),
                theme_override: None,
            };
        }

        let root_text = default_data_root.to_string_lossy();
        let trimmed = root_text.trim_end_matches(['\\', '/']);
        let data_root = PathBuf::from(format!("{trimmed}{}", Self::DATA_FOLDER_SUFFIX));
        Self {
            is_dev: true,
            data_root,
            mutex_name: Self::DEV_MUTEX_NAME.to_owned(),
            pipe_suffix: Self::DEV_PIPE_SUFFIX.to_owned(),
            app_user_model_id: Self::DEV_APP_USER_MODEL_ID.to_owned(),
            product_name: Self::DEV_PRODUCT_NAME.to_owned(),
            theme_override: Self::parse_theme(args),
        }
    }

    fn parse_theme(args: &[String]) -> Option<ThemeOption> {
        let pair_count = args.len().saturating_sub(1);
        for index in 0..pair_count {
            let Some(next) = args.get(index + 1) else {
                break;
            };
            if !args
                .get(index)
                .is_some_and(|argument| argument.eq_ignore_ascii_case(Self::THEME_SWITCH))
            {
                continue;
            }
            let lowered = next.to_ascii_lowercase();
            return match lowered.as_str() {
                "light" => Some(ThemeOption::Light),
                "dark" => Some(ThemeOption::Dark),
                _ => None,
            };
        }
        None
    }
}
