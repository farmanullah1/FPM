// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure coach-mark tour catalog, navigation rules, and onboarding texts ported from C#
//! (`TourStep.cs`, `TourViewModel.cs`, `OnboardingViewModel.cs`) for card V10-R6-05.
#![allow(dead_code)]

use serde_json::{Value, json};
use std::collections::BTreeSet;

/// One coach-mark step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TourStep {
    /// Stable step identifier.
    pub id: &'static str,
    /// Step heading.
    pub title: &'static str,
    /// Step explanation text.
    pub body: &'static str,
    /// Shell page key opened before focusing the anchor.
    pub page_key: &'static str,
    /// Target anchor key on that page or chrome.
    pub anchor_key: &'static str,
}

/// The nine coach-mark steps in exact oracle order (`TourCatalog.Steps`).
pub const TOUR_STEPS: [TourStep; 9] = [
    TourStep {
        id: "boost",
        title: "Boost frees memory",
        body: "Boost measures memory, trims working sets and can release safe temporary files. Only a Boost you start can delete temp files, and the result stays on Home.",
        page_key: "home",
        anchor_key: "boost",
    },
    TourStep {
        id: "health",
        title: "Health check explains the score",
        body: "Health check runs seven read-only checks — PC, network, space, apps, usage traces, default settings and startup — and explains every deduction. Nothing is changed.",
        page_key: "home",
        anchor_key: "health",
    },
    TourStep {
        id: "cleanup",
        title: "Deep cleanup reviews before deleting",
        body: "Deep cleanup scans, groups and explains every candidate, then shows a review where you untick rows. Nothing is removed until the single Confirm.",
        page_key: "home",
        anchor_key: "deep-cleanup",
    },
    TourStep {
        id: "storage",
        title: "Storage keeps cleanup and disks together",
        body: "Storage holds the drive readings, cleanup entry points, Downloads, large-file and duplicate scans, plus the read-only disk analysis window.",
        page_key: "storage",
        anchor_key: "storage",
    },
    TourStep {
        id: "process",
        title: "Process shows what is running",
        body: "Process lists running apps, background processes and memory. End asks an app to close first and only offers the forced End task after it is still running.",
        page_key: "process",
        anchor_key: "process",
    },
    TourStep {
        id: "toolbox",
        title: "AI Tools and the desktop toolbar",
        body: "Toolbox has the local utilities and the AI tool grid. The floating toolbar can stay on top of the desktop, show live memory and start Boost without the main window.",
        page_key: "toolbox",
        anchor_key: "toolbox",
    },
    TourStep {
        id: "restore",
        title: "Restore and Undo bring changes back",
        body: "Restore measures default-setting drift, keeps the combined undo timeline and offers per-row recovery. Restore points are created only through an explicit confirmed action.",
        page_key: "restore",
        anchor_key: "restore",
    },
    TourStep {
        id: "features",
        title: "Features is where Debloat lives",
        body: "Settings → Features keeps Windows and Android debloat off and hidden until you accept the one-time explainer. Every other setting, including this Help page, is beside it.",
        page_key: "settings",
        anchor_key: "settings",
    },
    TourStep {
        id: "palette",
        title: "Ctrl+K reaches every page",
        body: "Press Ctrl+K anywhere to search pages and commands. Esc closes the palette; Ctrl+, opens Settings and F5 refreshes the current page.",
        page_key: "settings",
        anchor_key: "search",
    },
];

/// JSON catalog for the web front end: `{steps: [{id, title, body, pageKey, anchorKey}]}`.
#[must_use]
pub fn steps_json() -> String {
    let steps: Vec<Value> = TOUR_STEPS
        .iter()
        .map(|step| {
            json!({
                "id": step.id,
                "title": step.title,
                "body": step.body,
                "pageKey": step.page_key,
                "anchorKey": step.anchor_key
            })
        })
        .collect();
    json!({ "steps": steps }).to_string()
}

/// Returns the next step index whose anchor is not in `unavailable`, or `None`.
#[must_use]
pub fn tour_move(
    steps: &[TourStep],
    from_exclusive: isize,
    direction: isize,
    unavailable: &BTreeSet<&str>,
) -> Option<usize> {
    if direction == 0 {
        return None;
    }
    let len = isize::try_from(steps.len()).ok()?;
    let mut index = from_exclusive + direction;
    while index >= 0 && index < len {
        let u = usize::try_from(index).ok()?;
        if !unavailable.contains(steps[u].anchor_key) {
            return Some(u);
        }
        index += direction;
    }
    None
}

/// Stateful coach-mark tour tracker mirroring `TourViewModel`.
#[derive(Debug, Clone, Default)]
pub struct TourState {
    is_open: bool,
    current_index: usize,
}

impl TourState {
    /// Creates a closed tour state.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            is_open: false,
            current_index: 0,
        }
    }

    /// True while the overlay is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.is_open
    }

    /// Current zero-based step index.
    #[must_use]
    pub const fn current_index(&self) -> usize {
        self.current_index
    }

    /// True on the first step.
    #[must_use]
    pub const fn is_first(&self) -> bool {
        self.current_index == 0
    }

    /// True on the last step.
    #[must_use]
    pub fn is_last(&self) -> bool {
        self.current_index >= TOUR_STEPS.len() - 1
    }

    /// Primary button label (`Next` or `Finish`).
    #[must_use]
    pub fn next_label(&self) -> &'static str {
        if self.is_last() { "Finish" } else { "Next" }
    }

    /// Progress string (`Step N of 9`) or empty when closed.
    #[must_use]
    pub fn progress_text(&self) -> String {
        if self.is_open {
            format!("Step {} of {}", self.current_index + 1, TOUR_STEPS.len())
        } else {
            String::new()
        }
    }

    /// Opens the tour at step 0.
    pub const fn start(&mut self) {
        if !self.is_open {
            self.is_open = true;
            self.current_index = 0;
        }
    }

    /// Moves to `index`, clamping to the last step.
    pub fn go_to(&mut self, index: usize) {
        if !self.is_open {
            return;
        }
        self.current_index = index.min(TOUR_STEPS.len() - 1);
    }

    /// Advances to the next step or closes after the last step.
    pub fn go_next(&mut self) {
        if !self.is_open {
            return;
        }
        if self.is_last() {
            self.is_open = false;
        } else {
            self.current_index += 1;
        }
    }

    /// Steps back if not on the first step.
    pub const fn go_back(&mut self) {
        if self.is_open && self.current_index > 0 {
            self.current_index -= 1;
        }
    }

    /// Closes the tour immediately.
    pub const fn close(&mut self) {
        self.is_open = false;
    }
}
