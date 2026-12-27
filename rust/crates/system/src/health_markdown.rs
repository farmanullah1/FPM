// SPDX-License-Identifier: GPL-3.0-or-later
//! Health check Markdown export ported from C# `HealthCheckMarkdown` (card V10-R3-05).
//! The Apps detail is always masked; cells are pipe-escaped and line-broken.

use crate::health_models::{HealthCheckReport, HealthStage};
use crate::health_score::HealthScoreReport;
use crate::health_verdict::HealthVerdict;

const NEWLINE: &str = "\r\n";
const MASKED_APPS_DETAIL: &str =
    "Installed app count and sizes were read locally; names are not exported.";
const HOW_TEXT: &str = "Every check is read-only. FPM reads the same system sources the pages use, \
reports each stage separately, and marks a stage Unavailable with its reason when the source \
cannot be read. Cancelling leaves the report explicitly incomplete.";

#[allow(clippy::collapsible_str_replace)]
fn escape(value: &str) -> String {
    value
        .replace('|', "\\|")
        .replace('\r', " ")
        .replace('\n', " ")
}

/// Builds the exported report. `checked_at` is the local `yyyy-MM-dd HH:mm` text.
#[must_use]
pub fn build_markdown(
    report: &HealthCheckReport,
    score: Option<&HealthScoreReport>,
    verdict: &HealthVerdict,
    checked_at: &str,
) -> String {
    let mut lines = vec![
        "# FPM health check".to_owned(),
        String::new(),
        format!("- Verdict: {} ({})", verdict.title, verdict.badge_word),
        format!("- Checked: {checked_at}"),
        match score.filter(|score| score.is_scored) {
            Some(scored) => format!(
                "- Health score: {}/100 ({})",
                scored.score, scored.band_word
            ),
            None => "- Health score: unavailable".to_owned(),
        },
        String::new(),
        "## The seven checks".to_owned(),
        String::new(),
        "| Check | Result | Detail |".to_owned(),
        "| --- | --- | --- |".to_owned(),
    ];

    for stage in &report.stages {
        let detail = if stage.stage == HealthStage::Apps {
            MASKED_APPS_DETAIL.to_owned()
        } else {
            escape(&stage.detail)
        };
        lines.push(format!(
            "| {} | {} | {} |",
            escape(&stage.title),
            stage.outcome.name(),
            detail
        ));
    }

    lines.push(String::new());
    lines.push("## How FPM checks your PC".to_owned());
    lines.push(String::new());
    lines.push(HOW_TEXT.to_owned());
    format!("{}{NEWLINE}", lines.join(NEWLINE))
}
