// SPDX-License-Identifier: GPL-3.0-or-later
//! JSON payload builders for the Home health check and score cards (card V10-R3-05).

use fpm_cleanup::{HealthCleanupRequest, HealthStage as CleanupStage};
use fpm_system::{
    CHECK_TEXTS, HealthCheckReport, HealthCheckStageResult, HealthResultCard, HealthScoreReport,
    HealthStage, HealthVerdict, progress_text, rail_items,
};
use serde_json::{Value, json};

fn stage_json(stage: &HealthCheckStageResult, ticked_space: bool, space_bytes: i64) -> Value {
    let words = fpm_system::stage_words(stage.outcome);
    let actionable = stage.stage == HealthStage::Space && space_bytes > 0;
    json!({
        "stage": stage.stage.name(),
        "title": stage.title,
        "checkText": CHECK_TEXTS[stage.stage.order_of().min(6)],
        "outcome": stage.outcome.name(),
        "detail": stage.detail,
        "outcomeWord": words.outcome_word,
        "statusWord": words.status_word,
        "isPending": words.is_pending,
        "isRunning": words.is_running,
        "isDone": words.is_done,
        "isUnavailable": words.is_unavailable,
        "isStopped": words.is_stopped,
        "isAnswered": words.is_answered,
        "bytes": stage.bytes,
        "items": stage.items,
        "actionable": actionable,
        "ticked": actionable && ticked_space
    })
}

pub fn request_json(cards: &[HealthResultCard], ticked_space: bool) -> Value {
    let space = cards.iter().find(|card| card.stage == HealthStage::Space);
    let bytes = space.map_or(0, |card| card.bytes.max(0));
    let ticked = ticked_space && bytes > 0;
    let request = HealthCleanupRequest {
        stages: if ticked {
            vec![CleanupStage::Space]
        } else {
            Vec::new()
        },
        cards: u32::from(ticked),
        bytes: u64::try_from(bytes).unwrap_or(0),
    };
    json!({
        "stage": "Space",
        "actionable": bytes > 0,
        "ticked": ticked,
        "requiredBytes": bytes,
        "stages": if ticked { vec!["Space"] } else { Vec::<&str>::new() },
        "cards": request.cards,
        "bytes": request.bytes,
        "buttonText": request.button_text()
    })
}

pub fn score_json(score: &HealthScoreReport, status: &str) -> Value {
    let factors: Vec<Value> = score
        .factors
        .iter()
        .map(|factor| {
            json!({
                "key": factor.key,
                "label": factor.label,
                "maximumDeduction": factor.maximum_deduction,
                "isAvailable": factor.is_available,
                "deduction": factor.deduction,
                "deductionText": factor.deduction_text(),
                "explanation": factor.explanation,
                "unavailableReason": factor.unavailable_reason
            })
        })
        .collect();
    json!({
        "isScored": score.is_scored,
        "score": score.score,
        "scoreText": score.score_text(),
        "bandWord": score.band_word,
        "summaryText": score.summary_text(),
        "message": score.message,
        "deductionTotal": score.deduction_total(),
        "hasDeductions": score.has_deductions(),
        "availableCount": score.available_count(),
        "factors": factors,
        "statusMessage": status
    })
}

pub fn report_json(report: &HealthCheckReport, ticked_space: bool) -> Value {
    let space_bytes = report
        .stages
        .iter()
        .find(|stage| stage.stage == HealthStage::Space)
        .and_then(|stage| stage.bytes)
        .unwrap_or(0);
    let stages: Vec<Value> = report
        .stages
        .iter()
        .map(|stage| stage_json(stage, ticked_space, space_bytes))
        .collect();
    json!({
        "completed": report.completed,
        "cancelled": report.cancelled,
        "isIncomplete": report.is_incomplete(),
        "answeredCount": report.answered_count(),
        "progressText": progress_text(report.answered_count()),
        "summaryText": report.summary_text(),
        "stages": stages
    })
}

pub fn verdict_json(verdict: &HealthVerdict) -> Value {
    json!({
        "level": verdict.level.name(),
        "title": verdict.title,
        "subtitle": verdict.subtitle,
        "badgeWord": verdict.badge_word,
        "showsAttentionBadge": verdict.shows_attention_badge()
    })
}

pub fn cards_json(cards: &[HealthResultCard], ticked_space: bool) -> Vec<Value> {
    let mut stage_ticked = ticked_space;
    cards
        .iter()
        .map(|card| {
            let actionable = card.stage == HealthStage::Space && card.bytes > 0;
            let ticked = actionable && stage_ticked;
            if card.stage != HealthStage::Space {
                stage_ticked = false;
            }
            json!({
                "stage": card.stage.name(),
                "title": card.title,
                "subtitle": card.subtitle,
                "iconKey": card.icon_key,
                "isProblem": card.is_problem,
                "isUnavailable": card.is_unavailable,
                "isHealthy": card.is_healthy,
                "bytes": card.bytes,
                "actionable": actionable,
                "ticked": ticked
            })
        })
        .collect()
}

pub fn rail_json() -> Vec<Value> {
    rail_items()
        .into_iter()
        .map(|item| {
            json!({
                "label": item.label,
                "iconKey": item.icon_key,
                "stage": item.stage.map(HealthStage::name),
                "isReport": item.is_report,
                "selected": item.selected
            })
        })
        .collect()
}

pub fn ring_json() -> Value {
    let chips: Vec<Value> = fpm_system::chip_positions()
        .iter()
        .map(|chip| {
            json!({
                "stage": chip.stage.name(),
                "shortTitle": chip.stage.short_title(),
                "left": chip.left,
                "top": chip.top
            })
        })
        .collect();
    json!({
        "canvasWidth": fpm_system::HealthCheckRing::CANVAS_WIDTH,
        "canvasHeight": fpm_system::HealthCheckRing::CANVAS_HEIGHT,
        "centreX": fpm_system::HealthCheckRing::CENTRE_X,
        "centreY": fpm_system::HealthCheckRing::CENTRE_Y,
        "chips": chips
    })
}

#[allow(clippy::too_many_arguments)]
pub fn state_json(
    report: Option<&HealthCheckReport>,
    verdict: Option<&HealthVerdict>,
    score: Option<&HealthScoreReport>,
    cards: &[HealthResultCard],
    checked_at: Option<&str>,
    ticked_space: bool,
    previous_text: &str,
    export_path: Option<&str>,
    status_message: &str,
) -> Value {
    let has_report = report.is_some();
    json!({
        "hasReport": has_report,
        "running": false,
        "canCancel": false,
        "statusMessage": status_message,
        "previousCheckText": previous_text,
        "checkedAt": checked_at,
        "exportPath": export_path,
        "rail": rail_json(),
        "ring": ring_json(),
        "report": report.map(|value| report_json(value, ticked_space)),
        "verdict": verdict.map(verdict_json),
        "cards": cards_json(cards, ticked_space),
        "score": score.map(|value| score_json(value, status_message)),
        "request": request_json(cards, ticked_space)
    })
}
