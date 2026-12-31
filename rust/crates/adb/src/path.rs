// SPDX-License-Identifier: GPL-3.0-or-later
//! ADB search paths and candidate resolution (C# `Services/Android/AdbPathResolver.cs`).

use std::path::{Path, PathBuf};

/// Search paths used to locate `adb.exe`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdbSearchPaths {
    /// FPM's own tools folder.
    pub local_tools_directory: String,
    /// Android SDK folders.
    pub common_directories: Vec<String>,
    /// `PATH` folders.
    pub path_directories: Vec<String>,
}

impl AdbSearchPaths {
    /// Builds search paths from the current Windows environment.
    #[must_use]
    pub fn from_environment() -> Self {
        let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let program_files = std::env::var("ProgramFiles").unwrap_or_default();
        let data_folder = std::env::var("LOCALAPPDATA").map_or_else(
            |_| String::new(),
            |base| format!("{base}\\FarmanullahPCManager"),
        );
        let local_tools_directory = Path::new(&data_folder)
            .join("tools")
            .join("platform-tools")
            .to_string_lossy()
            .into_owned();
        let mut common = Vec::new();
        for root in [
            std::env::var("ANDROID_HOME").ok(),
            std::env::var("ANDROID_SDK_ROOT").ok(),
            (!local_app_data.is_empty()).then(|| format!("{local_app_data}\\Android\\Sdk")),
            (!program_files.is_empty()).then(|| format!("{program_files}\\Android")),
        ]
        .into_iter()
        .flatten()
        {
            if !root.trim().is_empty() {
                common.push(format!("{root}\\platform-tools"));
            }
        }
        let path = std::env::var("PATH").unwrap_or_default();
        let path_directories = path
            .split(';')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect();
        Self {
            local_tools_directory,
            common_directories: common,
            path_directories,
        }
    }
}

/// One candidate `adb.exe` path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdbPathCandidate {
    /// Full path.
    pub path: String,
    /// Source label (`configured`, `FPM`, `Android SDK`, `PATH`).
    pub source: String,
}

fn expand_environment(value: &str) -> String {
    let mut output = String::new();
    let chars: Vec<char> = value.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '%'
            && let Some(end) = chars[index + 1..].iter().position(|ch| *ch == '%')
        {
            let name: String = chars[index + 1..index + 1 + end].iter().collect();
            if let Ok(value) = std::env::var(&name) {
                output.push_str(&value);
                index += end + 2;
                continue;
            }
        }
        output.push(chars[index]);
        index += 1;
    }
    output
}

fn add_candidate(
    candidates: &mut Vec<AdbPathCandidate>,
    seen: &mut Vec<String>,
    value: Option<&str>,
    source: &str,
) {
    let Some(value) = value else {
        return;
    };
    let trimmed = value.trim().trim_matches('"');
    if trimmed.trim().is_empty() {
        return;
    }
    let expanded = expand_environment(trimmed);
    let mut path = PathBuf::from(&expanded);
    if !expanded.to_ascii_lowercase().ends_with("adb.exe") {
        path = path.join("adb.exe");
    }
    let Ok(full) = std::path::absolute(&path) else {
        return;
    };
    let full_text = full.to_string_lossy().into_owned();
    let key = full_text.to_ascii_lowercase();
    if !seen.contains(&key) {
        seen.push(key);
        candidates.push(AdbPathCandidate {
            path: full_text,
            source: source.to_owned(),
        });
    }
}

/// Resolves ordered `adb.exe` candidates that exist.
#[must_use]
pub fn resolve_adb_paths(
    configured_path: Option<&str>,
    paths: &AdbSearchPaths,
    exists: &dyn Fn(&str) -> bool,
) -> Vec<AdbPathCandidate> {
    let mut candidates = Vec::new();
    let mut seen = Vec::new();
    add_candidate(&mut candidates, &mut seen, configured_path, "configured");
    add_candidate(
        &mut candidates,
        &mut seen,
        Some(&paths.local_tools_directory),
        "FPM",
    );
    for directory in &paths.common_directories {
        add_candidate(&mut candidates, &mut seen, Some(directory), "Android SDK");
    }
    for directory in &paths.path_directories {
        add_candidate(&mut candidates, &mut seen, Some(directory), "PATH");
    }
    candidates
        .into_iter()
        .filter(|candidate| exists(&candidate.path))
        .collect()
}
