// SPDX-License-Identifier: GPL-3.0-or-later
//! Construction errors for the cleanup crate.

use std::fmt;

/// Error returned when the safety guard or rule catalog cannot load its environment or data.
///
/// Messages are technical diagnostics only; user-facing text belongs to `fpm-i18n`.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A Windows folder variable needed to build the deny tables is missing.
    EnvironmentMissing {
        /// Name of the missing variable, for example `LOCALAPPDATA`.
        name: &'static str,
    },
    /// A Windows folder variable is present but not valid UTF-8 text.
    InvalidEnvironment {
        /// Name of the invalid variable.
        name: &'static str,
    },
    /// The embedded safety table is not valid JSON.
    InvalidJson {
        /// Underlying JSON parser error.
        source: serde_json::Error,
    },
    /// The embedded safety table has an unsupported schema or invalid entry.
    InvalidSafetyData {
        /// What is wrong with the table.
        reason: String,
    },
    /// The embedded rule document is not valid JSON.
    InvalidRulesJson {
        /// Underlying JSON parser error.
        source: serde_json::Error,
    },
    /// The embedded rule document has an unsupported schema or invalid entry.
    InvalidRulesData {
        /// What is wrong with the rule document.
        reason: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMissing { name } => {
                write!(formatter, "environment variable {name} is not set")
            }
            Self::InvalidEnvironment { name } => {
                write!(formatter, "environment variable {name} is not valid UTF-8")
            }
            Self::InvalidJson { source } => {
                write!(formatter, "safety table is not valid JSON: {source}")
            }
            Self::InvalidSafetyData { reason } => {
                write!(formatter, "invalid safety table: {reason}")
            }
            Self::InvalidRulesJson { source } => {
                write!(formatter, "rule catalog is not valid JSON: {source}")
            }
            Self::InvalidRulesData { reason } => {
                write!(formatter, "invalid rule catalog: {reason}")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidJson { source } | Self::InvalidRulesJson { source } => Some(source),
            Self::EnvironmentMissing { .. }
            | Self::InvalidEnvironment { .. }
            | Self::InvalidSafetyData { .. }
            | Self::InvalidRulesData { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn messages_name_the_missing_or_invalid_input() {
        let missing = Error::EnvironmentMissing {
            name: "LOCALAPPDATA",
        };
        assert_eq!(
            missing.to_string(),
            "environment variable LOCALAPPDATA is not set"
        );

        let invalid = Error::InvalidEnvironment { name: "WINDIR" };
        assert_eq!(
            invalid.to_string(),
            "environment variable WINDIR is not valid UTF-8"
        );

        let data = Error::InvalidSafetyData {
            reason: "deniedSubtrees must not be empty".to_owned(),
        };
        assert_eq!(
            data.to_string(),
            "invalid safety table: deniedSubtrees must not be empty"
        );

        let rules = Error::InvalidRulesData {
            reason: "rules must not be empty".to_owned(),
        };
        assert_eq!(
            rules.to_string(),
            "invalid rule catalog: rules must not be empty"
        );
    }

    #[test]
    fn json_error_is_kept_as_the_source() {
        let source = serde_json::from_str::<serde_json::Value>("{").expect_err("invalid JSON");
        let error = Error::InvalidJson { source };
        assert!(
            error
                .to_string()
                .starts_with("safety table is not valid JSON: ")
        );
        assert!(std::error::Error::source(&error).is_some());

        let source = serde_json::from_str::<serde_json::Value>("{").expect_err("invalid JSON");
        let rules = Error::InvalidRulesJson { source };
        assert!(
            rules
                .to_string()
                .starts_with("rule catalog is not valid JSON: ")
        );
        assert!(std::error::Error::source(&rules).is_some());
    }
}
