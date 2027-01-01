// SPDX-License-Identifier: GPL-3.0-or-later
//! Local, redacted crash reports (port of C# `CrashReportFormatter` / `CrashDialogWindow`):
//! panics are written to the logs folder and a pending marker shows the crash dialog on the
//! next launch, with Restart FPM and Close. Nothing is uploaded and user-folder names are
//! replaced before saving or display.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{Value, json};
use tauri::AppHandle;

use crate::dialogs_toasts::format_crash_report;
use crate::shell;

static HOOK_ACTIVE: AtomicBool = AtomicBool::new(false);
const MARKER_FILE: &str = "crash-pending.json";
const MAX_DETAIL_CHARS: usize = 8_000;

fn logs_dir() -> PathBuf {
    shell::data_dir().join("logs")
}

/// Replaces user-folder path segments with `%USERPROFILE%` and `$HOME`.
#[must_use]
pub fn redact_text(text: &str) -> String {
    let mut result = redact_prefix(text, "c:\\users\\", "%USERPROFILE%");
    result = redact_prefix(&result, "c:/users/", "%USERPROFILE%");
    result = redact_prefix(&result, "/home/", "$HOME");
    redact_prefix(&result, "/Users/", "$HOME")
}

fn redact_prefix(text: &str, prefix: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let lower = rest.to_ascii_lowercase();
        let Some(position) = lower.find(prefix) else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..position]);
        out.push_str(replacement);
        let tail = &rest[position + prefix.len()..];
        let end = tail
            .find(|character: char| {
                matches!(
                    character,
                    '\\' | '/'
                        | '\n'
                        | '\r'
                        | ' '
                        | '\t'
                        | '"'
                        | '\''
                        | '|'
                        | ','
                        | ';'
                        | ')'
                        | '('
                        | ']'
                        | '['
                )
            })
            .unwrap_or(tail.len());
        rest = &tail[end..];
    }
    out
}

fn clipped(text: &str) -> String {
    if text.chars().count() <= MAX_DETAIL_CHARS {
        return text.to_owned();
    }
    text.chars().take(MAX_DETAIL_CHARS).collect()
}

/// Builds the redacted crash report body with the same header fields as the C# formatter.
#[must_use]
pub fn format_report(source: &str, message: &str, detail: &str) -> String {
    let timestamp = fpm_cleanup::format_utc_time(SystemTime::now());
    format!(
        "FPM {} — Local Crash Report\nTimestamp (UTC): {timestamp}\nSource: {source}\nOS: {} ({})\nRust: panic/error capture\n\nType: {source}\nMessage: {}\nDetail:\n{}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        redact_text(message.trim()),
        redact_text(clipped(detail).trim())
    )
}

fn write_report(report: &str) -> Result<String, String> {
    let dir = logs_dir();
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |value| value.as_millis());
    let stamp = fpm_cleanup::format_utc_time(SystemTime::now()).replace(['-', ':', 'T', 'Z'], "");
    let path = dir.join(format!("crash-{stamp}-{:03}.txt", millis % 1000));
    fs::write(&path, report).map_err(|error| error.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

fn marker_path() -> PathBuf {
    logs_dir().join(MARKER_FILE)
}

fn write_marker(report: &str, saved_path: Option<&str>) {
    let dir = logs_dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let marker = json!({"report": report, "savedPath": saved_path});
    let _ = fs::write(marker_path(), marker.to_string());
}

/// Installs the process panic hook once; reports are saved and shown on the next launch.
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if HOOK_ACTIVE.swap(true, Ordering::SeqCst) {
            return;
        }
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|text| (*text).to_owned())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "Unknown panic payload".to_owned());
        let location = info.location().map_or_else(
            || "Unknown location".to_owned(),
            |loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()),
        );
        let report = format_report("Rust panic", &message, &location);
        let saved = write_report(&report).ok();
        write_marker(&report, saved.as_deref());
        HOOK_ACTIVE.store(false, Ordering::SeqCst);
        previous(info);
    }));
}

/// Pending crash report for the startup dialog, already formatted with `Saved to:` text.
#[must_use]
pub fn crash_state() -> String {
    let Ok(text) = fs::read_to_string(marker_path()) else {
        return json!({"pending": false}).to_string();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return json!({"pending": false}).to_string();
    };
    let report = value.get("report").and_then(Value::as_str).unwrap_or("");
    if report.trim().is_empty() {
        return json!({"pending": false}).to_string();
    }
    let saved = value.get("savedPath").and_then(Value::as_str);
    json!({
        "pending": true,
        "text": format_crash_report(report, saved)
    })
    .to_string()
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CaptureRequest {
    #[serde(default)]
    source: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    detail: String,
}

/// Captures one frontend error, saves a redacted report and returns its dialog text.
///
/// # Errors
///
/// Returns an error for bad request JSON or a failed report write.
pub fn crash_capture(request: &str) -> Result<String, String> {
    let request: CaptureRequest = serde_json::from_str(request)
        .map_err(|error| format!("bad crash capture request: {error}"))?;
    if request.message.trim().is_empty() {
        return Err("No crash message was given.".to_owned());
    }
    let source = if request.source.trim().is_empty() {
        "FPM error"
    } else {
        request.source.trim()
    };
    let report = format_report(source, &request.message, &request.detail);
    let saved = write_report(&report)?;
    Ok(json!({"text": format_crash_report(&report, Some(saved.as_str()))}).to_string())
}

/// Closes the crash dialog and removes the pending marker.
#[must_use]
pub fn crash_dismiss() -> String {
    let _ = fs::remove_file(marker_path());
    "Crash report closed.".to_owned()
}

/// Starts a fresh FPM process and exits this one.
///
/// # Errors
///
/// Returns an error when the new process cannot start.
pub fn crash_restart(app: &AppHandle) -> Result<String, String> {
    let exe =
        std::env::current_exe().map_err(|error| format!("Could not find FPM.exe: {error}"))?;
    Command::new(exe)
        .arg("--no-splash")
        .spawn()
        .map_err(|error| format!("Could not restart FPM: {error}"))?;
    let _ = fs::remove_file(marker_path());
    app.exit(0);
    Ok("Restarting FPM.".to_owned())
}
