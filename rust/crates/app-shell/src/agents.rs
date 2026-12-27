// SPDX-License-Identifier: GPL-3.0-or-later
//! Agents page shell state, payload and read-only commands (card V10-R3-08).

use std::sync::{Mutex, MutexGuard};

use fpm_system::{
    AgentDiscoveryResult, AiAgentInfo, CACHE_BUDGET_OPTIONS, DEFAULT_CACHE_BUDGET_BYTES,
    RedactionRoots, SandboxAvailability, SandboxAvailabilityState, agent_catalog, cache_alert_text,
    cache_budget_bytes, cache_budget_gb, cache_budget_text, empty_text, expand_definition,
    footprint_summary, is_over_budget, summary_text,
};
use serde_json::{Value, json};

use crate::agents_data::{DiscoveryOutput, discover};

pub(crate) struct Session {
    pub(crate) result: Option<AgentDiscoveryResult>,
    pub(crate) roots: Option<RedactionRoots>,
}

/// Shell state shared by the Agents page commands.
pub struct AgentsState {
    inner: Mutex<Session>,
}

impl Default for AgentsState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Session {
                result: None,
                roots: None,
            }),
        }
    }
}

impl AgentsState {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The agents state is unavailable. Restart the app.".to_owned())
    }

    pub(crate) fn store(&self, output: DiscoveryOutput) -> Result<(), String> {
        let mut session = self.lock()?;
        session.result = Some(output.result);
        session.roots = Some(output.roots);
        Ok(())
    }
}

fn status_message(result: &AgentDiscoveryResult) -> String {
    let installed = result.installed_count();
    if installed == 0 {
        return "No supported AI agent or IDE install was detected in the catalog's fixed locations."
            .to_owned();
    }
    let footprint = &result.footprint;
    let summary = footprint_summary(
        installed,
        footprint.startup_entries.len() + footprint.scheduled_tasks.len(),
        footprint.folders.len(),
        footprint.ports.len(),
        footprint.total_bytes(),
    );
    format!("Measured {installed} installed agent(s); {summary}.")
}

fn agent_json(agent: &AiAgentInfo) -> Value {
    json!({
        "id": agent.id,
        "name": agent.name,
        "category": agent.category.as_str(),
        "categoryText": agent.category_text(),
        "isInstalled": agent.is_installed,
        "versionDisplay": agent.version_display(),
        "runningText": agent.running_text(),
        "cacheText": agent.cache_text(),
        "startupText": agent.startup_text(),
        "statusText": agent.status_text(),
        "canCleanCache": agent.can_clean_cache(),
        "cacheBytes": agent.cache_bytes,
        "cacheRuleId": agent.cache_rule_id,
        "runSandboxAutomationName": agent.run_sandbox_automation_name(),
        "cleanCacheAutomationName": agent.clean_cache_automation_name(),
    })
}

fn sandbox_json(sandbox: &SandboxAvailability) -> Value {
    json!({
        "state": sandbox.state.as_str(),
        "edition": sandbox.edition,
        "featureDetected": sandbox.feature_detected,
        "isAvailable": sandbox.is_available(),
        "statusText": sandbox.status_text(),
        "reason": sandbox.reason,
        "guidance": sandbox.guidance,
    })
}

fn footprint_json(report: &fpm_system::AgentFootprintReport, roots: &RedactionRoots) -> Value {
    let startup: Vec<String> = report
        .startup_entries
        .iter()
        .map(fpm_system::AgentStartupFootprint::display_text)
        .collect();
    let tasks: Vec<String> = report
        .scheduled_tasks
        .iter()
        .map(fpm_system::AgentStartupFootprint::display_text)
        .collect();
    let folders: Vec<Value> = report
        .folders
        .iter()
        .map(|folder| {
            json!({
                "agent": folder.agent,
                "kindText": folder.kind_text(),
                "sizeText": folder.size_text(),
                "redactedPath": folder.redacted_path(roots),
                "automationName": folder.automation_name(roots),
            })
        })
        .collect();
    let ports: Vec<String> = report
        .ports
        .iter()
        .map(fpm_system::AgentPortFootprint::display_text)
        .collect();
    json!({
        "measuredText": report.measured_text(),
        "totalText": report.total_text(),
        "startupEntries": startup,
        "scheduledTasks": tasks,
        "folders": folders,
        "ports": ports,
        "notes": report.notes,
    })
}

fn payload(session: &Session) -> Result<String, String> {
    let result = session
        .result
        .as_ref()
        .ok_or_else(|| "Refresh the Agents page first.".to_owned())?;
    let roots = session.roots.clone().unwrap_or_default();
    let sandbox = result
        .sandbox
        .clone()
        .unwrap_or_else(SandboxAvailability::unknown);
    let mut installed: Vec<&AiAgentInfo> = result
        .agents
        .iter()
        .filter(|agent| agent.is_installed)
        .collect();
    installed.sort_by(|left, right| {
        left.name
            .to_ascii_lowercase()
            .cmp(&right.name.to_ascii_lowercase())
    });
    let agents: Vec<Value> = installed.iter().map(|agent| agent_json(agent)).collect();
    let settings = crate::shell::settings_store().load().settings;
    let configured = if settings.agent_cache_budget_bytes > 0 {
        settings.agent_cache_budget_bytes
    } else {
        DEFAULT_CACHE_BUDGET_BYTES
    };
    let selected_gb = cache_budget_gb(configured);
    let budget_bytes = cache_budget_bytes(selected_gb);
    let measured = result.cache_bytes();
    let over_budget = is_over_budget(measured, budget_bytes);
    let footprint = &result.footprint;
    let no_agents = installed.is_empty();
    Ok(json!({
        "statusMessage": status_message(result),
        "summaryText": summary_text(result.installed_count(), result.running_count(), measured),
        "footprintSummary": footprint_summary(
            result.installed_count(),
            footprint.startup_entries.len() + footprint.scheduled_tasks.len(),
            footprint.folders.len(),
            footprint.ports.len(),
            footprint.total_bytes(),
        ),
        "emptyText": empty_text(sandbox.state == SandboxAvailabilityState::HomeEdition),
        "editionText": format!("Windows edition: {}", sandbox.edition),
        "sandbox": sandbox_json(&sandbox),
        "isFeatureOff": sandbox.state == SandboxAvailabilityState::FeatureOff,
        "sandboxActionText": if sandbox.is_available() {
            "Create sandbox and deploy"
        } else {
            "Windows Sandbox unavailable"
        },
        "sandboxOptionsText": "Host folders read-only · networking off · clipboard off · vGPU off by default",
        "hasAgents": !no_agents,
        "isEmpty": no_agents,
        "hasFootprint": footprint.measured_unix.is_some(),
        "agents": agents,
        "cacheBudgetOptions": CACHE_BUDGET_OPTIONS,
        "selectedCacheBudgetGb": selected_gb,
        "isOverCacheBudget": over_budget,
        "cacheBudgetText": cache_budget_text(measured, budget_bytes),
        "cacheAlertText": cache_alert_text(measured, budget_bytes, over_budget),
        "footprint": footprint_json(footprint, &roots),
    })
    .to_string())
}

/// Re-runs the read-only discovery and returns the page payload.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn agents_refresh(state: &AgentsState) -> Result<String, String> {
    let output = discover();
    state.store(output)?;
    let session = state.lock()?;
    payload(&session)
}

/// Returns the cached Agents page payload, refreshing once when needed.
///
/// # Errors
///
/// Returns a message when discovery or the state lock fails.
pub fn agents_state(state: &AgentsState) -> Result<String, String> {
    let has_result = state.lock()?.result.is_some();
    if !has_result {
        return agents_refresh(state);
    }
    let session = state.lock()?;
    payload(&session)
}

/// Saves the recommendation-only cache budget (`request` is JSON `{gb}`).
///
/// # Errors
///
/// Returns a message for invalid JSON or when settings cannot be saved.
pub fn agents_set_cache_budget(state: &AgentsState, request: &str) -> Result<String, String> {
    let value: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid budget request: {err}"))?;
    let gb = value.get("gb").and_then(Value::as_i64).unwrap_or(0);
    if !CACHE_BUDGET_OPTIONS
        .iter()
        .any(|choice| i64::from(*choice) == gb)
    {
        return Err("Choose a listed cache budget.".to_owned());
    }
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    settings.agent_cache_budget_bytes = cache_budget_bytes(i32::try_from(gb).unwrap_or(2));
    store
        .save(&settings)
        .map_err(|error| format!("Could not save the cache budget: {error}"))?;
    let session = state.lock()?;
    payload(&session)
}

/// Opens the Deep cleanup handoff filtered to an agent cache (`request` is JSON `{id}`).
///
/// # Errors
///
/// Returns a message for invalid JSON or when the cache row cannot be opened.
pub fn agents_clean_cache(state: &AgentsState, request: &str) -> Result<String, String> {
    let value: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid clean request: {err}"))?;
    let id = value.get("id").and_then(Value::as_str).unwrap_or("");
    let session = state.lock()?;
    let result = session
        .result
        .as_ref()
        .ok_or_else(|| "Refresh the Agents page first.".to_owned())?;
    let Some(agent) = result
        .agents
        .iter()
        .find(|agent| agent.id.eq_ignore_ascii_case(id))
    else {
        return Err("Unknown agent row.".to_owned());
    };
    if !agent.can_clean_cache() {
        return Ok(json!({
            "statusMessage": "This app has no supported disposable cache row; its data is left untouched.",
        })
        .to_string());
    }
    let roots = session.roots.clone().unwrap_or_default();
    let cache_path = agent_catalog()
        .into_iter()
        .find(|definition| definition.id.eq_ignore_ascii_case(&agent.id))
        .map(|definition| expand_definition(&definition, &roots))
        .and_then(|definition| definition.cache_roots.into_iter().next())
        .unwrap_or_default();
    let cleanup = json!({
        "Application": agent.name,
        "RuleId": agent.cache_rule_id,
        "CachePath": cache_path,
    });
    Ok(json!({
        "navigateTo": "storage",
        "requestJson": cleanup.to_string(),
        "statusMessage": format!(
            "Opened Deep cleanup filtered to {}. Nothing has been deleted; review and confirm there.",
            agent.name
        ),
    })
    .to_string())
}
