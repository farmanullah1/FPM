// SPDX-License-Identifier: GPL-3.0-or-later
//! Elevated debloat command adapter for `ApplyTweak`, `RevertTweak` and `DetectTweak`.

#[cfg(windows)]
mod windows {
    use std::path::Path;
    use std::time::Duration;

    use fpm_debloat_win::catalog::load_embedded;
    use fpm_debloat_win::helper::{HelperDebloatCommand, HelperDebloatRequest, handle_debloat};
    use fpm_debloat_win::helper_registry::{FeatureBackend, RegData, RegRoot, RegistryBackend};
    use fpm_debloat_win::model::{DebloatTarget, DebloatUserProfile};
    use fpm_debloat_win::targets::{DebloatHiveApi, resolve};
    use fpm_win::{RegHive, RegistryData};

    use crate::process_runner::run_fixed;
    use crate::protocol::{HelperCommand, HelperRequest, HelperResponse};

    const PROFILE_LIST_PATH: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList";

    struct WindowsRegistry;

    const fn hive(root: RegRoot) -> RegHive {
        match root {
            RegRoot::CurrentUser => RegHive::CurrentUser,
            RegRoot::LocalMachine => RegHive::LocalMachine,
            RegRoot::Users => RegHive::Users,
        }
    }

    fn from_win(data: RegistryData) -> RegData {
        match data {
            RegistryData::DWord(number) => RegData::DWord(number),
            RegistryData::QWord(number) => RegData::QWord(number),
            RegistryData::String(text) => RegData::String(text),
            RegistryData::ExpandString(text) => RegData::ExpandString(text),
            RegistryData::MultiString(items) => RegData::MultiString(items),
            RegistryData::Binary(bytes) => RegData::Binary(bytes),
        }
    }

    fn to_win(data: &RegData) -> RegistryData {
        match data {
            RegData::DWord(number) => RegistryData::DWord(*number),
            RegData::QWord(number) => RegistryData::QWord(*number),
            RegData::String(text) => RegistryData::String(text.clone()),
            RegData::ExpandString(text) => RegistryData::ExpandString(text.clone()),
            RegData::MultiString(items) => RegistryData::MultiString(items.clone()),
            RegData::Binary(bytes) => RegistryData::Binary(bytes.clone()),
        }
    }

    impl RegistryBackend for WindowsRegistry {
        fn read(
            &mut self,
            root: RegRoot,
            subkey: &str,
            name: &str,
        ) -> Result<Option<RegData>, String> {
            fpm_win::registry_read_value(hive(root), subkey, name)
                .map(|value| value.map(from_win))
                .map_err(|error| error.to_string())
        }

        fn write(
            &mut self,
            root: RegRoot,
            subkey: &str,
            name: &str,
            data: &RegData,
        ) -> Result<(), String> {
            fpm_win::registry_write_value(hive(root), subkey, name, &to_win(data))
                .map_err(|error| error.to_string())
        }

        fn delete_value(&mut self, root: RegRoot, subkey: &str, name: &str) -> Result<(), String> {
            fpm_win::registry_delete_value(hive(root), subkey, name)
                .map_err(|error| error.to_string())
        }
    }

    struct WindowsFeatures;

    impl FeatureBackend for WindowsFeatures {
        fn is_enabled(&mut self, name: &str) -> Result<bool, String> {
            let feature = format!("/featurename:{name}");
            let outcome = run_fixed(
                "dism.exe",
                &["/online", "/get-featureinfo", feature.as_str()],
                Duration::from_secs(120),
                false,
            );
            if !outcome.started {
                return Err("Windows did not start DISM.".to_owned());
            }
            if outcome.timed_out {
                return Err(format!("DISM /get-featureinfo {name} timed out."));
            }
            let combined = format!("{}{}", outcome.stdout, outcome.stderr).to_lowercase();
            Ok(combined.contains("state : enabled"))
        }

        fn set_enabled(&mut self, name: &str, enable: bool) -> Result<(), String> {
            let verb = if enable {
                "/enable-feature"
            } else {
                "/disable-feature"
            };
            let feature = format!("/featurename:{name}");
            let outcome = run_fixed(
                "dism.exe",
                &["/online", verb, feature.as_str(), "/all", "/norestart"],
                Duration::from_secs(120),
                true,
            );
            if !outcome.started {
                return Err("Windows did not start DISM.".to_owned());
            }
            let code = outcome.exit_code.unwrap_or(1);
            if outcome.timed_out || (code != 0 && code != 3010) {
                return Err(format!("DISM {verb} {name} failed with exit code {code}."));
            }
            Ok(())
        }
    }

    struct WindowsHiveApi;

    impl DebloatHiveApi for WindowsHiveApi {
        fn is_loaded(&mut self, mount_key: &str) -> bool {
            fpm_win::registry_any_key_exists(RegHive::Users, mount_key).unwrap_or(false)
        }

        fn load(&mut self, mount_key: &str, hive_file: &str) -> Result<(), String> {
            fpm_win::registry_load_hive(mount_key, hive_file).map_err(|error| {
                format!(
                    "RegLoadKey failed for {mount_key} with error {}.",
                    error.os_code().unwrap_or(0)
                )
            })
        }

        fn unload(&mut self, mount_key: &str) -> Result<(), String> {
            fpm_win::registry_unload_hive(mount_key).map_err(|error| {
                format!(
                    "RegUnloadKey failed for {mount_key} with error {} after retries.",
                    error.os_code().unwrap_or(0)
                )
            })
        }
    }

    fn resolve_target(token: &str, current_sid: &str) -> Result<DebloatTarget, String> {
        let mut profiles = Vec::new();
        let sids =
            fpm_win::registry_subkeys(RegHive::LocalMachine, PROFILE_LIST_PATH).unwrap_or_default();
        for sid in sids {
            if ["S-1-5-18", "S-1-5-19", "S-1-5-20"]
                .iter()
                .any(|system| sid.eq_ignore_ascii_case(system))
            {
                continue;
            }
            let key = format!("{PROFILE_LIST_PATH}\\{sid}");
            let path = fpm_win::registry_string(RegHive::LocalMachine, &key, "ProfileImagePath")
                .ok()
                .flatten()
                .unwrap_or_default();
            if path.trim().is_empty() || !Path::new(&path).is_dir() {
                continue;
            }
            let name = Path::new(&path)
                .file_name()
                .map_or_else(String::new, |part| part.to_string_lossy().into_owned());
            profiles.push(DebloatUserProfile {
                name,
                sid: sid.clone(),
                profile_path: path,
                is_loaded: fpm_win::registry_any_key_exists(RegHive::Users, &sid).unwrap_or(false),
                is_current_user: sid.eq_ignore_ascii_case(current_sid),
            });
        }

        let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
        let default_hive = format!("{drive}\\Users\\Default\\NTUSER.DAT");
        let os_build = i64::from(fpm_win::os_build_number().unwrap_or(0));
        let resolution = resolve(
            Some(token),
            &profiles,
            current_sid,
            os_build,
            Some(&default_hive),
        );
        resolution.target.ok_or(resolution.message)
    }

    /// Handles one debloat helper request through the shared crate logic and Windows adapters.
    pub fn handle(request: &HelperRequest, log: &mut dyn FnMut(&str)) -> HelperResponse {
        let command = match request.command {
            HelperCommand::DetectTweak => HelperDebloatCommand::Detect,
            HelperCommand::ApplyTweak => HelperDebloatCommand::Apply,
            HelperCommand::RevertTweak => HelperDebloatCommand::Revert,
            other => {
                return HelperResponse::failure(
                    request,
                    format!("Unsupported debloat command {}.", other.name()),
                );
            }
        };
        let catalog = match load_embedded() {
            Ok(catalog) => catalog,
            Err(error) => return HelperResponse::failure(request, error),
        };
        let current_sid = fpm_win::current_user_sid().unwrap_or_default();
        let debloat_request = HelperDebloatRequest {
            command,
            tweak_id: &request.tweak_id,
            restore: &request.restore,
        };
        let mut registry = WindowsRegistry;
        let mut features = WindowsFeatures;
        let mut hive = WindowsHiveApi;
        let outcome = handle_debloat(
            &catalog,
            &debloat_request,
            || resolve_target(&request.target_user, &current_sid),
            &mut registry,
            &mut features,
            &mut hive,
            log,
        );
        HelperResponse {
            success: outcome.success,
            cancelled: outcome.cancelled,
            rolled_back: outcome.rolled_back,
            detected: outcome.detected,
            message: outcome.message,
            request_id: request.request_id.clone(),
            values: outcome.values,
            target_user: outcome.target_user,
            ..HelperResponse::default()
        }
    }
}

/// Handles one debloat helper request; on non-Windows platforms it reports unavailable.
#[cfg(windows)]
pub fn handle_request(
    request: &crate::protocol::HelperRequest,
    log: &mut dyn FnMut(&str),
) -> crate::protocol::HelperResponse {
    windows::handle(request, log)
}

/// Handles one debloat helper request; on non-Windows platforms it reports unavailable.
#[cfg(not(windows))]
pub fn handle_request(
    request: &crate::protocol::HelperRequest,
    _log: &mut dyn FnMut(&str),
) -> crate::protocol::HelperResponse {
    crate::protocol::HelperResponse::failure(
        request,
        "The Windows debloat helper is unavailable on this platform.",
    )
}
