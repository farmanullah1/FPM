// SPDX-License-Identifier: GPL-3.0-or-later
//! Health check view words, ring layout, rail items and constant texts (card V10-R3-05), ported
//! from C# `HealthCheckStageItem`, `HealthCheckRing` and `HealthCheckViewModel`.

use crate::health_models::{HealthCheckOutcome, HealthStage};

/// Text and boolean flags for one stage checklist item (`HealthCheckStageItem` words).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct StageWords {
    /// Status word.
    pub status_word: &'static str,
    /// Outcome glyph.
    pub outcome_word: &'static str,
    /// Pending flag.
    pub is_pending: bool,
    /// Running flag.
    pub is_running: bool,
    /// Done flag.
    pub is_done: bool,
    /// Unavailable flag.
    pub is_unavailable: bool,
    /// Stopped (cancelled or not run) flag.
    pub is_stopped: bool,
    /// Answered flag.
    pub is_answered: bool,
}

/// Builds the checklist words for an outcome (`stage_words`).
#[must_use]
pub fn stage_words(outcome: HealthCheckOutcome) -> StageWords {
    StageWords {
        status_word: outcome.status_word(),
        outcome_word: outcome.item_word(),
        is_pending: outcome == HealthCheckOutcome::Pending,
        is_running: outcome == HealthCheckOutcome::Running,
        is_done: outcome == HealthCheckOutcome::Done,
        is_unavailable: outcome == HealthCheckOutcome::Unavailable,
        is_stopped: matches!(
            outcome,
            HealthCheckOutcome::Cancelled | HealthCheckOutcome::NotRun
        ),
        is_answered: outcome.is_answered(),
    }
}

/// Fixed ring layout (`HealthCheckRing`): seven chips around a 96 DIP icon, constant geometry.
pub struct HealthCheckRing;

const RING_ANGLES: [f64; 7] = [90.0, 38.57, -12.86, -64.29, -115.71, -167.14, 141.43];
const RING_RADIUS_X: f64 = 172.0;
const RING_RADIUS_Y: f64 = 78.0;

impl HealthCheckRing {
    /// Canvas width.
    pub const CANVAS_WIDTH: f64 = 440.0;
    /// Canvas height.
    pub const CANVAS_HEIGHT: f64 = 196.0;
    /// Centre X.
    pub const CENTRE_X: f64 = 220.0;
    /// Centre Y.
    pub const CENTRE_Y: f64 = 100.0;

    /// X centre of stage chip `index` before subtracting half the chip width.
    fn x(index: usize) -> f64 {
        let angle = RING_ANGLES[index.min(RING_ANGLES.len() - 1)];
        Self::CENTRE_X + RING_RADIUS_X * (angle * std::f64::consts::PI / 180.0).cos()
    }

    /// Y centre of stage chip `index` before subtracting half the chip height.
    fn y(index: usize) -> f64 {
        let angle = RING_ANGLES[index.min(RING_ANGLES.len() - 1)];
        Self::CENTRE_Y - RING_RADIUS_Y * (angle * std::f64::consts::PI / 180.0).sin()
    }

    /// Left edge of chip `index` (`ChipLeft`).
    #[must_use]
    pub fn chip_left(index: usize) -> f64 {
        Self::x(index) - 48.0
    }

    /// Top edge of chip `index` (`ChipTop`).
    #[must_use]
    pub fn chip_top(index: usize) -> f64 {
        Self::y(index) - 13.0
    }
}

/// One secondary-rail item (`HealthRailItem`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthRailItem {
    /// Visible label.
    pub label: &'static str,
    /// Icon key.
    pub icon_key: &'static str,
    /// Stage highlighted by this item, when it is a stage.
    pub stage: Option<HealthStage>,
    /// True for the Report panel item.
    pub is_report: bool,
    /// True for the initially selected Summary item.
    pub selected: bool,
}

/// Rail items in C# order: Summary, seven stages and Report (no Startup entry, as in C#).
#[must_use]
pub fn rail_items() -> Vec<HealthRailItem> {
    vec![
        HealthRailItem {
            label: "Summary",
            icon_key: "HealthCheck",
            stage: None,
            is_report: false,
            selected: true,
        },
        HealthRailItem {
            label: "PC information",
            icon_key: "Cpu",
            stage: Some(HealthStage::PcInformation),
            is_report: false,
            selected: false,
        },
        HealthRailItem {
            label: "Network",
            icon_key: "Network",
            stage: Some(HealthStage::Network),
            is_report: false,
            selected: false,
        },
        HealthRailItem {
            label: "Space",
            icon_key: "DeepCleanup",
            stage: Some(HealthStage::Space),
            is_report: false,
            selected: false,
        },
        HealthRailItem {
            label: "Apps",
            icon_key: "ProcessList",
            stage: Some(HealthStage::Apps),
            is_report: false,
            selected: false,
        },
        HealthRailItem {
            label: "Usage traces",
            icon_key: "History",
            stage: Some(HealthStage::UsageTraces),
            is_report: false,
            selected: false,
        },
        HealthRailItem {
            label: "Default settings",
            icon_key: "Settings",
            stage: Some(HealthStage::Defaults),
            is_report: false,
            selected: false,
        },
        HealthRailItem {
            label: "Report",
            icon_key: "Report",
            stage: None,
            is_report: true,
            selected: false,
        },
    ]
}

/// Fixed chip position around the ring for one stage index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HealthChipPosition {
    /// Stage.
    pub stage: HealthStage,
    /// Chip left edge.
    pub left: f64,
    /// Chip top edge.
    pub top: f64,
}

/// Seven fixed chip positions (`HealthCheckRing.ChipLeft/ChipTop`).
#[must_use]
pub fn chip_positions() -> [HealthChipPosition; 7] {
    let mut positions = [HealthChipPosition {
        stage: HealthStage::PcInformation,
        left: 0.0,
        top: 0.0,
    }; 7];
    for (index, stage) in HealthStage::ORDERED.iter().enumerate() {
        positions[index] = HealthChipPosition {
            stage: *stage,
            left: HealthCheckRing::chip_left(index),
            top: HealthCheckRing::chip_top(index),
        };
    }
    positions
}

/// Constant texts around the run (`HealthCheckViewModel` and `HealthCheckStageItem`).
pub const INITIAL_DETAIL: &str = "Not checked yet.";
/// Detail while a stage scans.
pub const SCANNING_DETAIL: &str = "Scanning…";
/// Detail for a cancelled stage.
pub const CANCELLED_DETAIL: &str = "Stopped — the check was cancelled.";
/// Detail for a stage that never ran after cancellation.
pub const NOT_RUN_DETAIL: &str = "Not checked — the check was cancelled.";
/// Error prefix when a probe throws.
pub const COULD_NOT_CHECK_PREFIX: &str = "Could not check: ";
/// Initial title while the check runs.
pub const INITIAL_TITLE: &str = "Checking your PC…";
/// Initial subtitle while the check runs.
pub const INITIAL_SUBTITLE: &str = "Starting the seven checks…";
/// Card neutral subtitle for the Apps card.
pub const APPS_CARD_SUBTITLE: &str =
    "Installed sizes were read; stale-app suggestions arrive with the Apps page (V8-11).";
/// Card subtitle for the Usage traces card.
pub const USAGE_TRACES_CARD_SUBTITLE: &str =
    "Recent items, jump lists and Run dialog history; review before changing.";
/// Card subtitle for cards that did not run.
pub const NOT_CHECKED_CARD_SUBTITLE: &str = "Not checked — the run ended before this stage.";
/// Progress text for `answered` of seven checks.
#[must_use]
pub fn progress_text(answered: usize) -> String {
    format!("{answered} of 7 checks answered")
}
