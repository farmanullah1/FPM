// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure hosts-file section transforms and domain validation (port of `HostsFileContent` and
//! `HostsDomainValidator`).

/// Marker that starts the FPM section of a hosts file.
pub const BEGIN_MARKER: &str = "# BEGIN FPM";
/// Marker that ends the FPM section of a hosts file.
pub const END_MARKER: &str = "# END FPM";
/// Most domains the helper accepts in one request.
pub const MAX_DOMAINS_PER_REQUEST: usize = 100;

/// Pure transforms for the marker-delimited FPM section of a hosts file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostsFileContent;

impl HostsFileContent {
    /// Removes the FPM section (markers included) and leaves every other line intact.
    #[must_use]
    pub fn remove_block(content: &str) -> String {
        let newline = detect_newline(content);
        let unified = content.replace("\r\n", "\n");
        let mut lines: Vec<&str> = Vec::new();
        let mut inside = false;
        for line in unified.split('\n') {
            let trimmed = line.trim();
            if trimmed.eq_ignore_ascii_case(BEGIN_MARKER) {
                inside = true;
                continue;
            }
            if trimmed.eq_ignore_ascii_case(END_MARKER) {
                inside = false;
                continue;
            }
            if !inside {
                lines.push(line);
            }
        }
        let mut joined = lines.join(newline);
        joined.truncate(joined.trim_end().len());
        joined.push_str(newline);
        joined
    }

    /// Replaces any existing FPM section with one entry per supplied domain.
    #[must_use]
    pub fn apply_block(content: &str, domains: &[&str]) -> String {
        let newline = detect_newline(content);
        let without = Self::remove_block(content);
        let mut block = String::new();
        block.push_str(BEGIN_MARKER);
        block.push_str(newline);
        for domain in domains {
            block.push_str("0.0.0.0 ");
            block.push_str(domain);
            block.push_str(newline);
        }
        block.push_str(END_MARKER);
        let mut trimmed = without.trim_end().to_owned();
        trimmed.push_str(newline);
        trimmed.push_str(newline);
        trimmed.push_str(&block);
        trimmed.push_str(newline);
        trimmed
    }

    /// Counts non-empty, non-comment lines inside the FPM section.
    #[must_use]
    pub fn count_blocked_domains(content: &str) -> usize {
        let unified = content.replace("\r\n", "\n");
        let mut inside = false;
        let mut count = 0_usize;
        for line in unified.split('\n') {
            let trimmed = line.trim();
            if trimmed.eq_ignore_ascii_case(BEGIN_MARKER) {
                inside = true;
                continue;
            }
            if trimmed.eq_ignore_ascii_case(END_MARKER) {
                inside = false;
                continue;
            }
            if inside && !trimmed.is_empty() && !trimmed.starts_with('#') {
                count += 1;
            }
        }
        count
    }

    /// True when the content contains the begin marker (case-insensitive).
    #[must_use]
    pub fn has_block(content: &str) -> bool {
        contains_ignore_ascii_case(content, BEGIN_MARKER)
    }
}

fn detect_newline(content: &str) -> &'static str {
    if content.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    let haystack_bytes = haystack.as_bytes();
    let needle_bytes = needle.as_bytes();
    if needle_bytes.is_empty() {
        return true;
    }
    haystack_bytes
        .windows(needle_bytes.len())
        .any(|window| window.eq_ignore_ascii_case(needle_bytes))
}

/// Validates a domain before it can be written into the hosts block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostsDomainValidator;

impl HostsDomainValidator {
    /// Most domains the helper writes in one request.
    pub const MAX_DOMAINS_PER_REQUEST: usize = MAX_DOMAINS_PER_REQUEST;

    /// Accepts letters, digits, hyphens and dots, at least two labels, and an alphabetic
    /// top-level label of two or more ASCII letters. Uppercase is accepted.
    #[must_use]
    pub fn is_valid(domain: Option<&str>) -> bool {
        let Some(domain) = domain else {
            return false;
        };
        let length = domain.chars().count();
        if !(4..=253).contains(&length) || !domain.contains('.') {
            return false;
        }
        let labels: Vec<&str> = domain.split('.').collect();
        if labels.len() < 2 {
            return false;
        }
        let Some(top) = labels.last() else {
            return false;
        };
        if top.len() < 2 {
            return false;
        }
        labels.iter().all(|label| {
            let length = label.len();
            (1..=63).contains(&length)
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
    }
}
