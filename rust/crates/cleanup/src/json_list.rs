// SPDX-License-Identifier: GPL-3.0-or-later
//! Versioned list envelope shared with the C# `VersionedList` (card V9-74): a schema-1 file is
//! `{ "schemaVersion": 1, "entries": [...] }`; a bare array is the legacy version-0 shape. A
//! file from a newer FPM is reported as `Newer` so callers never overwrite it.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Current envelope version written by the C# and Rust builds.
pub(crate) const CURRENT_VERSION: u32 = 1;

/// Why a versioned list could not be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ListError {
    /// The file was written by a newer FPM (`schemaVersion` above [`CURRENT_VERSION`]).
    Newer,
    /// The JSON is not a list or an envelope, or an entry has the wrong shape.
    Shape,
}

#[derive(Serialize)]
struct Document<'a, T: Serialize> {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    entries: &'a [T],
}

/// Reads a bare array (version 0) or a versioned envelope.
pub(crate) fn read_list<T: DeserializeOwned>(json: &str) -> Result<(u32, Vec<T>), ListError> {
    if json.trim().is_empty() {
        return Err(ListError::Shape);
    }
    let root: Value = serde_json::from_str(json).map_err(|_| ListError::Shape)?;
    if root.is_array() {
        let entries = serde_json::from_value::<Vec<T>>(root).map_err(|_| ListError::Shape)?;
        return Ok((0, entries));
    }
    let Value::Object(object) = root else {
        return Err(ListError::Shape);
    };
    let version = object
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0);
    if version > CURRENT_VERSION {
        return Err(ListError::Newer);
    }
    let Some(entries) = object.get("entries") else {
        return Err(ListError::Shape);
    };
    if !entries.is_array() {
        return Err(ListError::Shape);
    }
    let parsed = serde_json::from_value::<Vec<T>>(entries.clone()).map_err(|_| ListError::Shape)?;
    Ok((version, parsed))
}

/// Writes the schema-1 envelope with two-space pretty indentation, like the C# writer.
pub(crate) fn write_list<T: Serialize>(entries: &[T]) -> Result<String, serde_json::Error> {
    let document = Document {
        schema_version: CURRENT_VERSION,
        entries,
    };
    serde_json::to_string_pretty(&document)
}

#[cfg(test)]
mod tests {
    use super::{ListError, read_list, write_list};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Entry {
        id: String,
    }

    #[test]
    fn envelope_and_legacy_array_round_trip() {
        let entries = vec![Entry { id: "a".to_owned() }];
        let json = write_list(&entries).expect("write");
        assert!(json.contains("\"schemaVersion\": 1"));
        let (version, parsed) = read_list::<Entry>(&json).expect("read");
        assert_eq!(version, 1);
        assert_eq!(parsed, entries);
        let (legacy, parsed) = read_list::<Entry>(r#"[{"id":"b"}]"#).expect("legacy");
        assert_eq!(legacy, 0);
        assert_eq!(parsed[0].id, "b");
    }

    #[test]
    fn newer_and_bad_shapes_are_refused() {
        assert_eq!(
            read_list::<Entry>(r#"{"schemaVersion":2,"entries":[]}"#),
            Err(ListError::Newer)
        );
        assert_eq!(read_list::<Entry>("{}"), Err(ListError::Shape));
        assert_eq!(read_list::<Entry>(""), Err(ListError::Shape));
        assert_eq!(read_list::<Entry>("42"), Err(ListError::Shape));
    }
}
