// SPDX-License-Identifier: GPL-3.0-or-later
//! Error type for rule-file parsing.

use std::fmt;

/// A rule file that does not meet the schema (port of C# `RuleFileException`).
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A schema or validation failure with the exact user-facing message.
    RuleFile(String),
    /// The JSON text could not be parsed.
    InvalidJson {
        /// Message shown for the rule file.
        message: String,
        /// Parser error that caused the failure.
        source: serde_json::Error,
    },
    /// Overrides could not be serialised.
    Serialization(String),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RuleFile(message) | Self::InvalidJson { message, .. } => {
                formatter.write_str(message)
            }
            Self::Serialization(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::RuleFile(_) | Self::Serialization(_) => None,
            Self::InvalidJson { source, .. } => Some(source),
        }
    }
}

impl Error {
    pub(crate) fn rule(message: impl Into<String>) -> Self {
        Self::RuleFile(message.into())
    }

    pub(crate) fn invalid_json(message: String, source: serde_json::Error) -> Self {
        Self::InvalidJson { message, source }
    }
}
