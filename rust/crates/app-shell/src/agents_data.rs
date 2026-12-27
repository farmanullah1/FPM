// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only agent discovery for the Agents page (card V10-R3-08): checks the fixed catalog
//! locations, process names, startup registrations, folder sizes and local listening ports.
//! No configuration file, token, chat or file content is read.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use fpm_system::{
    AgentDiscoveryResult, AgentFolderFootprint, AgentFootprintReport, AgentPortFootprint,
    AgentStartupFootprint, AiAgentInfo, RedactionRoots, StartupApp, StartupSource, agent_catalog,
    evaluate_sandbox, expand_definition, matches_startup, parse_listening_ports,
};

/// Maximum files measured per folder root, matching the C# probe.
const MAX_FILES_PER_ROOT: usize = 250_000;

/// Discovery result plus the environment roots used for live paths.
pub struct DiscoveryOutput {
    /// Full result.
    pub result: AgentDiscoveryResult,
    /// Machine roots for redaction.
    pub roots: RedactionRoots,
}

fn now_unix() -> Option<i64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_secs()).ok())
}

fn resolve_executable(
    definition: &fpm_system::AiAgentDefinition,
    roots: &RedactionRoots,
) -> Option<String> {
    for candidate in &definition.executable_paths {
        if Path::new(candidate).is_file() {
            return Some(candidate.clone());
        }
    }
    let executable = definition
        .executable_paths
        .first()
        .and_then(|path| path.rsplit(['\\', '/']).next())
        .unwrap_or("");
    if executable.is_empty() {
        return None;
    }
    let search_roots = [
        Path::new(&roots.local_app_data).join("Programs"),
        PathBuf::from(&roots.program_files),
    ];
    for root in search_roots {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let candidate = entry.path().join(executable);
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().into_owned());
            }
        }
    }
    None
}

fn measure_folder(path: &str) -> i64 {
    let root = Path::new(path);
    if !root.is_dir() {
        return 0;
    }
    let mut bytes = 0_i64;
    let mut files = 0_usize;
    let mut stack = vec![root.to_path_buf()];
    while let Some(folder) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            let path = entry.path();
            if file_type.is_dir() {
                stack.push(path);
            } else if file_type.is_file() {
                if let Ok(metadata) = entry.metadata() {
                    bytes = bytes.saturating_add(i64::try_from(metadata.len()).unwrap_or(i64::MAX));
                }
                files += 1;
                if files >= MAX_FILES_PER_ROOT {
                    return bytes;
                }
            }
        }
    }
    bytes
}

fn read_edition() -> String {
    #[cfg(windows)]
    {
        use fpm_win::RegHive;
        let key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        for value in ["EditionID", "ProductName"] {
            if let Ok(Some(text)) = fpm_win::registry_string(RegHive::LocalMachine, key, value) {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_owned();
                }
            }
        }
        "Unavailable".to_owned()
    }
    #[cfg(not(windows))]
    {
        "Unavailable".to_owned()
    }
}

fn sandbox_executable_exists() -> bool {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_owned());
    Path::new(&root)
        .join("System32")
        .join("WindowsSandbox.exe")
        .is_file()
}

fn read_version(path: &str) -> String {
    #[cfg(windows)]
    {
        fpm_win::file_version(path)
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| "Unavailable".to_owned())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        "Unavailable".to_owned()
    }
}

fn read_netstat() -> String {
    Command::new("netstat.exe")
        .args(["-ano", "-p", "tcp"])
        .output()
        .map_or_else(
            |_| String::new(),
            |output| String::from_utf8_lossy(&output.stdout).into_owned(),
        )
}

fn source_label(source: StartupSource) -> &'static str {
    match source {
        StartupSource::RegistryCurrentUser => "HKCU Run",
        StartupSource::RegistryLocalMachine => "HKLM Run",
        StartupSource::StartupFolder => "Startup folder",
        StartupSource::TaskScheduler => "Task Scheduler",
    }
}

#[allow(clippy::too_many_lines)]
fn build_report(
    definitions: &[fpm_system::AiAgentDefinition],
    agents: &[AiAgentInfo],
    startup_apps: &[StartupApp],
    process_names: &BTreeMap<i32, String>,
    edition: &str,
) -> AgentFootprintReport {
    let mut startup_entries = Vec::new();
    let mut scheduled_tasks = Vec::new();
    for app in startup_apps {
        let Some(definition) = definitions
            .iter()
            .find(|definition| matches_startup(definition, &app.name, &app.command))
        else {
            continue;
        };
        let row = AgentStartupFootprint {
            agent: definition.name.clone(),
            name: app.name.clone(),
            kind: if app.source == StartupSource::TaskScheduler {
                "Scheduled task".to_owned()
            } else {
                "Startup entry".to_owned()
            },
            is_enabled: app.is_enabled,
            source: source_label(app.source).to_owned(),
        };
        if app.source == StartupSource::TaskScheduler {
            scheduled_tasks.push(row);
        } else {
            startup_entries.push(row);
        }
    }
    let mut folders = Vec::new();
    for agent in agents.iter().filter(|agent| agent.is_installed) {
        let Some(definition) = definitions
            .iter()
            .find(|definition| definition.id.eq_ignore_ascii_case(&agent.id))
        else {
            continue;
        };
        let mut measured: BTreeMap<String, i64> = BTreeMap::new();
        let mut seen = HashSet::new();
        for root in definition.data_roots.iter().chain(&definition.cache_roots) {
            if !Path::new(root).is_dir() || !seen.insert(root.to_ascii_lowercase()) {
                continue;
            }
            let bytes = *measured
                .entry(root.clone())
                .or_insert_with(|| measure_folder(root));
            folders.push(AgentFolderFootprint {
                agent: agent.name.clone(),
                path: root.clone(),
                bytes,
                is_cache: definition
                    .cache_roots
                    .iter()
                    .any(|cache| cache.eq_ignore_ascii_case(root)),
            });
        }
    }
    folders.sort_by(|left, right| {
        right.bytes.cmp(&left.bytes).then_with(|| {
            left.agent
                .to_ascii_lowercase()
                .cmp(&right.agent.to_ascii_lowercase())
        })
    });
    let mut ports = Vec::new();
    for row in parse_listening_ports(&read_netstat()) {
        if ports.iter().any(|port: &AgentPortFootprint| {
            port.port == row.port && port.process_id == row.process_id
        }) {
            continue;
        }
        if let Some(name) = process_names.get(&row.process_id) {
            ports.push(AgentPortFootprint {
                port: row.port,
                protocol: row.protocol,
                process_name: name.clone(),
                process_id: row.process_id,
            });
        }
    }
    ports.sort_by_key(|port| port.port);
    let mut notes = Vec::new();
    if agents.iter().all(|agent| !agent.is_installed) {
        notes.push(
            "No supported AI agent or IDE install was detected in the catalog's fixed locations."
                .to_owned(),
        );
    }
    if let Some(omnirush) = agents
        .iter()
        .find(|agent| agent.id == "omnirush" && agent.is_installed)
        && omnirush.cache_rule_id.is_empty()
    {
        notes.push("Omnirush: no documented disposable cache folder was found, so its state folders are reported but never cleaned.".to_owned());
    }
    if ports.is_empty() {
        notes.push(
            "No listening TCP port was owned by a measured agent process at this snapshot."
                .to_owned(),
        );
    }
    notes.push(
        "Folder sizes come from enumeration; no file name, configuration value or chat content is read or exported."
            .to_owned(),
    );
    AgentFootprintReport {
        measured_unix: now_unix(),
        edition: edition.to_owned(),
        agents: agents.to_vec(),
        startup_entries,
        scheduled_tasks,
        folders,
        ports,
        notes,
    }
}

/// Runs one read-only discovery pass over the fixed catalog.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn discover() -> DiscoveryOutput {
    let roots = RedactionRoots::current();
    let definitions: Vec<_> = agent_catalog()
        .into_iter()
        .map(|definition| expand_definition(&definition, &roots))
        .collect();
    let processes = {
        #[cfg(windows)]
        {
            fpm_win::process_snapshot().unwrap_or_default()
        }
        #[cfg(not(windows))]
        {
            Vec::new()
        }
    };
    let startup_apps: Vec<StartupApp> = {
        #[cfg(windows)]
        {
            fpm_system::read_startup_apps()
        }
        #[cfg(not(windows))]
        {
            Vec::new()
        }
    };
    let mut process_names = BTreeMap::new();
    let mut agents = Vec::new();
    for definition in &definitions {
        let executable = resolve_executable(definition, &roots);
        let is_installed = executable.is_some();
        let running: Vec<_> = if is_installed {
            processes
                .iter()
                .filter(|process| {
                    definition
                        .process_names
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(&process.name))
                })
                .collect()
        } else {
            Vec::new()
        };
        for process in &running {
            if let Ok(pid) = i32::try_from(process.process_id) {
                process_names
                    .entry(pid)
                    .or_insert_with(|| process.name.clone());
            }
        }
        let mut cache_bytes = 0_i64;
        if is_installed {
            let mut seen = HashSet::new();
            for root in &definition.cache_roots {
                if seen.insert(root.to_ascii_lowercase()) {
                    cache_bytes = cache_bytes.saturating_add(measure_folder(root));
                }
            }
        }
        let startup_count = startup_apps
            .iter()
            .filter(|app| matches_startup(definition, &app.name, &app.command))
            .count();
        let data_root_count = definition
            .data_roots
            .iter()
            .filter(|root| Path::new(root).is_dir())
            .count();
        let executable_text = executable.clone().unwrap_or_default();
        let version_text = if is_installed {
            read_version(&executable_text)
        } else {
            "Unavailable".to_owned()
        };
        agents.push(AiAgentInfo {
            id: definition.id.clone(),
            name: definition.name.clone(),
            category: definition.category,
            is_installed,
            executable_path: executable_text,
            version_text,
            is_running: !running.is_empty(),
            process_count: u32::try_from(running.len()).unwrap_or(u32::MAX),
            cache_bytes,
            cache_rule_id: definition.cache_rule_id.clone(),
            startup_count: u32::try_from(startup_count).unwrap_or(u32::MAX),
            data_root_count: u32::try_from(data_root_count).unwrap_or(u32::MAX),
        });
    }
    let edition = read_edition();
    let sandbox = evaluate_sandbox(&edition, sandbox_executable_exists());
    let footprint = build_report(
        &definitions,
        &agents,
        &startup_apps,
        &process_names,
        &edition,
    );
    let result = AgentDiscoveryResult {
        agents,
        footprint,
        sandbox: Some(sandbox),
    };
    DiscoveryOutput { result, roots }
}
