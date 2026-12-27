// SPDX-License-Identifier: GPL-3.0-or-later
//! Agents models, page texts, footprint report and Markdown export (card V10-R3-08), ported from
//! `AgentModels` and `AgentCatalog.BuildMarkdown`.

use fpm_core::format_bytes;

use crate::agents_catalog::{AgentCategory, RedactionRoots, redact_path};
use crate::agents_sandbox::SandboxAvailability;
use crate::local_time::local_minute_text;

/// One discovered agent row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiAgentInfo {
    /// Stable catalog id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Category.
    pub category: AgentCategory,
    /// True when a catalog executable was found.
    pub is_installed: bool,
    /// Executable path.
    pub executable_path: String,
    /// Version text or `Unavailable`.
    pub version_text: String,
    /// True when a matching process is running.
    pub is_running: bool,
    /// Matching process count.
    pub process_count: u32,
    /// Measured cache bytes.
    pub cache_bytes: i64,
    /// Deep cleanup rule id or empty.
    pub cache_rule_id: String,
    /// Matching startup entry count.
    pub startup_count: u32,
    /// Existing data root count.
    pub data_root_count: u32,
}

impl AiAgentInfo {
    /// Category row label.
    #[must_use]
    pub fn category_text(&self) -> &'static str {
        self.category.label()
    }

    /// Version shown on the row.
    #[must_use]
    pub fn version_display(&self) -> String {
        if self.is_installed {
            self.version_text.clone()
        } else {
            "Not installed".to_owned()
        }
    }

    /// Running state text.
    #[must_use]
    pub fn running_text(&self) -> String {
        if !self.is_installed {
            "Not installed".to_owned()
        } else if self.is_running {
            if self.process_count == 1 {
                "Running · 1 process".to_owned()
            } else {
                format!("Running · {} processes", self.process_count)
            }
        } else {
            "Not running".to_owned()
        }
    }

    /// Cache size text.
    #[must_use]
    pub fn cache_text(&self) -> String {
        if self.is_installed {
            format_bytes(self.cache_bytes)
        } else {
            "Unavailable".to_owned()
        }
    }

    /// Startup state text.
    #[must_use]
    pub fn startup_text(&self) -> String {
        if !self.is_installed {
            "Unavailable".to_owned()
        } else if self.startup_count == 0 {
            "No startup entry".to_owned()
        } else if self.startup_count == 1 {
            "1 startup entry".to_owned()
        } else {
            format!("{} startup entries", self.startup_count)
        }
    }

    /// Status text shown on the row.
    #[must_use]
    pub fn status_text(&self) -> String {
        if self.is_installed {
            self.running_text()
        } else {
            "Not installed".to_owned()
        }
    }

    /// Automation name for the Run in sandbox button.
    #[must_use]
    pub fn run_sandbox_automation_name(&self) -> String {
        format!("Run {} in Windows Sandbox", self.name)
    }

    /// Automation name for the Clean temporary files button.
    #[must_use]
    pub fn clean_cache_automation_name(&self) -> String {
        format!("Open Deep cleanup filtered to the {} cache", self.name)
    }

    /// Only installed rows with a cache rule and measured bytes can open Deep cleanup.
    #[must_use]
    pub fn can_clean_cache(&self) -> bool {
        self.is_installed && !self.cache_rule_id.trim().is_empty() && self.cache_bytes > 0
    }
}

/// One agent startup registration or scheduled task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentStartupFootprint {
    /// Agent name.
    pub agent: String,
    /// Entry name.
    pub name: String,
    /// `Startup entry` or `Task`.
    pub kind: String,
    /// Enabled state.
    pub is_enabled: bool,
    /// Source label.
    pub source: String,
}

impl AgentStartupFootprint {
    /// Row text.
    #[must_use]
    pub fn display_text(&self) -> String {
        format!(
            "{} · {} · {} · {}",
            self.agent,
            self.name,
            self.source,
            if self.is_enabled {
                "enabled"
            } else {
                "disabled"
            }
        )
    }
}

/// One measured agent folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentFolderFootprint {
    /// Agent name.
    pub agent: String,
    /// Full folder path.
    pub path: String,
    /// Measured bytes.
    pub bytes: i64,
    /// True for a cache folder.
    pub is_cache: bool,
}

impl AgentFolderFootprint {
    /// Formatted size.
    #[must_use]
    pub fn size_text(&self) -> String {
        format_bytes(self.bytes)
    }

    /// Folder kind label.
    #[must_use]
    pub fn kind_text(&self) -> &'static str {
        if self.is_cache {
            "Cache folder"
        } else {
            "Data folder"
        }
    }

    /// Redacted path.
    #[must_use]
    pub fn redacted_path(&self, roots: &RedactionRoots) -> String {
        redact_path(&self.path, roots)
    }

    /// Automation name.
    #[must_use]
    pub fn automation_name(&self, roots: &RedactionRoots) -> String {
        format!(
            "{} {} {} {}",
            self.agent,
            self.kind_text(),
            self.size_text(),
            self.redacted_path(roots)
        )
    }
}

/// One local listening port owned by an agent process.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentPortFootprint {
    /// Port number.
    pub port: i32,
    /// Protocol text (`TCP`).
    pub protocol: String,
    /// Process image name.
    pub process_name: String,
    /// Process id.
    pub process_id: i32,
}

impl AgentPortFootprint {
    /// Row text.
    #[must_use]
    pub fn display_text(&self) -> String {
        format!(
            "{} {} · {} (PID {})",
            self.protocol, self.port, self.process_name, self.process_id
        )
    }
}

/// Complete read-only footprint report (no file contents, tokens or chats).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentFootprintReport {
    /// Measured UTC time as Unix seconds; `None` means not measured.
    pub measured_unix: Option<i64>,
    /// Windows edition label.
    pub edition: String,
    /// Detected agents.
    pub agents: Vec<AiAgentInfo>,
    /// Startup entries owned by agents.
    pub startup_entries: Vec<AgentStartupFootprint>,
    /// Scheduled tasks owned by agents.
    pub scheduled_tasks: Vec<AgentStartupFootprint>,
    /// Measured folders.
    pub folders: Vec<AgentFolderFootprint>,
    /// Listening ports.
    pub ports: Vec<AgentPortFootprint>,
    /// Notes shown at the end of the report.
    pub notes: Vec<String>,
}

impl AgentFootprintReport {
    /// The C# default report before measurement.
    #[must_use]
    pub fn empty(edition: &str) -> Self {
        Self {
            measured_unix: None,
            edition: edition.to_owned(),
            ..Self::default()
        }
    }

    /// Sum of folder bytes.
    #[must_use]
    pub fn total_bytes(&self) -> i64 {
        self.folders.iter().map(|folder| folder.bytes).sum()
    }

    /// Formatted total folder bytes.
    #[must_use]
    pub fn total_text(&self) -> String {
        format_bytes(self.total_bytes())
    }

    /// Measured-at text.
    #[must_use]
    pub fn measured_text(&self) -> String {
        self.measured_unix.map_or_else(
            || "Not measured".to_owned(),
            |secs| format!("Measured {}", local_minute_text(secs)),
        )
    }
}

/// One full discovery pass result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentDiscoveryResult {
    /// Detected agents.
    pub agents: Vec<AiAgentInfo>,
    /// Footprint report.
    pub footprint: AgentFootprintReport,
    /// Sandbox availability.
    pub sandbox: Option<SandboxAvailability>,
}

impl AgentDiscoveryResult {
    /// Installed agent count.
    #[must_use]
    pub fn installed_count(&self) -> usize {
        self.agents
            .iter()
            .filter(|agent| agent.is_installed)
            .count()
    }

    /// Running installed agent count.
    #[must_use]
    pub fn running_count(&self) -> usize {
        self.agents
            .iter()
            .filter(|agent| agent.is_installed && agent.is_running)
            .count()
    }

    /// Sum of cache bytes across all rows.
    #[must_use]
    pub fn cache_bytes(&self) -> i64 {
        self.agents.iter().map(|agent| agent.cache_bytes).sum()
    }
}
