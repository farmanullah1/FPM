// SPDX-License-Identifier: GPL-3.0-or-later
//! Contextual help topics, ported from C# `PCManager.Core.Help.HelpCatalog` (V8-19 §15).
//! Every page key in `PageKeys` has a topic; `memory` resolves to the Process topic.

use serde::Serialize;

/// Topic used when a page has no dedicated help sheet.
pub const HELP_FALLBACK_KEY: &str = "fallback";

/// Short contextual help for one page: no remote content and no fake claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct HelpTopic {
    /// Page key this topic belongs to (`fallback` for the generic topic).
    pub key: &'static str,
    /// Topic title.
    pub title: &'static str,
    /// One-sentence summary shown under the title.
    pub summary: &'static str,
    /// Three short points.
    pub points: [&'static str; 3],
}

const fn topic(
    key: &'static str,
    title: &'static str,
    summary: &'static str,
    points: [&'static str; 3],
) -> HelpTopic {
    HelpTopic {
        key,
        title,
        summary,
        points,
    }
}

const TOPICS: &[HelpTopic] = &[
    topic(
        "home",
        "Home",
        "The everyday starting point: Boost, a read-only health check and the main cleanup routes.",
        [
            "Boost frees memory and can release safe temp files; it never runs on a timer unless Smart Boost is on.",
            "Health check measures seven areas and explains each deduction. It only reads.",
            "Every cleanup route opens a review first; nothing is removed from Home.",
        ],
    ),
    topic(
        "process",
        "Process",
        "Apps, background processes and memory in one list, with live measurements.",
        [
            "End asks the app to close first. The forced End task is offered only after it is still running.",
            "Windows and FPM processes are protected and cannot be ended here.",
            "CPU is sampled over time; a first reading may show as unavailable rather than zero.",
        ],
    ),
    topic(
        "protection",
        "Protection",
        "Defender, Windows Update and the typed Troubleshoot repairs, with real status readings.",
        [
            "Status banners name the item Windows reports, not a guessed state.",
            "Troubleshoot shows the exact command before it runs and confirms elevated actions.",
            "A declined UAC prompt is reported as skipped, not as success.",
        ],
    ),
    topic(
        "troubleshoot",
        "Troubleshoot",
        "Category cards for the documented typed repairs. Nothing runs from the page without a confirmation.",
        [
            "SFC, DISM, service restarts and the online disk scan use the closed helper protocol.",
            "Long repairs report progress and stay cancellable where the tool allows it.",
            "Results are recorded in FPM's app log, and each fix explains what it changes.",
        ],
    ),
    topic(
        "storage",
        "Storage",
        "Drive readings and the cleanup, Downloads, large-file, duplicate and disk-analysis routes.",
        [
            "Disk analysis is read-only and lazy-loads each tab.",
            "Cleanup scans are read-only until the review and single Confirm.",
            "An unreadable category or drive says Unavailable with its reason instead of showing zero.",
        ],
    ),
    topic(
        "apps",
        "Apps",
        "The hub for Process management, Deep uninstall, Startup apps and App updates.",
        [
            "Deep uninstall reads the real uninstall registry and asks before removing anything.",
            "Startup entries keep an undo route for the last successful change.",
            "App updates runs one typed winget command per ticked package after confirmation.",
        ],
    ),
    topic(
        "deep-uninstall",
        "Deep uninstall",
        "Installed apps with search, real size/date sorting and a details sheet.",
        [
            "Leftovers are reviewed after the uninstall; nothing is deleted automatically.",
            "The publisher and signer come from the executable's real signature.",
            "Last-used stays Unavailable until the local usage tracker is enabled and measured.",
        ],
    ),
    topic(
        "startup",
        "Startup",
        "Real startup entries, filters, boot duration and the New baseline.",
        [
            "Toggles revert on failure and keep an Undo toast for the last change.",
            "New entries are measured against the baseline you established.",
            "Per-app impact is not measured by Windows and stays marked unavailable.",
        ],
    ),
    topic(
        "files",
        "Files",
        "Downloads, large files and duplicate groups with one shared selection bar.",
        [
            "Large-file scans use the selected drive and the real size threshold.",
            "Duplicate groups use full SHA-256 and keep the oldest copy.",
            "The only removal route is the Recycle Bin review; a group's last copy is refused.",
        ],
    ),
    topic(
        "downloads",
        "Downloads",
        "The download engine's own queue, with the reason whenever it cannot be read.",
        [
            "FPM starts the engine itself; a missing engine names the file to reinstall, never an empty list.",
            "Speed, size and state come from the engine every time the page is read.",
            "A size the server never sent is shown as unavailable, not as 0 %.",
        ],
    ),
    topic(
        "app-updates",
        "App updates",
        "A read-only winget upgrade list, then one typed update per package you tick.",
        [
            "A missing or unreadable winget shows Unavailable, not an empty list.",
            "Packages update only after the confirmation sheet.",
            "No silent or background update runs.",
        ],
    ),
    topic(
        "restore",
        "Restore",
        "Default-setting drift, the combined undo timeline and restore-point state.",
        [
            "Keep current accepts a changed default as the new baseline.",
            "Undo rows use the existing journals and snapshots; owner-specific items say so.",
            "Creating a restore point requires an explicit confirmation and elevation.",
        ],
    ),
    topic(
        "agents",
        "Agents",
        "The preview surface for AI agents, local caches and the optional Windows Sandbox.",
        [
            "Discovery is read-only and never reads agent configs, tokens or chats.",
            "Clean temporary files opens the filtered Deep cleanup review; nothing is deleted here.",
            "Windows Home cannot run Sandbox, and the page says so instead of pretending.",
        ],
    ),
    topic(
        "toolbox",
        "AI Toolbox",
        "Local utilities, the AI tool grid and the desktop-toolbar controls.",
        [
            "Hashing, image conversion, OCR, color picking and unit tables run locally.",
            "Browser fallbacks are labelled; they are not presented as local tools.",
            "Right-click a tool to pin or hide it; the toolbar editor keeps one ring and three lines.",
        ],
    ),
    topic(
        "capture",
        "Capture & Act",
        "Region capture, text cleaning, unit conversion, color picking, hashing, resizing and a focus timer, all locally.",
        [
            "Region capture copies a dragged area of the screen to the captures folder; OCR is not bound yet and says so.",
            "The text cleaner, unit table, hashes and image resize run on this PC with Windows tools.",
            "The focus timer lives on this page and stops when the app closes.",
        ],
    ),
    topic(
        "debloat",
        "Windows extras",
        "Windows changes and Android packages behind the feature gate.",
        [
            "Both modules are off until enabled in Settings → Features.",
            "Every change is planned and reviewed with its typed action and undo data.",
            "Unsupported or protected items stay disabled with the reason shown.",
        ],
    ),
    topic(
        "audio-guard",
        "Audio Guard",
        "An off-by-default earphone guard with honest battery, rules, history and undo.",
        [
            "Audio Guard is off and hidden until enabled in Settings → Features.",
            "The battery card shows measured parts or Unavailable with the reason.",
            "Only rules you enable can mute or cap; Undo restores what FPM muted.",
        ],
    ),
    topic(
        "feedback",
        "Feedback",
        "A local form, a redacted diagnostic preview and a pre-filled GitHub issue you submit yourself.",
        [
            "The bundle is written under FPM's data folder; the screenshot is copied, never uploaded.",
            "The diagnostic preview excludes your name, local paths, settings values, tokens and documents.",
            "Open GitHub issue opens a browser page; FPM never posts the issue for you.",
        ],
    ),
    topic(
        "settings",
        "Settings",
        "Searchable preference groups, reset actions, Help and the real About page.",
        [
            "Search matches a setting's title and keywords and opens its group.",
            "Reset this section restores only that group's persisted defaults.",
            "Help can replay this tour; About reads the real version, commit and build date.",
        ],
    ),
];

const FALLBACK: HelpTopic = topic(
    HELP_FALLBACK_KEY,
    "FPM help",
    "This page has no dedicated help sheet yet. The shortcuts and the tour are still available.",
    [
        "Ctrl+K opens the command palette; Ctrl+, opens Settings; F5 refreshes the page.",
        "Settings → Help can replay the guided tour and open the logs.",
        "FPM never uploads logs or settings unless you start a network action.",
    ],
);

/// Help topic for `page_key` with the C# fallback. `memory` keeps the Process topic.
#[must_use]
pub fn help_topic(page_key: &str) -> HelpTopic {
    let key = if page_key == "memory" {
        "process"
    } else {
        page_key
    };
    TOPICS
        .iter()
        .find(|entry| entry.key == key)
        .copied()
        .unwrap_or(FALLBACK)
}

/// Every page key that has a dedicated topic, in catalog order.
#[must_use]
pub fn known_help_keys() -> Vec<&'static str> {
    TOPICS.iter().map(|entry| entry.key).collect()
}
