// SPDX-License-Identifier: GPL-3.0-or-later
//! Toolbox layout rules ported from `ToolbarLayoutRules`, `ToolboxLayoutService` and
//! `ToolboxViewModel.UpdateColumns` (card V10-R3-12).

/// Maximum extra metric lines beside the RAM ring (C# `MaximumLines`).
pub const MAXIMUM_LINES: usize = 3;

/// Entry kind (C# `ToolboxLayoutKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutKind {
    /// C# `Metric` member.
    Metric,
    /// C# `Action` member.
    Action,
    /// C# `Tool` member.
    Tool,
}

impl LayoutKind {
    #[must_use]
    /// As Str helper ported from the C# oracle.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Metric => "Metric",
            Self::Action => "Action",
            Self::Tool => "Tool",
        }
    }

    #[must_use]
    /// Parse helper ported from the C# oracle.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "Metric" | "metric" => Some(Self::Metric),
            "Action" | "action" => Some(Self::Action),
            "Tool" | "tool" => Some(Self::Tool),
            _ => None,
        }
    }
}

/// One toolbar layout row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutEntry {
    /// C# `pub` member.
    pub id: &'static str,
    /// C# `pub` member.
    pub title: &'static str,
    /// C# `pub` member.
    pub icon: &'static str,
    /// C# `pub` member.
    pub enabled: bool,
    /// C# `pub` member.
    pub kind: LayoutKind,
    /// C# `pub` member.
    pub status: &'static str,
}

const fn entry(
    id: &'static str,
    title: &'static str,
    icon: &'static str,
    kind: LayoutKind,
    status: &'static str,
) -> LayoutEntry {
    LayoutEntry {
        id,
        title,
        icon,
        enabled: true,
        kind,
        status,
    }
}

/// The nine default entries from C# `ToolboxLayoutService.DefaultLayout`.
pub const DEFAULT_LAYOUT: [LayoutEntry; 9] = [
    entry(
        "metric_ram",
        "RAM",
        "Memory",
        LayoutKind::Metric,
        "Live memory percentage",
    ),
    entry(
        "metric_battery",
        "Battery",
        "Battery",
        LayoutKind::Metric,
        "Battery status or no-battery reason",
    ),
    entry(
        "metric_temperature",
        "Temperature",
        "Temperature",
        LayoutKind::Metric,
        "System thermal zone or unavailable reason",
    ),
    entry(
        "action_boost",
        "Boost",
        "Boost",
        LayoutKind::Action,
        "Manual memory/temp action",
    ),
    entry(
        "tool_screenshot",
        "Screenshot",
        "Screenshot",
        LayoutKind::Tool,
        "Capture every screen",
    ),
    entry(
        "tool_notepad",
        "Notepad",
        "Notepad",
        LayoutKind::Tool,
        "Open Notepad",
    ),
    entry(
        "tool_calculator",
        "Calculator",
        "Calculator",
        LayoutKind::Tool,
        "Open Calculator",
    ),
    entry(
        "tool_taskmgr",
        "Task Manager",
        "ProcessList",
        LayoutKind::Tool,
        "Open Task Manager",
    ),
    entry(
        "tool_quick_links",
        "Quick links",
        "QuickLinks",
        LayoutKind::Tool,
        "Open configured web links",
    ),
];

/// Default layout as an owned list.
#[must_use]
pub fn default_layout() -> Vec<LayoutEntry> {
    DEFAULT_LAYOUT.to_vec()
}

/// Counts enabled extra metric lines (the RAM ring is not counted).
#[must_use]
pub fn enabled_line_count(layout: &[LayoutEntry]) -> usize {
    layout
        .iter()
        .filter(|entry| {
            entry.enabled
                && entry.kind == LayoutKind::Metric
                && !entry.id.eq_ignore_ascii_case("metric_ram")
        })
        .count()
}

/// True when the metric can be enabled without exceeding three extra lines.
#[must_use]
pub fn can_enable_metric(layout: &[LayoutEntry], entry: &LayoutEntry) -> bool {
    if entry.id.eq_ignore_ascii_case("metric_ram") {
        return true;
    }
    if entry.kind != LayoutKind::Metric {
        return true;
    }
    enabled_line_count(layout) < MAXIMUM_LINES
        || layout
            .iter()
            .any(|item| item.enabled && item.id.eq_ignore_ascii_case(entry.id))
}

/// Toolbar preview line: `RAM ring · lines · tools`.
#[must_use]
pub fn build_preview(layout: &[LayoutEntry]) -> String {
    let enabled: Vec<&LayoutEntry> = layout.iter().filter(|entry| entry.enabled).collect();
    let lines: Vec<&str> = enabled
        .iter()
        .filter(|entry| {
            entry.kind == LayoutKind::Metric && !entry.id.eq_ignore_ascii_case("metric_ram")
        })
        .take(MAXIMUM_LINES)
        .map(|entry| entry.title)
        .collect();
    let tool_count = enabled
        .iter()
        .filter(|entry| entry.kind != LayoutKind::Metric)
        .take(6)
        .count();
    let line_text = if lines.is_empty() {
        "No extra metric lines".to_owned()
    } else {
        lines.join(" · ")
    };
    let tool_text = if tool_count == 0 {
        "No tools".to_owned()
    } else {
        format!("{tool_count} tool(s)")
    };
    format!("RAM ring · {line_text} · {tool_text}")
}

/// Grid column count for the given content width (C# `UpdateColumns`).
#[must_use]
pub fn column_count(content_width: f64) -> u8 {
    if content_width < 520.0 {
        2
    } else if content_width < 760.0 {
        3
    } else if content_width < 980.0 {
        4
    } else if content_width < 1200.0 {
        5
    } else {
        6
    }
}

/// Applies the C# `ImportAsync` rules: only known ids, first occurrence wins, default titles and
/// kinds survive, and the result must cover every default entry in file order.
#[must_use]
pub fn filter_import(entries: &[(String, bool)]) -> Option<Vec<LayoutEntry>> {
    let mut result: Vec<LayoutEntry> = Vec::new();
    for (id, enabled) in entries {
        let Some(default_entry) = DEFAULT_LAYOUT
            .iter()
            .find(|item| item.id.eq_ignore_ascii_case(id))
        else {
            continue;
        };
        if result
            .iter()
            .any(|item| item.id.eq_ignore_ascii_case(default_entry.id))
        {
            continue;
        }
        let mut copy = default_entry.clone();
        copy.enabled = *enabled;
        result.push(copy);
    }
    if result.len() == DEFAULT_LAYOUT.len() {
        Some(result)
    } else {
        None
    }
}

/// Moves an entry by offset, returning false when the move is out of range.
pub fn move_entry(layout: &mut Vec<LayoutEntry>, id: &str, offset: isize) -> bool {
    let Some(index) = layout
        .iter()
        .position(|entry| entry.id.eq_ignore_ascii_case(id))
    else {
        return false;
    };
    let Ok(index_i) = isize::try_from(index) else {
        return false;
    };
    let target = index_i + offset;
    let Ok(target_usize) = usize::try_from(target) else {
        return false;
    };
    if target_usize >= layout.len() {
        return false;
    }
    let entry = layout.remove(index);
    layout.insert(target_usize, entry);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_and_lines_follow_csharp_rules() {
        let layout = default_layout();
        assert_eq!(enabled_line_count(&layout), 2);
        assert_eq!(
            build_preview(&layout),
            "RAM ring · Battery · Temperature · 6 tool(s)"
        );
        assert_eq!(column_count(519.0), 2);
        assert_eq!(column_count(1200.0), 6);
    }

    #[test]
    fn third_metric_line_is_refused_and_import_needs_all_entries() {
        let mut layout = default_layout();
        layout[0].enabled = false;
        let extra = LayoutEntry {
            id: "metric_cpu",
            title: "CPU",
            icon: "ProcessList",
            enabled: true,
            kind: LayoutKind::Metric,
            status: "",
        };
        let mut three = layout.clone();
        three.push(extra.clone());
        assert!(can_enable_metric(&three, &extra));
        let mut four = three.clone();
        let fourth = LayoutEntry {
            id: "metric_gpu",
            ..extra
        };
        assert!(!can_enable_metric(&four, &fourth));
        four.truncate(4);
        assert!(can_enable_metric(&four, &fourth));
        assert!(filter_import(&[]).is_none());
    }
}
