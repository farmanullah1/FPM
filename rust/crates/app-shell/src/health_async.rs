// SPDX-License-Identifier: GPL-3.0-or-later
//! Background health check runner and cancel command (v11 B2). The runner uses the real
//! cancellation flag between stages; a cancelled run stays marked Incomplete.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fpm_system::{
    HealthCheckProbe, HealthCheckReport, HealthCheckRunner, HealthResultCard,
    HealthScoreCalculator, HealthScoreReport, HealthStage, HealthVerdict, ProbeResult,
    build_health_cards, local_minute_of_timestamp,
};

use crate::health::{HealthState, load_previous_text, now_local};
use crate::health_data;

pub(crate) struct Outcome {
    pub(crate) report: HealthCheckReport,
    pub(crate) score: HealthScoreReport,
    pub(crate) verdict: HealthVerdict,
    pub(crate) cards: Vec<HealthResultCard>,
    pub(crate) checked_at: Option<String>,
    pub(crate) ticked_space: bool,
    pub(crate) previous_text: String,
}

fn probe<F>(stage: HealthStage, run: F) -> HealthCheckProbe
where
    F: FnMut(&AtomicBool) -> ProbeResult + 'static,
{
    HealthCheckProbe::new(stage, run)
}

pub(crate) fn check_once(cancel: &AtomicBool) -> Result<Outcome, String> {
    let data_dir = crate::shell::data_dir();
    let readings = Arc::new(health_data::read_all(&data_dir));
    let previous = load_previous_text();
    let mut probes = Vec::new();
    {
        let readings = Arc::clone(&readings);
        probes.push(probe(HealthStage::PcInformation, move |_| {
            ProbeResult::Answered(health_data::pc_result(&readings))
        }));
    }
    probes.push(probe(HealthStage::Network, |_| {
        ProbeResult::Answered(health_data::network_result())
    }));
    {
        let readings = Arc::clone(&readings);
        probes.push(probe(
            HealthStage::Space,
            move |_| match health_data::space_result(&readings) {
                Ok(result) => ProbeResult::Answered(result),
                Err(message) => ProbeResult::Failed(message),
            },
        ));
    }
    {
        let readings = Arc::clone(&readings);
        probes.push(probe(
            HealthStage::Apps,
            move |_| match health_data::apps_result(&readings) {
                Ok(result) => ProbeResult::Answered(result),
                Err(message) => ProbeResult::Failed(message),
            },
        ));
    }
    {
        let readings = Arc::clone(&readings);
        probes.push(probe(HealthStage::UsageTraces, move |_| {
            ProbeResult::Answered(health_data::usage_result(&readings))
        }));
    }
    probes.push(probe(HealthStage::Defaults, |_| {
        ProbeResult::Answered(health_data::defaults_result())
    }));
    {
        let readings = Arc::clone(&readings);
        probes.push(probe(HealthStage::Startup, move |_| {
            ProbeResult::Answered(health_data::startup_result(&readings))
        }));
    }
    let mut runner =
        HealthCheckRunner::new(probes).map_err(|error| format!("Health check failed: {error}"))?;
    let report = runner.run(cancel, &mut |_| {});
    let score_report = HealthScoreCalculator::calculate(&health_data::score_inputs(&readings));
    let cards = build_health_cards(&report);
    let problems = cards.iter().filter(|card| card.is_problem).count();
    let verdict = HealthVerdict::for_report(&report, Some(&score_report), problems);
    let now_local = now_local();
    let checked_at = local_minute_of_timestamp(&now_local);
    let ticked_space = cards
        .iter()
        .any(|card| card.stage == HealthStage::Space && card.bytes > 0);

    if report.completed && !report.cancelled {
        let store = crate::shell::settings_store();
        let mut settings = store.load().settings;
        settings.last_health_check_utc = Some(health_data::iso_utc_now());
        verdict
            .title
            .clone_into(&mut settings.last_health_check_title);
        verdict
            .badge_word
            .clone_into(&mut settings.last_health_check_status);
        store.save(&settings).map_err(|error| error.to_string())?;
    }
    Ok(Outcome {
        report,
        score: score_report,
        verdict,
        cards,
        checked_at,
        ticked_space,
        previous_text: previous,
    })
}

fn store(session: &mut crate::health::Session, outcome: Outcome) {
    let checked_at = outcome.checked_at.clone();
    session.status_message = if outcome.report.cancelled {
        "Check incomplete — the check was cancelled before every stage answered.".to_owned()
    } else if outcome.report.completed {
        format!("Checked at {}.", checked_at.clone().unwrap_or_default())
    } else {
        "Check incomplete.".to_owned()
    };
    session.report = Some(outcome.report);
    session.score = Some(outcome.score);
    session.verdict = Some(outcome.verdict);
    session.cards = outcome.cards;
    session.checked_at = checked_at;
    session.export_path = None;
    session.ticked_space = outcome.ticked_space;
    session.previous_text = outcome.previous_text;
}

/// Starts the seven checks on a worker thread and returns the running state quickly.
///
/// # Errors
///
/// Returns a message when the state lock fails or a run is already active.
pub fn health_start(state: &HealthState) -> Result<String, String> {
    let (handle, cancel) = {
        let mut session = state.lock()?;
        if session.running {
            return Err("The health check is already running.".to_owned());
        }
        session.running = true;
        session.cancel = Arc::new(AtomicBool::new(false));
        "Checking your PC…".clone_into(&mut session.status_message);
        session.previous_text = load_previous_text();
        (Arc::clone(&state.inner), Arc::clone(&session.cancel))
    };
    std::thread::spawn(move || {
        let result = check_once(&cancel);
        if let Ok(mut session) = handle.lock() {
            session.running = false;
            match result {
                Ok(outcome) => store(&mut session, outcome),
                Err(message) => session.status_message = format!("Health check failed: {message}"),
            }
        }
    });
    crate::health::health_state(state)
}

/// Requests cancellation of the active run; the runner stops at the next stage boundary.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn health_cancel(state: &HealthState) -> Result<String, String> {
    {
        let mut session = state.lock()?;
        if session.running {
            session.cancel.store(true, Ordering::Relaxed);
            "Stopping at the current stage — the report stays incomplete."
                .clone_into(&mut session.status_message);
        }
    }
    crate::health::health_state(state)
}
