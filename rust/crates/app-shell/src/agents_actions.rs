// SPDX-License-Identifier: GPL-3.0-or-later
//! Agents page actions (card V10-R3-08): sandbox enable/create/run, report export and fixed
//! Windows explorers. Missing elevated helper and unavailable sandbox states are reported
//! honestly; no configuration, token or chat content is read.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use fpm_system::{
    AgentDiscoveryResult, AiAgentInfo, RedactionRoots, SandboxMappedFolder, SandboxOptions,
    agent_catalog, build_markdown, build_sandbox_configuration, expand_definition,
};
use serde_json::{Value, json};

use crate::agents::AgentsState;
use crate::agents_data::discover;

fn snapshot(state: &AgentsState) -> Result<(AgentDiscoveryResult, RedactionRoots), String> {
    if state.lock()?.result.is_none() {
        state.store(discover())?;
    }
    let session = state.lock()?;
    let result = session
        .result
        .clone()
        .ok_or_else(|| "Refresh the Agents page first.".to_owned())?;
    Ok((result, session.roots.clone().unwrap_or_default()))
}

fn stamp() -> String {
    #[cfg(windows)]
    {
        fpm_win::local_timestamp(SystemTime::now()).map_or_else(
            |_| "00000000-000000".to_owned(),
            |text| {
                let digits: String = text.chars().filter(char::is_ascii_digit).collect();
                if digits.len() >= 14 {
                    format!("{}-{}", &digits[..8], &digits[8..14])
                } else {
                    digits
                }
            },
        )
    }
    #[cfg(not(windows))]
    {
        SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_secs())
            .to_string()
    }
}

fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if matches!(
                character,
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0'
            ) || character.is_control()
            {
                '-'
            } else {
                character
            }
        })
        .collect()
}

/// Reports the honest elevated-helper gap for enabling the optional Sandbox feature.
#[must_use]
pub fn agents_enable_sandbox() -> String {
    let request =
        crate::helper_bridge::request(fpm_helper::protocol::HelperCommand::EnableSandboxFeature);
    match crate::helper_bridge::exchange(&request) {
        Ok(response) => json!({
            "enabled": response.success,
            "statusMessage": response.message,
        })
        .to_string(),
        Err(error) => json!({
            "enabled": false,
            "statusMessage": format!(
                "Windows Sandbox could not be enabled: {}",
                crate::helper_bridge::error_text(&error)
            ),
        })
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)]
fn deploy(state: &AgentsState, request: &str, create: bool) -> Result<String, String> {
    let value: Value = serde_json::from_str(request).unwrap_or_else(|_| json!({}));
    let requested_id = value.get("id").and_then(Value::as_str).unwrap_or("");
    let (result, roots) = snapshot(state)?;
    let sandbox = result
        .sandbox
        .clone()
        .unwrap_or_else(fpm_system::SandboxAvailability::unknown);
    if !sandbox.is_available() {
        return Ok(json!({
            "success": false,
            "started": false,
            "statusMessage": format!("{} {}", sandbox.reason, sandbox.guidance),
        })
        .to_string());
    }
    let agent: Option<&AiAgentInfo> = if requested_id.is_empty() && create {
        result.agents.iter().find(|agent| agent.is_installed)
    } else {
        result
            .agents
            .iter()
            .find(|agent| agent.id.eq_ignore_ascii_case(requested_id) && agent.is_installed)
    };
    let Some(agent) = agent else {
        let message = if create && requested_id.is_empty() {
            "Install a supported AI agent first; no sandbox was written."
        } else {
            "A supported installed agent is required before FPM can generate and deploy a sandbox."
        };
        return Ok(json!({
            "success": false,
            "started": false,
            "statusMessage": message,
        })
        .to_string());
    };
    if agent.executable_path.trim().is_empty() {
        return Ok(json!({
            "success": false,
            "started": false,
            "statusMessage": "A supported installed agent is required before FPM can generate and deploy a sandbox.",
        })
        .to_string());
    }
    let sandbox_root = r"C:\Users\WDAGUtilityAccount\Desktop";
    let agent_folder = format!(r"{sandbox_root}\Agent");
    let mut mapped = Vec::new();
    let executable = Path::new(&agent.executable_path);
    let directory = executable.parent().and_then(Path::to_str).unwrap_or("");
    if !directory.is_empty() && Path::new(directory).is_dir() {
        mapped.push(SandboxMappedFolder {
            host_folder: directory.to_owned(),
            sandbox_folder: agent_folder.clone(),
            read_only: true,
        });
    }
    if let Some(definition) = agent_catalog()
        .into_iter()
        .find(|definition| definition.id.eq_ignore_ascii_case(&agent.id))
    {
        let expanded = expand_definition(&definition, &roots);
        let mut index = 0_usize;
        for root in &expanded.data_roots {
            if !Path::new(root).is_dir() {
                continue;
            }
            index += 1;
            mapped.push(SandboxMappedFolder {
                host_folder: root.clone(),
                sandbox_folder: format!(r"{sandbox_root}\Data{index}"),
                read_only: true,
            });
        }
    }
    let launch_command = if directory.is_empty() {
        String::new()
    } else {
        let name = executable
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        format!(r#"cmd.exe /c start "" "{agent_folder}\{name}""#)
    };
    let options = SandboxOptions {
        read_only_folders: true,
        networking: false,
        clipboard: false,
        video_gpu: false,
        folders: mapped,
        launch_command: (!launch_command.is_empty()).then_some(launch_command),
    };
    let directory_path = crate::shell::data_dir().join("sandboxes");
    let file_name = format!("agent-{}-{}.wsb", sanitize(&agent.id), stamp());
    let path = directory_path.join(&file_name);
    if let Err(error) = std::fs::create_dir_all(&directory_path) {
        return Ok(json!({
            "success": false,
            "started": false,
            "statusMessage": format!("Sandbox deployment failed: {error}"),
        })
        .to_string());
    }
    if let Err(error) = std::fs::write(&path, build_sandbox_configuration(&options)) {
        return Ok(json!({
            "success": false,
            "started": false,
            "statusMessage": format!("Sandbox deployment failed: {error}"),
        })
        .to_string());
    }
    let path_text = path.to_string_lossy().into_owned();
    let started = Command::new("WindowsSandbox.exe")
        .arg(&path)
        .spawn()
        .is_ok();
    let status_message = if started {
        format!(
            "Sandbox started from {file_name}. Mapped host folders are read-only; networking is off."
        )
    } else {
        format!("The sandbox file was written to {path_text}, but Windows Sandbox did not start.")
    };
    Ok(json!({
        "success": started,
        "started": started,
        "configurationPath": path_text,
        "statusMessage": status_message,
    })
    .to_string())
}

/// Creates a `.wsb` for the first installed agent and asks Windows Sandbox to start it.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn agents_create_sandbox(state: &AgentsState, request: &str) -> Result<String, String> {
    deploy(state, request, true)
}

/// Creates a `.wsb` for one installed agent and asks Windows Sandbox to start it.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn agents_run_in_sandbox(state: &AgentsState, request: &str) -> Result<String, String> {
    deploy(state, request, false)
}

/// Writes the redacted Markdown report to the app data folder and returns its path.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn agents_export_footprint(state: &AgentsState) -> Result<String, String> {
    let (result, roots) = snapshot(state)?;
    let sandbox = result
        .sandbox
        .clone()
        .unwrap_or_else(fpm_system::SandboxAvailability::unknown);
    if result.footprint.measured_unix.is_none() {
        return Ok(json!({
            "statusMessage": "No footprint has been measured yet.",
        })
        .to_string());
    }
    let markdown = build_markdown(&result.footprint, &sandbox, &roots);
    let file_name = format!("agent-footprint-{}.md", stamp());
    let path: PathBuf = crate::shell::data_dir().join(file_name);
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        return Ok(json!({
            "statusMessage": format!("Report export failed: {error}"),
        })
        .to_string());
    }
    match std::fs::write(&path, markdown) {
        Ok(()) => {
            let path_text = path.to_string_lossy().into_owned();
            Ok(json!({
                "savedPath": path_text,
                "statusMessage": format!("Redacted Markdown report written to {path_text}."),
            })
            .to_string())
        }
        Err(error) => Ok(json!({
            "statusMessage": format!("Report export failed: {error}"),
        })
        .to_string()),
    }
}

/// Opens Windows Features so the owner can tick Windows Sandbox manually.
#[must_use]
pub fn agents_open_windows_features() -> String {
    let message = match Command::new("optionalfeatures.exe").spawn() {
        Ok(_) => "Opened Windows Features. Tick Windows Sandbox, then restart Windows.".to_owned(),
        Err(error) => format!("Could not open Windows Features: {error}"),
    };
    json!({ "statusMessage": message }).to_string()
}

/// Opens the sandbox configuration folder, creating it when needed.
#[must_use]
pub fn agents_open_sandbox_folder() -> String {
    let path = crate::shell::data_dir().join("sandboxes");
    let message = match std::fs::create_dir_all(&path) {
        Ok(()) => match Command::new("explorer.exe").arg(&path).spawn() {
            Ok(_) => "Opened the sandbox configuration folder.".to_owned(),
            Err(error) => format!("Could not open the sandbox folder: {error}"),
        },
        Err(error) => format!("Could not open the sandbox folder: {error}"),
    };
    json!({ "statusMessage": message }).to_string()
}
