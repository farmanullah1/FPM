// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard tray tooltip, colour and menu policy (card V10-R4-03).
//!
//! Ports the pure parts of C# `AudioGuardTray`: tooltip text (63-character tray limit), state
//! colour and which menu commands are enabled. The actual icon and menu live in the app shell.

use crate::models::AudioGuardState;

/// Maximum tooltip length accepted by the Windows notification area.
pub const MAX_TOOLTIP_CHARS: usize = 63;

/// Tray tooltip for a guard state, capped at [`MAX_TOOLTIP_CHARS`] characters.
#[must_use]
pub fn tray_tooltip(state: AudioGuardState) -> String {
    let text = match state {
        AudioGuardState::Watching => "FPM Audio Guard: Watching",
        AudioGuardState::MutedByFpm => "FPM Audio Guard: Muted by FPM",
        AudioGuardState::Paused => "FPM Audio Guard: Paused",
        AudioGuardState::Off => "FPM Audio Guard: Off",
    };
    text.chars().take(MAX_TOOLTIP_CHARS).collect()
}

/// Tray dot colour for a guard state (`R`, `G`, `B`).
#[must_use]
pub const fn tray_color(state: AudioGuardState) -> [u8; 3] {
    match state {
        AudioGuardState::Watching => [16, 124, 16],
        AudioGuardState::MutedByFpm => [193, 156, 0],
        AudioGuardState::Paused => [0, 120, 212],
        AudioGuardState::Off => [128, 128, 128],
    }
}

/// Which Audio Guard tray menu entries are enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct TrayMenuEnabled {
    /// Pause 15 min is enabled.
    pub pause15: bool,
    /// Pause 1 h is enabled.
    pub pause60: bool,
    /// Pause until restart is enabled.
    pub pause_until_restart: bool,
    /// Resume is enabled.
    pub resume: bool,
    /// Mute now is enabled.
    pub mute_now: bool,
    /// Unmute now is enabled.
    pub unmute_now: bool,
}

/// Menu enable flags matching C# `AudioGuardTray.Update`.
#[must_use]
pub const fn tray_menu_enabled(state: AudioGuardState, active_entries: usize) -> TrayMenuEnabled {
    let active = matches!(
        state,
        AudioGuardState::Watching | AudioGuardState::MutedByFpm
    );
    TrayMenuEnabled {
        pause15: active,
        pause60: active,
        pause_until_restart: active,
        resume: matches!(state, AudioGuardState::Paused),
        mute_now: active,
        unmute_now: active || active_entries > 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_and_colour_match_each_state() {
        assert_eq!(
            tray_tooltip(AudioGuardState::Watching),
            "FPM Audio Guard: Watching"
        );
        assert_eq!(tray_color(AudioGuardState::MutedByFpm), [193, 156, 0]);
        assert!(tray_tooltip(AudioGuardState::Off).chars().count() <= MAX_TOOLTIP_CHARS);
    }

    #[test]
    fn menu_flags_follow_state_and_active_entries() {
        let paused = tray_menu_enabled(AudioGuardState::Paused, 0);
        assert!(paused.resume);
        assert!(!paused.mute_now);
        assert!(!paused.unmute_now);

        let watching_with_entry = tray_menu_enabled(AudioGuardState::Watching, 1);
        assert!(watching_with_entry.mute_now);
        assert!(watching_with_entry.unmute_now);
        assert!(!tray_menu_enabled(AudioGuardState::Off, 0).pause15);
    }
}
