// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure `--debloat` CLI flow matching `DebloatCli.RunAsync` (card V10-R4-06).
//!
//! Output text comes from `fpm-debloat-win::cli_text`. The engine and profile resolver are
//! injected, so tests exercise every branch without elevation, registry access or console I/O.

use std::collections::BTreeSet;
use std::io::{BufRead, Write};
use std::path::Path;

use fpm_debloat_win::catalog::load_embedded;
use fpm_debloat_win::cli_text::{self, CliResult, PRODUCT_NAME};
use fpm_debloat_win::command_line::parse;
use fpm_debloat_win::engine::{DebloatEngine, DebloatExecutor, NullLogger, RestorePointService};
use fpm_debloat_win::journal::DebloatJournalStore;
use fpm_debloat_win::model::DebloatTargetResolution;
use fpm_debloat_win::planner::plan;
use fpm_debloat_win::presets::select;

/// Dependencies injected into the pure CLI flow.
pub struct CliDeps<'a> {
    /// Elevated or fake debloat executor.
    pub executor: &'a mut dyn DebloatExecutor,
    /// Elevated or fake restore-point service.
    pub restore_point: &'a mut dyn RestorePointService,
    /// Resolves a user token to a typed target.
    pub resolve_target: &'a mut dyn FnMut(&str) -> DebloatTargetResolution,
    /// Shell data folder (journal and backup root).
    pub data_dir: &'a Path,
    /// Current Windows build number.
    pub os_build: i64,
    /// True on Windows 11.
    pub is_windows11: bool,
}

fn write_lines(writer: &mut impl Write, lines: &[String]) -> Result<(), std::io::Error> {
    for line in lines {
        writeln!(writer, "{line}")?;
    }
    Ok(())
}

fn emit(
    out: &mut impl Write,
    err: &mut impl Write,
    result: &CliResult,
) -> Result<(), std::io::Error> {
    write_lines(out, &result.stdout)?;
    write_lines(err, &result.stderr)?;
    if let Some(prompt) = &result.prompt {
        write!(out, "{prompt}")?;
        out.flush()?;
    }
    Ok(())
}

/// Runs one debloat CLI command and returns its exit code.
///
/// # Errors
///
/// Returns an I/O error only when writing stdout/stderr fails; the CLI maps that to exit 1.
#[allow(clippy::too_many_lines, clippy::needless_pass_by_value)]
pub fn run_core(
    args: &[String],
    enabled: bool,
    deps: CliDeps<'_>,
    out: &mut impl Write,
    err: &mut impl Write,
    input: &mut impl BufRead,
) -> Result<i32, std::io::Error> {
    writeln!(out, "{}", cli_text::banner(PRODUCT_NAME))?;

    if !enabled {
        let result = cli_text::feature_off(PRODUCT_NAME);
        write_lines(out, &result.stdout[1..])?;
        write_lines(err, &result.stderr)?;
        return Ok(result.exit_code);
    }

    let parsed = parse(args);
    let Some(options) = parsed.options else {
        let result = cli_text::parse_refusal(
            PRODUCT_NAME,
            parsed
                .error
                .as_deref()
                .unwrap_or("Invalid debloat command."),
        );
        write_lines(out, &result.stdout[1..])?;
        write_lines(err, &result.stderr)?;
        return Ok(result.exit_code);
    };

    let catalog = match load_embedded() {
        Ok(catalog) => catalog,
        Err(error) => {
            writeln!(
                err,
                "Refused: The embedded debloat catalog could not be loaded: {error}"
            )?;
            return Ok(2);
        }
    };

    if !options.apps.is_empty() {
        let result = cli_text::apps_refusal(PRODUCT_NAME);
        write_lines(err, &result.stderr)?;
        return Ok(result.exit_code);
    }

    let resolution = (deps.resolve_target)(&options.user);
    let Some(resolved) = resolution.target else {
        let result = cli_text::target_refusal(PRODUCT_NAME, &resolution.message);
        write_lines(err, &result.stderr)?;
        return Ok(result.exit_code);
    };

    let mut ids = BTreeSet::new();
    if let Some(preset) = &options.preset {
        ids.extend(select(&catalog, preset));
    }
    let mut unknown = Vec::new();
    for id in &options.tweaks {
        if catalog.tweaks.iter().any(|tweak| &tweak.id == id) {
            ids.insert(id.clone());
        } else {
            unknown.push(id.clone());
        }
    }
    if !unknown.is_empty() {
        let result = cli_text::unknown_tweaks(PRODUCT_NAME, &unknown);
        write_lines(err, &result.stderr)?;
        return Ok(result.exit_code);
    }
    if ids.is_empty() {
        let result = cli_text::custom_needs_tweaks(PRODUCT_NAME);
        write_lines(err, &result.stderr)?;
        return Ok(result.exit_code);
    }

    let ids: Vec<String> = ids.into_iter().collect();
    let planned = plan(&catalog, &ids, deps.os_build, deps.is_windows11);
    let ready = planned
        .items
        .iter()
        .filter(|item| item.is_runnable())
        .count();

    if options.dry_run {
        let result = cli_text::dry_run(PRODUCT_NAME, &resolved, &planned);
        write_lines(out, &result.stdout[1..])?;
        return Ok(result.exit_code);
    }
    if ready == 0 {
        let result = cli_text::nothing_to_apply(PRODUCT_NAME, &resolved, &planned);
        write_lines(out, &result.stdout[1..])?;
        return Ok(result.exit_code);
    }

    write_lines(out, &cli_text::plan_lines(&resolved, &planned))?;
    if !options.silent {
        write!(out, "{}", cli_text::prompt(ready, &resolved.display_name))?;
        out.flush()?;
        let mut answer = String::new();
        let _ = input.read_line(&mut answer);
        if !answer.trim().eq_ignore_ascii_case("y") {
            writeln!(out, "Cancelled; nothing was changed.")?;
            return Ok(2);
        }
    }

    let journal_dir = deps.data_dir.join("debloat").join("journal");
    let backup_dir = deps.data_dir.join("debloat").join("backups");
    let journal_path = journal_dir.to_string_lossy().into_owned();
    let mut logger = NullLogger;
    let record = {
        let mut engine = DebloatEngine::new(
            deps.executor,
            deps.restore_point,
            &mut logger,
            DebloatJournalStore::new(&journal_dir),
            &backup_dir,
        );
        engine.apply(&ids, deps.os_build, deps.is_windows11, true, &options.user)
    };
    let titles: Vec<String> = record
        .entries
        .iter()
        .map(|entry| entry.title.clone())
        .collect();
    let result = if record.rolled_back {
        cli_text::apply_rolled_back(
            PRODUCT_NAME,
            &resolved,
            &planned,
            &titles,
            &record.failure_message,
            &journal_path,
        )
    } else if !record.completed {
        cli_text::apply_stopped(
            PRODUCT_NAME,
            &resolved,
            &planned,
            &titles,
            &record.failure_message,
        )
    } else {
        cli_text::apply_completed(
            PRODUCT_NAME,
            &resolved,
            &planned,
            &titles,
            record.entries.len(),
            &record.restore_point_status,
            &journal_path,
        )
    };
    emit(out, err, &result)?;
    Ok(result.exit_code)
}
