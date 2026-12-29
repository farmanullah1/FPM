// SPDX-License-Identifier: GPL-3.0-or-later
//! Settings enums shared with C# `PCManager.Core.Models` (integer values in JSON).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

/// Theme mode stored in `settings.json` (matches C# `ThemeOption` integer values).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemeMode {
    /// Product default theme (`0`).
    Default = 0,
    /// Light theme (`1`).
    Light = 1,
    /// Dark theme (`2`).
    Dark = 2,
    /// Follow the operating system (`3`).
    #[default]
    System = 3,
}

impl Serialize for ThemeMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for ThemeMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::Number(num) => match num.as_i64() {
                Some(0) => Ok(Self::Default),
                Some(1) => Ok(Self::Light),
                Some(2) => Ok(Self::Dark),
                _ => Ok(Self::System),
            },
            Value::String(s) => match s.to_ascii_lowercase().as_str() {
                "default" => Ok(Self::Default),
                "light" => Ok(Self::Light),
                "dark" => Ok(Self::Dark),
                _ => Ok(Self::System),
            },
            _ => Ok(Self::System),
        }
    }
}

/// Temperature display unit stored in settings (C# `TemperatureUnit`: 0 Celsius, 1 Fahrenheit).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TemperatureUnit {
    /// Degrees Celsius (`0`).
    #[default]
    Celsius = 0,
    /// Degrees Fahrenheit (`1`).
    Fahrenheit = 1,
}

impl TemperatureUnit {
    /// Returns true when Fahrenheit is selected.
    #[must_use]
    pub const fn is_fahrenheit(self) -> bool {
        matches!(self, Self::Fahrenheit)
    }
}

impl Serialize for TemperatureUnit {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for TemperatureUnit {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::Number(num) => Ok(match num.as_i64() {
                Some(1) => Self::Fahrenheit,
                _ => Self::Celsius,
            }),
            Value::String(text) => Ok(match text.to_ascii_lowercase().as_str() {
                "fahrenheit" | "f" => Self::Fahrenheit,
                _ => Self::Celsius,
            }),
            _ => Ok(Self::Celsius),
        }
    }
}

/// UI spacing density stored in settings (C# `UiDensity`: 0 Standard, 1 Compact, 2 Roomy).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Density {
    /// Standard spacing (`0`).
    #[default]
    Standard = 0,
    /// Compact spacing (`1`).
    Compact = 1,
    /// Roomy spacing (`2`, Rust port v2.0.0).
    Roomy = 2,
}

impl Density {
    /// Lower-case token name (`compact`, `standard`, `roomy`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Compact => "compact",
            Self::Roomy => "roomy",
        }
    }

    /// Parses a lower-case density name; `None` for an unknown value.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "standard" => Some(Self::Standard),
            "compact" => Some(Self::Compact),
            "roomy" => Some(Self::Roomy),
            _ => None,
        }
    }
}

impl Serialize for Density {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for Density {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::Number(num) => match num.as_i64() {
                Some(1) => Ok(Self::Compact),
                Some(2) => Ok(Self::Roomy),
                _ => Ok(Self::Standard),
            },
            Value::String(text) => Ok(Self::parse(&text.to_ascii_lowercase()).unwrap_or_default()),
            _ => Ok(Self::Standard),
        }
    }
}
