// SPDX-License-Identifier: GPL-3.0-or-later
//! Key-parity report between English and every other catalog.

/// Coverage of one language against the English baseline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyParity {
    /// Language tag of this catalog.
    pub language: String,
    /// Number of English keys.
    pub total: usize,
    /// Keys this language has approved or draft text for.
    pub translated: usize,
    /// Part of `translated` that comes only from draft side files.
    pub draft: usize,
    /// English keys with neither approved nor draft text (they fall back to English).
    pub missing: Vec<String>,
    /// Keys this language has that English does not (a defect: no fallback exists).
    pub extra: Vec<String>,
}

impl KeyParity {
    /// Percentage of English keys this language has approved or draft text for, rounded down.
    #[must_use]
    pub fn percent(&self) -> usize {
        if self.total == 0 {
            return 0;
        }
        self.translated.min(self.total) * 100 / self.total
    }

    /// One line for a report or log.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "{}: {}/{} strings ({}%), {} draft, {} keys not in English",
            self.language,
            self.translated,
            self.total,
            self.percent(),
            self.draft,
            self.extra.len()
        )
    }
}
