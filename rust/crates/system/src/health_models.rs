// SPDX-License-Identifier: GPL-3.0-or-later
//! Health check models, stage order, outcomes, ring layout and report texts (card V10-R3-05),
//! ported from C# `HealthCheckModels`, `HealthCheckStageItem` and `HealthCheckRing`.

/// The seven checks in the canonical order (`HealthCheckStages.Ordered`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HealthStage {
    /// PC information.
    PcInformation,
    /// Network check.
    Network,
    /// Space cleanup.
    Space,
    /// App review.
    Apps,
    /// Usage traces.
    UsageTraces,
    /// Default settings.
    Defaults,
    /// Startup.
    Startup,
}

impl HealthStage {
    /// Canonical stage order.
    pub const ORDERED: [Self; 7] = [
        Self::PcInformation,
        Self::Network,
        Self::Space,
        Self::Apps,
        Self::UsageTraces,
        Self::Defaults,
        Self::Startup,
    ];

    /// C# enum name, used in JSON and golden vectors.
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

    /// Alias for [`Self::name`].
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.name()
    }

    /// Parses a C# enum name.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "PcInformation" => Some(Self::PcInformation),
            "Network" => Some(Self::Network),
            "Space" => Some(Self::Space),
            "Apps" => Some(Self::Apps),
            "UsageTraces" => Some(Self::UsageTraces),
            "Defaults" => Some(Self::Defaults),
            "Startup" => Some(Self::Startup),
            _ => None,
        }
    }

    /// Full stage title (`HealthCheckStages.Title`).
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::PcInformation => "PC information",
            Self::Network => "Network check",
            Self::Space => "Space cleanup",
            Self::Apps => "App review",
            Self::UsageTraces => "Usage traces",
            Self::Defaults => "Default settings",
            Self::Startup => "Startup",
        }
    }

    /// Compact chip label (`HealthCheckRing.ShortTitle`).
    #[must_use]
    pub fn short_title(self) -> &'static str {
        match self {
            Self::PcInformation => "PC info",
            Self::Network => "Network",
            Self::Space => "Space",
            Self::Apps => "Apps",
            Self::UsageTraces => "Traces",
            Self::Defaults => "Defaults",
            Self::Startup => "Startup",
        }
    }

    /// Zero-based canonical position.
    #[must_use]
    pub fn order_of(self) -> usize {
        Self::ORDERED
            .iter()
            .position(|stage| *stage == self)
            .unwrap_or(usize::MAX)
    }

    /// Icon key for the result card (`HealthResultCard.Icon`).
    #[must_use]
    pub fn icon_key(self) -> &'static str {
        match self {
            Self::PcInformation => "Cpu",
            Self::Network => "Network",
            Self::Space => "DeepCleanup",
            Self::Apps => "ProcessList",
            Self::UsageTraces => "History",
            Self::Defaults => "Settings",
            Self::Startup => "Startup",
        }
    }

    /// One-line description shown under the checklist row (`HealthCheckViewModel.Stages`).
    #[must_use]
    pub fn check_text(self) -> &'static str {
        match self {
            Self::PcInformation => "OS build, uptime, RAM, drives and thermal",
            Self::Network => "Adapter, gateway, DNS and internet reachability",
            Self::Space => "Read-only scan of safe and caution cleanup items",
            Self::Apps => "Installed apps, sizes and rarely used candidates",
            Self::UsageTraces => "Recent items, jump lists and Run dialog history",
            Self::Defaults => "Drift from FPM's recorded default settings",
            Self::Startup => "Enabled startup entries and their measured impact",
        }
    }
}

/// How one stage ended (`HealthCheckOutcome`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HealthCheckOutcome {
    /// Not started yet.
    Pending,
    /// Running now.
    Running,
    /// Answered with a measured result.
    Done,
    /// Answered with a reason the source could not be read.
    Unavailable,
    /// Stopped by cancellation.
    Cancelled,
    /// Never ran because the run ended early.
    NotRun,
}

impl HealthCheckOutcome {
    /// Every outcome in C# declaration order.
    pub const ALL: [Self; 6] = [
        Self::Pending,
        Self::Running,
        Self::Done,
        Self::Unavailable,
        Self::Cancelled,
        Self::NotRun,
    ];

    /// C# enum name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Unavailable => "Unavailable",
            Self::Cancelled => "Cancelled",
            Self::NotRun => "NotRun",
        }
    }

    /// Alias for [`Self::name`].
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.name()
    }

    /// Parses a C# enum name.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "Pending" => Some(Self::Pending),
            "Running" => Some(Self::Running),
            "Done" => Some(Self::Done),
            "Unavailable" => Some(Self::Unavailable),
            "Cancelled" => Some(Self::Cancelled),
            "NotRun" => Some(Self::NotRun),
            _ => None,
        }
    }

    /// True for a real answer (`Done` or `Unavailable`).
    #[must_use]
    pub fn is_answered(self) -> bool {
        matches!(self, Self::Done | Self::Unavailable)
    }

    /// Outcome glyph on `HealthCheckStageResult` (`✓`, `!`, `–`, `…` or empty).
    #[must_use]
    pub fn result_outcome_word(self) -> &'static str {
        match self {
            Self::Done => "✓",
            Self::Unavailable => "!",
            Self::Cancelled | Self::NotRun => "–",
            Self::Running => "…",
            Self::Pending => "",
        }
    }

    /// Alias for [`Self::result_outcome_word`].
    #[must_use]
    pub fn result_word(self) -> &'static str {
        self.result_outcome_word()
    }

    /// Status word on `HealthCheckStageItem` (never colour alone).
    #[must_use]
    pub fn status_word(self) -> &'static str {
        match self {
            Self::Pending => "Waiting",
            Self::Running => "Scanning…",
            Self::Done => "Normal",
            Self::Unavailable => "Unavailable",
            Self::Cancelled => "Stopped",
            Self::NotRun => "Not run",
        }
    }

    /// Outcome glyph on `HealthCheckStageItem`.
    #[must_use]
    pub fn item_word(self) -> &'static str {
        match self {
            Self::Pending => "•",
            Self::Running => "…",
            Self::Done => "✓",
            Self::Unavailable => "!",
            Self::Cancelled | Self::NotRun => "–",
        }
    }
}

/// One stage's measured answer (`HealthCheckStageResult`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthCheckStageResult {
    /// Stage.
    pub stage: HealthStage,
    /// Stage title.
    pub title: String,
    /// Outcome.
    pub outcome: HealthCheckOutcome,
    /// Measured sentence or the unavailable reason.
    pub detail: String,
    /// Measured bytes, when the stage reports them.
    pub bytes: Option<i64>,
    /// Measured items, when the stage reports them.
    pub items: Option<i32>,
}

impl HealthCheckStageResult {
    /// Creates a result with no byte or item count.
    #[must_use]
    pub fn new(stage: HealthStage, outcome: HealthCheckOutcome, detail: impl Into<String>) -> Self {
        Self {
            stage,
            title: stage.title().to_owned(),
            outcome,
            detail: detail.into(),
            bytes: None,
            items: None,
        }
    }

    /// A `Done` result.
    #[must_use]
    pub fn done(stage: HealthStage, detail: impl Into<String>) -> Self {
        Self::new(stage, HealthCheckOutcome::Done, detail)
    }

    /// An `Unavailable` result with its reason.
    #[must_use]
    pub fn unavailable(stage: HealthStage, detail: impl Into<String>) -> Self {
        Self::new(stage, HealthCheckOutcome::Unavailable, detail)
    }

    /// True for `Done` or `Unavailable`.
    #[must_use]
    pub fn is_answered(&self) -> bool {
        self.outcome.is_answered()
    }

    /// Outcome glyph (`HealthCheckStageResult.OutcomeWord`).
    #[must_use]
    pub fn outcome_word(&self) -> &'static str {
        self.outcome.result_outcome_word()
    }
}

/// The finished (or cancelled) check (`HealthCheckReport`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthCheckReport {
    /// Stage results.
    pub stages: Vec<HealthCheckStageResult>,
    /// True when every stage answered.
    pub completed: bool,
    /// True when cancellation stopped the run.
    pub cancelled: bool,
}

impl HealthCheckReport {
    /// True when the run was cancelled or ended incomplete.
    #[must_use]
    pub fn is_incomplete(&self) -> bool {
        self.cancelled || !self.completed
    }

    /// Number of stages that answered (`Done` or `Unavailable`).
    #[must_use]
    pub fn answered_count(&self) -> usize {
        self.stages
            .iter()
            .filter(|stage| stage.is_answered())
            .count()
    }

    /// Summary sentence (`HealthCheckReport.SummaryText`).
    #[must_use]
    pub fn summary_text(&self) -> String {
        let answered = self.answered_count();
        let total = self.stages.len();
        if self.cancelled {
            format!("Check cancelled after {answered} of {total} stages — incomplete.")
        } else if self.completed {
            format!("Checked {answered} of {total} stages.")
        } else {
            format!("Check stopped after {answered} of {total} stages — incomplete.")
        }
    }
}
