// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure helper policy: pipe-name resolution and client image checking.

/// Prefix for a per-user helper pipe name.
pub const PIPE_PREFIX: &str = "FPM.Helper.";
/// Legacy prefix accepted from older callers.
pub const LEGACY_PIPE_PREFIX: &str = "FarmanullahPCManager.Helper.";
/// Client image names allowed to connect to the helper.
pub const ALLOWED_CLIENT_IMAGES: [&str; 2] = ["fpm.exe", "fpm-app-shell.exe"];

/// Mirrors C# `Program.ResolvePipeName`: the first argument is used when it starts with an
/// accepted prefix and contains none of `\ / : \0`; otherwise the per-user fallback is used.
///
/// `user_sid` is the signed-in user's SID when available; `user_name` is the fallback.
#[must_use]
pub fn resolve_pipe_name(args: &[String], user_sid: Option<&str>, user_name: &str) -> String {
    const FORBIDDEN: [char; 4] = ['\\', '/', ':', '\0'];
    if let Some(first) = args.first()
        && (first.starts_with(PIPE_PREFIX) || first.starts_with(LEGACY_PIPE_PREFIX))
        && !first.contains(FORBIDDEN)
    {
        return first.clone();
    }
    let suffix = user_sid.filter(|sid| !sid.is_empty()).unwrap_or(user_name);
    format!("{PIPE_PREFIX}{suffix}")
}

/// True when `client_exe` is an allowed FPM image in the helper's own folder.
///
/// The helper ships beside the main app binary. A same-user process cannot replace that image in
/// the program folder without administrator rights, so the folder plus image-name check closes
/// the connection race in AR-43 while keeping the helper usable by debug builds.
#[must_use]
pub fn is_allowed_client_image(helper_exe: &str, client_exe: &str) -> bool {
    let Some((helper_parent, _)) = split_windows_path(helper_exe) else {
        return false;
    };
    let Some((client_parent, client_name)) = split_windows_path(client_exe) else {
        return false;
    };
    if normalize_parent(helper_parent) != normalize_parent(client_parent) {
        return false;
    }
    ALLOWED_CLIENT_IMAGES
        .iter()
        .any(|allowed| client_name.eq_ignore_ascii_case(allowed))
}

fn split_windows_path(path: &str) -> Option<(&str, &str)> {
    let index = path.rfind(['\\', '/'])?;
    let parent = &path[..index];
    let name = &path[index + 1..];
    if name.is_empty() || parent.is_empty() {
        return None;
    }
    Some((parent, name))
}

fn normalize_parent(parent: &str) -> String {
    parent
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipe_name_accepts_prefixed_arguments_and_rejects_paths() {
        let args = vec!["FPM.Helper.S-1-5-21.abc".to_owned()];
        assert_eq!(
            resolve_pipe_name(&args, Some("S-1-5-21"), "user"),
            "FPM.Helper.S-1-5-21.abc"
        );
        let legacy = vec!["FarmanullahPCManager.Helper.abc".to_owned()];
        assert_eq!(
            resolve_pipe_name(&legacy, Some("S-1-5-21"), "user"),
            "FarmanullahPCManager.Helper.abc"
        );
        let bad = vec![r"FPM.Helper.\path".to_owned()];
        assert_eq!(
            resolve_pipe_name(&bad, Some("S-1-5-21"), "user"),
            "FPM.Helper.S-1-5-21"
        );
        assert_eq!(resolve_pipe_name(&[], None, "user"), "FPM.Helper.user");
    }

    #[test]
    fn client_image_must_be_an_allowed_fpm_image_in_the_helper_folder() {
        assert!(is_allowed_client_image(
            r"C:\Program Files\FPM\fpm-helper.exe",
            r"c:\program files\fpm\FPM.exe"
        ));
        assert!(is_allowed_client_image(
            r"C:\dev\fpm\fpm-helper.exe",
            r"C:\dev\fpm\fpm-app-shell.exe"
        ));
        assert!(!is_allowed_client_image(
            r"C:\Program Files\FPM\fpm-helper.exe",
            r"C:\Temp\FPM.exe"
        ));
        assert!(!is_allowed_client_image(
            r"C:\Program Files\FPM\fpm-helper.exe",
            r"C:\Program Files\FPM\notepad.exe"
        ));
        assert!(!is_allowed_client_image(
            "",
            r"C:\Program Files\FPM\FPM.exe"
        ));
    }
}
