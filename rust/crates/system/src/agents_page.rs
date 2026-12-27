// SPDX-License-Identifier: GPL-3.0-or-later
//! Agents page summary texts, cache budget helpers, netstat parsing and Markdown export
//! (card V10-R3-08).

use fpm_core::format_bytes;

use crate::agents_catalog::RedactionRoots;
use crate::agents_models::{AgentFootprintReport, AgentStartupFootprint};
use crate::agents_sandbox::SandboxAvailability;
use crate::local_time::days_from_civil;

/// Page summary line from `AgentsViewModel.Report.Apply`.
#[must_use]
pub fn summary_text(installed: usize, running: usize, cache_bytes: i64) -> String {
    if installed == 0 {
        "No supported AI agent or IDE install was detected.".to_owned()
    } else {
        format!(
            "{installed} installed · {running} running · {} in supported caches",
            format_bytes(cache_bytes)
        )
    }
}

/// Footprint summary line.
#[must_use]
pub fn footprint_summary(
    installed: usize,
    startup_and_tasks: usize,
    folders: usize,
    ports: usize,
    total_bytes: i64,
) -> String {
    if installed == 0 {
        "No agent footprint was measured.".to_owned()
    } else {
        format!(
            "{startup_and_tasks} startup item(s) · {folders} folder(s) · {ports} listening port(s) · {}",
            format_bytes(total_bytes)
        )
    }
}

/// Empty-list text; Windows Home adds the sandbox note.
#[must_use]
pub fn empty_text(home_edition: bool) -> &'static str {
    if home_edition {
        "No supported agent was detected. Windows Home also cannot run Windows Sandbox."
    } else {
        "No supported AI agent or IDE was detected in the catalog's fixed locations."
    }
}

/// Configured cache budget in whole gigabytes, clamped to the C# `1..=10` range.
#[must_use]
pub fn cache_budget_gb(bytes: i64) -> i32 {
    let gb = bytes / (1024 * 1024 * 1024);
    i32::try_from(gb.clamp(1, 10)).unwrap_or(1)
}

/// Budget bytes for a GB selection, with a minimum of 1 GiB.
#[must_use]
pub fn cache_budget_bytes(gb: i32) -> i64 {
    i64::from(gb.max(1)) * 1024 * 1024 * 1024
}

/// Cache budget line.
#[must_use]
pub fn cache_budget_text(measured_bytes: i64, budget_bytes: i64) -> String {
    format!(
        "Cache budget: {} measured of {}",
        format_bytes(measured_bytes),
        format_bytes(budget_bytes)
    )
}

/// Recommendation-only cache alert line.
#[must_use]
pub fn cache_alert_text(measured_bytes: i64, budget_bytes: i64, over_budget: bool) -> String {
    if over_budget {
        format!(
            "Recommendation only: {} above the budget. Open a row's Clean cache to review it in Deep cleanup; nothing is removed from here.",
            format_bytes(measured_bytes - budget_bytes)
        )
    } else {
        "Within the recommendation-only budget.".to_owned()
    }
}

/// Parses a UTC ISO timestamp (`yyyy-MM-ddTHH:mm:ssZ`) into Unix seconds.
#[must_use]
pub fn parse_utc_seconds(text: &str) -> Option<i64> {
    let (date, rest) = text.split_once('T')?;
    let (time, _) = rest.split_once('Z').unwrap_or((rest, ""));
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next()?.parse().ok()?;
    let day: i64 = date_parts.next()?.parse().ok()?;
    if year <= 1 {
        return None;
    }
    let mut time_parts = time.split(':');
    let hour: i64 = time_parts.next()?.parse().ok()?;
    let minute: i64 = time_parts.next()?.parse().ok()?;
    let second: i64 = time_parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second)
}

/// One listening TCP row parsed from `netstat -ano -p tcp`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListeningPort {
    /// Port number.
    pub port: i32,
    /// Protocol text.
    pub protocol: String,
    /// Owning process id.
    pub process_id: i32,
}

/// Parses only listening TCP rows from `netstat` output, matching the C# probe.
#[must_use]
pub fn parse_listening_ports(output: &str) -> Vec<ListeningPort> {
    let mut rows = Vec::new();
    for line in output.split('\n') {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5
            || !parts[0].eq_ignore_ascii_case("TCP")
            || !parts[3].eq_ignore_ascii_case("LISTENING")
        {
            continue;
        }
        let Ok(process_id) = parts[4].parse::<i32>() else {
            continue;
        };
        let local = parts[1];
        let Some((_, port)) = local.rsplit_once(':') else {
            continue;
        };
        let Ok(port) = port.parse::<i32>() else {
            continue;
        };
        rows.push(ListeningPort {
            port,
            protocol: "TCP".to_owned(),
            process_id,
        });
    }
    rows
}

#[allow(clippy::format_push_string)]
fn append_startup(out: &mut String, rows: &[AgentStartupFootprint]) {
    if rows.is_empty() {
        out.push_str("None found.\r\n");
        return;
    }
    for row in rows {
        out.push_str(&format!("- {}\r\n", row.display_text()));
    }
}

/// Builds the redacted Markdown report, matching `AgentCatalog.BuildMarkdown`.
#[must_use]
#[allow(clippy::format_push_string)]
pub fn build_markdown(
    report: &AgentFootprintReport,
    sandbox: &SandboxAvailability,
    roots: &RedactionRoots,
) -> String {
    let mut out = String::from("# Agent footprint report\r\n\r\n");
    out.push_str(&format!("- {}\r\n", report.measured_text()));
    out.push_str(&format!("- Windows edition: {}\r\n", report.edition));
    out.push_str(&format!("- Windows Sandbox: {}\r\n", sandbox.status_text()));
    out.push_str(&format!(
        "- Measured folder footprint: {}\r\n\r\n",
        report.total_text()
    ));
    out.push_str("## Detected AI agents and IDEs\r\n\r\n");
    out.push_str("| Name | Kind | Version | Running | Cache | Startup |\r\n");
    out.push_str("| --- | --- | --- | --- | --- | --- |\r\n");
    for agent in &report.agents {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\r\n",
            agent.name,
            agent.category_text(),
            agent.version_display(),
            agent.running_text(),
            agent.cache_text(),
            agent.startup_text()
        ));
    }
    out.push_str("\r\n## Starts with Windows\r\n\r\n");
    append_startup(&mut out, &report.startup_entries);
    out.push_str("\r\n## Scheduled tasks owned by agents\r\n\r\n");
    append_startup(&mut out, &report.scheduled_tasks);
    out.push_str("\r\n## Folders they write to (sizes only)\r\n\r\n");
    if report.folders.is_empty() {
        out.push_str("No supported data or cache folder was found.\r\n");
    }
    for folder in &report.folders {
        out.push_str(&format!(
            "- {} · {} · `{}` · {}\r\n",
            folder.agent,
            folder.kind_text(),
            folder.redacted_path(roots),
            folder.size_text()
        ));
    }
    out.push_str("\r\n## Local listening ports owned by agent processes\r\n\r\n");
    if report.ports.is_empty() {
        out.push_str("No listening port owned by a detected agent process was found.\r\n");
    }
    for port in &report.ports {
        out.push_str(&format!("- {}\r\n", port.display_text()));
    }
    if !report.notes.is_empty() {
        out.push_str("\r\n## Notes\r\n\r\n");
        for note in &report.notes {
            out.push_str(&format!("- {note}\r\n"));
        }
    }
    out.push_str(
        "\r\n> Privacy: this report reads startup registrations, task names, folder sizes and \r\n",
    );
    out.push_str(
        "> listening-port ownership. It never reads configuration files, tokens, credentials, \r\n",
    );
    out.push_str("> chat history or file contents, and it never uploads anything.\r\n");
    out
}
