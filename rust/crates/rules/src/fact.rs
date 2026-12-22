// SPDX-License-Identifier: GPL-3.0-or-later
//! Typed fact values (port of C# `FactValue`).

use std::fmt;

/// What a fact holds. The rule engine never guesses a type: a mismatch is "not matched".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactKind {
    /// A floating-point measurement.
    Number,
    /// A text value.
    Text,
    /// A Boolean flag.
    Flag,
}

/// One typed fact value, for example `ram.used.pct = 87.5`.
///
/// Producing code fills these from real measurements. Nothing in the rule layer reads the
/// machine itself.
#[derive(Debug, Clone)]
pub enum FactValue {
    /// A numeric measurement.
    Number(f64),
    /// A text value.
    Text(String),
    /// A Boolean flag.
    Flag(bool),
}

impl FactValue {
    /// Creates a numeric fact.
    #[must_use]
    pub const fn from_number(value: f64) -> Self {
        Self::Number(value)
    }

    /// Creates a text fact.
    #[must_use]
    pub fn from_text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    /// Creates a flag fact.
    #[must_use]
    pub const fn from_flag(value: bool) -> Self {
        Self::Flag(value)
    }

    /// Kind of this value.
    #[must_use]
    pub const fn kind(&self) -> FactKind {
        match self {
            Self::Number(_) => FactKind::Number,
            Self::Text(_) => FactKind::Text,
            Self::Flag(_) => FactKind::Flag,
        }
    }

    /// Numeric value; `0.0` for a non-number, matching C# `FactValue.Number`.
    #[must_use]
    pub const fn number(&self) -> f64 {
        match self {
            Self::Number(value) => *value,
            Self::Text(_) | Self::Flag(_) => 0.0,
        }
    }

    /// Text value, if this is a text fact.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(value) => Some(value),
            Self::Number(_) | Self::Flag(_) => None,
        }
    }

    /// Flag value; `false` for a non-flag, matching C# `FactValue.Flag`.
    #[must_use]
    pub const fn flag(&self) -> bool {
        match self {
            Self::Flag(value) => *value,
            Self::Number(_) | Self::Text(_) => false,
        }
    }

    /// Reads a JSON scalar exactly as the C# `RuleJson.ReadFactValue` does.
    pub(crate) fn from_json(value: &serde_json::Value) -> Option<Self> {
        match value {
            serde_json::Value::Number(number) => number.as_f64().map(Self::from_number),
            serde_json::Value::String(text) => Some(Self::from_text(text.clone())),
            serde_json::Value::Bool(flag) => Some(Self::from_flag(*flag)),
            _ => None,
        }
    }
}

impl PartialEq for FactValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Number(left), Self::Number(right)) => {
                (left.is_nan() && right.is_nan()) || left == right
            }
            (Self::Text(left), Self::Text(right)) => left == right,
            (Self::Flag(left), Self::Flag(right)) => left == right,
            _ => false,
        }
    }
}

impl Eq for FactValue {}

impl fmt::Display for FactValue {
    /// Human form for "Why did this fire?" using C# `0.##` invariant formatting.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(value) => formatter.write_str(&format_measurement(*value)),
            Self::Text(value) => formatter.write_str(value),
            Self::Flag(value) => formatter.write_str(if *value { "true" } else { "false" }),
        }
    }
}

fn format_measurement(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value.is_sign_positive() {
            "Infinity".to_owned()
        } else {
            "-Infinity".to_owned()
        };
    }
    let rounded = (value * 100.0).round() / 100.0;
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    let mut text = format!("{rounded:.2}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    text
}
