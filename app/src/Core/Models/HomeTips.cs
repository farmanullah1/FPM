// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Models;

/// <summary>What a tip's link opens. Pages are FPM's own; nothing leaves the machine.</summary>
public enum HomeTipAction
{
    TipsWindow,
    CleanupCenter,
    Startup,
    HealthCheck,
    Storage,
    Files,
    Toolbar,
    Shortcuts
}

/// <summary>One local tip on Home (HM-01): a title, one or two sentences, and a link.</summary>
public sealed record HomeTip(string Title, string Body, string LinkText, HomeTipAction Action);

/// <summary>
/// HM-01: twelve local tips in FPM's own voice. Windows shortcuts are described, never copied from
/// another product's marketing, and no tip opens an external page — the link either opens the Tips
/// window or jumps to the FPM surface that demonstrates it.
/// </summary>
public static class HomeTips
{
    public static IReadOnlyList<HomeTip> All { get; } = new[]
    {
        new HomeTip(
            "Switch between open windows",
            "Win + Tab shows every open window and virtual desktop; Win + Ctrl + Left/Right moves between desktops.",
            "More tips ›",
            HomeTipAction.TipsWindow),
        new HomeTip(
            "Scan once, clean once",
            "One-Click Cleanup reviews every supported category before anything is removed, and the report keeps the bytes it measured.",
            "Open Deep cleanup ›",
            HomeTipAction.CleanupCenter),
        new HomeTip(
            "Trim what starts with Windows",
            "Every startup entry stays reversible: turning one off is logged, and Undo puts it back.",
            "Open Startup ›",
            HomeTipAction.Startup),
        new HomeTip(
            "Check before you trust a number",
            "Health check runs seven read-only stages and says Unavailable with a reason when Windows will not answer.",
            "Run Health check ›",
            HomeTipAction.HealthCheck),
        new HomeTip(
            "Keep an eye on the drive",
            "Storage shows the used and free split per drive, and Disk analysis explains what filled it.",
            "Open Storage ›",
            HomeTipAction.Storage),
        new HomeTip(
            "Find the big files first",
            "Files sorts large files by size, finds duplicates by full SHA-256, and never deletes the last copy of anything.",
            "Open Files ›",
            HomeTipAction.Files),
        new HomeTip(
            "Watch memory from the desktop",
            "The desktop toolbar shows a live memory ring and upload/download rates without leaving your work.",
            "Set up the toolbar ›",
            HomeTipAction.Toolbar),
        new HomeTip(
            "Learn the shortcuts",
            "Ctrl+K opens the command palette, Ctrl+/ lists every shortcut, and F1 explains the page you are on.",
            "Open the shortcut map ›",
            HomeTipAction.Shortcuts),
        new HomeTip(
            "Debloat stays off until you say so",
            "Windows and Android debloat are hidden by default; enable them in Settings → Features when you want them.",
            "Read more tips ›",
            HomeTipAction.TipsWindow),
        new HomeTip(
            "Nothing leaves this PC",
            "FPM has no telemetry and no account. Settings, logs and cleanup evidence stay under %LOCALAPPDATA%\\FPM.",
            "More tips ›",
            HomeTipAction.TipsWindow),
        new HomeTip(
            "Quarantine before delete",
            "When quarantine is on, removed files go to a restorable store first, so a wrong pick is not permanent.",
            "Open Deep cleanup ›",
            HomeTipAction.CleanupCenter),
        new HomeTip(
            "Portable when you need it",
            "A portable.flag beside FPM.exe (or --portable) keeps every write under .\\Data and leaves the registry alone.",
            "More tips ›",
            HomeTipAction.TipsWindow)
    };
}
