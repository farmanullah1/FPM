// SPDX-License-Identifier: GPL-3.0-or-later
//! Versioned list envelope shared by Audio Guard's ownership journal (port of C#
//! `PCManager.Core.Persistence.VersionedList` and `SchemaMigrations.ReadVersion`).
//!
//! A 1.0 file is a bare JSON array, read as version 0 and rewritten inside the envelope on the
//! next save. A newer `schemaVersion` is reported so the caller refuses to overwrite it.

use std::fmt;

use serde::Serialize;
use serde::de::{DeserializeOwned, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::Value;

/// The on-disk shape this build writes.
pub const CURRENT_VERSION: i32 = 1;

/// Why a versioned list could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadProblem {
    /// The JSON is not a list, not an envelope, or has an invalid shape.
    Shape,
    /// The file was written by a newer FPM; it is left untouched.
    Newer,
}

impl ReadProblem {
    /// Stable problem label matching the C# oracle (`"shape"` or `"newer"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::Newer => "newer",
        }
    }
}

impl fmt::Display for ReadProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Outcome of reading one versioned list file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadResult<T> {
    /// True when the list was read.
    pub ok: bool,
    /// Envelope version found in the file (0 for a legacy bare array).
    pub version: i32,
    /// Parsed entries (empty on failure).
    pub entries: Vec<T>,
    /// Failure reason, if any.
    pub problem: Option<ReadProblem>,
}

impl<T> ReadResult<T> {
    fn failed(version: i32, problem: ReadProblem) -> Self {
        Self {
            ok: false,
            version,
            entries: Vec::new(),
            problem: Some(problem),
        }
    }
}

/// Reads `schemaVersion` (either casing) from a JSON object.
///
/// Returns `0` for a file that predates the field, `-1` when the text is not a readable JSON
/// object or the value is not a JSON integer in `i32` range. The first matching property wins,
/// exactly like the C# `JsonDocument` loop.
#[must_use]
pub fn read_version(json: &str) -> i32 {
    if json.trim().is_empty() {
        return 0;
    }
    serde_json::from_str::<VersionProbe>(json).map_or(-1, |probe| probe.version)
}

struct VersionProbe {
    version: i32,
}

impl<'de> serde::Deserialize<'de> for VersionProbe {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ProbeVisitor;

        impl<'de> Visitor<'de> for ProbeVisitor {
            type Value = VersionProbe;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut seen = false;
                let mut version = 0;
                while let Some(key) = map.next_key::<String>()? {
                    if !seen && key.eq_ignore_ascii_case("schemaVersion") {
                        seen = true;
                        let value: Value = map.next_value()?;
                        version = integer_version(&value);
                    } else {
                        let _: IgnoredAny = map.next_value()?;
                    }
                }
                Ok(VersionProbe { version })
            }
        }

        deserializer.deserialize_map(ProbeVisitor)
    }
}

fn integer_version(value: &Value) -> i32 {
    match value {
        Value::Number(number) => number
            .as_i64()
            .and_then(|number| i32::try_from(number).ok())
            .unwrap_or(-1),
        _ => -1,
    }
}

/// Reads a versioned list without guessing at shapes.
///
/// Accepts a legacy bare array (version 0) or the `{ "schemaVersion", "entries" }` envelope.
/// Any JSON or typing error becomes a [`ReadProblem::Shape`] failure with version 0, matching the
/// C# `catch (JsonException)` boundary.
#[must_use]
pub fn read_list<T: DeserializeOwned>(json: &str) -> ReadResult<T> {
    if json.trim().is_empty() {
        return ReadResult::failed(0, ReadProblem::Shape);
    }
    let Ok(root) = serde_json::from_str::<Value>(json) else {
        return ReadResult::failed(0, ReadProblem::Shape);
    };
    match root {
        Value::Array(_) => match serde_json::from_value::<Vec<T>>(root) {
            Ok(entries) => ReadResult {
                ok: true,
                version: 0,
                entries,
                problem: None,
            },
            Err(_) => ReadResult::failed(0, ReadProblem::Shape),
        },
        Value::Object(mut map) => {
            let version = read_version(json);
            if version > CURRENT_VERSION {
                return ReadResult::failed(version, ReadProblem::Newer);
            }
            if !matches!(map.get("entries"), Some(Value::Array(_))) {
                return ReadResult::failed(version, ReadProblem::Shape);
            }
            let Some(Value::Array(entries)) = map.remove("entries") else {
                return ReadResult::failed(version, ReadProblem::Shape);
            };
            match serde_json::from_value::<Vec<T>>(Value::Array(entries)) {
                Ok(parsed) => ReadResult {
                    ok: true,
                    version,
                    entries: parsed,
                    problem: None,
                },
                Err(_) => ReadResult::failed(0, ReadProblem::Shape),
            }
        }
        _ => ReadResult::failed(0, ReadProblem::Shape),
    }
}

#[derive(Serialize)]
struct Envelope<'a, T: Serialize> {
    #[serde(rename = "schemaVersion")]
    schema_version: i32,
    entries: &'a [T],
}

/// Serializes entries inside the current envelope, pretty-printed like the C# oracle.
///
/// # Errors
///
/// Returns the underlying [`serde_json::Error`] when an entry cannot be serialized.
pub fn write_list<T: Serialize>(entries: &[T]) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&Envelope {
        schema_version: CURRENT_VERSION,
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_probe_matches_oracle_rules() {
        assert_eq!(read_version(""), 0);
        assert_eq!(read_version("   "), 0);
        assert_eq!(read_version("not json"), -1);
        assert_eq!(read_version("[1,2]"), -1);
        assert_eq!(read_version("42"), -1);
        assert_eq!(read_version("{}"), 0);
        assert_eq!(read_version(r#"{"schemaVersion":1}"#), 1);
        assert_eq!(read_version(r#"{"schemaversion":2}"#), 2);
        assert_eq!(read_version(r#"{"SCHEMAVERSION": 3}"#), 3);
        assert_eq!(read_version(r#"{"schemaVersion":"1"}"#), -1);
        assert_eq!(read_version(r#"{"schemaVersion":1.5}"#), -1);
        assert_eq!(read_version(r#"{"schemaVersion":1.0}"#), -1);
        assert_eq!(read_version(r#"{"schemaVersion":null}"#), -1);
        assert_eq!(read_version(r#"{"schemaVersion":1,"schemaVersion":2}"#), 1);
        assert_eq!(read_version(r#"{"schemaVersion":2147483648}"#), -1);
        assert_eq!(read_version("{bad"), -1);
    }

    #[test]
    fn envelope_round_trips_and_rejects_unknown_shapes() {
        let written = write_list(&[7_u32, 8]).expect("write");
        let read: ReadResult<u32> = read_list(&written);
        assert!(read.ok);
        assert_eq!(read.version, CURRENT_VERSION);
        assert_eq!(read.entries, vec![7, 8]);
        assert_eq!(read.problem, None);

        let legacy: ReadResult<u32> = read_list("[1,2]");
        assert!(legacy.ok);
        assert_eq!(legacy.version, 0);
        assert_eq!(legacy.entries, vec![1, 2]);

        let newer: ReadResult<u32> = read_list(r#"{"schemaVersion":2,"entries":[]}"#);
        assert_eq!(newer.problem, Some(ReadProblem::Newer));
        assert_eq!(newer.version, 2);

        let missing: ReadResult<u32> = read_list(r#"{"schemaVersion":1}"#);
        assert_eq!(missing.problem, Some(ReadProblem::Shape));
        assert_eq!(missing.version, 1);
    }
}
