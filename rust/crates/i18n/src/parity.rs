// SPDX-License-Identifier: GPL-3.0-or-later
//! Key-parity report between English and every other catalog.

/// Coverage of one language against the English baseline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyParity {
    /// Language tag of this catalog.
    pub language: String,
    /// Number of English keys.
    pub total: usize,
    /// Keys this language has a non-empty text for.
    pub translated: usize,
    /// English keys this language leaves untranslated (they fall back to English).
    pub missing: Vec<String>,
    /// Keys this language has that English does not (a defect: no fallback exists).
    pub extra: Vec<String>,
}

impl KeyParity {
    /// Percentage of English keys this language translates, rounded down.
    #[must_use]
    pub fn percent(&self) -> usize {
        if self.total == 0 {
            return 0;
        }
        self.translated * 100 / self.total
    }

    /// One line for a report or log.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "{}: {}/{} strings ({}%), {} keys not in English",
            self.language,
            self.translated,
            self.total,
            self.percent(),
            self.extra.len()
        )
    }
}
