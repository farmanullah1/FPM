// SPDX-License-Identifier: GPL-3.0-or-later
//! Parsed `--debloat` command line, matching `DebloatCommandLine`.

/// Parsed debloat command options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DebloatCommandOptions {
    /// Parse only.
    pub dry_run: bool,
    /// Unattended mode.
    pub silent: bool,
    /// Caller accepted the risk.
    pub accept_risk: bool,
    /// Preset id in lower case.
    pub preset: Option<String>,
    /// Tweak ids in order, deduplicated.
    pub tweaks: Vec<String>,
    /// App ids in order, deduplicated.
    pub apps: Vec<String>,
    /// Target user token.
    pub user: String,
}

/// Parse result with either options or an error.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DebloatCommandParse {
    /// Options when parsing succeeded.
    pub options: Option<DebloatCommandOptions>,
    /// Error text when parsing failed.
    pub error: Option<String>,
}

impl DebloatCommandParse {
    /// True when options were produced.
    #[must_use]
    pub const fn success(&self) -> bool {
        self.options.is_some()
    }
}

/// True when any argument equals `--debloat` case-insensitively.
#[must_use]
pub fn is_debloat_command(args: &[String]) -> bool {
    args.iter().any(|arg| arg.eq_ignore_ascii_case("--debloat"))
}

/// Parses debloat options from the full command line.
#[must_use]
pub fn parse(args: &[String]) -> DebloatCommandParse {
    let mut dry_run = false;
    let mut silent = false;
    let mut accept_risk = false;
    let mut preset: Option<String> = None;
    let mut user = "current".to_owned();
    let mut tweaks = Vec::new();
    let mut apps = Vec::new();
    let mut index = 0;

    while index < args.len() {
        let arg = &args[index];
        match arg.to_lowercase().as_str() {
            "--debloat" => {}
            "--dry-run" => dry_run = true,
            "--silent" => silent = true,
            "--accept-risk" => accept_risk = true,
            "--preset" => {
                let Some(value) = next_value(args, &mut index) else {
                    return fail("--preset needs a preset name.");
                };
                preset = Some(value);
            }
            "--tweaks" => {
                let Some(value) = next_value(args, &mut index) else {
                    return fail("--tweaks needs a comma-separated id list.");
                };
                tweaks.extend(split_ids(&value));
            }
            "--apps" => {
                let Some(value) = next_value(args, &mut index) else {
                    return fail("--apps needs a comma-separated id list.");
                };
                apps.extend(split_ids(&value));
            }
            "--user" => {
                let Some(value) = next_value(args, &mut index) else {
                    return fail("--user needs a profile name or SID.");
                };
                user = value;
            }
            _ => return fail(&format!("Unknown debloat option '{arg}'.")),
        }
        index += 1;
    }

    if silent && !accept_risk {
        return fail("--silent requires --accept-risk. Nothing was changed.");
    }
    if preset.is_none() && tweaks.is_empty() && apps.is_empty() {
        return fail("Choose --preset, --tweaks or --apps.");
    }
    let preset_ids = ["recommended", "privacy", "performance", "minimal", "custom"];
    if let Some(value) = &preset
        && !preset_ids
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(value))
    {
        return fail(&format!(
            "Unknown preset '{value}'. Use recommended, privacy, performance, minimal, custom."
        ));
    }
    if preset.is_none() && tweaks.is_empty() {
        return fail("App removal is not enabled; --apps can only accompany a tweak selection.");
    }

    DebloatCommandParse {
        options: Some(DebloatCommandOptions {
            dry_run,
            silent,
            accept_risk,
            preset: preset.map(|value| value.to_lowercase()),
            tweaks: unique(tweaks),
            apps: unique(apps),
            user,
        }),
        error: None,
    }
}

fn next_value(args: &[String], index: &mut usize) -> Option<String> {
    if *index + 1 >= args.len() {
        return None;
    }
    *index += 1;
    Some(args[*index].clone())
}

fn split_ids(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

fn unique(values: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    values
        .into_iter()
        .filter(|value| seen.insert(value.clone()))
        .collect()
}

fn fail(message: &str) -> DebloatCommandParse {
    DebloatCommandParse {
        options: None,
        error: Some(message.to_owned()),
    }
}
