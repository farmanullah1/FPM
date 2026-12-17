# FPM v9 — Organizer

> Agent file `FPM_V9_05_ORGANIZER.md` (git-ignored). Slice of `FPM_Master_Plan_v9.md`, which holds the full text. Start at `FPM_V9_00_START_HERE.md`. Laws, decisions and card order live there. Section numbers (§) refer to the full plan.

## 23. Organization features

Organizing is **moving, renaming and grouping**, never deleting. Everything is preview → approve → journal → undo.

### 23.1 File organization (new "Organizer" tool, Toolbox → Files, Off until used)
| # | Feature | Design |
|---|---|---|
| OR1 | **Downloads organizer** | Rule-based sort by type/date/source into sub-folders (`Documents`, `Images`, `Archives`, `Installers`, `Video`, `Audio`); preview table (file → destination) with per-row skip; runs on demand. |
| OR2 | **Auto-organize watcher** (opt-in) | Watches one or more folders; moves only files **older than N minutes and not locked**, never partial downloads (`.crdownload`, `.part`, `.tmp`); daily cap; pause switch; every move journaled. |
| OR3 | **Rules editor** | Condition (extension, name pattern, size, age, source-URL zone mark if present) → destination template (`{type}\{yyyy}\{MM}`); test-run shows matches; rules cannot target system or program folders. |
| OR4 | **Bulk rename** | Patterns (`{date}`, `{n:000}`, case, replace), live preview, collision handling, undo. |
| OR5 | **Duplicate-aware move** | If an identical file exists at the destination, offer "keep one" instead of creating `file (1)`. |
| OR6 | **Folder tidy-up** | Detect empty folders, single-file folders, deeply nested leftovers; suggest flattening; review-only. |
| OR7 | **Desktop tidy** | Group desktop files into a dated folder; shortcuts and `.lnk` kept in place by default. |
| OR8 | **Project-folder guard** | Folders containing `.git`, `*.sln`, `package.json`, `pyproject.toml` etc. are **never** reorganized or flagged as clutter. |
| OR9 | **Organizer history and undo** | One journal (`%LOCALAPPDATA%\FPM\organizer\journal.json`) with batch undo; same ownership rule as Audio Guard (L19): undo only if the file is still where FPM put it. |
| OR10 | **Dry-run by default** | First run of any rule is always a preview. |

Out of scope on purpose: renaming or moving anything under Windows, Program Files, `AppData`, OneDrive-placeholder (online-only) files, system-attribute files.

### 23.2 App-side organization
- **Favorites and groups** across features, Toolbox tools, cleaner profiles and palette entries; drag to reorder; groups collapse.
- **Home layout editor:** show/hide/reorder Home cards (the reference-like layout stays the default; reset button).
- **Profiles ("Modes"):** Work · Gaming · Battery saver · Presentation — each is a bundle of settings (toolbar items, notifications, Audio Guard rules, startup suggestions). Switch manually or by rule (e.g., on battery saver). Reversible and visible in the Undo center.
- **Tags/notes on startup items and processes** ("needed for VPN"), shown as chips; used by the rule engine to suppress repeat advice.
- **Settings search** and **settings grouping** by task ("Privacy", "Performance", "Appearance"); every setting reachable from the palette.
- **Backup/restore of FPM's own config** (JSON, schema-checked, no personal paths unless chosen).
- **Activity timeline:** one chronological page of everything FPM did (clean, organize, mute, boost, debloat) with filters and undo.
