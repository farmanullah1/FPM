// SPDX-License-Identifier: GPL-3.0-or-later
//! One redaction helper for paths and free text (port of `AgentCatalog.RedactPath` and
//! `CrashReportFormatter.RedactText`).

/// Machine-specific folder prefixes used by [`redact_path`] and [`redact_text`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RedactionContext {
    user_profile: String,
    local_app_data: String,
    app_data: String,
    program_files: String,
}

impl RedactionContext {
    /// Builds a context from the current process environment.
    #[must_use]
    pub fn from_environment() -> Self {
        Self {
            user_profile: env_text("USERPROFILE"),
            local_app_data: env_text("LOCALAPPDATA"),
            app_data: env_text("APPDATA"),
            program_files: env_text("PROGRAMFILES"),
        }
    }

    /// Builds a context from explicit prefixes; tests use this instead of the real environment.
    #[must_use]
    pub fn new(
        user_profile: impl Into<String>,
        local_app_data: impl Into<String>,
        app_data: impl Into<String>,
        program_files: impl Into<String>,
    ) -> Self {
        Self {
            user_profile: user_profile.into(),
            local_app_data: local_app_data.into(),
            app_data: app_data.into(),
            program_files: program_files.into(),
        }
    }
}

fn env_text(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

/// Redacts machine-specific prefixes in a path or folder string.
///
/// Empty or whitespace-only input returns `"Unavailable"`, matching the C# oracle. Prefixes are
/// replaced in the same order as C# (`%USERPROFILE%`, `%LOCALAPPDATA%`, `%APPDATA%`,
/// `%PROGRAMFILES%`) and matches are ASCII case-insensitive.
#[must_use]
pub fn redact_path(value: &str, context: &RedactionContext) -> String {
    if value.trim().is_empty() {
        return "Unavailable".to_owned();
    }
    let mut redacted = value.to_owned();
    for (prefix, replacement) in [
        (context.user_profile.as_str(), "%USERPROFILE%"),
        (context.local_app_data.as_str(), "%LOCALAPPDATA%"),
        (context.app_data.as_str(), "%APPDATA%"),
        (context.program_files.as_str(), "%PROGRAMFILES%"),
    ] {
        if !prefix.trim().is_empty() {
            redacted = replace_ignore_ascii_case(&redacted, prefix, replacement);
        }
    }
    redacted
}

/// Redacts paths and user-folder patterns in free text (crash reports, diagnostics).
///
/// Empty input returns `""`. The result matches C# `CrashReportFormatter.RedactText`: first the
/// [`redact_path`] prefixes, then `C:\Users\<name>` becomes `%USERPROFILE%` and
/// `/home/<name>` or `/Users/<name>` becomes `$HOME`.
#[must_use]
pub fn redact_text(value: &str, context: &RedactionContext) -> String {
    if value.is_empty() {
        return String::new();
    }
    let redacted = redact_path(value, context);
    let redacted = redact_windows_user_segments(&redacted);
    redact_posix_user_segments(&redacted)
}

fn replace_ignore_ascii_case(haystack: &str, needle: &str, replacement: &str) -> String {
    if needle.is_empty() {
        return haystack.to_owned();
    }
    let lower_haystack = haystack.to_ascii_lowercase();
    let lower_needle = needle.to_ascii_lowercase();
    let mut result = String::with_capacity(haystack.len());
    let mut cursor = 0_usize;
    while let Some(relative) = lower_haystack[cursor..].find(&lower_needle) {
        let start = cursor + relative;
        result.push_str(&haystack[cursor..start]);
        result.push_str(replacement);
        cursor = start + needle.len();
    }
    result.push_str(&haystack[cursor..]);
    result
}

fn redact_windows_user_segments(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut result = String::with_capacity(text.len());
    let mut cursor = 0_usize;
    let mut index = 0_usize;
    while index < bytes.len() {
        if is_windows_user_root(bytes, index) {
            let mut end = index + 9;
            while end < bytes.len() && !matches!(bytes[end], b'\\' | b'\r' | b'\n') {
                end += 1;
            }
            if end > index + 9 {
                result.push_str(&text[cursor..index]);
                result.push_str("%USERPROFILE%");
                cursor = end;
                index = end;
                continue;
            }
        }
        index += 1;
    }
    result.push_str(&text[cursor..]);
    result
}

fn is_windows_user_root(bytes: &[u8], index: usize) -> bool {
    index + 9 < bytes.len()
        && bytes[index].is_ascii_alphabetic()
        && bytes[index + 1] == b':'
        && bytes[index + 2] == b'\\'
        && bytes[index + 3..index + 9].eq_ignore_ascii_case(b"Users\\")
}

fn redact_posix_user_segments(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut result = String::with_capacity(text.len());
    let mut cursor = 0_usize;
    let mut index = 0_usize;
    while index < bytes.len() {
        let root_len = posix_root_len(bytes, index);
        if root_len > 0 {
            let mut end = index + root_len;
            while end < bytes.len() && !matches!(bytes[end], b'/' | b'\r' | b'\n') {
                end += 1;
            }
            if end > index + root_len {
                result.push_str(&text[cursor..index]);
                result.push_str("$HOME");
                cursor = end;
                index = end;
                continue;
            }
        }
        index += 1;
    }
    result.push_str(&text[cursor..]);
    result
}

fn posix_root_len(bytes: &[u8], index: usize) -> usize {
    for root in [b"/home/".as_slice(), b"/Users/".as_slice()] {
        if index + root.len() < bytes.len()
            && bytes
                .get(index..index + root.len())
                .is_some_and(|slice| slice.eq_ignore_ascii_case(root))
        {
            return root.len();
        }
    }
    0
}
