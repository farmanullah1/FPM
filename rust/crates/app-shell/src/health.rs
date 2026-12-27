// SPDX-License-Identifier: GPL-3.0-or-later
//! Home health check and health score commands (card V10-R3-05). The check runs synchronously on
//! an explicit user press; Network and Default settings answer Unavailable with an honest reason.
//! Space is the only actionable card and hands its selection to Storage cleanup for approval.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fpm_cleanup::{HealthCleanupRequest, HealthStage as CleanupStage};
use fpm_system::{
    HealthCheckProbe, HealthCheckReport, HealthCheckRunner, HealthResultCard,
    HealthScoreCalculator, HealthScoreReport, HealthStage, HealthVerdict, ProbeResult,
    SCORE_UNAVAILABLE_BAND, SCORE_UNAVAILABLE_MESSAGE, build_health_cards, build_health_markdown,
    export_file_stamp, local_minute_of_timestamp, previous_check_text,
};
use serde_json::{Value, json};

use crate::health_data;
use crate::health_json;

struct Session {
    report: Option<HealthCheckReport>,
    score: Option<HealthScoreReport>,
    verdict: Option<HealthVerdict>,
    cards: Vec<HealthResultCard>,
    checked_at: Option<String>,
    export_path: Option<String>,
    ticked_space: bool,
    previous_text: String,
    status_message: String,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            report: None,
            score: None,
            verdict: None,
            cards: Vec::new(),
            checked_at: None,
            export_path: None,
            ticked_space: false,
            previous_text: String::new(),
            status_message: "Not checked yet.".to_owned(),
        }
    }
}

/// Shell state shared by the Home health commands.
#[derive(Default)]
pub struct HealthState {
    inner: Mutex<Session>,
}

impl HealthState {
    fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The health check state is unavailable. Restart the app.".to_owned())
    }
}

fn now_local() -> String {
    #[cfg(windows)]
    {
        fpm_win::local_timestamp(SystemTime::now()).unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        String::new()
    }
}

fn today_local() -> String {
    #[cfg(windows)]
    {
        fpm_win::local_date(SystemTime::now()).map_or_else(
            |_| String::new(),
            |date| format!("{:04}-{:02}-{:02}", date.year, date.month, date.day),
        )
    }
    #[cfg(not(windows))]
    {
        String::new()
    }
}

fn previous_local(utc: &str) -> Option<String> {
    let seconds = fpm_system::parse_iso_utc_seconds(utc)?;
    let time = UNIX_EPOCH.checked_add(Duration::from_secs(u64::try_from(seconds).ok()?))?;
    #[cfg(windows)]
    {
        fpm_win::local_timestamp(time).ok()
    }
    #[cfg(not(windows))]
    {
        let _ = time;
        Some(utc.replace('T', " "))
    }
}

fn load_previous_text() -> String {
    let settings = crate::shell::settings_store().load().settings;
    let previous = settings
        .last_health_check_utc
        .as_deref()
        .and_then(previous_local);
    previous_check_text(
        &settings.last_health_check_status,
        previous.as_deref(),
        &today_local(),
    )
}

fn state_payload(session: &Session) -> Value {
    health_json::state_json(
        session.report.as_ref(),
        session.verdict.as_ref(),
        session.score.as_ref(),
        &session.cards,
        session.checked_at.as_deref(),
        session.ticked_space,
        &session.previous_text,
        session.export_path.as_deref(),
        &session.status_message,
    )
}

/// Returns the Home health card payload without running the check.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn health_state(state: &HealthState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.previous_text = load_previous_text();
    Ok(state_payload(&session).to_string())
}

fn probe<F>(stage: HealthStage, run: F) -> HealthCheckProbe
where
    F: FnMut(&AtomicBool) -> ProbeResult + 'static,
{
    HealthCheckProbe::new(stage, run)
}

/// Runs the seven checks synchronously and stores the finished report in settings and state.
///
/// # Errors
///
/// Returns a message when the state lock fails or the settings cannot be saved.
pub fn health_run(state: &HealthState) -> Result<String, String> {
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
    let report = runner.run(&AtomicBool::new(false), &mut |_| {});
    let score_report = HealthScoreCalculator::calculate(&health_data::score_inputs(&readings));
    let cards = build_health_cards(&report);
    let problems = cards.iter().filter(|card| card.is_problem).count();
    let verdict = HealthVerdict::for_report(&report, Some(&score_report), problems);
    let now_local = now_local();
    let checked_at = local_minute_of_timestamp(&now_local);
    let ticked_space = cards
        .iter()
        .any(|card| card.stage == HealthStage::Space && card.bytes > 0);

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

    let mut session = state.lock()?;
    session.status_message = format!("Checked at {}.", checked_at.clone().unwrap_or_default());
    session.report = Some(report);
    session.score = Some(score_report);
    session.verdict = Some(verdict);
    session.cards = cards;
    session.checked_at = checked_at;
    session.export_path = None;
    session.ticked_space = ticked_space;
    session.previous_text = previous;
    Ok(state_payload(&session).to_string())
}

/// Refreshes only the health score from live readings.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn health_score_refresh(state: &HealthState) -> Result<String, String> {
    let inputs = health_data::read_score_inputs(&crate::shell::data_dir());
    let score = HealthScoreCalculator::calculate(&inputs);
    let mut session = state.lock()?;
    session.score = Some(score);
    let payload = health_json::score_json(
        session.score.as_ref().expect("score"),
        fpm_system::SCORE_REFRESHED_STATUS,
    );
    Ok(payload.to_string())
}

/// Ticks or unticks the Space card (`request` is JSON `{stage, ticked}`).
///
/// # Errors
///
/// Returns a message for invalid request JSON, an unknown or non-actionable stage, or a lock
/// failure.
pub fn health_toggle_card(state: &HealthState, request: &str) -> Result<String, String> {
    let request: Value = serde_json::from_str(request)
        .map_err(|err| format!("Invalid health card request: {err}"))?;
    let stage_name = request
        .get("stage")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if stage_name != "Space" {
        return Err("Only the Space card can be ticked for cleanup.".to_owned());
    }
    let ticked = request
        .get("ticked")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut session = state.lock()?;
    let has_space = session
        .cards
        .iter()
        .any(|card| card.stage == HealthStage::Space && card.bytes > 0);
    if !has_space {
        return Err("There are no Space cleanup bytes to tick.".to_owned());
    }
    session.ticked_space = ticked;
    let mut payload = health_json::request_json(&session.cards, session.ticked_space);
    payload["stages"] = json!(if ticked {
        vec!["Space"]
    } else {
        Vec::<&str>::new()
    });
    Ok(json!({
        "request": payload,
        "ticked": ticked,
        "buttonText": payload["buttonText"]
    })
    .to_string())
}

/// Returns the Storage cleanup handoff for the current ticked cards.
///
/// # Errors
///
/// Returns a message when no health check has run or the lock fails.
pub fn health_optimize(state: &HealthState) -> Result<String, String> {
    let session = state.lock()?;
    if session.report.is_none() {
        return Err("Run the health check first, then choose Optimize now.".to_owned());
    }
    let request = health_json::request_json(&session.cards, session.ticked_space);
    let stages: Vec<CleanupStage> = if session.ticked_space {
        vec![CleanupStage::Space]
    } else {
        Vec::new()
    };
    let cleanup = HealthCleanupRequest {
        stages,
        cards: request["cards"]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(0),
        bytes: request["bytes"].as_u64().unwrap_or(0),
    };
    Ok(json!({
        "navigateTo": "storage",
        "request": cleanup,
        "requestJson": serde_json::to_string(&cleanup).unwrap_or_default(),
        "buttonText": cleanup.button_text(),
        "statusMessage": if cleanup.is_empty() {
            "No health card is ticked; Storage opens with the page selection only."
        } else {
            "Storage opened with the ticked health card selection; review and approve there."
        }
    })
    .to_string())
}

/// Writes the Markdown report to the exports folder under the data directory.
///
/// # Errors
///
/// Returns a message when no check has finished, the timestamp is missing, or the write fails.
pub fn health_export_markdown(state: &HealthState) -> Result<String, String> {
    let session = state.lock()?;
    let Some(report) = session.report.as_ref() else {
        return Err("Run the health check first, then export the report.".to_owned());
    };
    let Some(score) = session.score.as_ref() else {
        return Err("The health score is unavailable; run the health check again.".to_owned());
    };
    let Some(verdict) = session.verdict.as_ref() else {
        return Err("The health verdict is unavailable; run the health check again.".to_owned());
    };
    let stamp = session
        .checked_at
        .as_deref()
        .and_then(export_file_stamp)
        .unwrap_or_else(|| "report".to_owned());
    let checked_at = session
        .checked_at
        .clone()
        .unwrap_or_else(|| now_local().chars().take(16).collect());
    let markdown = build_health_markdown(report, Some(score), verdict, &checked_at);
    let dir = crate::shell::data_dir().join("exports");
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let path = dir.join(format!("fpm-health-check-{stamp}.md"));
    std::fs::write(&path, markdown.as_bytes()).map_err(|error| error.to_string())?;
    let saved = path.display().to_string();
    Ok(json!({
        "savedPath": saved,
        "fileName": path.file_name().and_then(|name| name.to_str()).unwrap_or_default(),
        "statusMessage": format!("Health check report saved to {saved}."),
        "scoreBand": if score.is_scored { score.band_word.clone() } else { SCORE_UNAVAILABLE_BAND.to_owned() },
        "fallbackMessage": SCORE_UNAVAILABLE_MESSAGE
    })
    .to_string())
}
