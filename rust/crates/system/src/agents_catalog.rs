// SPDX-License-Identifier: GPL-3.0-or-later
//! Agents catalog, path redaction/template expansion and startup matching (card V10-R3-08),
//! ported from C# `AgentCatalog` and `AgentModels`.
/// Default recommendation-only cache budget (2 GiB) from the C# oracle.
pub const DEFAULT_CACHE_BUDGET_BYTES: i64 = 2 * 1024 * 1024 * 1024;

/// Cache budget choices shown by the C# page, in gigabytes.
pub const CACHE_BUDGET_OPTIONS: [i32; 4] = [1, 2, 5, 10];

/// The kind of AI software the catalog reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentCategory {
    /// AI agent.
    Agent,
    /// AI IDE.
    Ide,
    /// Desktop assistant.
    DesktopAssistant,
    /// Local model runner.
    LocalModel,
}

impl AgentCategory {
    /// C# enum name (`Agent`, `Ide`, `DesktopAssistant`, `LocalModel`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "Agent",
            Self::Ide => "Ide",
            Self::DesktopAssistant => "DesktopAssistant",
            Self::LocalModel => "LocalModel",
        }
    }

    /// Row category label from `AiAgentInfo.CategoryText`.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Agent => "AI agent",
            Self::Ide => "AI IDE",
            Self::DesktopAssistant => "Desktop assistant",
            Self::LocalModel => "Local model",
        }
    }
}

/// A known agent/IDE and the fixed locations the catalog may inspect. Paths are stored in
/// redacted template form (`%USERPROFILE%`, `%PROGRAMFILES%`); use [`expand_definition`] for live
/// file checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiAgentDefinition {
    /// Stable id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Category.
    pub category: AgentCategory,
    /// Executable locations.
    pub executable_paths: Vec<String>,
    /// Process image names without `.exe`.
    pub process_names: Vec<String>,
    /// Data folders.
    pub data_roots: Vec<String>,
    /// Cache folders.
    pub cache_roots: Vec<String>,
    /// Deep cleanup rule id, or empty.
    pub cache_rule_id: String,
}

#[allow(clippy::too_many_arguments)]
fn define(
    id: &str,
    name: &str,
    category: AgentCategory,
    executables: &[&str],
    processes: &[&str],
    data_roots: &[&str],
    cache_roots: &[&str],
    cache_rule_id: &str,
) -> AiAgentDefinition {
    AiAgentDefinition {
        id: id.to_owned(),
        name: name.to_owned(),
        category,
        executable_paths: executables.iter().map(|s| (*s).to_owned()).collect(),
        process_names: processes.iter().map(|s| (*s).to_owned()).collect(),
        data_roots: data_roots.iter().map(|s| (*s).to_owned()).collect(),
        cache_roots: cache_roots.iter().map(|s| (*s).to_owned()).collect(),
        cache_rule_id: cache_rule_id.to_owned(),
    }
}

/// The fixed ten-entry V8-16 catalog in redacted template form.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn catalog() -> Vec<AiAgentDefinition> {
    use AgentCategory::{Agent, DesktopAssistant, Ide, LocalModel};
    vec![
        define(
            "antigravity",
            "Antigravity",
            Ide,
            &[r"%USERPROFILE%\AppData\Local\Programs\Antigravity\Antigravity.exe"],
            &["Antigravity"],
            &[
                r"%USERPROFILE%\AppData\Roaming\Antigravity",
                r"%USERPROFILE%\.antigravity",
                r"%USERPROFILE%\.antigravity-ide",
            ],
            &[r"%USERPROFILE%\AppData\Roaming\Antigravity"],
            "ai.antigravity",
        ),
        define(
            "freebuff",
            "Freebuff",
            Agent,
            &[
                r"%USERPROFILE%\AppData\Local\Programs\Freebuff\Freebuff.exe",
                r"%USERPROFILE%\AppData\Local\Freebuff\Freebuff.exe",
            ],
            &["Freebuff", "freebuff"],
            &[
                r"%USERPROFILE%\AppData\Roaming\Freebuff",
                r"%USERPROFILE%\.freebuff",
            ],
            &[r"%USERPROFILE%\AppData\Roaming\Freebuff"],
            "ai.freebuff",
        ),
        define(
            "omnirush",
            "Omnirush",
            Agent,
            &[
                r"%USERPROFILE%\AppData\Local\Programs\Omnirush\Omnirush.exe",
                r"%USERPROFILE%\AppData\Local\Programs\omnirush\omnirush.exe",
            ],
            &["Omnirush", "omnirush"],
            &[
                r"%USERPROFILE%\AppData\Roaming\Omnirush",
                r"%USERPROFILE%\AppData\Roaming\omnirush",
                r"%USERPROFILE%\.omnirush",
            ],
            &[],
            "",
        ),
        define(
            "cursor",
            "Cursor",
            Ide,
            &[
                r"%USERPROFILE%\AppData\Local\Programs\cursor\Cursor.exe",
                r"%USERPROFILE%\AppData\Local\Programs\Cursor\Cursor.exe",
            ],
            &["Cursor"],
            &[
                r"%USERPROFILE%\AppData\Roaming\Cursor",
                r"%USERPROFILE%\.cursor",
            ],
            &[r"%USERPROFILE%\AppData\Roaming\Cursor"],
            "ai.cursor",
        ),
        define(
            "vscode",
            "Visual Studio Code",
            Ide,
            &[
                r"%USERPROFILE%\AppData\Local\Programs\Microsoft VS Code\Code.exe",
                r"%PROGRAMFILES%\Microsoft VS Code\Code.exe",
            ],
            &["Code"],
            &[
                r"%USERPROFILE%\AppData\Roaming\Code",
                r"%USERPROFILE%\AppData\Roaming\Code - Insiders",
            ],
            &[
                r"%USERPROFILE%\AppData\Roaming\Code",
                r"%USERPROFILE%\AppData\Roaming\Code - Insiders",
            ],
            "ai.vscode",
        ),
        define(
            "windsurf",
            "Windsurf",
            Ide,
            &[r"%USERPROFILE%\AppData\Local\Programs\Windsurf\Windsurf.exe"],
            &["Windsurf"],
            &[
                r"%USERPROFILE%\AppData\Roaming\Windsurf",
                r"%USERPROFILE%\.windsurf",
            ],
            &[r"%USERPROFILE%\AppData\Roaming\Windsurf"],
            "ai.windsurf",
        ),
        define(
            "claude",
            "Claude",
            DesktopAssistant,
            &[
                r"%USERPROFILE%\AppData\Local\AnthropicClaude\claude.exe",
                r"%USERPROFILE%\AppData\Local\Programs\Claude\Claude.exe",
            ],
            &["claude", "Claude"],
            &[r"%USERPROFILE%\AppData\Roaming\Claude"],
            &[],
            "",
        ),
        define(
            "chatgpt",
            "ChatGPT",
            DesktopAssistant,
            &[r"%USERPROFILE%\AppData\Local\Programs\ChatGPT\ChatGPT.exe"],
            &["ChatGPT"],
            &[r"%USERPROFILE%\AppData\Roaming\ChatGPT"],
            &[],
            "",
        ),
        define(
            "ollama",
            "Ollama",
            LocalModel,
            &[
                r"%USERPROFILE%\AppData\Local\Programs\Ollama\ollama app.exe",
                r"%USERPROFILE%\AppData\Local\Programs\Ollama\ollama.exe",
            ],
            &["ollama app", "ollama"],
            &[
                r"%USERPROFILE%\.ollama\models",
                r"%USERPROFILE%\AppData\Local\Ollama",
            ],
            &[r"%USERPROFILE%\AppData\Local\Ollama"],
            "",
        ),
        define(
            "lmstudio",
            "LM Studio",
            LocalModel,
            &[r"%USERPROFILE%\AppData\Local\Programs\LM Studio\LM Studio.exe"],
            &["LM Studio"],
            &[
                r"%USERPROFILE%\.lmstudio\models",
                r"%USERPROFILE%\.cache\lm-studio\models",
            ],
            &[],
            "",
        ),
    ]
}

/// Finds a catalog entry by id, ignoring case.
#[must_use]
pub fn find(id: &str) -> Option<AiAgentDefinition> {
    catalog()
        .into_iter()
        .find(|definition| definition.id.eq_ignore_ascii_case(id))
}

/// Known machine-specific prefixes used for redaction and template expansion.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RedactionRoots {
    /// `%USERPROFILE%`.
    pub user_profile: String,
    /// `%LOCALAPPDATA%`.
    pub local_app_data: String,
    /// `%APPDATA%`.
    pub roaming_app_data: String,
    /// `%PROGRAMFILES%`.
    pub program_files: String,
}

impl RedactionRoots {
    /// Reads the current Windows environment roots. Missing variables stay empty.
    #[must_use]
    pub fn current() -> Self {
        let env = |name: &str| std::env::var(name).unwrap_or_default();
        Self {
            user_profile: env("USERPROFILE"),
            local_app_data: env("LOCALAPPDATA"),
            roaming_app_data: env("APPDATA"),
            program_files: env("ProgramFiles"),
        }
    }
}

fn replace_case_insensitive(value: &str, prefix: &str, replacement: &str) -> String {
    if prefix.trim().is_empty() {
        return value.to_owned();
    }
    let lower_value = value.to_ascii_lowercase();
    let lower_prefix = prefix.to_ascii_lowercase();
    let mut out = String::with_capacity(value.len());
    let mut cursor = 0_usize;
    while let Some(relative) = lower_value[cursor..].find(&lower_prefix) {
        let start = cursor + relative;
        out.push_str(&value[cursor..start]);
        out.push_str(replacement);
        cursor = start + prefix.len();
    }
    out.push_str(&value[cursor..]);
    out
}

/// Expands the redacted catalog templates to real locations.
#[must_use]
pub fn expand_path(path: &str, roots: &RedactionRoots) -> String {
    let mut value = path.to_owned();
    for (token, root) in [
        ("%USERPROFILE%", &roots.user_profile),
        ("%LOCALAPPDATA%", &roots.local_app_data),
        ("%APPDATA%", &roots.roaming_app_data),
        ("%PROGRAMFILES%", &roots.program_files),
    ] {
        if !root.trim().is_empty() {
            value = replace_case_insensitive(&value, token, root);
        }
    }
    value
}

/// Returns a copy of the definition with real paths for live checks.
#[must_use]
pub fn expand_definition(
    definition: &AiAgentDefinition,
    roots: &RedactionRoots,
) -> AiAgentDefinition {
    let expand = |items: &[String]| -> Vec<String> {
        items.iter().map(|item| expand_path(item, roots)).collect()
    };
    AiAgentDefinition {
        id: definition.id.clone(),
        name: definition.name.clone(),
        category: definition.category,
        executable_paths: expand(&definition.executable_paths),
        process_names: definition.process_names.clone(),
        data_roots: expand(&definition.data_roots),
        cache_roots: expand(&definition.cache_roots),
        cache_rule_id: definition.cache_rule_id.clone(),
    }
}

/// Redacts machine-specific prefixes from a path, matching `AgentCatalog.RedactPath`.
#[must_use]
pub fn redact_path(path: &str, roots: &RedactionRoots) -> String {
    if path.trim().is_empty() {
        return "Unavailable".to_owned();
    }
    let mut value = path.to_owned();
    for (prefix, replacement) in [
        (&roots.user_profile, "%USERPROFILE%"),
        (&roots.local_app_data, "%LOCALAPPDATA%"),
        (&roots.roaming_app_data, "%APPDATA%"),
        (&roots.program_files, "%PROGRAMFILES%"),
    ] {
        if !prefix.trim().is_empty() {
            value = replace_case_insensitive(&value, prefix, replacement);
        }
    }
    value
}

fn contains_ci(haystack: &str, needle: &str) -> bool {
    !needle.trim().is_empty()
        && haystack
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase())
}

/// True when a startup name or command belongs to this agent.
#[must_use]
pub fn matches_startup(
    definition: &AiAgentDefinition,
    startup_name: &str,
    startup_command: &str,
) -> bool {
    if contains_ci(startup_name, &definition.name) {
        return true;
    }
    definition.executable_paths.iter().any(|path| {
        path.rsplit(['\\', '/'])
            .next()
            .is_some_and(|name| contains_ci(startup_command, name))
    }) || definition
        .data_roots
        .iter()
        .any(|root| contains_ci(startup_command, root))
}

/// Finds the first catalog agent that matches a startup row.
#[must_use]
pub fn agent_for_startup(startup_name: &str, startup_command: &str) -> Option<AiAgentDefinition> {
    catalog()
        .into_iter()
        .find(|definition| matches_startup(definition, startup_name, startup_command))
}

/// True when measured cache bytes exceed a positive budget.
#[must_use]
pub const fn is_over_budget(cache_bytes: i64, budget_bytes: i64) -> bool {
    budget_bytes > 0 && cache_bytes > budget_bytes
}
