// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only local profile and target resolution for the Debloat page and CLI (card V10-R4-06).
//!
//! Reads `ProfileList` and checks which HKU hives are loaded. No hive is opened or mounted here;
//! the elevated helper performs the typed target resolution again for every command.

use std::path::Path;

use fpm_debloat_win::model::{DebloatTargetResolution, DebloatUserProfile};
use fpm_debloat_win::targets::resolve;

const PROFILE_LIST_PATH: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList";
const SYSTEM_SIDS: [&str; 3] = ["S-1-5-18", "S-1-5-19", "S-1-5-20"];

/// Returns the current Windows build and whether it is Windows 11.
#[must_use]
pub fn os_info() -> (i64, bool) {
    #[cfg(windows)]
    let build = i64::from(fpm_win::os_build_number().unwrap_or(0));
    #[cfg(not(windows))]
    let build = 0_i64;
    (build, build >= 22000)
}

/// Returns the current user's SID, or empty text when unavailable.
#[must_use]
pub fn current_sid() -> String {
    #[cfg(windows)]
    {
        fpm_win::current_user_sid().unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        String::new()
    }
}

/// Lists local profiles without secrets, sorted current first then name.
#[must_use]
pub fn read_profiles() -> Vec<DebloatUserProfile> {
    #[cfg(windows)]
    {
        use fpm_win::RegHive;

        let current = current_sid();
        let mut profiles = Vec::new();
        let sids =
            fpm_win::registry_subkeys(RegHive::LocalMachine, PROFILE_LIST_PATH).unwrap_or_default();
        for sid in sids {
            if SYSTEM_SIDS
                .iter()
                .any(|system| sid.eq_ignore_ascii_case(system))
            {
                continue;
            }
            let subkey = format!("{PROFILE_LIST_PATH}\\{sid}");
            let Ok(Some(path)) =
                fpm_win::registry_string(RegHive::LocalMachine, &subkey, "ProfileImagePath")
            else {
                continue;
            };
            if path.trim().is_empty() || !Path::new(&path).is_dir() {
                continue;
            }
            let name = Path::new(&path)
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or(&path)
                .to_owned();
            let is_loaded = fpm_win::registry_any_key_exists(RegHive::Users, &sid).unwrap_or(false);
            profiles.push(DebloatUserProfile {
                name,
                is_loaded,
                is_current_user: !current.is_empty() && sid.eq_ignore_ascii_case(&current),
                profile_path: path,
                sid,
            });
        }
        profiles.sort_by(|left, right| {
            right
                .is_current_user
                .cmp(&left.is_current_user)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        });
        profiles
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// Resolves one client target token with the same oracle rules as the helper.
#[must_use]
pub fn resolve_target(token: &str) -> DebloatTargetResolution {
    let profiles = read_profiles();
    let (build, _) = os_info();
    resolve(Some(token), &profiles, &current_sid(), build, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_current_user_needs_no_machine_data() {
        let resolved = resolve_target("current");
        assert!(resolved.target.is_some());
        let target = resolved.target.expect("current target");
        assert_eq!(target.display_name, "This account");
        assert_eq!(target.warning, "Changes apply to your signed-in account.");
    }

    #[test]
    fn resolve_unknown_token_reports_the_oracle_message() {
        let resolved = resolve_target("this-profile-does-not-exist-9f8e7d");
        assert!(resolved.target.is_none());
        assert!(resolved.message.starts_with("No local profile matches"));
    }
}
