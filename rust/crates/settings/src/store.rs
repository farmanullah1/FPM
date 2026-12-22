// SPDX-License-Identifier: GPL-3.0-or-later
//! Schema-aware settings store with alpha folder isolation.

use std::fs;
use std::path::{Path, PathBuf};

use fpm_alpha::alpha_data_dir;
use fpm_core::AppInfo;

use crate::{
    AppSettings, CURRENT_SCHEMA_VERSION, LoadNotice, LoadedSettings, SettingsError,
    read_schema_version, try_upgrade_file,
};

/// File name inside an FPM data folder.
pub const SETTINGS_FILE_NAME: &str = "settings.json";

/// Which data folder a [`SettingsStore`] reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsTarget {
    /// Stable v1/v2 data folder (`%LOCALAPPDATA%\FPM`).
    Stable {
        /// Path to `%LOCALAPPDATA%`.
        local_app_data: PathBuf,
    },
    /// Legacy data folder (`%LOCALAPPDATA%\FarmanullahPCManager`).
    Legacy {
        /// Path to `%LOCALAPPDATA%`.
        local_app_data: PathBuf,
    },
    /// Isolated alpha build data folder (`%LOCALAPPDATA%\FPM Alpha`).
    Alpha {
        /// Path to `%LOCALAPPDATA%`.
        local_app_data: PathBuf,
    },
    /// Explicit folder (for isolated tests or portable mode).
    Custom {
        /// Directory containing `settings.json`.
        dir: PathBuf,
    },
}

impl SettingsTarget {
    /// Resolves the data directory for this target.
    #[must_use]
    pub fn data_dir(&self) -> PathBuf {
        match self {
            Self::Stable { local_app_data } => local_app_data.join(AppInfo::DATA_FOLDER_NAME),
            Self::Legacy { local_app_data } => {
                local_app_data.join(AppInfo::LEGACY_DATA_FOLDER_NAME)
            }
            Self::Alpha { local_app_data } => alpha_data_dir(local_app_data),
            Self::Custom { dir } => dir.clone(),
        }
    }

    /// Resolves the `settings.json` path for this target.
    #[must_use]
    pub fn settings_path(&self) -> PathBuf {
        self.data_dir().join(SETTINGS_FILE_NAME)
    }
}

/// Reads and writes `settings.json` for a single [`SettingsTarget`].
#[derive(Debug, Clone)]
pub struct SettingsStore {
    target: SettingsTarget,
}

impl SettingsStore {
    /// Creates a store bound to `target`.
    #[must_use]
    pub fn new(target: SettingsTarget) -> Self {
        Self { target }
    }

    /// Returns the store's target.
    #[must_use]
    pub fn target(&self) -> &SettingsTarget {
        &self.target
    }

    /// Returns the resolved data directory.
    #[must_use]
    pub fn data_dir(&self) -> PathBuf {
        self.target.data_dir()
    }

    /// Returns the resolved `settings.json` path.
    #[must_use]
    pub fn settings_path(&self) -> PathBuf {
        self.target.settings_path()
    }

    /// Loads `settings.json` without ever overwriting a newer schema or corrupt file.
    #[must_use]
    pub fn load(&self) -> LoadedSettings {
        let path = self.settings_path();
        if !path.exists() {
            let settings = AppSettings {
                onboarding_completed: false,
                ..AppSettings::default()
            };
            return LoadedSettings {
                settings,
                is_first_run: true,
                notice: None,
            };
        }

        let Ok(json) = fs::read_to_string(&path) else {
            return LoadedSettings {
                settings: AppSettings::default(),
                is_first_run: false,
                notice: Some(LoadNotice::CorruptFile),
            };
        };

        let version = read_schema_version(&json);
        if version > CURRENT_SCHEMA_VERSION {
            return LoadedSettings {
                settings: AppSettings::default(),
                is_first_run: false,
                notice: Some(LoadNotice::NewerSchema { found: version }),
            };
        }
        if version < 0 {
            return LoadedSettings {
                settings: AppSettings::default(),
                is_first_run: false,
                notice: Some(LoadNotice::CorruptFile),
            };
        }

        let Ok(mut settings) = serde_json::from_str::<AppSettings>(&json) else {
            return LoadedSettings {
                settings: AppSettings::default(),
                is_first_run: false,
                notice: Some(LoadNotice::CorruptFile),
            };
        };

        settings.schema_version = CURRENT_SCHEMA_VERSION;
        let mut notice = None;

        if version < CURRENT_SCHEMA_VERSION {
            let serialized = serde_json::to_string_pretty(&settings);
            let upgraded = match serialized {
                Ok(text) => try_upgrade_file(&path, version, |p| {
                    write_atomic(p, text.as_bytes()).map_err(|e| e.to_string())
                }),
                Err(source) => Err(SettingsError::Json { source }),
            };
            if upgraded.is_err() {
                notice = Some(LoadNotice::UpgradeFailed);
            }
        }

        LoadedSettings {
            settings,
            is_first_run: false,
            notice,
        }
    }

    /// Saves `settings` into this store's own folder.
    ///
    /// Refuses to overwrite an existing file whose schema version is newer than
    /// [`CURRENT_SCHEMA_VERSION`].
    ///
    /// # Errors
    ///
    /// Returns [`SettingsError::NewerSchemaOnDisk`] if a newer schema file exists at the target,
    /// [`SettingsError::Json`] if serialization fails, or [`SettingsError::Io`] on disk errors.
    pub fn save(&self, settings: &AppSettings) -> Result<(), SettingsError> {
        let dir = self.data_dir();
        let path = dir.join(SETTINGS_FILE_NAME);

        if path.exists()
            && let Ok(existing) = fs::read_to_string(&path)
        {
            let found = read_schema_version(&existing);
            if found > CURRENT_SCHEMA_VERSION {
                return Err(SettingsError::NewerSchemaOnDisk {
                    found,
                    supported: CURRENT_SCHEMA_VERSION,
                    path,
                });
            }
        }

        fs::create_dir_all(&dir).map_err(|source| SettingsError::Io {
            path: dir.clone(),
            source,
        })?;

        let json = serde_json::to_string_pretty(settings)
            .map_err(|source| SettingsError::Json { source })?;
        write_atomic(&path, json.as_bytes())
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), SettingsError> {
    let mut temp_os = path.as_os_str().to_os_string();
    temp_os.push(".tmp");
    let temp = PathBuf::from(temp_os);

    fs::write(&temp, bytes).map_err(|source| SettingsError::Io {
        path: temp.clone(),
        source,
    })?;
    if let Err(source) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(SettingsError::Io {
            path: path.to_path_buf(),
            source,
        });
    }
    Ok(())
}
