// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests for `fpm-nav` (card V10-R1-07): page-key parity with C#, palette filtering and ranking,
//! navigation history, help coverage and keyboard routes.

use fpm_nav::{
    HELP_FALLBACK_KEY, KeyRoute, NavigationHistory, PAGES, PageKeys, PaletteAction, SHORTCUTS,
    default_palette, filter_palette, help_topic, known_help_keys, move_selection, normalize_key,
    primary_key_for_digit, route_key,
};

const CSHARP_PAGE_KEYS: [&str; 19] = [
    "home",
    "protection",
    "storage",
    "apps",
    "toolbox",
    "settings",
    "memory",
    "process",
    "startup",
    "files",
    "downloads",
    "debloat",
    "deep-uninstall",
    "app-updates",
    "troubleshoot",
    "restore",
    "agents",
    "feedback",
    "audio-guard",
];

#[test]
fn page_keys_are_identical_to_csharp_pagekeys() {
    let rust_keys = [
        PageKeys::HOME,
        PageKeys::PROTECTION,
        PageKeys::STORAGE,
        PageKeys::APPS,
        PageKeys::TOOLBOX,
        PageKeys::SETTINGS,
        PageKeys::MEMORY,
        PageKeys::PROCESS,
        PageKeys::STARTUP,
        PageKeys::FILES,
        PageKeys::DOWNLOADS,
        PageKeys::DEBLOAT,
        PageKeys::DEEP_UNINSTALL,
        PageKeys::APP_UPDATES,
        PageKeys::TROUBLESHOOT,
        PageKeys::RESTORE,
        PageKeys::AGENTS,
        PageKeys::FEEDBACK,
        PageKeys::AUDIO_GUARD,
    ];
    assert_eq!(rust_keys, CSHARP_PAGE_KEYS);
}

#[test]
fn rail_items_match_keys_and_old_memory_route_lands_on_process() {
    let keys: Vec<&str> = PAGES.iter().map(|page| page.key).collect();
    assert_eq!(keys.len(), 19);
    for key in &keys {
        assert!(
            CSHARP_PAGE_KEYS.contains(key) || *key == PageKeys::CAPTURE,
            "unknown rail key {key}"
        );
    }
    assert!(
        !keys.contains(&PageKeys::MEMORY),
        "Memory is a route, not a page"
    );
    let debloat = PAGES.iter().find(|p| p.key == PageKeys::DEBLOAT).unwrap();
    let audio = PAGES
        .iter()
        .find(|p| p.key == PageKeys::AUDIO_GUARD)
        .unwrap();
    assert!(!debloat.default_visible && !audio.default_visible);
    let pinned: Vec<&str> = PAGES.iter().filter(|p| p.pinned).map(|p| p.key).collect();
    assert_eq!(pinned, ["settings", "feedback"]);
    assert_eq!(normalize_key("memory"), "process");
    assert_eq!(normalize_key("storage"), "storage");
}

fn titles(entries: &[fpm_nav::PaletteEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.title).collect()
}

#[test]
fn empty_query_preserves_full_catalog_order() {
    let entries = default_palette(false, false);
    assert_eq!(filter_palette(&entries, "  "), entries);
}

#[test]
fn search_is_case_insensitive_across_title_and_category() {
    let entries = vec![
        entry("Open Memory", "Navigation"),
        entry("Export settings", "Action"),
        entry("Open Settings", "Navigation"),
    ];
    assert_eq!(titles(&filter_palette(&entries, "memory")), ["Open Memory"]);
    assert_eq!(
        titles(&filter_palette(&entries, "action")),
        ["Export settings"]
    );
}

#[test]
fn title_prefix_ranks_before_substring_and_category_match() {
    let entries = vec![
        entry("Open cleanup reports folder", "Action"),
        entry("Open Memory", "Navigation"),
        entry("Run memory relief", "Action"),
    ];
    let result = filter_palette(&entries, "open");
    assert_eq!(result[0].title, "Open cleanup reports folder");
    assert_eq!(result[1].title, "Open Memory");
    assert!(
        result
            .iter()
            .all(|entry| entry.title != "Run memory relief")
    );
}

#[test]
fn unknown_query_returns_no_rows_without_fabricating_commands() {
    let entries = vec![
        entry("Open Memory", "Navigation"),
        entry("Export settings", "Action"),
    ];
    assert_eq!(
        titles(&filter_palette(&entries, "not-a-command")),
        Vec::<&str>::new()
    );
}

#[test]
fn hidden_features_stay_out_of_the_palette_until_enabled() {
    let default_entries = default_palette(false, false);
    assert!(!titles(&default_entries).contains(&"Navigate to Windows extras"));
    assert!(!titles(&default_entries).contains(&"Navigate to Audio Guard"));
    let enabled = default_palette(true, true);
    assert!(titles(&enabled).contains(&"Navigate to Windows extras"));
    assert!(titles(&enabled).contains(&"Navigate to Audio Guard"));
    assert_eq!(
        default_entries
            .iter()
            .find(|entry| entry.title == "Navigate to Storage")
            .map(|entry| entry.action),
        Some(PaletteAction::Navigate("storage"))
    );
    assert!(default_entries.iter().any(|entry| {
        entry.title == "Keyboard shortcuts" && entry.action == PaletteAction::Shortcuts
    }));
}

#[test]
fn selection_moves_and_clamps_like_csharp() {
    assert_eq!(move_selection(None, 1, 0), None);
    assert_eq!(move_selection(None, 1, 3), Some(0));
    assert_eq!(move_selection(None, -1, 3), Some(2));
    assert_eq!(move_selection(Some(0), -1, 3), Some(0));
    assert_eq!(move_selection(Some(2), 1, 3), Some(2));
    assert_eq!(move_selection(Some(1), 1, 3), Some(2));
}

#[test]
fn back_and_forward_return_the_visited_sequence() {
    let mut history = NavigationHistory::new();
    history.push("home");
    history.push("storage");
    assert_eq!(history.try_back("debloat"), Some("storage"));
    assert_eq!(history.try_back("storage"), Some("home"));
    assert_eq!(history.try_forward("home"), Some("storage"));
    assert_eq!(history.try_forward("storage"), Some("debloat"));
    assert_eq!(history.try_forward("debloat"), None);
}

#[test]
fn new_navigation_clears_the_forward_branch() {
    let mut history = NavigationHistory::new();
    history.push("home");
    history.push("storage");
    assert_eq!(history.try_back("storage"), Some("storage"));
    assert!(history.can_go_forward());
    history.push("home");
    assert!(!history.can_go_forward());
}

#[test]
fn help_covers_every_page_key_and_falls_back_honestly() {
    let keys = known_help_keys();
    assert_eq!(keys.len(), 19);
    for key in &CSHARP_PAGE_KEYS {
        if *key == PageKeys::MEMORY {
            assert_eq!(help_topic("memory").key, "process");
            continue;
        }
        let topic = help_topic(key);
        assert_eq!(topic.key, *key, "missing help for {key}");
        assert!(!topic.title.is_empty() && !topic.summary.is_empty());
        assert!(topic.points.iter().all(|point| !point.is_empty()));
    }
    let fallback = help_topic("not-a-page");
    assert_eq!(fallback.key, HELP_FALLBACK_KEY);
    assert_eq!(fallback.title, "FPM help");
}

#[test]
fn shortcut_catalog_matches_csharp_order() {
    let keys: Vec<&str> = SHORTCUTS.iter().map(|item| item.keys).collect();
    assert_eq!(
        keys,
        [
            "Ctrl + K",
            "Ctrl + /",
            "Ctrl + 1..7",
            "Ctrl + ,",
            "Alt + Left / Right",
            "F1",
            "F5",
            "Esc"
        ]
    );
    assert!(SHORTCUTS.iter().all(|item| !item.description.is_empty()));
}

#[test]
fn keyboard_routes_match_csharp_window_handler() {
    assert_eq!(route_key(true, false, "k"), Some(KeyRoute::TogglePalette));
    assert_eq!(route_key(true, false, "K"), Some(KeyRoute::TogglePalette));
    assert_eq!(route_key(true, false, "/"), Some(KeyRoute::ShowShortcuts));
    assert_eq!(route_key(true, false, ","), Some(KeyRoute::Settings));
    assert_eq!(
        route_key(true, false, "1"),
        Some(KeyRoute::SelectPage(PageKeys::HOME))
    );
    assert_eq!(
        route_key(true, false, "2"),
        Some(KeyRoute::SelectPage(PageKeys::MEMORY))
    );
    assert_eq!(primary_key_for_digit('7'), Some(PageKeys::DEBLOAT));
    assert_eq!(primary_key_for_digit('8'), None);
    assert_eq!(route_key(true, false, "8"), None);
    assert_eq!(route_key(false, true, "ArrowLeft"), Some(KeyRoute::Back));
    assert_eq!(
        route_key(false, true, "ArrowRight"),
        Some(KeyRoute::Forward)
    );
    assert_eq!(route_key(false, false, "F1"), Some(KeyRoute::Help));
    assert_eq!(route_key(false, false, "F5"), Some(KeyRoute::Refresh));
    assert_eq!(route_key(false, false, "Escape"), Some(KeyRoute::Escape));
    assert_eq!(route_key(false, false, "a"), None);
    assert_eq!(route_key(true, false, "F5"), Some(KeyRoute::Refresh));
}

fn entry(title: &'static str, category: &'static str) -> fpm_nav::PaletteEntry {
    fpm_nav::PaletteEntry {
        title,
        category,
        shortcut: "",
        action: PaletteAction::Shortcuts,
    }
}
