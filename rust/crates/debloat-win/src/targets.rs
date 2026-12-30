// SPDX-License-Identifier: GPL-3.0-or-later
//! Typed target resolution and hive load/unload scope, matching `DebloatTargets.cs`.

use std::path::Path;

use crate::model::{DebloatTarget, DebloatTargetKind, DebloatTargetResolution, DebloatUserProfile};

/// Resolves a client token against the machine's local profile list.
#[must_use]
pub fn resolve(
    token: Option<&str>,
    profiles: &[DebloatUserProfile],
    current_sid: &str,
    os_build: i64,
    default_hive_file: Option<&str>,
) -> DebloatTargetResolution {
    let value = token.unwrap_or("").trim();

    if value.is_empty()
        || value.eq_ignore_ascii_case("current")
        || value.eq_ignore_ascii_case(current_sid)
    {
        return current_target();
    }

    if value.eq_ignore_ascii_case("default") {
        if os_build < 10240 {
            return failed("The Default user hive is only available on Windows 10 or newer.");
        }
        let hive = default_hive_file.map_or_else(
            || {
                let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
                format!("{drive}\\Users\\Default\\NTUSER.DAT")
            },
            str::to_owned,
        );
        return ok(DebloatTarget {
            token: "default".to_owned(),
            kind: DebloatTargetKind::DefaultUser,
            display_name: "Default user (sysprep)".to_owned(),
            mount_root: "HKU\\FPM_Default".to_owned(),
            needs_load: true,
            hive_file: Some(hive),
            warning:
                "SYSPREP TARGET: this changes the profile Windows copies to every new account. \
                Use only while preparing an image; the helper unloads the hive when it finishes."
                    .to_owned(),
        });
    }

    let lookup = if value
        .get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("user:"))
    {
        value.get(5..).unwrap_or("").trim()
    } else if value
        .get(..4)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("sid:"))
    {
        value.get(4..).unwrap_or("").trim()
    } else {
        value
    };

    if lookup.is_empty() || lookup.encode_utf16().count() > 120 {
        return failed("Choose a local profile name or SID.");
    }

    let Some(profile) = profiles.iter().find(|candidate| {
        candidate.sid.eq_ignore_ascii_case(lookup) || candidate.name.eq_ignore_ascii_case(lookup)
    }) else {
        return failed(&format!(
            "No local profile matches '{lookup}'. Refresh the profile list and try again."
        ));
    };

    if profile.sid.eq_ignore_ascii_case(current_sid) || profile.is_current_user {
        return current_target();
    }
    if !is_valid_sid(&profile.sid) {
        return failed("That profile has an invalid SID.");
    }
    if profile.is_loaded {
        return ok(DebloatTarget {
            token: format!("sid:{}", profile.sid),
            kind: DebloatTargetKind::OtherUser,
            display_name: format!("{} (signed in, live hive)", profile.name),
            mount_root: format!("HKU\\{}", profile.sid),
            needs_load: false,
            hive_file: None,
            warning: "This account is signed in. FPM uses its live hive; changes take effect immediately."
                .to_owned(),
        });
    }

    ok(DebloatTarget {
        token: format!("sid:{}", profile.sid),
        kind: DebloatTargetKind::OtherUser,
        display_name: profile.name.clone(),
        mount_root: format!("HKU\\FPM_{}", profile.sid.replace('-', "")),
        needs_load: true,
        hive_file: Some(format!("{}\\NTUSER.DAT", profile.profile_path)),
        warning: format!(
            "Offline profile: the helper loads {}'s NTUSER.DAT, applies the tweaks, and unloads it in a finally block.",
            profile.name
        ),
    })
}

fn current_target() -> DebloatTargetResolution {
    ok(DebloatTarget {
        token: "current".to_owned(),
        kind: DebloatTargetKind::CurrentUser,
        display_name: "This account".to_owned(),
        mount_root: "HKCU".to_owned(),
        needs_load: false,
        hive_file: None,
        warning: "Changes apply to your signed-in account.".to_owned(),
    })
}

fn ok(target: DebloatTarget) -> DebloatTargetResolution {
    DebloatTargetResolution {
        target: Some(target),
        message: String::new(),
    }
}

fn failed(message: &str) -> DebloatTargetResolution {
    DebloatTargetResolution {
        target: None,
        message: message.to_owned(),
    }
}

fn is_valid_sid(sid: &str) -> bool {
    let Some(rest) = sid.strip_prefix("S-1-") else {
        return false;
    };
    !rest.is_empty()
        && rest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'-')
}

/// Thin seam over `RegLoadKey`/`RegUnloadKey`.
pub trait DebloatHiveApi {
    /// True when the mount key is already loaded.
    fn is_loaded(&mut self, mount_key: &str) -> bool;
    /// Loads a hive file under the mount key.
    ///
    /// # Errors
    ///
    /// Returns the platform error text when loading fails.
    fn load(&mut self, mount_key: &str, hive_file: &str) -> Result<(), String>;
    /// Unloads the mount key.
    ///
    /// # Errors
    ///
    /// Returns the platform error text when unloading fails.
    fn unload(&mut self, mount_key: &str) -> Result<(), String>;
}

/// Loaded hive that must be unloaded after the command.
pub struct DebloatHiveScope<'a> {
    api: &'a mut dyn DebloatHiveApi,
    mount_key: String,
    loaded: bool,
    unload_error: Option<String>,
}

impl<'a> DebloatHiveScope<'a> {
    /// Loads the target hive when needed.
    ///
    /// # Errors
    ///
    /// Returns the same refusal messages as the C# oracle.
    pub fn acquire(
        api: &'a mut dyn DebloatHiveApi,
        target: &DebloatTarget,
    ) -> Result<Option<Self>, String> {
        if !target.needs_load {
            return Ok(None);
        }
        let mount_root_lower = target.mount_root.to_ascii_lowercase();
        let Some(mount_key) = target.mount_root.get(4..) else {
            return Err("An offline target must mount under HKU.".to_owned());
        };
        if !mount_root_lower.starts_with("hku\\") {
            return Err("An offline target must mount under HKU.".to_owned());
        }
        let mount_key = mount_key.to_owned();
        if api.is_loaded(&mount_key) {
            return Err(format!(
                "The hive {} is already loaded. Unload it before trying again.",
                target.mount_root
            ));
        }
        let Some(hive_file) = target.hive_file.as_deref() else {
            return Err(format!(
                "The profile hive was not found: {}",
                target.hive_file.as_deref().unwrap_or("")
            ));
        };
        if hive_file.trim().is_empty() || !Path::new(hive_file).is_file() {
            return Err(format!("The profile hive was not found: {hive_file}"));
        }
        api.load(&mount_key, hive_file)?;
        Ok(Some(Self {
            api,
            mount_key,
            loaded: true,
            unload_error: None,
        }))
    }

    /// Unloads the hive if it was loaded; repeated calls are safe.
    pub fn dispose(&mut self) -> Option<String> {
        if !self.loaded {
            return self.unload_error.clone();
        }
        self.loaded = false;
        if let Err(error) = self.api.unload(&self.mount_key) {
            self.unload_error = Some(error);
        }
        self.unload_error.clone()
    }

    /// Error from the last unload attempt.
    #[must_use]
    pub fn unload_error(&self) -> Option<&str> {
        self.unload_error.as_deref()
    }
}
