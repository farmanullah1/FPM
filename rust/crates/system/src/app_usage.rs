// SPDX-License-Identifier: GPL-3.0-or-later
//! Local app usage tracker, ported from C# `LocalAppUsageTracker` (card V10-R3-10).
//!
//! It observes running apps during a scan and records UTC timestamps in a small JSON file.
//! Nothing leaves the PC and no unseen date is ever invented.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::deep_uninstall::{InstalledApp, format_day};
use crate::local_time::days_from_civil;

/// Apps unseen for this many days are marked rarely used.
pub const RARELY_USED_THRESHOLD_DAYS: i64 = 30;
const SECONDS_PER_DAY: i64 = 86_400;

/// On-disk store, `PascalCase` like the C# file so both builds read the same data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageStore {
    /// When local tracking first started, seconds since 1970-01-01 UTC.
    #[serde(rename = "TrackingStartedUtc", with = "iso_utc")]
    pub tracking_started_utc: i64,
    /// Last observed time per app key, seconds since 1970-01-01 UTC.
    #[serde(rename = "LastSeenUtcByKey", with = "iso_map")]
    pub last_seen_utc_by_key: BTreeMap<String, i64>,
}

mod iso_utc {
    use serde::{Deserialize, Deserializer, Serializer};

    use super::parse_iso_utc;

    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(super) fn serialize<S: Serializer>(value: &i64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&format_iso_utc(*value))
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
        let text = String::deserialize(deserializer)?;
        Ok(parse_iso_utc(&text).unwrap_or(0))
    }

    pub(super) fn format_iso_utc(seconds: i64) -> String {
        let days = seconds.div_euclid(super::SECONDS_PER_DAY);
        let rest = seconds.rem_euclid(super::SECONDS_PER_DAY);
        let (year, month, day) = crate::local_time::civil_from_days(days);
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            rest / 3600,
            (rest % 3600) / 60,
            rest % 60
        )
    }
}

mod iso_map {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::parse_iso_utc;

    pub(super) fn serialize<S: Serializer>(
        value: &BTreeMap<String, i64>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let mut map = BTreeMap::new();
        for (key, seconds) in value {
            map.insert(key.clone(), super::iso_utc::format_iso_utc(*seconds));
        }
        map.serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<BTreeMap<String, i64>, D::Error> {
        let raw = BTreeMap::<String, String>::deserialize(deserializer)?;
        Ok(raw
            .into_iter()
            .filter_map(|(key, text)| parse_iso_utc(&text).map(|seconds| (key, seconds)))
            .collect())
    }
}

/// Parses a C# UTC timestamp such as `2026-12-09T12:00:00Z` or `2026-12-09T12:00:00.0000000Z`.
#[must_use]
pub fn parse_iso_utc(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() < 19 {
        return None;
    }
    let year: i64 = text.get(0..4)?.parse().ok()?;
    let month: i64 = text.get(5..7)?.parse().ok()?;
    let day: i64 = text.get(8..10)?.parse().ok()?;
    let hour: i64 = text.get(11..13)?.parse().ok()?;
    let minute: i64 = text.get(14..16)?.parse().ok()?;
    let second: i64 = text.get(17..19)?.parse().ok()?;
    Some(days_from_civil(year, month, day) * SECONDS_PER_DAY + hour * 3600 + minute * 60 + second)
}

/// Day number of a UTC timestamp, for date text.
fn day_of(seconds: i64) -> i64 {
    seconds.div_euclid(SECONDS_PER_DAY)
}

/// Key that identifies one installed app: name, plus install folder when present.
#[must_use]
pub fn build_key(name: &str, install_location: &str) -> String {
    let trimmed_name = name.trim().to_lowercase();
    if install_location.trim().is_empty() {
        trimmed_name
    } else {
        format!("{trimmed_name}|{}", install_location.trim().to_lowercase())
    }
}

/// Reduces a `DisplayIcon` path or process name to its file stem.
#[must_use]
pub fn extract_stem(raw: &str) -> Option<String> {
    if raw.trim().is_empty() {
        return None;
    }
    let mut cleaned = raw.trim().trim_matches('"');
    if let Some(comma) = cleaned.find(',').filter(|&comma| comma > 0) {
        cleaned = cleaned[..comma].trim().trim_matches('"');
    }
    let file_name = cleaned.rsplit(['\\', '/']).next().unwrap_or(cleaned).trim();
    let stem = match file_name.rfind('.') {
        Some(dot) if dot > 0 => &file_name[..dot],
        _ => file_name,
    };
    let stem = stem.trim();
    (!stem.is_empty()).then(|| stem.to_owned())
}

/// True when the app is running, by icon stem or app name.
fn matches_running(app: &InstalledApp, running_stems: &[String]) -> bool {
    if let Some(stem) = extract_stem(&app.display_icon)
        && running_stems
            .iter()
            .any(|running| running.eq_ignore_ascii_case(&stem))
    {
        return true;
    }
    let name = app.name.trim();
    name.chars().count() >= 3
        && running_stems
            .iter()
            .any(|running| running.eq_ignore_ascii_case(name))
}

/// Records the running apps observed now; returns true when the store changed.
pub fn record_observed_running(
    store: &mut UsageStore,
    installed: &[InstalledApp],
    running_names: &[String],
    now_utc: i64,
) -> bool {
    let mut stems: Vec<String> = Vec::new();
    for entry in running_names {
        if let Some(stem) = extract_stem(entry)
            && stem.chars().count() >= 3
            && !stems.iter().any(|known| known.eq_ignore_ascii_case(&stem))
        {
            stems.push(stem);
        }
    }
    if stems.is_empty() {
        return false;
    }
    let mut changed = false;
    for app in installed {
        if !matches_running(app, &stems) {
            continue;
        }
        store
            .last_seen_utc_by_key
            .insert(build_key(&app.name, &app.install_location), now_utc);
        changed = true;
    }
    changed
}

/// Last observed time for the app, if any.
#[must_use]
pub fn last_used(store: &UsageStore, app: &InstalledApp) -> Option<i64> {
    let key = build_key(&app.name, &app.install_location);
    store
        .last_seen_utc_by_key
        .iter()
        .find(|(stored, _)| stored.eq_ignore_ascii_case(&key))
        .map(|(_, seconds)| *seconds)
}

/// Rarely-used verdict and its reason text.
#[must_use]
pub fn is_rarely_used(store: &UsageStore, app: &InstalledApp, now_utc: i64) -> (bool, String) {
    let threshold = RARELY_USED_THRESHOLD_DAYS * SECONDS_PER_DAY;
    if let Some(seen) = last_used(store, app) {
        let age = now_utc - seen;
        if age >= threshold {
            let days = (age / SECONDS_PER_DAY).max(RARELY_USED_THRESHOLD_DAYS);
            return (true, format!("Last observed {days} day(s) ago."));
        }
        return (
            false,
            format!("Observed recently ({}).", format_day(day_of(seen))),
        );
    }
    if now_utc - store.tracking_started_utc >= threshold {
        return (
            true,
            "Not observed in 30+ days of local tracking.".to_owned(),
        );
    }
    (
        false,
        format!(
            "Not observed yet (tracking started {}).",
            format_day(day_of(store.tracking_started_utc))
        ),
    )
}

/// Loads the store; a missing or unreadable file starts fresh tracking at `now_utc`.
#[must_use]
pub fn load_store(path: &Path, now_utc: i64) -> UsageStore {
    if let Ok(text) = std::fs::read_to_string(path)
        && let Ok(store) = serde_json::from_str::<UsageStore>(&text)
    {
        return store;
    }
    UsageStore {
        tracking_started_utc: now_utc,
        last_seen_utc_by_key: BTreeMap::new(),
    }
}

/// Writes the store, creating the folder if needed; failures are ignored like C#.
pub fn save_store(path: &Path, store: &UsageStore) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(store) {
        let _ = std::fs::write(path, text);
    }
}
