// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only Audio Guardian name matcher (port of C# `AudioGuardianProbe.IsGuardianName`).

/// Matches process names such as `Audio Guardian`, `audio-guardian.exe`, `audio_guardian` or
/// `AudioGuardian`; everything else is `false`. Only process names are inspected — FPM never
/// kills, changes or shares files with another audio guard.
#[must_use]
pub fn is_guardian_name(process_name: &str) -> bool {
    if process_name.trim().is_empty() {
        return false;
    }
    let trimmed = if process_name.len() >= 4
        && process_name
            .get(process_name.len() - 4..)
            .is_some_and(|suffix| suffix.eq_ignore_ascii_case(".exe"))
    {
        process_name
            .get(..process_name.len() - 4)
            .unwrap_or(process_name)
    } else {
        process_name
    };
    let normalized: String = trimmed
        .chars()
        .filter(|character| !matches!(character, ' ' | '-' | '_' | '.'))
        .flat_map(char::to_lowercase)
        .collect();
    normalized == "audioguardian"
}

#[cfg(test)]
mod tests {
    use super::is_guardian_name;

    #[test]
    fn matches_guardian_spellings_only() {
        for name in [
            "Audio Guardian",
            "audio-guardian.exe",
            "audio_guardian",
            "AUDIOGUARDIAN.EXE",
            "Audio.Guardian.exe",
            " audio guardian ",
            "AudioGuardian",
        ] {
            assert!(is_guardian_name(name), "{name}");
        }
        for name in [
            "FPM",
            "",
            "   ",
            "audio guardian helper",
            "guardian",
            "audio-guardian.exe.exe",
        ] {
            assert!(!is_guardian_name(name), "{name}");
        }
    }
}
