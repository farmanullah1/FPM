// SPDX-License-Identifier: GPL-3.0-or-later
//! Feedback composer pure logic, ported from `PCManager.Core.Feedback.FeedbackCatalog` and
//! `FeedbackComposer` (FB-01): redacted diagnostic text, bundle Markdown, issue title/body/URL.
//! Nothing here uploads; every function returns text for the user to review.

use serde::{Deserialize, Serialize};

/// Line ending used by C# `StringBuilder.AppendLine` on Windows.
const NL: &str = "\r\n";

/// Problem types in C# order.
pub const PROBLEM_TYPES: [&str; 5] = [
    "Bug or crash",
    "Wrong or confusing result",
    "Performance or responsiveness",
    "Feature request",
    "Other",
];

/// Public repository URL.
pub const REPOSITORY: &str = "https://github.com/farmanullah1/FPM";
/// New issue page URL.
pub const NEW_ISSUE_URL: &str = "https://github.com/farmanullah1/FPM/issues/new";
/// Maximum issue body length before shortening.
pub const MAXIMUM_ISSUE_BODY_LENGTH: usize = 6000;
/// Maximum screenshot size in bytes.
pub const MAXIMUM_SCREENSHOT_BYTES: u64 = 20 * 1024 * 1024;
/// Allowed screenshot file extensions (lower case).
pub const ALLOWED_SCREENSHOT_EXTENSIONS: [&str; 4] = [".png", ".jpg", ".jpeg", ".webp"];

/// The user's answers for one feedback bundle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedbackDraft {
    /// One of [`PROBLEM_TYPES`].
    pub problem_type: String,
    /// Short neutral summary.
    pub summary: String,
    /// What happened, in the user's words.
    pub description: String,
    /// True when the redacted diagnostic summary is included.
    pub include_diagnostics: bool,
}

/// Inputs for the redacted diagnostic summary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticInput {
    /// FPM version text.
    pub version: String,
    /// Commit text or `Unavailable`.
    pub commit: String,
    /// Build channel (`Debug` / `Release`).
    pub channel: String,
    /// Runtime line after `Runtime: `.
    pub runtime: String,
    /// Windows description line after `Windows: `.
    pub windows: String,
    /// False when FPM counters cannot be read.
    pub available: bool,
    /// Reason when `available` is false.
    pub unavailable_reason: String,
    /// CPU reading text.
    pub cpu_text: String,
    /// Working-set text.
    pub working_set_text: String,
    /// Private-bytes text.
    pub private_text: String,
    /// Thread count text.
    pub threads_text: String,
    /// Handle count text.
    pub handles_text: String,
    /// Managed heap text.
    pub heap_text: String,
    /// Uptime text.
    pub uptime_text: String,
    /// GC collections text.
    pub collections_text: String,
    /// Sampled time text.
    pub sampled_text: String,
}

fn and(text: &mut String, line: &str) {
    text.push_str(line);
    text.push_str(NL);
}

/// Builds the redacted summary shown in the preview and pasted into issues.
#[must_use]
pub fn build_diagnostic_summary(input: &DiagnosticInput) -> String {
    let mut text = String::new();
    and(&mut text, &format!("FPM version: {}", input.version));
    and(&mut text, &format!("Commit: {}", input.commit));
    and(&mut text, &format!("Channel: {}", input.channel));
    and(&mut text, &format!("Runtime: {}", input.runtime));
    and(&mut text, &format!("Windows: {}", input.windows));
    and(
        &mut text,
        "Privacy: no user name, local path, settings value, token or document is included.",
    );
    if !input.available {
        and(
            &mut text,
            &format!("FPM counters: Unavailable — {}", input.unavailable_reason),
        );
        return text.trim_end().to_owned();
    }
    and(&mut text, &format!("CPU: {}", input.cpu_text));
    and(
        &mut text,
        &format!("Working set: {}", input.working_set_text),
    );
    and(&mut text, &format!("Private bytes: {}", input.private_text));
    and(&mut text, &format!("Threads: {}", input.threads_text));
    and(&mut text, &format!("Handles: {}", input.handles_text));
    and(&mut text, &format!("Managed heap: {}", input.heap_text));
    and(&mut text, &format!("Uptime: {}", input.uptime_text));
    and(&mut text, &format!("GC: {}", input.collections_text));
    text.push_str(&input.sampled_text);
    text.trim_end().to_owned()
}

/// Builds the local Markdown bundle. `created_local` is formatted as
/// `yyyy-MM-dd HH:mm:ss zzz` in the machine's local time zone.
#[must_use]
pub fn build_bundle_markdown(
    draft: &FeedbackDraft,
    diagnostic_summary: &str,
    screenshot_file_name: Option<&str>,
    created_local: &str,
) -> String {
    let mut text = String::new();
    and(&mut text, "# FPM feedback");
    text.push_str(NL);
    and(&mut text, &format!("- Created: {created_local}"));
    and(
        &mut text,
        &format!("- Problem type: {}", draft.problem_type),
    );
    and(&mut text, &format!("- Summary: {}", draft.summary));
    text.push_str(NL);
    and(&mut text, "## Description");
    text.push_str(NL);
    and(&mut text, &draft.description);
    text.push_str(NL);
    if draft.include_diagnostics {
        and(&mut text, "## Redacted diagnostic summary");
        text.push_str(NL);
        and(&mut text, diagnostic_summary);
        text.push_str(NL);
    }
    if let Some(name) = screenshot_file_name.filter(|name| !name.trim().is_empty()) {
        and(&mut text, "## Screenshot");
        text.push_str(NL);
        and(&mut text, &format!("Attached in this folder: {name}"));
        text.push_str(NL);
    }
    and(&mut text, "## Sharing");
    text.push_str(NL);
    text.push_str(
        "Nothing in this folder was uploaded. Open an issue at https://github.com/farmanullah1/FPM/issues and attach this file yourself if you choose.",
    );
    text.trim_end().to_owned()
}

/// Issue title: `[<problem type>] <trimmed summary>`.
#[must_use]
pub fn build_issue_title(draft: &FeedbackDraft) -> String {
    format!("[{}] {}", draft.problem_type, draft.summary.trim())
}

/// Issue body, shortened when it is longer than [`MAXIMUM_ISSUE_BODY_LENGTH`] characters.
#[must_use]
pub fn build_issue_body(
    draft: &FeedbackDraft,
    diagnostic_summary: &str,
    screenshot_file_name: Option<&str>,
) -> String {
    let mut text = String::new();
    and(&mut text, draft.description.trim());
    text.push_str(NL);
    if draft.include_diagnostics {
        and(&mut text, "### Redacted diagnostic summary");
        and(&mut text, "```");
        and(&mut text, diagnostic_summary);
        and(&mut text, "```");
        text.push_str(NL);
    }
    if let Some(name) = screenshot_file_name.filter(|name| !name.trim().is_empty()) {
        and(
            &mut text,
            &format!(
                "A screenshot was saved locally as `{name}`. Attach it to this issue yourself if it is safe to share."
            ),
        );
        text.push_str(NL);
    }
    text.push_str("Created from FPM's local Feedback page. Nothing was uploaded automatically.");
    let body = text.trim_end();
    if body.chars().count() <= MAXIMUM_ISSUE_BODY_LENGTH {
        return body.to_owned();
    }
    let cut: String = body.chars().take(MAXIMUM_ISSUE_BODY_LENGTH - 40).collect();
    format!(
        "{}

[Body shortened by FPM to fit the issue URL.]",
        cut.trim_end()
    )
}

fn percent_encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        let ch = byte as char;
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '.' | '_' | '~') {
            out.push(ch);
        } else {
            const HEX: &[u8; 16] = b"0123456789ABCDEF";
            out.push('%');
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 0x0F)]));
        }
    }
    out
}

/// Pre-filled GitHub new-issue URL with percent-encoded title and body.
#[must_use]
pub fn build_issue_url(title: &str, body: &str) -> String {
    format!(
        "{NEW_ISSUE_URL}?title={}&body={}",
        percent_encode(title),
        percent_encode(body)
    )
}

/// True when the file name has an allowed screenshot extension (case-insensitive).
#[must_use]
pub fn is_supported_screenshot_extension(file_name: &str) -> bool {
    let lower = file_name.to_ascii_lowercase();
    ALLOWED_SCREENSHOT_EXTENSIONS
        .iter()
        .any(|candidate| lower.ends_with(candidate))
}

/// Status text for a chosen screenshot row.
#[must_use]
pub fn screenshot_detail(file_name: Option<&str>, bytes: Option<u64>) -> String {
    match file_name.filter(|name| !name.trim().is_empty()) {
        None => "No screenshot attached.".to_owned(),
        Some(name) => match bytes {
            Some(size) => {
                let mut whole = size / 1024;
                let mut tenth = (size % 1024) * 10 / 1024;
                if (size % 1024) * 10 % 1024 >= 512 {
                    tenth += 1;
                }
                if tenth == 10 {
                    whole += 1;
                    tenth = 0;
                }
                format!("{name} · {whole}.{tenth} KB")
            }
            None => format!("{name} · size unavailable"),
        },
    }
}

/// Literal texts shown on the Feedback page, matching the C# view model.
pub const REPORT_ISSUE_HINT: &str = "Open GitHub issue prepares the title and body from this form. You review it on GitHub and submit yourself.";
/// Screenshot hint text.
pub const SCREENSHOT_HINT: &str = "Optional PNG, JPEG or WebP up to 20 MB. FPM copies it into the local bundle; it is not uploaded.";
/// Message for an unsupported screenshot pick.
pub const SCREENSHOT_REJECTED: &str =
    "Choose a PNG, JPEG or WebP image under 20 MB. Nothing was attached.";
/// Screenshot attached status.
pub const SCREENSHOT_ATTACHED: &str = "Screenshot attached to the local bundle.";
/// Screenshot removed status.
pub const SCREENSHOT_REMOVED: &str = "Screenshot removed.";
/// No bundle saved yet text.
pub const NO_BUNDLE: &str = "No bundle saved yet.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshots_and_urls_follow_csharp_rules() {
        assert!(is_supported_screenshot_extension("shot.PNG"));
        assert!(!is_supported_screenshot_extension("shot.gif"));
        assert_eq!(screenshot_detail(None, None), "No screenshot attached.");
        assert_eq!(
            screenshot_detail(Some("a.png"), Some(2048)),
            "a.png · 2.0 KB"
        );
        assert_eq!(
            build_issue_url("[Bug or crash] a b", "x&y"),
            "https://github.com/farmanullah1/FPM/issues/new?title=%5BBug%20or%20crash%5D%20a%20b&body=x%26y"
        );
    }
}
