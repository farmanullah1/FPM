// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Guard data models (card V10-R4-01).
//!
//! Mirrors the C# records in `PCManager.Core.Audio.AudioGuardModels` and the endpoint state in
//! `PCManager.Services.Audio.IEndpointController`. The ownership journal entry keeps the C#
//! `PascalCase` on-disk field names, accepts any field casing when reading, and serializes
//! integral volume percentages as whole numbers so files match the oracle.

use std::fmt;

use serde::de::{self, MapAccess, Visitor};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// The state of the Audio Guard feature; `Off` means no timers, no COM and no events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioGuardState {
    /// Inert: nothing is watched and no hardware is touched.
    Off,
    /// Watching for disconnects and manual mute or cap requests.
    Watching,
    /// FPM has muted or capped at least one endpoint or session and owns the journal entries.
    MutedByFpm,
    /// Suspended (manually, or because another Audio Guardian is running).
    Paused,
}

impl AudioGuardState {
    /// Stable label used by the C# `AudioGuardState` enum and the golden vectors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Watching => "Watching",
            Self::MutedByFpm => "MutedByFpm",
            Self::Paused => "Paused",
        }
    }

    /// Parses the C# enum label; unknown labels return `None`.
    #[must_use]
    pub fn parse(label: &str) -> Option<Self> {
        match label {
            "Off" => Some(Self::Off),
            "Watching" => Some(Self::Watching),
            "MutedByFpm" => Some(Self::MutedByFpm),
            "Paused" => Some(Self::Paused),
            _ => None,
        }
    }
}

impl fmt::Display for AudioGuardState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// One audio endpoint (playback or capture) as FPM sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct AudioEndpoint {
    /// Endpoint id string from `IMMDevice.GetId`.
    pub id: String,
    /// Friendly device name, or `Unavailable` when it could not be read.
    pub friendly_name: String,
    /// True for a render (playback) endpoint.
    pub is_playback: bool,
    /// True only when the device enumerator is `BTHENUM`; unknown is false, never a guess.
    pub is_bluetooth: bool,
    /// True for the current default playback endpoint.
    pub is_default_playback: bool,
    /// True for the current default capture endpoint.
    pub is_default_capture: bool,
}

/// One audio render session (an app's audio stream).
#[derive(Debug, Clone, PartialEq)]
pub struct AudioSession {
    /// Session instance identifier from `IAudioSessionControl2.GetSessionInstanceIdentifier`.
    pub id: String,
    /// Owning process id, or zero when unknown.
    pub process_id: u32,
    /// Process name, empty when unknown.
    pub process_name: String,
    /// Endpoint id the session renders to, or empty when unknown.
    pub endpoint_id: String,
    /// True when the session is muted.
    pub is_muted: bool,
    /// Session volume as a 0..=100 percentage.
    pub volume_percent: f32,
    /// True when the owning process has an active capture session (meeting guard input).
    pub has_active_capture: bool,
}

/// One endpoint's current volume and mute state.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioEndpointState {
    /// Endpoint id the state belongs to.
    pub endpoint_id: String,
    /// True when the endpoint is muted.
    pub is_muted: bool,
    /// Master volume as a 0..=100 percentage.
    pub volume_percent: f32,
}

/// One entry in the ownership journal. FPM records this before muting or capping; restore uses
/// it and never overwrites a newer manual change (law L19). `is_session` marks a per-app session
/// target, in which case `endpoint_id` holds the session instance id.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioGuardJournalEntry {
    /// Unique journal entry id (32 lowercase hex characters, equivalent to C# `Guid:N`).
    pub journal_id: String,
    /// Endpoint id, or session instance id when `is_session` is true.
    pub endpoint_id: String,
    /// Whether the target was muted before FPM acted.
    pub was_muted: bool,
    /// Volume percentage before FPM acted.
    pub previous_volume_percent: f32,
    /// Human-readable reason recorded with the action.
    pub reason: String,
    /// RFC 3339 timestamp string (the C# oracle stores a `DateTimeOffset`).
    pub recorded_at: String,
    /// True for a per-app session target.
    pub is_session: bool,
    /// Volume cap percentage for a cap entry; `None` for mutes.
    pub target_volume_percent: Option<f32>,
}

/// Serializes a float like the C# oracle: whole numbers without a decimal point.
struct Percent(f32);

impl Serialize for Percent {
    #[allow(clippy::cast_possible_truncation)]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let value = self.0;
        if value.is_finite() && value.fract() == 0.0 {
            serializer.serialize_i64(value as i64)
        } else {
            serializer.serialize_f32(value)
        }
    }
}

enum EntryField {
    JournalId,
    EndpointId,
    WasMuted,
    PreviousVolumePercent,
    Reason,
    RecordedAt,
    IsSession,
    TargetVolumePercent,
    Unknown,
}

fn entry_field(key: &str) -> EntryField {
    if key.eq_ignore_ascii_case("JournalId") {
        EntryField::JournalId
    } else if key.eq_ignore_ascii_case("EndpointId") {
        EntryField::EndpointId
    } else if key.eq_ignore_ascii_case("WasMuted") {
        EntryField::WasMuted
    } else if key.eq_ignore_ascii_case("PreviousVolumePercent") {
        EntryField::PreviousVolumePercent
    } else if key.eq_ignore_ascii_case("Reason") {
        EntryField::Reason
    } else if key.eq_ignore_ascii_case("RecordedAt") {
        EntryField::RecordedAt
    } else if key.eq_ignore_ascii_case("IsSession") {
        EntryField::IsSession
    } else if key.eq_ignore_ascii_case("TargetVolumePercent") {
        EntryField::TargetVolumePercent
    } else {
        EntryField::Unknown
    }
}

fn expect_string<E: de::Error>(value: Value, field: &str) -> Result<String, E> {
    match value {
        Value::String(text) => Ok(text),
        _ => Err(E::custom(format!("field `{field}` must be a string"))),
    }
}

fn expect_bool<E: de::Error>(value: &Value, field: &str) -> Result<bool, E> {
    value
        .as_bool()
        .ok_or_else(|| E::custom(format!("field `{field}` must be a boolean")))
}

#[allow(clippy::cast_possible_truncation)]
fn expect_number<E: de::Error>(value: &Value, field: &str) -> Result<f32, E> {
    value
        .as_f64()
        .map(|number| number as f32)
        .ok_or_else(|| E::custom(format!("field `{field}` must be a number")))
}

struct EntryVisitor;

impl<'de> Visitor<'de> for EntryVisitor {
    type Value = AudioGuardJournalEntry;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an Audio Guard journal entry object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut entry = AudioGuardJournalEntry {
            journal_id: String::new(),
            endpoint_id: String::new(),
            was_muted: false,
            previous_volume_percent: 0.0,
            reason: String::new(),
            recorded_at: String::new(),
            is_session: false,
            target_volume_percent: None,
        };
        while let Some(key) = map.next_key::<String>()? {
            let value = map.next_value::<Value>()?;
            match entry_field(&key) {
                EntryField::JournalId => entry.journal_id = expect_string(value, "JournalId")?,
                EntryField::EndpointId => entry.endpoint_id = expect_string(value, "EndpointId")?,
                EntryField::WasMuted => entry.was_muted = expect_bool(&value, "WasMuted")?,
                EntryField::PreviousVolumePercent => {
                    entry.previous_volume_percent = expect_number(&value, "PreviousVolumePercent")?;
                }
                EntryField::Reason => entry.reason = expect_string(value, "Reason")?,
                EntryField::RecordedAt => entry.recorded_at = expect_string(value, "RecordedAt")?,
                EntryField::IsSession => entry.is_session = expect_bool(&value, "IsSession")?,
                EntryField::TargetVolumePercent => {
                    entry.target_volume_percent = match value {
                        Value::Null => None,
                        other => Some(expect_number(&other, "TargetVolumePercent")?),
                    };
                }
                EntryField::Unknown => {}
            }
        }
        Ok(entry)
    }
}

impl<'de> Deserialize<'de> for AudioGuardJournalEntry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(EntryVisitor)
    }
}

impl Serialize for AudioGuardJournalEntry {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("AudioGuardJournalEntry", 8)?;
        state.serialize_field("JournalId", &self.journal_id)?;
        state.serialize_field("EndpointId", &self.endpoint_id)?;
        state.serialize_field("WasMuted", &self.was_muted)?;
        state.serialize_field(
            "PreviousVolumePercent",
            &Percent(self.previous_volume_percent),
        )?;
        state.serialize_field("Reason", &self.reason)?;
        state.serialize_field("RecordedAt", &self.recorded_at)?;
        state.serialize_field("IsSession", &self.is_session)?;
        state.serialize_field(
            "TargetVolumePercent",
            &self.target_volume_percent.map(Percent),
        )?;
        state.end()
    }
}

/// Directory name Audio Guard keeps its ownership journal in.
pub const JOURNAL_DIRECTORY: &str = "audio-guard";

/// File name of the ownership journal.
pub const JOURNAL_FILE_NAME: &str = "journal.json";

/// Builds the journal path `<data_dir>/audio-guard/journal.json`.
#[must_use]
pub fn journal_path(data_dir: &std::path::Path) -> std::path::PathBuf {
    data_dir.join(JOURNAL_DIRECTORY).join(JOURNAL_FILE_NAME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trips_through_labels() {
        for state in [
            AudioGuardState::Off,
            AudioGuardState::Watching,
            AudioGuardState::MutedByFpm,
            AudioGuardState::Paused,
        ] {
            assert_eq!(AudioGuardState::parse(state.as_str()), Some(state));
            assert_eq!(state.to_string(), state.as_str());
        }
        assert_eq!(AudioGuardState::parse("Unknown"), None);
    }

    #[test]
    fn entry_reads_any_field_casing_and_defaults_missing_fields() {
        let entry: AudioGuardJournalEntry = serde_json::from_str(
            r#"{"journalid":"a","endpointid":"speaker","wasmuted":true,"previousvolumepercent":42.5,"reason":"r","recordedat":"2026-12-18T12:00:00+00:00"}"#,
        )
        .expect("entry");
        assert_eq!(entry.journal_id, "a");
        assert_eq!(entry.endpoint_id, "speaker");
        assert!(entry.was_muted);
        assert!((entry.previous_volume_percent - 42.5).abs() < f32::EPSILON);
        assert_eq!(entry.reason, "r");
        assert!(!entry.is_session);
        assert_eq!(entry.target_volume_percent, None);
    }

    #[test]
    fn entry_writes_pascal_case_with_whole_percentages() {
        let entry = AudioGuardJournalEntry {
            journal_id: "entry-1".to_owned(),
            endpoint_id: "speaker".to_owned(),
            was_muted: false,
            previous_volume_percent: 70.0,
            reason: "Earphones disconnected".to_owned(),
            recorded_at: "2026-12-18T14:02:00+00:00".to_owned(),
            is_session: false,
            target_volume_percent: None,
        };
        let text = serde_json::to_string(&entry).expect("json");
        assert_eq!(
            text,
            r#"{"JournalId":"entry-1","EndpointId":"speaker","WasMuted":false,"PreviousVolumePercent":70,"Reason":"Earphones disconnected","RecordedAt":"2026-12-18T14:02:00+00:00","IsSession":false,"TargetVolumePercent":null}"#
        );
    }

    #[test]
    fn entry_rejects_wrong_field_types() {
        let result = serde_json::from_str::<AudioGuardJournalEntry>(r#"{"JournalId":123}"#);
        assert!(result.is_err());
    }

    #[test]
    fn journal_path_appends_guard_folder() {
        let path = journal_path(std::path::Path::new("data"));
        assert!(path.ends_with("audio-guard/journal.json"));
    }
}
