// SPDX-License-Identifier: GPL-3.0-or-later
//! Notification centre commands (card V10-R3-12): persisted history in the C# shape
//! (`NotificationHistory` in settings, newest 50), mark all read, clear and honest event pushes.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use fpm_system::{
    MAX_ENTRIES, NotificationEntry, NotificationKind, automation_name, kind_label, mark_all_read,
    unread_count,
};
use serde_json::{Value, json};

use crate::shell;

static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

fn extra_entries(settings: &fpm_settings::AppSettings) -> Vec<Value> {
    settings
        .extra
        .get("NotificationHistory")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// Parses the start of `YYYY-MM-DDTHH:MM:SS` plus an optional `Z` or `±HH:MM` offset into epoch
/// seconds. Returns `None` for other shapes.
fn parse_epoch(created_utc: &str) -> Option<i64> {
    let text = created_utc.trim();
    if text.len() < 19 {
        return None;
    }
    let year: i64 = text.get(0..4)?.parse().ok()?;
    let month: i64 = text.get(5..7)?.parse().ok()?;
    let day: i64 = text.get(8..10)?.parse().ok()?;
    if text.as_bytes().get(10) != Some(&b'T') && text.as_bytes().get(10) != Some(&b' ') {
        return None;
    }
    let hour: i64 = text.get(11..13)?.parse().ok()?;
    let minute: i64 = text.get(14..16)?.parse().ok()?;
    let second: i64 = text.get(17..19)?.parse().ok()?;
    let base = days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second;
    let rest = text.get(19..).unwrap_or("");
    let offset = if let Some(sign) = rest.strip_prefix('+').or_else(|| rest.strip_prefix('-')) {
        let negative = rest.starts_with('-');
        let digits: String = sign.chars().filter(char::is_ascii_digit).take(4).collect();
        if digits.len() < 4 {
            return Some(base);
        }
        let hours: i64 = digits[..2].parse().ok()?;
        let minutes: i64 = digits[2..].parse().ok()?;
        let value = hours * 3600 + minutes * 60;
        if negative { -value } else { value }
    } else {
        0
    };
    Some(base - offset)
}

fn utc_now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            i64::try_from(duration.as_secs()).unwrap_or(i64::MAX)
        });
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

#[allow(clippy::cast_possible_truncation)]
fn new_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos() as u64);
    let count = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    let a = nanos ^ (count.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let b = u64::from(std::process::id()).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ count;
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (a >> 32) as u32,
        (a >> 16) as u16,
        a as u16,
        (b >> 48) as u16,
        b & 0xFFFF_FFFF_FFFF
    )
}

fn entry_from_value(value: &Value) -> Option<NotificationEntry> {
    let kind = NotificationKind::from_number(u8::try_from(value.get("Kind")?.as_u64()?).ok()?)?;
    Some(NotificationEntry {
        id: value
            .get("Id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        kind,
        title: value
            .get("Title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        message: value
            .get("Message")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        created_utc: value
            .get("CreatedUtc")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        is_read: value
            .get("IsRead")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

fn time_text(created_utc: &str) -> String {
    let Some(epoch) = parse_epoch(created_utc) else {
        return "Unavailable".to_owned();
    };
    let Ok(secs) = u64::try_from(epoch) else {
        return "Unavailable".to_owned();
    };
    let time = UNIX_EPOCH + std::time::Duration::from_secs(secs);
    fpm_win::local_timestamp(time).map_or_else(
        |_| "Unavailable".to_owned(),
        |text| text.get(11..16).unwrap_or("Unavailable").to_owned(),
    )
}

fn state_json(settings: &fpm_settings::AppSettings, status: &str) -> String {
    let raw = extra_entries(settings);
    let entries: Vec<NotificationEntry> = raw.iter().filter_map(entry_from_value).collect();
    let rows: Vec<Value> = raw
        .iter()
        .filter_map(|value| entry_from_value(value).map(|entry| (value, entry)))
        .map(|(value, entry)| {
            json!({
                "id": entry.id,
                "kind": entry.kind.number(),
                "kindLabel": kind_label(entry.kind),
                "title": entry.title,
                "message": entry.message,
                "isRead": entry.is_read,
                "timeText": time_text(&entry.created_utc),
                "automationName": automation_name(&entry),
                "createdUtc": value.get("CreatedUtc").cloned().unwrap_or(Value::Null)
            })
        })
        .collect();
    json!({
        "entries": rows,
        "unreadCount": unread_count(&entries),
        "isEmpty": entries.is_empty(),
        "status": status
    })
    .to_string()
}

/// Current notification history (newest first).
///
/// # Errors
///
/// Returns a message when the settings file cannot be read.
#[allow(clippy::unnecessary_wraps)]
pub fn notifications_state() -> Result<String, String> {
    let store = shell::settings_store();
    let loaded = store.load();
    Ok(state_json(&loaded.settings, ""))
}

/// Marks every entry read and persists it.
///
/// # Errors
///
/// Returns a message when the settings file cannot be saved.
pub fn notifications_mark_all_read() -> Result<String, String> {
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    let mut raw = extra_entries(&settings);
    let mut parsed: Vec<NotificationEntry> = raw.iter().filter_map(entry_from_value).collect();
    let changed = mark_all_read(&mut parsed);
    if changed {
        for value in &mut raw {
            if let Some(object) = value.as_object_mut() {
                object.insert("IsRead".to_owned(), Value::Bool(true));
            }
        }
        settings
            .extra
            .insert("NotificationHistory".to_owned(), Value::Array(raw));
        store.save(&settings).map_err(|error| error.to_string())?;
    }
    Ok(state_json(&settings, "All notifications marked as read."))
}

/// Clears the history and persists it.
///
/// # Errors
///
/// Returns a message when the settings file cannot be saved.
pub fn notifications_clear() -> Result<String, String> {
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    settings
        .extra
        .insert("NotificationHistory".to_owned(), Value::Array(Vec::new()));
    store.save(&settings).map_err(|error| error.to_string())?;
    Ok(state_json(&settings, "Notifications cleared."))
}

/// Adds a new unread notification at the top of the persisted history.
///
/// # Errors
///
/// Returns a message when the settings file cannot be saved.
pub fn push_notification(kind: NotificationKind, title: &str, message: &str) -> Result<(), String> {
    let store = shell::settings_store();
    let mut settings = store.load().settings;
    let mut raw = extra_entries(&settings);
    raw.insert(
        0,
        json!({
            "Id": new_id(),
            "Kind": kind.number(),
            "Title": title,
            "Message": message,
            "CreatedUtc": utc_now_iso(),
            "IsRead": false
        }),
    );
    raw.truncate(MAX_ENTRIES);
    settings
        .extra
        .insert("NotificationHistory".to_owned(), Value::Array(raw));
    store.save(&settings).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_parsing_handles_offsets_and_utc() {
        let utc = parse_epoch("2026-12-28T10:00:00Z").expect("utc");
        let plus = parse_epoch("2026-12-28T15:00:00+05:00").expect("plus");
        assert_eq!(utc, plus);
        let minus = parse_epoch("2026-12-28T05:00:00-05:00").expect("minus");
        assert_eq!(utc, minus);
        assert!(parse_epoch("not a date").is_none());
    }

    #[test]
    fn ids_have_guid_shape() {
        let id = new_id();
        let parts: Vec<&str> = id.split('-').collect();
        assert_eq!(
            parts.iter().map(|part| part.len()).collect::<Vec<_>>(),
            vec![8, 4, 4, 4, 12]
        );
    }
}
