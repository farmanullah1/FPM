// SPDX-License-Identifier: GPL-3.0-or-later
//! Health-check cleanup handoff, ported from C# `HealthCleanupSelection.cs` (card V10-R2-02).

use serde::{Deserialize, Serialize};

use crate::catalog::Tier;
use crate::format::format_bytes;
use crate::scanner::ScanCandidate;

/// Health-check stage names; mirrors C# `PCManager.Core.Health.HealthStage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum HealthStage {
    /// PC information card.
    PcInformation,
    /// Network card.
    Network,
    /// Storage space card.
    Space,
    /// Apps card.
    Apps,
    /// Usage-history traces card.
    UsageTraces,
    /// Defaults card.
    Defaults,
    /// Startup card.
    Startup,
}

/// All stages in C# declaration order.
pub const ALL_STAGES: [HealthStage; 7] = [
    HealthStage::PcInformation,
    HealthStage::Network,
    HealthStage::Space,
    HealthStage::Apps,
    HealthStage::UsageTraces,
    HealthStage::Defaults,
    HealthStage::Startup,
];

impl HealthStage {
    /// Name used as the golden-vector key (matches the C# enum name).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::PcInformation => "PcInformation",
            Self::Network => "Network",
            Self::Space => "Space",
            Self::Apps => "Apps",
            Self::UsageTraces => "UsageTraces",
            Self::Defaults => "Defaults",
            Self::Startup => "Startup",
        }
    }
}

/// The cards ticked in the health check, handed to the cleanup window as a selection.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct HealthCleanupRequest {
    /// Ticked stages.
    pub stages: Vec<HealthStage>,
    /// Number of ticked cards.
    pub cards: u32,
    /// Total bytes the cards reported.
    pub bytes: u64,
}

impl HealthCleanupRequest {
    /// True when no card is ticked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cards == 0
    }

    /// True when `stage` is among the ticked stages.
    #[must_use]
    pub fn includes(&self, stage: HealthStage) -> bool {
        self.stages.contains(&stage)
    }

    /// The primary button text: `"Optimize now"` at zero, otherwise with count and size.
    #[must_use]
    pub fn button_text(&self) -> String {
        if self.cards == 0 {
            "Optimize now".to_owned()
        } else {
            format!(
                "Optimize now · {} · {}",
                self.cards,
                format_bytes(i64::try_from(self.bytes).unwrap_or(i64::MAX))
            )
        }
    }
}

/// The Space card is the only stage backed by cleanup candidates in this build.
#[must_use]
pub fn is_actionable(stage: HealthStage) -> bool {
    stage == HealthStage::Space
}

/// True when `request` ticks a row with the given tier and byte count.
#[must_use]
pub fn includes_row(request: &HealthCleanupRequest, tier: Tier, bytes: u64) -> bool {
    request.includes(HealthStage::Space) && bytes > 0 && tier != Tier::OptIn
}

/// True when `request` ticks `row`.
#[must_use]
pub fn includes_candidate(request: &HealthCleanupRequest, row: &ScanCandidate) -> bool {
    includes_row(request, row.rule.tier, row.bytes)
}

/// Ticks exactly the rows the request owns and clears the rest; returns the ticked count.
pub fn apply_request(request: &HealthCleanupRequest, rows: &mut [ScanCandidate]) -> usize {
    let mut ticked = 0;
    for row in rows.iter_mut() {
        row.is_selected = includes_candidate(request, row);
        if row.is_selected {
            ticked += 1;
        }
    }
    ticked
}
