// SPDX-License-Identifier: GPL-3.0-or-later
//! Feedback page commands (card V10-R3-11): local form state, redacted diagnostic preview,
//! Markdown bundle under the data folder and a pre-filled GitHub issue URL. Nothing uploads.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fpm_system::{
    DiagnosticInput, FeedbackDraft, MAXIMUM_SCREENSHOT_BYTES, NO_BUNDLE, PROBLEM_TYPES,
    REPORT_ISSUE_HINT, SCREENSHOT_HINT, build_bundle_markdown, build_diagnostic_summary,
    build_issue_body, build_issue_title, build_issue_url, is_supported_screenshot_extension,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::shell;

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * month_index + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn local_now_with_offset() -> String {
    let now = SystemTime::now();
    let Ok(local) = fpm_win::local_timestamp(now) else {
        return "Unavailable".to_owned();
    };
    let parts: Vec<i64> = local
        .split(|ch: char| !ch.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse().ok())
        .collect();
    if parts.len() < 6 {
        return local;
    }
    let (year, month, day, hour, minute, second) =
        (parts[0], parts[1], parts[2], parts[3], parts[4], parts[5]);
    let local_secs =
        days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second;
    let utc_secs = now
        .duration_since(UNIX_EPOCH)
        .map_or(0, |delta| i64::try_from(delta.as_secs()).unwrap_or(0));
    let offset_minutes = (local_secs - utc_secs) / 60;
    let sign = if offset_minutes < 0 { '-' } else { '+' };
    let abs = offset_minutes.abs();
    format!("{local} {sign}{:02}:{:02}", abs / 60, abs % 60)
}

fn diagnostic() -> DiagnosticInput {
    DiagnosticInput {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        commit: "Unavailable".to_owned(),
        channel: if cfg!(debug_assertions) {
            "Debug".to_owned()
        } else {
            "Release".to_owned()
        },
        runtime: format!(
            "Rust {} · {} · {}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH,
            std::env::consts::OS
        ),
        windows: "Unavailable — OS description is not read by the Rust build.".to_owned(),
        available: false,
        unavailable_reason: "FPM process counters are not measured in the Rust build.".to_owned(),
        cpu_text: "Unavailable".to_owned(),
        working_set_text: "Unavailable".to_owned(),
        private_text: "Unavailable".to_owned(),
        threads_text: "Unavailable".to_owned(),
        handles_text: "Unavailable".to_owned(),
        heap_text: "Unavailable".to_owned(),
        uptime_text: "Unavailable".to_owned(),
        collections_text: "Unavailable".to_owned(),
        sampled_text: "Not sampled yet.".to_owned(),
    }
}

fn diagnostic_summary() -> String {
    build_diagnostic_summary(&diagnostic())
}

/// Feedback page state: problem types, hints, the redacted diagnostic preview and bundle text.
#[must_use]
pub fn feedback_state() -> String {
    let summary = diagnostic_summary();
    json!({
        "problemTypes": PROBLEM_TYPES,
        "reportIssueHint": REPORT_ISSUE_HINT,
        "screenshotHint": SCREENSHOT_HINT,
        "diagnosticSummary": summary,
        "diagnosticPreview": summary,
        "screenshotText": "No screenshot attached.",
        "bundleText": NO_BUNDLE
    })
    .to_string()
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SaveRequest {
    problem_type: String,
    summary: String,
    description: String,
    include_diagnostics: bool,
    #[serde(default)]
    screenshot_path: Option<String>,
}

fn validate(request: &SaveRequest) -> Result<FeedbackDraft, String> {
    if !PROBLEM_TYPES.contains(&request.problem_type.as_str()) {
        return Err("Choose one of the listed problem types.".to_owned());
    }
    if request.summary.trim().is_empty() {
        return Err("Enter a short summary.".to_owned());
    }
    if request.description.trim().is_empty() {
        return Err("Enter what happened.".to_owned());
    }
    Ok(FeedbackDraft {
        problem_type: request.problem_type.clone(),
        summary: request.summary.trim().to_owned(),
        description: request.description.trim().to_owned(),
        include_diagnostics: request.include_diagnostics,
    })
}

fn unique_path(folder: &Path, stem: &str, extension: &str) -> PathBuf {
    let mut path = folder.join(format!("{stem}{extension}"));
    let mut index = 2;
    while path.exists() {
        path = folder.join(format!("{stem}-{index}{extension}"));
        index += 1;
    }
    path
}

fn file_name_of(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

struct SavedBundle {
    folder: String,
    file_path: String,
    screenshot_file_name: Option<String>,
    status: String,
}

fn save_bundle(request: &SaveRequest) -> Result<SavedBundle, String> {
    let draft = validate(request)?;
    let folder = shell::data_dir().join("feedback");
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let stamp = local_now_with_offset();
    let digits: String = stamp
        .chars()
        .filter(char::is_ascii_digit)
        .take(14)
        .collect();
    let stem = if digits.len() == 14 {
        format!("feedback-{}-{}", &digits[..8], &digits[8..])
    } else {
        "feedback-bundle".to_owned()
    };
    let file_path = unique_path(&folder, &stem, ".md");
    let mut screenshot_name = None;
    let mut screenshot_note = None;
    if let Some(source) = request
        .screenshot_path
        .as_deref()
        .filter(|path| !path.trim().is_empty())
    {
        let source_path = Path::new(source);
        let detail = match std::fs::metadata(source_path) {
            Ok(meta) if is_supported_screenshot_extension(&file_name_of(source))
                && meta.len() <= MAXIMUM_SCREENSHOT_BYTES =>
            {
                let extension = source_path
                    .extension()
                    .map_or_else(String::new, |ext| ext.to_string_lossy().to_ascii_lowercase());
                let target = unique_path(&folder, &format!("{stem}-screenshot"), &format!(".{extension}"));
                match std::fs::copy(source_path, &target) {
                    Ok(_) => {
                        screenshot_name = target
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned());
                        None
                    }
                    Err(error) => Some(format!("The screenshot could not be copied: {error}")),
                }
            }
            _ => Some(
                "The screenshot was not copied because it is missing, over 20 MB or not a PNG, JPEG or WebP file."
                    .to_owned(),
            ),
        };
        screenshot_note = detail;
    }
    let summary = diagnostic_summary();
    let markdown = build_bundle_markdown(
        &draft,
        &summary,
        screenshot_name.as_deref(),
        &local_now_with_offset(),
    );
    std::fs::write(&file_path, markdown).map_err(|error| error.to_string())?;
    let path_text = file_path.to_string_lossy().into_owned();
    let status = match screenshot_note {
        None => format!("Saved the feedback bundle. Nothing was uploaded. {path_text}"),
        Some(note) => format!("Saved the feedback text. {note} {path_text}"),
    };
    Ok(SavedBundle {
        folder: folder.to_string_lossy().into_owned(),
        file_path: path_text,
        screenshot_file_name: screenshot_name,
        status,
    })
}

/// Saves a local feedback bundle and returns the fresh page payload.
///
/// # Errors
///
/// Returns an error for an invalid form or a failed write.
pub fn feedback_save(request: &str) -> Result<String, String> {
    let request: SaveRequest =
        serde_json::from_str(request).map_err(|error| format!("bad feedback request: {error}"))?;
    let saved = save_bundle(&request)?;
    Ok(json!({
        "status": saved.status,
        "folderPath": saved.folder,
        "filePath": saved.file_path,
        "bundleText": saved.file_path,
        "screenshotText": saved.screenshot_file_name.map_or_else(
            || "No screenshot attached.".to_owned(),
            |name| format!("Attached as {name}")
        ),
        "hasSavedBundle": true
    })
    .to_string())
}

/// Saves the bundle, then opens the pre-filled GitHub issue page in the default browser.
///
/// # Errors
///
/// Returns an error for an invalid form, a failed write or a failed browser launch.
pub fn feedback_open_issue(request: &str) -> Result<String, String> {
    let request: SaveRequest =
        serde_json::from_str(request).map_err(|error| format!("bad feedback request: {error}"))?;
    let saved = save_bundle(&request)?;
    let draft = validate(&request)?;
    let summary = diagnostic_summary();
    let body = build_issue_body(&draft, &summary, saved.screenshot_file_name.as_deref());
    let url = build_issue_url(&build_issue_title(&draft), &body);
    crate::protection_win::open_uri(&url)?;
    let payload: Value = json!({
        "status": format!("GitHub opened in your browser. Nothing was uploaded. Local bundle: {}", saved.file_path),
        "folderPath": saved.folder,
        "filePath": saved.file_path,
        "bundleText": saved.file_path,
        "hasSavedBundle": true,
        "issueUrl": url
    });
    Ok(payload.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_requires_problem_type_summary_and_description() {
        let base = SaveRequest {
            problem_type: "Bug or crash".to_owned(),
            summary: "S".to_owned(),
            description: "D".to_owned(),
            include_diagnostics: true,
            screenshot_path: None,
        };
        assert!(validate(&base).is_ok());
        assert!(
            validate(&SaveRequest {
                problem_type: "No such type".to_owned(),
                ..base.clone()
            })
            .is_err()
        );
        assert!(
            validate(&SaveRequest {
                problem_type: "Other".to_owned(),
                ..base
            })
            .is_ok()
        );
    }

    #[test]
    fn unique_path_adds_a_counter() {
        let dir = std::env::temp_dir().join(format!("fpm-feedback-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let first = unique_path(&dir, "feedback-x", ".md");
        std::fs::write(&first, "x").expect("write");
        let second = unique_path(&dir, "feedback-x", ".md");
        assert_ne!(first, second);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
