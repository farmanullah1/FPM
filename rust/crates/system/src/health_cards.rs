// SPDX-License-Identifier: GPL-3.0-or-later
//! Health result cards ported from C# `HealthResultCard` in `HealthCheckResult.cs`
//! (card V10-R3-05). Only what a stage actually measured; an unavailable stage keeps its reason.

use fpm_core::format_bytes;

use crate::health_models::{
    HealthCheckOutcome, HealthCheckReport, HealthCheckStageResult, HealthStage,
};

/// One result card (`HealthResultCard`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthResultCard {
    /// Stage identity.
    pub stage: HealthStage,
    /// Card headline.
    pub title: String,
    /// Card supporting line.
    pub subtitle: String,
    /// Icon key.
    pub icon_key: &'static str,
    /// True when the card measured something worth acting on.
    pub is_problem: bool,
    /// True when the card has no reading.
    pub is_unavailable: bool,
    /// True when the card is healthy.
    pub is_healthy: bool,
    /// Measured bytes behind the card.
    pub bytes: i64,
}

fn icon(stage: HealthStage) -> &'static str {
    match stage {
        HealthStage::PcInformation => "Cpu",
        HealthStage::Network => "Network",
        HealthStage::Space => "DeepCleanup",
        HealthStage::Apps => "ProcessList",
        HealthStage::UsageTraces => "History",
        HealthStage::Defaults => "Settings",
        HealthStage::Startup => "Startup",
    }
}

/// Builds the cards for a report in canonical stage order (`HealthResultCard.Build`).
#[must_use]
pub fn build_cards(report: &HealthCheckReport) -> Vec<HealthResultCard> {
    let mut stages: Vec<&HealthCheckStageResult> = report.stages.iter().collect();
    stages.sort_by_key(|stage| stage.stage.order_of());
    stages.into_iter().map(build_card).collect()
}

#[allow(clippy::too_many_lines)]
fn build_card(result: &HealthCheckStageResult) -> HealthResultCard {
    let title = result.stage.title();
    if result.outcome == HealthCheckOutcome::Unavailable {
        return HealthResultCard {
            stage: result.stage,
            title: title.to_owned(),
            subtitle: result.detail.clone(),
            icon_key: icon(result.stage),
            is_problem: false,
            is_unavailable: true,
            is_healthy: false,
            bytes: 0,
        };
    }
    if !matches!(
        result.outcome,
        HealthCheckOutcome::Done | HealthCheckOutcome::Unavailable
    ) {
        return HealthResultCard {
            stage: result.stage,
            title: title.to_owned(),
            subtitle: "Not checked — the run ended before this stage.".to_owned(),
            icon_key: icon(result.stage),
            is_problem: false,
            is_unavailable: true,
            is_healthy: false,
            bytes: 0,
        };
    }
    let bytes = result.bytes.unwrap_or(0);
    let items = result.items.unwrap_or(0);
    match result.stage {
        HealthStage::Space => HealthResultCard {
            stage: result.stage,
            title: format!("{} can be freed", format_bytes(bytes)),
            subtitle: format!("{items} cleanup candidate(s) measured (safe and caution)."),
            icon_key: "DeepCleanup",
            is_problem: bytes > 0,
            is_unavailable: false,
            is_healthy: false,
            bytes,
        },
        HealthStage::UsageTraces => HealthResultCard {
            stage: result.stage,
            title: format!("{items} usage trace(s) found"),
            subtitle: "Recent items, jump lists and Run dialog history; review before changing."
                .to_owned(),
            icon_key: "History",
            is_problem: items > 0,
            is_unavailable: false,
            is_healthy: false,
            bytes: 0,
        },
        HealthStage::Startup => HealthResultCard {
            stage: result.stage,
            title: format!("{items} startup entr(ies) enabled"),
            subtitle: result.detail.clone(),
            icon_key: "Startup",
            is_problem: items > 0,
            is_unavailable: false,
            is_healthy: false,
            bytes: 0,
        },
        HealthStage::Apps => HealthResultCard {
            stage: result.stage,
            title: format!("{items} app(s) installed"),
            subtitle:
                "Installed sizes were read; stale-app suggestions arrive with the Apps page (V8-11)."
                    .to_owned(),
            icon_key: "ProcessList",
            is_problem: false,
            is_unavailable: false,
            is_healthy: true,
            bytes: 0,
        },
        HealthStage::Network => {
            let lower = result.detail.to_lowercase();
            let normal = !lower.contains("no internet") && !lower.starts_with("degraded");
            HealthResultCard {
                stage: result.stage,
                title: if normal {
                    "Network is healthy"
                } else {
                    "Network needs a look"
                }
                .to_owned(),
                subtitle: result.detail.clone(),
                icon_key: "Network",
                is_problem: !normal,
                is_unavailable: false,
                is_healthy: normal,
                bytes: 0,
            }
        }
        HealthStage::PcInformation => HealthResultCard {
            stage: result.stage,
            title: "PC information read".to_owned(),
            subtitle: result.detail.clone(),
            icon_key: "Cpu",
            is_problem: false,
            is_unavailable: false,
            is_healthy: true,
            bytes: 0,
        },
        HealthStage::Defaults => HealthResultCard {
            stage: result.stage,
            title: title.to_owned(),
            subtitle: result.detail.clone(),
            icon_key: icon(result.stage),
            is_problem: false,
            is_unavailable: false,
            is_healthy: true,
            bytes: 0,
        },
    }
}
