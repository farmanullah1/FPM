// SPDX-License-Identifier: GPL-3.0-or-later
//! Motion policy ported from `PCManager.Core.MotionPolicy` (plan U4).

use std::time::Duration;

/// How much motion the shell may use right now (plan U4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionLevel {
    /// No animation at all; state changes are applied instantly.
    None = 0,
    /// Fades only. No slides, scales, springs, pulses or shakes.
    Reduced = 1,
    /// Every primitive is allowed.
    Full = 2,
}

/// Inputs that decide [`MotionLevel`]. Kept as a plain value so the decision is unit-testable;
/// the shell fills it from the OS, the app setting and the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct MotionEnvironment {
    /// Windows "Animation effects" / client-area animation enabled.
    pub system_animations_enabled: bool,
    /// App-level reduce-motion setting.
    pub reduce_motion: bool,
    /// Battery saver is on.
    pub battery_saver: bool,
    /// Running in a remote session.
    pub remote_session: bool,
    /// Low resource mode enabled.
    pub low_resource_mode: bool,
    /// The window is visible.
    pub window_visible: bool,
}

impl Default for MotionEnvironment {
    fn default() -> Self {
        Self {
            system_animations_enabled: true,
            reduce_motion: false,
            battery_saver: false,
            remote_session: false,
            low_resource_mode: false,
            window_visible: true,
        }
    }
}

/// Shared motion timings and the one place that decides whether the shell may animate.
pub struct MotionPolicy;

impl MotionPolicy {
    /// Micro feedback: hover, press, icon tilt.
    pub const MICRO_DURATION: Duration = Duration::from_millis(120);
    /// Standard enter/exit for cards, rows and toasts.
    pub const STANDARD_DURATION: Duration = Duration::from_millis(200);
    /// Page swap (plan range 180-260 ms).
    pub const PAGE_DURATION: Duration = Duration::from_millis(200);
    /// Command palette appear.
    pub const PALETTE_DURATION: Duration = Duration::from_millis(140);
    /// Hero animations (splash, boost) must finish within 2.2 s.
    pub const HERO_DURATION: Duration = Duration::from_millis(2200);
    /// Gap between staggered list items.
    pub const STAGGER_STEP: Duration = Duration::from_millis(30);
    /// Only the first 12 items of a list are staggered.
    pub const STAGGER_MAXIMUM_ITEMS: usize = 12;

    /// Resolves the motion level from the environment (plan U4).
    #[must_use]
    pub fn resolve(environment: &MotionEnvironment) -> MotionLevel {
        if !environment.system_animations_enabled || !environment.window_visible {
            return MotionLevel::None;
        }
        if environment.reduce_motion
            || environment.battery_saver
            || environment.remote_session
            || environment.low_resource_mode
        {
            return MotionLevel::Reduced;
        }
        MotionLevel::Full
    }

    /// Whether fades are allowed.
    #[must_use]
    pub fn allows_fades(level: MotionLevel) -> bool {
        level != MotionLevel::None
    }

    /// Whether transforms are allowed.
    #[must_use]
    pub fn allows_transforms(level: MotionLevel) -> bool {
        level == MotionLevel::Full
    }

    /// The duration to use, or zero when even fades are off.
    #[must_use]
    pub fn duration(level: MotionLevel, motion: Duration) -> Duration {
        if Self::allows_fades(level) {
            motion
        } else {
            Duration::ZERO
        }
    }

    /// Delay for item `index`; items past the cap share the last slot.
    #[must_use]
    pub fn stagger_delay(index: usize, step: Option<Duration>) -> Duration {
        if index == 0 {
            return Duration::ZERO;
        }
        let slot = index.min(Self::STAGGER_MAXIMUM_ITEMS - 1);
        let step = step.unwrap_or(Self::STAGGER_STEP);
        step * u32::try_from(slot).unwrap_or(u32::MAX)
    }
}

/// Named duration preset for the shell animation kit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurationPreset {
    /// Micro feedback: hover, press, icon tilt (120 ms).
    Micro,
    /// Standard enter/exit for cards, rows and toasts (200 ms).
    Base,
    /// Page swap (200 ms).
    Page,
    /// Command palette appear (140 ms).
    Palette,
    /// Hero animations (splash, boost) (2200 ms).
    Hero,
}

impl DurationPreset {
    /// The duration for this preset when motion is enabled.
    #[must_use]
    pub const fn duration(self) -> Duration {
        match self {
            Self::Micro => MotionPolicy::MICRO_DURATION,
            Self::Base => MotionPolicy::STANDARD_DURATION,
            Self::Page => MotionPolicy::PAGE_DURATION,
            Self::Palette => MotionPolicy::PALETTE_DURATION,
            Self::Hero => MotionPolicy::HERO_DURATION,
        }
    }
}

/// Shell-facing motion kit: resolves durations against the current reduced-motion state.
pub struct MotionKit {
    reduced: bool,
}

impl MotionKit {
    /// Create a new motion kit. `reduced_motion` comes from the OS preference or app setting.
    #[must_use]
    pub fn new(reduced_motion: bool) -> Self {
        Self {
            reduced: reduced_motion,
        }
    }

    /// The duration to use for `preset`, or zero when reduced motion is on.
    #[must_use]
    pub fn duration(&self, preset: DurationPreset) -> Duration {
        if self.reduced {
            Duration::ZERO
        } else {
            preset.duration()
        }
    }

    /// Whether the kit is in reduced-motion mode.
    #[must_use]
    pub const fn is_reduced(&self) -> bool {
        self.reduced
    }
}
