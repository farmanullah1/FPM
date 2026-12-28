// SPDX-License-Identifier: GPL-3.0-or-later
//! Toolbox catalog data ported from `ToolboxService.GetTools`, `AiToolFilter` and `AiToolModels`
//! (card V10-R3-12).

/// Toolbox grid category (C# `AiToolCategory`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolCategory {
    /// C# `Capture` member.
    Capture,
    /// C# `Text` member.
    Text,
    /// C# `Convert` member.
    Convert,
    /// C# `System` member.
    System,
    /// C# `Web` member.
    Web,
}

impl ToolCategory {
    #[must_use]
    /// As Str helper ported from the C# oracle.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Capture => "Capture",
            Self::Text => "Text",
            Self::Convert => "Convert",
            Self::System => "System",
            Self::Web => "Web",
        }
    }
}

/// How a tool opens (C# `AiToolLaunchKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchKind {
    /// C# `Screenshot` member.
    Screenshot,
    /// C# `OpenFolder` member.
    OpenFolder,
    /// C# `Browser` member.
    Browser,
    /// C# `External` member.
    External,
    /// C# `LocalWindow` member.
    LocalWindow,
    /// C# `CircleToAct` member.
    CircleToAct,
    /// C# `ClipboardSettings` member.
    ClipboardSettings,
}

impl LaunchKind {
    #[must_use]
    /// As Str helper ported from the C# oracle.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Screenshot => "Screenshot",
            Self::OpenFolder => "OpenFolder",
            Self::Browser => "Browser",
            Self::External => "External",
            Self::LocalWindow => "LocalWindow",
            Self::CircleToAct => "CircleToAct",
            Self::ClipboardSettings => "ClipboardSettings",
        }
    }

    /// True when the C# view model opens the local AI tool window for this tool.
    #[must_use]
    pub const fn is_local_window(self) -> bool {
        matches!(self, Self::LocalWindow | Self::CircleToAct)
    }
}

/// One entry in the Toolbox grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolboxTool {
    /// C# `pub` member.
    pub id: &'static str,
    /// C# `pub` member.
    pub title: &'static str,
    /// C# `pub` member.
    pub description: &'static str,
    /// C# `pub` member.
    pub icon: &'static str,
    /// C# `pub` member.
    pub category: ToolCategory,
    /// C# `pub` member.
    pub launch_kind: LaunchKind,
    /// C# `pub` member.
    pub target: &'static str,
    /// C# `pub` member.
    pub requires_provider: bool,
}

#[allow(clippy::too_many_arguments)]
const fn tool(
    id: &'static str,
    title: &'static str,
    description: &'static str,
    icon: &'static str,
    category: ToolCategory,
    launch_kind: LaunchKind,
    target: &'static str,
    requires_provider: bool,
) -> ToolboxTool {
    ToolboxTool {
        id,
        title,
        description,
        icon,
        category,
        launch_kind,
        target,
        requires_provider,
    }
}

/// The 25 Toolbox entries from C# `ToolboxService.GetTools`, in oracle order.
pub const TOOLBOX_TOOLS: [ToolboxTool; 25] = [
    tool(
        "circle-to-act",
        "Capture & Act",
        "Capture a region, read its text and copy the result.",
        "CircleToAct",
        ToolCategory::Capture,
        LaunchKind::CircleToAct,
        "",
        false,
    ),
    tool(
        "screenshot",
        "Screenshot",
        "Capture every screen and save a PNG.",
        "Screenshot",
        ToolCategory::Capture,
        LaunchKind::Screenshot,
        "",
        false,
    ),
    tool(
        "screenshot-folder",
        "Screenshot folder",
        "Open the folder where FPM saves screenshots.",
        "Screenshot",
        ToolCategory::Capture,
        LaunchKind::OpenFolder,
        "",
        false,
    ),
    tool(
        "color-picker",
        "Color picker",
        "Pick a pixel and copy HEX, RGB or HSL.",
        "ImageSearch",
        ToolCategory::Capture,
        LaunchKind::LocalWindow,
        "",
        false,
    ),
    tool(
        "screen-recorder",
        "Screen recorder",
        "Record the screen with Windows Game Bar.",
        "Screenshot",
        ToolCategory::Capture,
        LaunchKind::External,
        "",
        false,
    ),
    tool(
        "translate",
        "Translate",
        "Translate text in your browser; no provider key is required.",
        "Translate",
        ToolCategory::Text,
        LaunchKind::Browser,
        "https://www.bing.com/translator",
        true,
    ),
    tool(
        "ocr",
        "OCR text & table",
        "Read text from a captured region with Windows OCR.",
        "Ocr",
        ToolCategory::Text,
        LaunchKind::LocalWindow,
        "",
        false,
    ),
    tool(
        "captions",
        "Captions",
        "Open Windows live captions settings.",
        "Captions",
        ToolCategory::Text,
        LaunchKind::External,
        "ms-settings:easeofaccess-closedcaptioning",
        false,
    ),
    tool(
        "notepad",
        "Notepad",
        "Open a blank text document.",
        "Notepad",
        ToolCategory::Text,
        LaunchKind::External,
        "notepad.exe",
        false,
    ),
    tool(
        "text-cleaner",
        "Text cleaner",
        "Remove line breaks and extra spaces, change case and copy.",
        "Notepad",
        ToolCategory::Text,
        LaunchKind::LocalWindow,
        "",
        false,
    ),
    tool(
        "clipboard-history",
        "Clipboard history",
        "Open Windows clipboard history settings; FPM never monitors it.",
        "Lock",
        ToolCategory::Text,
        LaunchKind::ClipboardSettings,
        "",
        false,
    ),
    tool(
        "file-hash",
        "File hash checker",
        "Verify SHA-256, SHA-1 and MD5 against a pasted value.",
        "Lock",
        ToolCategory::System,
        LaunchKind::LocalWindow,
        "",
        false,
    ),
    tool(
        "image-resize",
        "Image resize & convert",
        "Resize to a maximum side and save PNG, JPG or BMP.",
        "ImageSearch",
        ToolCategory::Convert,
        LaunchKind::LocalWindow,
        "",
        false,
    ),
    tool(
        "unit-converter",
        "Unit converter",
        "Convert length, mass, temperature, data size and speed offline.",
        "Calculator",
        ToolCategory::Convert,
        LaunchKind::LocalWindow,
        "",
        false,
    ),
    tool(
        "calculator",
        "Calculator",
        "Open the Windows calculator.",
        "Calculator",
        ToolCategory::System,
        LaunchKind::External,
        "calc.exe",
        false,
    ),
    tool(
        "taskmgr",
        "Task Manager",
        "Open Windows Task Manager.",
        "ProcessList",
        ToolCategory::System,
        LaunchKind::External,
        "taskmgr.exe",
        false,
    ),
    tool(
        "dns-flush",
        "DNS / network flush",
        "Clear the DNS cache and renew the resolver state.",
        "Network",
        ToolCategory::System,
        LaunchKind::External,
        "",
        false,
    ),
    tool(
        "focus-timer",
        "Focus timer",
        "Start a Pomodoro timer that respects quiet mode.",
        "ResourceMonitor",
        ToolCategory::System,
        LaunchKind::LocalWindow,
        "",
        false,
    ),
    tool(
        "battery-report",
        "Battery report",
        "Generate Windows' own battery report and open it.",
        "Battery",
        ToolCategory::System,
        LaunchKind::External,
        "",
        false,
    ),
    tool(
        "quick-links",
        "Quick web links",
        "Open your saved web destinations.",
        "QuickLinks",
        ToolCategory::Web,
        LaunchKind::Browser,
        "",
        false,
    ),
    tool(
        "translator",
        "Translator",
        "Open a full translator in your browser.",
        "Translate",
        ToolCategory::Web,
        LaunchKind::Browser,
        "https://translate.google.com/",
        true,
    ),
    tool(
        "currency",
        "Currency converter",
        "Open a currency converter in your browser.",
        "Currency",
        ToolCategory::Web,
        LaunchKind::Browser,
        "https://www.bing.com/search?q=currency+converter",
        true,
    ),
    tool(
        "weather",
        "Weather",
        "Open the weather forecast in your browser.",
        "Weather",
        ToolCategory::Web,
        LaunchKind::Browser,
        "https://www.bing.com/weather",
        true,
    ),
    tool(
        "image-search",
        "Image search",
        "Search images in your browser.",
        "ImageSearch",
        ToolCategory::Web,
        LaunchKind::Browser,
        "https://www.bing.com/images",
        true,
    ),
    tool(
        "calendar",
        "Calendar",
        "Open the Windows calendar app.",
        "Calendar",
        ToolCategory::Web,
        LaunchKind::External,
        "outlookcal:",
        false,
    ),
];
