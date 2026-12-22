// SPDX-License-Identifier: GPL-3.0-or-later
//! Fact snapshot builder (port of C# `RuleFactSnapshot`).

use std::collections::HashMap;

use crate::catalog::audio_facts;
use crate::fact::FactValue;

/// Memory facts input for [`RuleFactSnapshot::add_memory`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemorySnapshot {
    /// Total physical memory in bytes.
    pub total_physical_bytes: u64,
    /// Available physical memory in bytes.
    pub available_bytes: u64,
    /// Memory load percentage.
    pub load_percent: f64,
}

/// Audio Guard facts input for [`RuleFactSnapshot::add_audio`].
///
/// A `None` field means the measurement is unavailable and the builder adds it to `unavailable`
/// with the same reason as the C# oracle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AudioFacts {
    /// Number of active audio endpoints.
    pub endpoint_count: Option<i32>,
    /// The default playback endpoint is Bluetooth.
    pub default_playback_is_bluetooth: Option<bool>,
    /// A Bluetooth earphone endpoint is connected.
    pub earphones_connected: Option<bool>,
    /// Earphone battery percent.
    pub earphone_battery_percent: Option<i32>,
    /// Earphone charging state.
    pub earphone_charging: Option<bool>,
    /// The PC battery saver is active.
    pub battery_saver_active: Option<bool>,
    /// The laptop lid is closed.
    pub lid_closed: Option<bool>,
    /// The Windows session is locked.
    pub session_locked: Option<bool>,
    /// Number of audio sessions with an active capture.
    pub capture_session_count: Option<i32>,
    /// The configured quiet-hours schedule is active now.
    pub quiet_hours_active: bool,
}

/// One measurement pass over the facts the rules use.
///
/// A fact that could not be measured is absent from `facts` and named in `unavailable` with the
/// reason, so the Rules page can say why a rule did not fire instead of showing a zero.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleFactSnapshot {
    facts: HashMap<String, FactValue>,
    unavailable: Vec<String>,
}

impl RuleFactSnapshot {
    /// An empty snapshot with no facts and no unavailable entries.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Measured facts.
    #[must_use]
    pub const fn facts(&self) -> &HashMap<String, FactValue> {
        &self.facts
    }

    /// Entries of the form `fact.name — reason`.
    #[must_use]
    pub fn unavailable(&self) -> &[String] {
        &self.unavailable
    }

    /// Starts a builder.
    #[must_use]
    pub fn builder() -> Builder {
        Builder::default()
    }

    /// Memory facts; `None` or zero total memory means the reading failed.
    #[allow(clippy::cast_precision_loss)]
    pub fn add_memory(builder: &mut Builder, memory: Option<&MemorySnapshot>) {
        match memory {
            Some(memory) if memory.total_physical_bytes != 0 => {
                builder.add("ram.used.pct", FactValue::from_number(memory.load_percent));
                let gigabytes = memory.available_bytes as f64 / 1024.0 / 1024.0 / 1024.0;
                builder.add("ram.available.gb", FactValue::from_number(gigabytes));
            }
            Some(_) | None => {
                builder.add_unavailable("ram.used.pct", "the memory reading is unavailable");
                builder.add_unavailable("ram.available.gb", "the memory reading is unavailable");
            }
        }
    }

    /// Free space on the system drive, as a percentage.
    #[allow(clippy::cast_precision_loss)]
    pub fn add_system_drive(builder: &mut Builder, free_bytes: i64, total_bytes: i64) {
        if total_bytes <= 0 {
            builder.add_unavailable(
                "disk.system.free.pct",
                "the system drive could not be measured",
            );
            return;
        }
        let percent = free_bytes as f64 * 100.0 / total_bytes as f64;
        builder.add("disk.system.free.pct", FactValue::from_number(percent));
    }

    /// How many startup entries are enabled.
    pub fn add_startup(builder: &mut Builder, enabled_count: i32) {
        builder.add(
            "startup.enabled.count",
            FactValue::from_number(f64::from(enabled_count)),
        );
    }

    /// Battery charge and charging state; a machine without a battery says so.
    pub fn add_battery(
        builder: &mut Builder,
        has_battery: bool,
        percent: Option<i32>,
        charging: bool,
    ) {
        if let (true, Some(percent)) = (has_battery, percent) {
            builder.add("battery.pct", FactValue::from_number(f64::from(percent)));
            builder.add("battery.charging", FactValue::from_flag(charging));
        } else {
            builder.add_unavailable("battery.pct", "this PC reports no battery");
            builder.add_unavailable("battery.charging", "this PC reports no battery");
        }
    }

    /// The two process facts are aggregates over the running processes.
    pub fn add_processes(builder: &mut Builder, any_in_temp_or_appdata: bool, any_unsigned: bool) {
        builder.add(
            "proc.path.in_temp_or_appdata",
            FactValue::from_flag(any_in_temp_or_appdata),
        );
        builder.add("proc.signature.valid", FactValue::from_flag(!any_unsigned));
    }

    /// Downloads facts from the queue.
    #[allow(clippy::cast_precision_loss)]
    pub fn add_downloads(builder: &mut Builder, active_count: i32, total_bandwidth_bps: i64) {
        builder.add(
            "downloads.active.count",
            FactValue::from_number(f64::from(active_count)),
        );
        builder.add(
            "downloads.bandwidth.bps",
            FactValue::from_number(total_bandwidth_bps as f64),
        );
    }

    /// Audio Guard facts. `None` marks every audio fact unavailable; partial readings name only
    /// the missing facts and why.
    pub fn add_audio(builder: &mut Builder, facts: Option<&AudioFacts>) {
        let Some(facts) = facts else {
            const REASON: &str = "the audio fact source is unavailable";
            for fact in [
                audio_facts::ENDPOINT_COUNT,
                audio_facts::DEFAULT_BLUETOOTH,
                audio_facts::EARPHONES_CONNECTED,
                audio_facts::EARPHONE_BATTERY_PERCENT,
                audio_facts::EARPHONE_CHARGING,
                audio_facts::BATTERY_SAVER_ACTIVE,
                audio_facts::LID_CLOSED,
                audio_facts::SESSION_LOCKED,
                audio_facts::CAPTURE_SESSION_COUNT,
                audio_facts::QUIET_HOURS_ACTIVE,
            ] {
                builder.add_unavailable(fact, REASON);
            }
            return;
        };

        add_fact(
            builder,
            audio_facts::ENDPOINT_COUNT,
            facts
                .endpoint_count
                .map(|value| FactValue::from_number(f64::from(value))),
            "audio endpoints could not be read",
        );
        add_fact(
            builder,
            audio_facts::DEFAULT_BLUETOOTH,
            facts
                .default_playback_is_bluetooth
                .map(FactValue::from_flag),
            "the default playback device could not be read",
        );
        add_fact(
            builder,
            audio_facts::EARPHONES_CONNECTED,
            facts.earphones_connected.map(FactValue::from_flag),
            "the Bluetooth earphone state could not be read",
        );
        add_fact(
            builder,
            audio_facts::EARPHONE_BATTERY_PERCENT,
            facts
                .earphone_battery_percent
                .map(|value| FactValue::from_number(f64::from(value))),
            "Windows does not expose earphone battery for this headset",
        );
        add_fact(
            builder,
            audio_facts::EARPHONE_CHARGING,
            facts.earphone_charging.map(FactValue::from_flag),
            "Windows does not expose earphone charging state for this headset",
        );
        add_fact(
            builder,
            audio_facts::BATTERY_SAVER_ACTIVE,
            facts.battery_saver_active.map(FactValue::from_flag),
            "the power watcher is unavailable",
        );
        add_fact(
            builder,
            audio_facts::LID_CLOSED,
            facts.lid_closed.map(FactValue::from_flag),
            "the power watcher is unavailable",
        );
        add_fact(
            builder,
            audio_facts::SESSION_LOCKED,
            facts.session_locked.map(FactValue::from_flag),
            "the power watcher is unavailable",
        );
        add_fact(
            builder,
            audio_facts::CAPTURE_SESSION_COUNT,
            facts
                .capture_session_count
                .map(|value| FactValue::from_number(f64::from(value))),
            "audio capture sessions could not be read",
        );
        builder.add(
            audio_facts::QUIET_HOURS_ACTIVE,
            FactValue::from_flag(facts.quiet_hours_active),
        );
    }
}

fn add_fact(builder: &mut Builder, fact: &str, value: Option<FactValue>, unavailable_reason: &str) {
    match value {
        Some(present) => {
            builder.add(fact, present);
        }
        None => {
            builder.add_unavailable(fact, unavailable_reason);
        }
    }
}

/// Collects facts and reasons, then freezes them.
#[derive(Debug, Default)]
pub struct Builder {
    facts: HashMap<String, FactValue>,
    unavailable: Vec<String>,
}

impl Builder {
    /// Creates an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds or replaces a measured fact.
    pub fn add(&mut self, fact: impl Into<String>, value: FactValue) -> &mut Self {
        self.facts.insert(fact.into(), value);
        self
    }

    /// Adds an unavailable fact with its reason.
    pub fn add_unavailable(&mut self, fact: &str, reason: &str) -> &mut Self {
        self.unavailable.push(format!("{fact} — {reason}"));
        self
    }

    /// Freezes the collected facts and reasons.
    #[must_use]
    pub fn build(self) -> RuleFactSnapshot {
        RuleFactSnapshot {
            facts: self.facts,
            unavailable: self.unavailable,
        }
    }
}
