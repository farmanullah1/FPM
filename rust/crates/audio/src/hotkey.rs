// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard rebindable hotkey parsing and conflict detection (card V10-R4-03).
//!
//! Ports C# `PCManager.Core.Input.AudioGuardHotkey`, `HotkeyChord` and `GlobalHotkeys` without a
//! desktop dependency, so spelling, validation and conflicts are testable in every build.

use std::fmt;

/// Default Audio Guard mute/unmute chord; matches C# `AudioGuardHotkey.Default`.
pub const DEFAULT_HOTKEY: &str = "Ctrl+Alt+M";

/// `MOD_ALT` value exchanged with `RegisterHotKey`.
pub const MOD_ALT: u32 = 0x0001;
/// `MOD_CONTROL` value exchanged with `RegisterHotKey`.
pub const MOD_CONTROL: u32 = 0x0002;
/// `MOD_SHIFT` value exchanged with `RegisterHotKey`.
pub const MOD_SHIFT: u32 = 0x0004;
/// `MOD_WIN` value exchanged with `RegisterHotKey`.
pub const MOD_WIN: u32 = 0x0008;

/// Health check shortcut reserved by FPM (`Ctrl+Alt+Shift+H`).
pub const HEALTH_CHECK_MODIFIERS: u32 = MOD_CONTROL | MOD_ALT | MOD_SHIFT;
/// Virtual key for `H`.
pub const HEALTH_CHECK_VIRTUAL_KEY: u32 = 0x48;

/// One system-wide shortcut chord (modifiers plus a single virtual key).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HotkeyChord {
    /// Bitmask of [`MOD_CONTROL`], [`MOD_ALT`], [`MOD_SHIFT`] and [`MOD_WIN`].
    pub modifiers: u32,
    /// Virtual-key code (`0x30..=0x5A` for Audio Guard chords).
    pub virtual_key: u32,
}

impl HotkeyChord {
    /// Human spelling in Windows order, e.g. `Ctrl+Alt+Shift+H`.
    #[must_use]
    pub fn display(&self) -> String {
        Self::format(self.modifiers, self.virtual_key)
    }

    /// Formats modifiers then key name.
    #[must_use]
    pub fn format(modifiers: u32, virtual_key: u32) -> String {
        let mut parts = Vec::with_capacity(5);
        if modifiers & MOD_CONTROL != 0 {
            parts.push("Ctrl".to_owned());
        }
        if modifiers & MOD_ALT != 0 {
            parts.push("Alt".to_owned());
        }
        if modifiers & MOD_SHIFT != 0 {
            parts.push("Shift".to_owned());
        }
        if modifiers & MOD_WIN != 0 {
            parts.push("Win".to_owned());
        }
        parts.push(Self::key_name(virtual_key));
        parts.join("+")
    }

    /// A–Z and 0–9 spell themselves; other virtual keys show their hex code.
    #[must_use]
    pub fn key_name(virtual_key: u32) -> String {
        match virtual_key {
            0x41..=0x5A => char::from_u32(virtual_key).map_or_else(
                || format!("0x{virtual_key:02X}"),
                |character| character.to_string(),
            ),
            0x30..=0x39 => char::from_u32(virtual_key).map_or_else(
                || format!("0x{virtual_key:02X}"),
                |character| character.to_string(),
            ),
            _ => format!("0x{virtual_key:02X}"),
        }
    }

    /// Health check's reserved chord.
    #[must_use]
    pub const fn health_check() -> Self {
        Self {
            modifiers: HEALTH_CHECK_MODIFIERS,
            virtual_key: HEALTH_CHECK_VIRTUAL_KEY,
        }
    }
}

impl fmt::Display for HotkeyChord {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.display())
    }
}

fn parse_key(part: &str) -> Option<u32> {
    if part.len() > 2 && part[..2].eq_ignore_ascii_case("0x") {
        if let Ok(hex) = u32::from_str_radix(&part[2..], 16)
            && (0x30..=0x5A).contains(&hex)
        {
            return Some(hex);
        }
        return None;
    }
    if part.chars().count() != 1 {
        return None;
    }
    let upper = part.to_ascii_uppercase();
    let byte = upper.as_bytes().first().copied()?;
    if byte.is_ascii_uppercase() || byte.is_ascii_digit() {
        return Some(u32::from(byte));
    }
    None
}

/// Parses `Ctrl+Alt+M` style text. Requires at least one modifier and an A–Z/0–9 key.
///
/// # Errors
///
/// Returns the same user-facing message as the C# oracle for empty, incomplete or invalid text.
pub fn parse_hotkey(text: Option<&str>) -> Result<HotkeyChord, String> {
    let Some(text) = text else {
        return Err("Enter a shortcut such as Ctrl+Alt+M.".to_owned());
    };
    if text.trim().is_empty() {
        return Err("Enter a shortcut such as Ctrl+Alt+M.".to_owned());
    }
    let parts: Vec<&str> = text
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < 2 {
        return Err(
            "Use at least one modifier (Ctrl, Alt, Shift or Win) plus a letter or number."
                .to_owned(),
        );
    }
    let mut modifiers = 0_u32;
    let mut virtual_key = 0_u32;
    for part in parts {
        let lower = part.to_ascii_lowercase();
        match lower.as_str() {
            "ctrl" | "control" => modifiers |= MOD_CONTROL,
            "alt" => modifiers |= MOD_ALT,
            "shift" => modifiers |= MOD_SHIFT,
            "win" | "windows" => modifiers |= MOD_WIN,
            _ if virtual_key == 0 => match parse_key(part) {
                Some(key) => virtual_key = key,
                None => return Err(format!("'{part}' is not a valid modifier or key.")),
            },
            _ => return Err(format!("'{part}' is not a valid modifier or key.")),
        }
    }
    if modifiers == 0 || virtual_key == 0 {
        return Err(
            "Use at least one modifier (Ctrl, Alt, Shift or Win) plus a letter or number."
                .to_owned(),
        );
    }
    Ok(HotkeyChord {
        modifiers,
        virtual_key,
    })
}

/// Parses a chord and rejects FPM's other system-wide shortcuts.
///
/// # Errors
///
/// Returns a conflict message naming Health check or Capture & Act, or the parse error.
pub fn validate_hotkey(
    text: Option<&str>,
    capture_shortcut: Option<&str>,
) -> Result<HotkeyChord, String> {
    let chord = parse_hotkey(text)?;
    if chord == HotkeyChord::health_check() {
        return Err(format!("{} is reserved for Health check.", chord.display()));
    }
    if let Ok(capture) = parse_hotkey(capture_shortcut)
        && chord == capture
    {
        return Err(format!(
            "{} is already used by Capture & Act.",
            chord.display()
        ));
    }
    Ok(chord)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_accepts_modifiers_and_rejects_conflicts() {
        let chord = parse_hotkey(Some("ctrl + win + 9")).expect("chord");
        assert_eq!(chord.display(), "Ctrl+Win+9");
        assert!(validate_hotkey(Some("Ctrl+Alt+Shift+H"), None).is_err());
        assert!(validate_hotkey(Some("Ctrl+Shift+M"), Some("Ctrl+Shift+M")).is_err());
        assert_eq!(
            validate_hotkey(Some("Ctrl+Alt+M"), None)
                .expect("default")
                .modifiers,
            MOD_CONTROL | MOD_ALT
        );
    }
}
