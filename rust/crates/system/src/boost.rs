// SPDX-License-Identifier: GPL-3.0-or-later
//! Boost pure logic ported from C# `BoostVisualPolicy`, `TempConsentPolicy`, `BoostPolicy`,
//! `BoostPhase`, `BoostButton` labels and `HomeViewModel` texts (card V10-R3-03).

use fpm_core::format_bytes;
use fpm_ui::MotionLevel;

/// In-button label when Boost is ready.
pub const IDLE_LABEL: &str = "Boost";
/// In-button label while a Boost run is busy.
pub const BUSY_LABEL: &str = "Optimizing…";
/// In-button label after a successful run.
pub const RESULT_LABEL: &str = "Boosted";
/// Full error label shown in the wide tooltip.
pub const ERROR_LABEL: &str = "Couldn't boost — see details";
/// In-button label after cancellation.
pub const CANCELLED_LABEL: &str = "Boost";
/// Compact error label that fits the 360 px button.
pub const ERROR_COMPACT_LABEL: &str = "Boost failed";
/// Initial Home Boost status before any run.
pub const INITIAL_BOOST_STATUS: &str = "0 KB of temporary files released so far.";
/// Initial Home Boost result line.
pub const INITIAL_RESULT_TEXT: &str = "Nothing has been optimised yet.";
/// Smart Boost status when disabled.
pub const SMART_OFF: &str = "Smart Boost off.";
/// Home status after a cancelled run.
pub const STATUS_CANCELLED: &str = "Boost cancelled.";
/// Home status after a failed run.
pub const STATUS_FAILED: &str = "Boost failed — nothing was trimmed.";
/// Home status after a manual run.
pub const STATUS_COMPLETE: &str = "Boost complete.";
/// Home status after a Smart Boost run.
pub const STATUS_AUTOMATIC_COMPLETE: &str = "Smart Boost finished.";
/// Consent checkbox label.
pub const CONSENT_REMEMBER_LABEL: &str = "Don't ask again for safe temp files";
/// Consent dialog title.
pub const CONSENT_TITLE: &str = "Temporary-file consent";
/// Consent allow button label.
pub const CONSENT_ALLOW_LABEL: &str = "Release safe temp files";
/// Consent skip button label.
pub const CONSENT_SKIP_LABEL: &str = "Skip temp files this time";
/// Consent cancel button label.
pub const CONSENT_CANCEL_LABEL: &str = "Cancel Boost consent";
/// Smart Boost toggle label.
pub const SMART_TOGGLE_LABEL: &str = "Smart boost";
/// Smart Boost toggle tooltip.
pub const SMART_TOGGLE_TOOLTIP: &str = "Trim memory automatically when usage crosses the threshold";
/// Boost button tooltip.
pub const BOOST_BUTTON_TOOLTIP: &str =
    "Trim process working sets and release safe temporary files when allowed";
/// Home card title.
pub const CARD_TITLE: &str = "PC boost";
/// Home memory usage label.
pub const MEMORY_USAGE_LABEL: &str = "Memory usage";
/// Home temporary files label.
pub const TEMP_FILES_LABEL: &str = "Temporary files";
/// Seconds the result and check stay before the button settles.
pub const SETTLE_DELAY_SECONDS: u64 = 2;

/// Shared Boost state machine, matching C# `BoostPhase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoostPhase {
    /// Ready for a run.
    Idle,
    /// Reading the memory snapshot.
    Measuring,
    /// Trimming working sets or releasing temporary files.
    Working,
    /// Result and check visible.
    Completed,
    /// Run failed.
    Failed,
}

impl BoostPhase {
    /// Name used in JSON and golden vectors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Measuring => "Measuring",
            Self::Working => "Working",
            Self::Completed => "Completed",
            Self::Failed => "Failed",
        }
    }

    /// Parses the vector name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Idle" => Some(Self::Idle),
            "Measuring" => Some(Self::Measuring),
            "Working" => Some(Self::Working),
            "Completed" => Some(Self::Completed),
            "Failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

/// What started a Boost run, matching C# `BoostTrigger`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoostTrigger {
    /// The user pressed Boost.
    Manual,
    /// Smart Boost fired automatically.
    Automatic,
}

/// The single temporary-file confirmation rule, matching C# `BoostPolicy`.
pub struct BoostPolicy;

impl BoostPolicy {
    /// Only a manual press with consent may delete temporary files.
    #[must_use]
    pub const fn allows_temp_cleanup(trigger: BoostTrigger, allow_temp_cleanup: bool) -> bool {
        matches!(trigger, BoostTrigger::Manual) && allow_temp_cleanup
    }

    /// True for Measuring and Working phases.
    #[must_use]
    pub const fn is_busy(phase: BoostPhase) -> bool {
        matches!(phase, BoostPhase::Measuring | BoostPhase::Working)
    }
}

/// How the in-button fill is painted, matching C# `BoostFillMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoostFillMode {
    /// No fill.
    None,
    /// Gold fill driven by a real denominator.
    Determinate,
    /// Shimmer without a denominator.
    Indeterminate,
    /// Full fill left in place while the result shows.
    Complete,
}

impl BoostFillMode {
    /// Name used in JSON and golden vectors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Determinate => "Determinate",
            Self::Indeterminate => "Indeterminate",
            Self::Complete => "Complete",
        }
    }
}

/// Visual state for the Boost button, matching C# `BoostVisual`.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq)]
pub struct BoostVisual {
    /// Fill mode.
    pub fill: BoostFillMode,
    /// Show the rocket.
    pub show_rocket: bool,
    /// Rocket is leaving.
    pub rocket_leaving: bool,
    /// Show the check mark.
    pub show_check: bool,
    /// Shake on failure.
    pub shake: bool,
    /// Show the cancel control.
    pub show_cancel: bool,
    /// Wide label.
    pub label: String,
    /// Compact label.
    pub compact_label: String,
    /// Progress in `0..=1`.
    pub progress: f64,
}

impl BoostVisual {
    /// True when the fill is determinate or indeterminate.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        matches!(
            self.fill,
            BoostFillMode::Determinate | BoostFillMode::Indeterminate
        )
    }
}

/// State to visual mapping, matching C# `BoostVisualPolicy.For`.
#[must_use]
pub fn visual_for(
    phase: BoostPhase,
    progress: f64,
    motion: MotionLevel,
    cancelled: bool,
) -> BoostVisual {
    let full = motion == MotionLevel::Full;
    let has_progress = !progress.is_nan() && progress > 0.0;
    match phase {
        BoostPhase::Measuring | BoostPhase::Working => BoostVisual {
            fill: if motion == MotionLevel::None {
                BoostFillMode::None
            } else if has_progress {
                BoostFillMode::Determinate
            } else {
                BoostFillMode::Indeterminate
            },
            show_rocket: full,
            rocket_leaving: false,
            show_check: false,
            shake: false,
            show_cancel: true,
            label: if motion == MotionLevel::None {
                IDLE_LABEL
            } else {
                BUSY_LABEL
            }
            .to_owned(),
            compact_label: if motion == MotionLevel::None {
                IDLE_LABEL
            } else {
                BUSY_LABEL
            }
            .to_owned(),
            progress: if has_progress {
                progress.clamp(0.0, 1.0)
            } else {
                0.0
            },
        },
        BoostPhase::Completed => BoostVisual {
            fill: if motion == MotionLevel::None {
                BoostFillMode::None
            } else {
                BoostFillMode::Complete
            },
            show_rocket: full && !cancelled,
            rocket_leaving: full && !cancelled,
            show_check: motion != MotionLevel::None,
            shake: false,
            show_cancel: false,
            label: RESULT_LABEL.to_owned(),
            compact_label: RESULT_LABEL.to_owned(),
            progress: 1.0,
        },
        BoostPhase::Failed => BoostVisual {
            fill: BoostFillMode::None,
            show_rocket: false,
            rocket_leaving: false,
            show_check: false,
            shake: full,
            show_cancel: false,
            label: ERROR_LABEL.to_owned(),
            compact_label: ERROR_COMPACT_LABEL.to_owned(),
            progress: 0.0,
        },
        BoostPhase::Idle => BoostVisual {
            fill: BoostFillMode::None,
            show_rocket: false,
            rocket_leaving: false,
            show_check: false,
            shake: false,
            show_cancel: false,
            label: if cancelled {
                CANCELLED_LABEL
            } else {
                IDLE_LABEL
            }
            .to_owned(),
            compact_label: if cancelled {
                CANCELLED_LABEL
            } else {
                IDLE_LABEL
            }
            .to_owned(),
            progress: 0.0,
        },
    }
}

/// Smart Boost on message with the configured threshold.
#[must_use]
pub fn smart_on_text(threshold_percent: i32) -> String {
    format!("Smart Boost on - memory is trimmed automatically above {threshold_percent}%.")
}

/// Temp consent question with the formatted reclaimable bytes.
#[must_use]
pub fn consent_question(reclaimable_bytes: i64) -> String {
    format!(
        "Release {} of safe temporary files from your own temp folder?",
        format_bytes(reclaimable_bytes)
    )
}

/// How Boost treats temporary files, matching C# `TempConsentChoice`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempConsentChoice {
    /// Ask inline on the next Boost.
    Ask,
    /// Release safe user temp files without asking.
    SafeOnly,
    /// Never release temp files from Boost.
    Never,
}

impl TempConsentChoice {
    /// Name used in JSON and settings.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ask => "Ask",
            Self::SafeOnly => "SafeOnly",
            Self::Never => "Never",
        }
    }

    /// Parses a stored choice; unknown values fall back to `Ask`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Ask" => Some(Self::Ask),
            "SafeOnly" => Some(Self::SafeOnly),
            "Never" => Some(Self::Never),
            _ => None,
        }
    }
}

/// Per-request consent decision, matching C# `TempConsentDecision`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempConsentDecision {
    /// Ask the user before touching temp files.
    pub ask: bool,
    /// The run may release safe temp files.
    pub allow_temp: bool,
}

/// Consent rules ported from C# `TempConsentPolicy`.
pub struct TempConsentPolicy;

impl TempConsentPolicy {
    /// Ask only when the answer is unknown and there is something to release.
    #[must_use]
    pub const fn plan(choice: TempConsentChoice, reclaimable_bytes: i64) -> TempConsentDecision {
        let ask = matches!(choice, TempConsentChoice::Ask) && reclaimable_bytes > 0;
        TempConsentDecision {
            ask,
            allow_temp: matches!(choice, TempConsentChoice::SafeOnly),
        }
    }

    /// True when the standing answer is `Ask`.
    #[must_use]
    pub const fn should_ask(choice: TempConsentChoice) -> bool {
        matches!(choice, TempConsentChoice::Ask)
    }

    /// True when the standing answer allows safe temp cleanup.
    #[must_use]
    pub const fn allows_temp(choice: TempConsentChoice) -> bool {
        matches!(choice, TempConsentChoice::SafeOnly)
    }

    /// The choice a remembered inline answer produces.
    #[must_use]
    pub const fn remember(
        current: TempConsentChoice,
        allowed: bool,
        remember: bool,
    ) -> TempConsentChoice {
        if !remember {
            return current;
        }
        if allowed {
            TempConsentChoice::SafeOnly
        } else {
            TempConsentChoice::Never
        }
    }

    /// Human label for the settings choice.
    #[must_use]
    pub const fn label(choice: TempConsentChoice) -> &'static str {
        match choice {
            TempConsentChoice::SafeOnly => "Release safe temp files without asking",
            TempConsentChoice::Never => "Never release temp files",
            TempConsentChoice::Ask => "Ask each time",
        }
    }
}
