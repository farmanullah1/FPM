// SPDX-License-Identifier: GPL-3.0-or-later
//! Home PC boost shell commands (card V10-R3-03): one-click Boost with the inline temporary-file
//! consent, Smart boost toggle, memory and temporary-file tiles, and the oracle status texts.
//! Boost trims process working sets; safe user temp files are released only after a manual press
//! and an explicit consent decision that allows it.

use std::sync::{Mutex, MutexGuard};

use fpm_core::format_bytes;
use fpm_settings::{AppSettings, BoostTempConsent};
use fpm_system::{
    BOOST_BUTTON_TOOLTIP, BoostCoordinator, BoostPhase, BoostTrigger, CARD_TITLE,
    CONSENT_ALLOW_LABEL, CONSENT_CANCEL_LABEL, CONSENT_REMEMBER_LABEL, CONSENT_SKIP_LABEL,
    CONSENT_TITLE, INITIAL_BOOST_STATUS, INITIAL_RESULT_TEXT, MEMORY_USAGE_LABEL, MemorySnapshot,
    SMART_OFF, SMART_TOGGLE_LABEL, SMART_TOGGLE_TOOLTIP, STATUS_AUTOMATIC_COMPLETE,
    STATUS_CANCELLED, STATUS_COMPLETE, STATUS_FAILED, TEMP_FILES_LABEL, TempConsentChoice,
    TempConsentPolicy, consent_question, smart_on_text, visual_for,
};
use fpm_ui::MotionLevel;
use serde_json::{Value, json};

#[cfg(not(windows))]
struct Backend;

#[cfg(not(windows))]
impl fpm_system::BoostBackend for Backend {
    fn memory_snapshot(&mut self) -> MemorySnapshot {
        MemorySnapshot::default()
    }

    fn optimize(
        &mut self,
        _cancelled: &dyn Fn() -> bool,
    ) -> Result<fpm_system::MemoryTrimResult, fpm_system::BoostRunError> {
        Err(fpm_system::BoostRunError::Failed(
            "Unavailable: Boost is only available on Windows.".to_owned(),
        ))
    }

    fn clean_safe_temp_files(
        &mut self,
        _cancelled: &dyn Fn() -> bool,
    ) -> Result<i64, fpm_system::BoostRunError> {
        Err(fpm_system::BoostRunError::Failed(
            "Unavailable: Boost is only available on Windows.".to_owned(),
        ))
    }
}

#[cfg(windows)]
type Backend = fpm_system::WindowsBoostBackend;

fn backend() -> Backend {
    #[cfg(windows)]
    {
        fpm_system::WindowsBoostBackend::new(std::process::id())
    }
    #[cfg(not(windows))]
    {
        Backend
    }
}

struct Session {
    coordinator: BoostCoordinator,
    consent_open: bool,
    consent_text: String,
    status_message: String,
    result_line: String,
    notice: String,
    temp_bytes: i64,
}

/// Shell state shared by the Home Boost commands.
pub struct BoostState {
    inner: Mutex<Session>,
}

impl Default for BoostState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Session {
                coordinator: BoostCoordinator::new(),
                consent_open: false,
                consent_text: String::new(),
                status_message: INITIAL_BOOST_STATUS.to_owned(),
                result_line: INITIAL_RESULT_TEXT.to_owned(),
                notice: String::new(),
                temp_bytes: 0,
            }),
        }
    }
}

impl BoostState {
    fn lock(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.inner
            .lock()
            .map_err(|_| "The Boost state is unavailable. Restart the app.".to_owned())
    }
}

fn read_snapshot() -> Option<MemorySnapshot> {
    #[cfg(windows)]
    {
        fpm_system::read_memory_snapshot().ok()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn choice_from_settings(value: BoostTempConsent) -> TempConsentChoice {
    match value {
        BoostTempConsent::Ask => TempConsentChoice::Ask,
        BoostTempConsent::SafeOnly => TempConsentChoice::SafeOnly,
        BoostTempConsent::Never => TempConsentChoice::Never,
    }
}

fn choice_to_settings(value: TempConsentChoice) -> BoostTempConsent {
    match value {
        TempConsentChoice::Ask => BoostTempConsent::Ask,
        TempConsentChoice::SafeOnly => BoostTempConsent::SafeOnly,
        TempConsentChoice::Never => BoostTempConsent::Never,
    }
}

fn motion(settings: &AppSettings) -> MotionLevel {
    if settings.reduce_motion {
        MotionLevel::Reduced
    } else {
        MotionLevel::Full
    }
}

fn payload(session: &Session, settings: &AppSettings, snapshot: Option<MemorySnapshot>) -> String {
    let coordinator = &session.coordinator;
    let phase = coordinator.phase();
    let visual = visual_for(
        phase,
        f64::NAN,
        motion(settings),
        coordinator.was_cancelled(),
    );
    let (load_text, load_percent) = snapshot.map_or_else(
        || ("Unavailable".to_owned(), 0_u32),
        |value| (format!("{}%", value.load_percent), value.load_percent),
    );
    let smart_enabled = settings.smart_boost_enabled;
    let smart_message = if smart_enabled {
        smart_on_text(settings.smart_boost_threshold_percent)
    } else {
        SMART_OFF.to_owned()
    };
    let choice = choice_from_settings(settings.boost_temp_consent);
    json!({
        "phase": phase.as_str(),
        "headline": coordinator.headline(),
        "statusMessage": session.status_message,
        "resultLine": session.result_line,
        "resultDetail": coordinator.result_text(),
        "notice": session.notice,
        "busy": coordinator.is_busy(),
        "visual": {
            "fill": visual.fill.as_str(),
            "showRocket": visual.show_rocket,
            "rocketLeaving": visual.rocket_leaving,
            "showCheck": visual.show_check,
            "shake": visual.shake,
            "showCancel": visual.show_cancel,
            "label": visual.label,
            "compactLabel": visual.compact_label,
            "progress": if visual.progress.is_nan() { 0.0 } else { visual.progress }
        },
        "smartBoostEnabled": smart_enabled,
        "smartMessage": smart_message,
        "consentOpen": session.consent_open,
        "consentText": session.consent_text,
        "consentChoiceLabel": TempConsentPolicy::label(choice),
        "memoryUsageLabel": MEMORY_USAGE_LABEL,
        "memoryLoadText": load_text,
        "memoryLoadPercent": load_percent,
        "tempFilesLabel": TEMP_FILES_LABEL,
        "tempFilesText": format_bytes(session.temp_bytes),
        "cardTitle": CARD_TITLE,
        "buttonTooltip": BOOST_BUTTON_TOOLTIP,
        "smartToggleLabel": SMART_TOGGLE_LABEL,
        "smartToggleTooltip": SMART_TOGGLE_TOOLTIP,
        "consentTitle": CONSENT_TITLE,
        "consentRememberLabel": CONSENT_REMEMBER_LABEL,
        "consentAllowLabel": CONSENT_ALLOW_LABEL,
        "consentSkipLabel": CONSENT_SKIP_LABEL,
        "consentCancelLabel": CONSENT_CANCEL_LABEL
    })
    .to_string()
}

fn run_boost(session: &mut Session, trigger: BoostTrigger, allow_temp: bool) {
    let mut backend = backend();
    session.coordinator.run(&mut backend, trigger, allow_temp);
    let phase = session.coordinator.phase();
    if session.coordinator.was_cancelled() {
        STATUS_CANCELLED.clone_into(&mut session.status_message);
        return;
    }
    if phase == BoostPhase::Failed {
        STATUS_FAILED.clone_into(&mut session.status_message);
        return;
    }
    if let Some(trim) = session.coordinator.last_result() {
        session.result_line = format!(
            "{} working sets trimmed · {} available",
            trim.working_sets_trimmed,
            trim.available_delta_text()
        );
    }
    session
        .coordinator
        .headline()
        .clone_into(&mut session.status_message);
    match trigger {
        BoostTrigger::Automatic => STATUS_AUTOMATIC_COMPLETE,
        BoostTrigger::Manual => STATUS_COMPLETE,
    }
    .clone_into(&mut session.notice);
    session.temp_bytes = fpm_system::reclaimable_temp_bytes();
}

fn current(session: &Session, settings: &AppSettings) -> String {
    payload(session, settings, read_snapshot())
}

/// Returns the Home PC boost card state: memory and temp tiles, settings and status texts.
///
/// # Errors
///
/// Returns a message when the state lock or settings cannot be read.
pub fn boost_state(state: &BoostState) -> Result<String, String> {
    let mut session = state.lock()?;
    session.temp_bytes = fpm_system::reclaimable_temp_bytes();
    let settings = crate::shell::settings_store().load().settings;
    Ok(current(&session, &settings))
}

/// Handles the Boost press: opens the inline temp consent when `TempConsentChoice::Ask` and there
/// is something to release, otherwise runs the manual Boost straight away.
///
/// # Errors
///
/// Returns a message when the state lock fails.
pub fn boost_press(state: &BoostState) -> Result<String, String> {
    let mut session = state.lock()?;
    let settings = crate::shell::settings_store().load().settings;
    let choice = choice_from_settings(settings.boost_temp_consent);
    let reclaimable = if TempConsentPolicy::should_ask(choice) {
        fpm_system::reclaimable_temp_bytes()
    } else {
        0
    };
    session.temp_bytes = reclaimable;
    let plan = TempConsentPolicy::plan(choice, reclaimable);
    if plan.ask {
        session.consent_open = true;
        session.consent_text = consent_question(reclaimable);
        session.notice.clear();
        return Ok(current(&session, &settings));
    }
    session.consent_open = false;
    session.notice.clear();
    run_boost(&mut session, BoostTrigger::Manual, plan.allow_temp);
    Ok(current(&session, &settings))
}

/// Applies the inline consent answer (`request` is JSON `{allow, remember}`), remembers it when
/// asked, and runs the manual Boost with the decided temp setting.
///
/// # Errors
///
/// Returns a message for invalid request JSON or when the state lock or settings fail.
pub fn boost_decide(state: &BoostState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid boost request: {err}"))?;
    let allow = request
        .get("allow")
        .and_then(Value::as_bool)
        .ok_or_else(|| "No boost consent answer was given.".to_owned())?;
    let remember = request
        .get("remember")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    let mut session = state.lock()?;
    let current_choice = choice_from_settings(settings.boost_temp_consent);
    let next = TempConsentPolicy::remember(current_choice, allow, remember);
    if remember {
        settings.boost_temp_consent = choice_to_settings(next);
        store
            .save(&settings)
            .map_err(|error| format!("Could not save the temp-file consent: {error}"))?;
    }
    session.consent_open = false;
    session.consent_text.clear();
    session.notice.clear();
    run_boost(&mut session, BoostTrigger::Manual, allow);
    Ok(current(&session, &settings))
}

/// Saves the Smart boost toggle (`request` is JSON `{enabled}`) and returns the card state.
///
/// # Errors
///
/// Returns a message for invalid request JSON or when the state lock or settings fail.
pub fn boost_set_smart(state: &BoostState, request: &str) -> Result<String, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|err| format!("Invalid boost request: {err}"))?;
    let enabled = request
        .get("enabled")
        .and_then(Value::as_bool)
        .ok_or_else(|| "No Smart boost value was given.".to_owned())?;
    let store = crate::shell::settings_store();
    let mut settings = store.load().settings;
    settings.smart_boost_enabled = enabled;
    store
        .save(&settings)
        .map_err(|error| format!("Could not save Smart boost: {error}"))?;
    let mut session = state.lock()?;
    session.notice = if enabled {
        smart_on_text(settings.smart_boost_threshold_percent)
    } else {
        SMART_OFF.to_owned()
    };
    Ok(current(&session, &settings))
}

/// Cancels the open inline temp consent without running Boost.
///
/// # Errors
///
/// Returns a message when the state lock or settings cannot be read.
pub fn boost_cancel_consent(state: &BoostState) -> Result<String, String> {
    let mut session = state.lock()?;
    let settings = crate::shell::settings_store().load().settings;
    session.consent_open = false;
    CONSENT_CANCEL_LABEL.clone_into(&mut session.notice);
    Ok(current(&session, &settings))
}
