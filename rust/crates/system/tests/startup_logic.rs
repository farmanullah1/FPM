// SPDX-License-Identifier: GPL-3.0-or-later
//! Rust-only tests for Startup and boot-time parsing helpers (card V10-R3-02).

use fpm_system::{
    BOOT_EVENT_LABEL, HISTORY_DEPTH, RawBootEvent, parse_boot_events, parse_iso_utc_seconds,
};

#[test]
fn parses_boot_events_and_skips_invalid_rows() {
    let xml = r#"
<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event">
  <System><TimeCreated SystemTime="2026-11-29T08:00:00.123Z"/><EventID>100</EventID></System>
  <EventData><Data Name="BootTime">25000</Data></EventData>
</Event>
<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event">
  <System><TimeCreated SystemTime="2026-11-28T08:00:00.000Z"/><EventID>100</EventID></System>
  <EventData><Data Name="BootTime">0</Data></EventData>
</Event>
<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event">
  <System><TimeCreated SystemTime="2026-11-27T08:00:00.000Z"/><EventID>100</EventID></System>
  <EventData><Data Name="BootTime">not-a-number</Data></EventData>
</Event>
"#;
    let events = parse_boot_events(xml);
    assert_eq!(
        events,
        vec![RawBootEvent {
            system_time: "2026-11-29T08:00:00.123Z".to_owned(),
            boot_milliseconds: 25_000
        }]
    );
    assert_eq!(parse_boot_events("").len(), 0);
}

#[test]
fn parses_iso_utc_timestamps() {
    assert_eq!(parse_iso_utc_seconds("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(
        parse_iso_utc_seconds("2026-11-29T08:00:00.123Z"),
        Some(1_795_939_200)
    );
    assert_eq!(parse_iso_utc_seconds("not a date"), None);
    assert_eq!(parse_iso_utc_seconds("2026-13-01T00:00:00Z"), None);
    assert_eq!(parse_iso_utc_seconds("2026-01-01T24:00:00Z"), None);
}

#[test]
fn boot_time_constants_match_the_oracle() {
    assert_eq!(HISTORY_DEPTH, 5);
    assert!(BOOT_EVENT_LABEL.contains("ID 100"));
}
