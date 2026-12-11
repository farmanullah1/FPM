# FPM surface specifications (V8)

FPM's own spec for the v8.2 surfaces. It is written from the observed anatomy recorded in
`FPM_Master_Plan_v8.2.md` §6.2 and the presentation matrix in §6.3, in FPM's own words: no Microsoft
text, images, icons or measurements are copied into the product. Where the reference anatomy was
never observed, the row says **REA to confirm** and no code should be built against a guess.

Status: seeded 2026-11-30 by card V8-01. Every row is a target; none of the restructured surfaces
exist yet. Measurements are DIP.

## 1. Presentation matrix (authoritative, §6.3)

| Feature | Surface | Basis |
|---|---|---|
| Health check | landscape window 940×560, own icon rail | observed |
| Deep cleanup | portrait window 560×760 | **REA to confirm** |
| Disk analysis | portrait window | **REA to confirm** |
| Process management | in-app page with back arrow, Pop-out | observed |
| Startup | in-app page under Apps, Pop-out, plus a link to Windows startup settings | FPM-original |
| Files (Downloaded / Large / Duplicate) | in-app page with tabs, Pop-out | **REA to confirm** |
| Deep uninstall, App updates | in-app pages, Pop-out | **REA to confirm** |
| Troubleshoot | in-app page under Protection | FPM-original |
| Restore, Agents, AI Tools, Settings, Feedback | main-window pages | observed |
| App details, restore point, confirm sheets | sheets | FPM |
| Toolbar flyout / editor | popup / small window | observed + FPM |
| Guided tour | overlay | FPM |

Rule: a REA result changes the row and the card before any code.

## 2. Main window

- Portrait, default **460×680**, min 360×520, remembered per monitor/DPI, Maximize kept (FPM spec).
- Title bar: emblem, product name (plus a visible `DEV` label only in `--dev`), back and forward
  arrows on sub-pages, `Ctrl+K` chip, then minimize / maximize / close on the right.
- Rail: 64 DIP, icon over label, 11 px labels, two-line wrap with a tooltip; top items Home,
  Protection, Storage, Apps, AI Tools, Restore, Agents (Debloat only when enabled); bottom Settings,
  Feedback. Selected item: accent label, accent icon and a left-edge pill.
- Content sits on one tinted panel with a rounded top-left corner; cards use 8 DIP radius, 8 DIP
  gaps, 16 DIP padding, 1 px border token.
- Compact (< 440): bottom bar with Home, Protection, Storage, Apps, More.

## 3. Home

1. **Tips** — bulb badge, bold title, two lines of copy, "Discover more tips ›"; paging dots; dismiss
   persists.
2. **PC boost** — rocket and title on the left; "Set Smart boost" and a speedometer otherwise; one
   result line; two metric columns (memory %, temporary files) each with a thin vertical bar, a bold
   value and a caption; full-width primary **Boost**. Rocket animation plays inside the button.
3. **2×2 grid** — Health check ("Last check …"), Process ("N running"), Deep cleanup ("Local Disk
   (C:) x / y"), Startup ("Manage startup items in system settings"), each with a top-right glyph.
4. **Further FPM cards** — One-Click Cleanup, Capture & Act (only when OCR is verified), optional
   live status strip in expanded widths, coexistence card while Microsoft PC Manager is present.

## 4. Health check window

- Landscape 940×560, minimizable/maximizable, own icon-only rail with a menu button at the bottom.
- **Running:** header with laptop glyph, "Health check in progress…", current stage, outlined
  **Cancel**; thin progress line; centre isometric illustration with stage chips (pending = subtle,
  active = surface with "Scanning…", done = "Normal"); checklist rows (stage, one-line description,
  tick or dot). Cancel ends in **Incomplete**, never a fake result.
- **Result:** laptop glyph with a warning badge, one-sentence verdict, primary **Optimize now**;
  summary heading; two-column cards with checkbox, round icon, coloured number + title, subtitle,
  chevron; healthy items use the success-tinted surface without a checkbox; report block with date,
  OS state and result chips.
- **Optimize now** opens the Deep cleanup review with items pre-ticked. It never deletes before the
  single Confirm (L15).

## 5. Toolbar

- Floating pill ≈ 178×66: grip bar on the top edge, ring with a percentage, two stacked lines
  (upload/download rate), divider, "…". Always above other FPM windows.
- Docked: the same contents as a vertical strip against a screen edge, grip bar facing the interior.
- "…" flyout: metrics and tools toggles, Edit toolbar, Dock left/top/right/bottom, Undock, opacity,
  reset position, hide. Unavailable metrics show their reason.

## 6. Protection

- Title "System protection". Rows are icon, title, subtitle, trailing control: virus & threat
  (primary **Scan** + last result), Windows update (timestamp + availability), default browser
  (external-link glyph), taskbar repair, restore default apps, pop-up management (blocked count in
  accent), network check, and **Troubleshoot ›**.
- A scan row expands to an inline hairline progress with elapsed time and Cancel; the last five
  results are kept.
- Banner above the rows: "Your PC is protected" or "1 item needs attention" naming the item, with a
  Fix button that opens that row.

## 7. Storage

- Title "Storage management"; drive card with a drive dropdown, segmented usage bar (user files,
  applications, system, Recycle Bin, other) with legend, "Used a / b", and a partial-scan badge when
  applicable.
- Rows in order: Disk analysis › · Deep cleanup [Scan] · Downloaded files › · Large files [drive ▾] ›
  · Duplicate files ("Over x duplicate files", [scope ▾]) › · Storage sense ↗.
- FPM extras stay reachable: One-Click Cleanup, Recycle Bin (size + Empty with confirm), Growth
  forecast summary, cleanup schedule.

## 8. Apps

- Title "App management"; rows: Process management ("N running" in accent) › · Deep uninstall › ·
  Store ↗ · Startup apps › · Debloat › (only when enabled) · App updates ›.
- Deep uninstall: search, size/last-used/installed sort, a "Rarely used" chip from the usage tracker,
  size column, uninstall → wait → leftover review → result.
- App updates: winget detected read-only; typed upgrade per app; absent or unparseable output says
  "Unavailable — winget not found". Never automatic.

## 9. Process page (in-app)

- Back arrow left of the emblem; page title and one-line subtitle; optional Pop-out.
- Memory tab first-class; collapsible "End these apps if needed" card; rows: icon, name,
  "Memory usage: x", outlined **End**. Graceful close first, End task only after a second confirm.
- Sorted by memory by default; every row explains protected processes instead of offering End.

## 10. AI Tools

- Tools settings expander: shortcut box with clear button, text-selection toolbar toggle (off by
  default), desktop toolbar toggle.
- All tools as three-column tiles; a tool appears only when its local implementation works offline.

## 11. Settings

- Collapsible groups: Performance (Smart boost threshold, usage duration), General (start at sign-in,
  appearance [System default], language + restart note), Features (Debloat windows/Android off by
  default), Storage, Notifications, Help, About & data (activity, privacy & data, diagnostics, logs,
  About, reset per section).
- Every setting is searchable; unavailable settings are disabled with the reason.

## 12. Restore, Agents, Feedback

- **Restore:** "These default settings were changed", recommend restoring N, manual reset rows that
  expand to an inner action; Undo & recovery tab lists every FPM change with its real undo path.
- **Agents:** title "Agent management" with a Preview pill; sandbox card explaining what it does and
  what it does not, illustration, outlined "Create sandbox and deploy"; detected agents with a
  footprint report that never reads configuration or tokens.
- **Feedback:** problem type, detail, description, optional redacted diagnostic summary with preview,
  local bundle written, "Open GitHub issue" pre-filled. No automatic upload.

## 13. Cross-surface states

Every surface has empty, loading, error and partial states: an `Icon3D`, one sentence, one action.
Long tasks show progress (indeterminate unless the denominator is real), elapsed time and Cancel.
Destructive dialogs name the operation, count and size. Undo toasts last 6 s.

## 14. Comparison against the reference set (2026-11-30)

Source: 17 PNG files supplied by the owner, sitting in `Screenshots/` (git-ignored; not the
`reference/screenshots/` folder §6.1 names). 12 distinct screens; five are exact duplicates.
FPM side: real dev-instance captures at 460 DIP, Light, from `tools/capture-matrix.ps1`
(`artifacts/captures`, not committed). Colour differences are out of scope by design — FPM is gold.

| Reference screen | FPM today (observed) | Difference that matters | Fed to |
|---|---|---|---|
| Main window + Home | Same rail order concept, but 68 DIP rail with Memory/Toolbox/Debloat instead of AI Tools/Restore/Agents; big Icon3D header + stacked cards; labels clip ("rotectic", "ettings") at 460 | Rail width/labels, surface rhythm, Home anatomy (tips ×12, boost metrics, 2×2 grid, Capture & Act) | SH-01/02/04, HM-01…07 |
| Home, in context on the desktop | FPM window same shell concept | Frameless portrait look is close; window proportions and panel tint differ | SH-01/04 |
| Toolbar strip (97×260) | FPM toolbar is a horizontal pill; vertical strip not implemented | Vertical dock, grip side, ring/metrics order | V8-13b |
| Protection | FPM shows a banner + two-column detail tiles + "Check for updates"; reference is one flat list with trailing Scan/status/chevron | Row anatomy, inline scan progress, no tile grid | PR-01…03 |
| Storage | FPM drive card has a single progress bar and no legend; Storage map/Growth watch cards follow | Segmented bar + legend, drive dropdown, reference row order | ST-01…03 |
| Health check — running (landscape) | Not built; Home has a Health Score card only | Whole window: own rail, stage chips, checklist, Cancel → Incomplete | V8-06b |
| Apps hub | FPM shows an embedded process table with End buttons; no hub rows, no Store/Startup/updates rows | Hub rows with counts and chevrons; Process moves to its own page | AP-01, V8-07 |
| Process page | In-app page with back arrow does not exist; process list lives in Apps | Back arrow + Pop-out, "End these apps" card, sorted-by-memory rows | V8-07 |
| AI Toolbox | FPM "Toolbox" is a launcher grid with settings card; no AI tiles, no shortcut box | Tool settings expander and tool tile set | V8-12 |
| Settings | FPM uses separate cards (Start with Windows, Smart Boost, Protected paths…); reference uses three collapsible groups | Grouped rows, search, reset per section | V8-18 |
| Restore | Not built as a page; Undo Center lives in Settings | "Default settings were changed" + manual reset rows | V8-15 |
| Agents | Not built | Agent management page with Preview pill + sandbox card | V8-16 |
| Health result (O4) | Home Health Score card shows score + deductions; no result window | Result cards with checkboxes, Optimize now, report block | V8-06c |

Layout defects found while comparing FPM's own captures (not reference issues): at 460 DIP the
Protection status pill overlaps the "Protection tools" heading, and the Apps header overlaps its
subtitle; rail labels clip. Recorded for SH-02/PR-01/AP-01; not fixed in this docs card.

## 15. Not observed yet (REA targets, §6.4)

Deep cleanup scan/result/empty · Disk analysis · Downloaded/Large/Duplicate files · Deep uninstall ·
Boost progress/result · toolbar flyout and settings · tray menu · Capture & Act overlay and OCR
tools · Health check cancelled/error · Network check · Pop-up management · Windows update action ·
Discover more tips · Smart boost settings · Feedback form · Restore with zero items · Agents create
flow · first-run behaviour.

These rows stay **REA to confirm**. The reference screenshots folder is still empty and this machine
has no disposable VM, so nothing here was observed directly.
