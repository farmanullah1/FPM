// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the sidecar keeps its files, and the pipe name it publishes.
//!
//! The folder is `%LOCALAPPDATA%\FPM\downloads`, the one `docs/dev/DOWNLOADS_IPC.md` names;
//! `FPM_DOWNLOADS_DIR` overrides it so a test never touches the user's downloads.

use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

/// The folder holding `ipc.json`, `state.json` and the resume states.
///
/// # Errors
///
/// When neither `FPM_DOWNLOADS_DIR` nor `LOCALAPPDATA` is set: without one there is no per-user
/// place to write, and falling back to the working directory would put the engine's files
/// wherever the process happened to start.
pub fn data_dir() -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os("FPM_DOWNLOADS_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }

    let local = std::env::var_os("LOCALAPPDATA")
        .filter(|d| !d.is_empty())
        .ok_or_else(|| {
            "neither FPM_DOWNLOADS_DIR nor LOCALAPPDATA is set, so there is nowhere to write"
                .to_owned()
        })?;

    Ok(PathBuf::from(local).join("FPM").join("downloads"))
}

/// The discovery file a client reads to find the pipe.
#[must_use]
pub fn ipc_path(dir: &Path) -> PathBuf {
    dir.join("ipc.json")
}

/// The versioned queue file (card V9-74's rules, implemented by `fpm-dl-store`).
#[must_use]
pub fn state_path(dir: &Path) -> PathBuf {
    dir.join("state.json")
}

/// Where the engine keeps its resume states: FPM's own folder, never beside the user's file, so a
/// cancelled download leaves nothing behind in the folder they chose.
#[must_use]
pub fn resume_dir(dir: &Path) -> PathBuf {
    dir.join("resume")
}

/// The pipe name: `\\.\pipe\fpm-downloads-<suffix>`, the suffix being 16 hex digits of the
/// SHA-256 of the user's profile path.
///
/// The contract calls for the user's SID hash. Reading a SID needs the `unsafe` Windows calls this
/// workspace forbids, so the profile path — unique per account on one machine, and the folder
/// `LOCALAPPDATA` is derived from — stands in for it. The name is not the security boundary in
/// either case: the token in `ipc.json` is.
#[must_use]
pub fn pipe_name(profile: &str) -> String {
    let digest = Sha256::digest(profile.trim().to_lowercase().as_bytes());
    let suffix = hex::encode(&digest[..8]);
    format!("\\\\.\\pipe\\fpm-downloads-{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pipe_name_follows_the_contract() {
        let name = pipe_name(r"C:\Users\Someone");
        assert!(name.starts_with(r"\\.\pipe\fpm-downloads-"), "{name}");
        assert_eq!(name.len(), r"\\.\pipe\fpm-downloads-".len() + 16, "{name}");
        assert!(
            name[r"\\.\pipe\fpm-downloads-".len()..]
                .chars()
                .all(|c| c.is_ascii_hexdigit())
        );
    }

    #[test]
    fn one_profile_always_gets_one_name() {
        assert_eq!(
            pipe_name(r"C:\Users\Someone"),
            pipe_name(r"c:\users\SOMEONE ")
        );
        assert_ne!(
            pipe_name(r"C:\Users\Someone"),
            pipe_name(r"C:\Users\Another")
        );
    }

    #[test]
    fn the_file_names_are_the_ones_the_contract_names() {
        let dir = Path::new(r"C:\data");
        assert_eq!(ipc_path(dir), dir.join("ipc.json"));
        assert_eq!(state_path(dir), dir.join("state.json"));
        assert_eq!(resume_dir(dir), dir.join("resume"));
    }
}
