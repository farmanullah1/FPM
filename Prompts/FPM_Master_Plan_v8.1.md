# FPM — MASTER PLAN & BUILD PROMPT v8.1
### Microsoft-PC-Manager look and flow (in solar gold) · feature pop-up windows · merged sections · Troubleshoot · Restore & Agents v2 · Debloat gate · guided tour · installer pipeline · open-source release

Merges and supersedes for the topics it covers: `FPM_Master_Plan_v7.md`, `FPM_Master_Prompt_v6.md`,
`docs/freebuff/FPM_FreeBuff_00…05_*.md` and the owner requests of 2026-11-29.
**v8.1 changes:** large cards split into session-sized sub-cards (§19); file-location map (§19.1); Health check
illustration fallback (§7.1); version-upgrade check and test (§17.2, §17.5).

**Precedence:** v8 → FreeBuff 00–05 → v7 → v6. Anything v8 does not mention stays exactly as the older file says
(safety laws, cleanup engine, helper, debloat engine, Android engine, tokens, gates).

---

## 0. HOW TO USE THIS FILE (agent: read §0–§5, then only your current card)

**Prompt to give FreeBuff / Antigravity (copy exactly):**

> Read `AGENTS.md`, then `FPM_Master_Plan_v8.1.md` §0–§5. Find the first card in §19 that is not DONE in
> `AGENT_STATE.md`. Read only that card and the sections it links. Work that one card to the Definition of Done,
> update `AGENT_STATE.md`, `docs/readiness/PROGRESS_LOG.md` and `CHANGELOG.md`, commit, and stop.
> Never invent APIs, paths, package versions or numbers; never remove an FPM-original feature; never copy
> Microsoft code, art, icons or text; never push without my explicit confirmation.

Rules for the agent (unchanged from FreeBuff 00 §1, repeated because they matter most):
1. One card per session. Files < 400 lines. Build `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`
   → **0 warnings / 0 errors**, then tests, `tools/lint-xaml.ps1` (ratchet never raised), `tools/contrast-check.ps1`,
   `IconGen --check`. Paste the last lines into `AGENT_STATE.md`. Never claim success without output.
2. Stop `FPM.exe` before building, but **never close an owner-started `FPM.exe --toolbar-only` to force a capture** —
   ask the owner, or record the capture as open.
3. Context > 70 % → write the handoff and stop.
4. Every "Before" line in §8 was taken from `AGENT_STATE.md` / `BUILD_STATUS.md`. **Verify it against the code first.**
   If the code already does the "Now", mark the item DONE with evidence instead of rebuilding it.
5. Evidence is real: build output, test counts, UIA probes, PrintWindow captures. What was not checked is written down.

---

## 1. MISSION v8 (what the owner asked for, in one list)

1. FPM looks and flows like **Microsoft PC Manager** (portrait main window, icon+label rail, card hubs, feature pop-up
   windows) — but every blue becomes **solar gold/amber**, and every Microsoft asset is replaced by an FPM original.
2. Every Home card opens a **feature window** like Microsoft's: Health check, Process, Deep cleanup, Startup — and the
   same pattern for Storage, Apps, AI Tools, Protection tools.
3. **Boost** plays a rocket animation **inside the Boost button**. Theme follows the **Windows setting by default**.
4. **Merge similar features** into one section with a chooser, so the user never hunts for a tool.
5. Storage, Apps, AI Tools gain Microsoft's remaining items plus FPM extras. The desktop toolbar gets a Microsoft-style
   pill, edge docking, and a user-editable set of metrics and tools.
6. Debloat becomes easy to use and is **hidden until the user turns it on in Settings (default Off)**.
7. New **Troubleshoot** section, **Restore v2**, **Agents v2**, richer **Settings**, an in-app **About**.
8. **First-run guided tour** that shows how to use the app.
9. A verified **installer pipeline** (Inno Setup, self-contained win-x64), GitHub **Release**, open-source **README**
   with real screenshots, description, topics, About.
10. Keep every FPM-original feature (cleanup engine, One-Click Cleanup, Memory, Growth Watch, Health Score, Undo Center,
    command palette, Debloat, Android, sensors, portable mode, …).

---

## 2. PROJECT UNDERSTANDING (snapshot 2026-11-29 — re-verify in card V8-00)

**Stack.** WPF/.NET 8, `app/PCManager.sln` (`PCManager.Core`, `.Services`, `.ViewModels`, `PCManager` shell,
`PCManager.Helper`, `PCManager.Tests`), hand-written Fluent XAML (no Wpf.Ui), CommunityToolkit.Mvvm, DI, xUnit.
Identity `FPM.exe` / `FPM.Helper.exe`, AUMID `FPM.Desktop.8A4F2C1E`, data `%LOCALAPPDATA%\FPM\`. License GPL-3.0-or-later.

**Done (per AGENT_STATE):** G0, R1, R2, R4, U1–U6, U12, W1–W5, T1, D1–D5, A1–A7, R6, v7 §9 Health Score, §14 Storage
Map + Growth Watch, §16 command palette / onboarding (settings-only) / quiet mode / boot time / Undo Center / schedule
preview, §17 diagnostics card, §19 portable mode + settings export/import. Suite ≈ 500 tests, lint baseline 360,
113 Icon3D icons, CI green on `origin/main` `9cf0849`.

**Partial / open (carry into v8 cards):**
| Item | Open part | v8 card |
|---|---|---|
| U7 Boost | reduced-motion, failure/cancel, settle captures | V8-05 |
| U8–U11 | live visual captures; dense rows; startup filter captures | V8-21 |
| U10 | 360 px rail labels clip (68 px rail, 9.5 px labels); Home stays 2-col at 360 | V8-03 |
| T2 temps | LibreHardwareMonitor in helper needs owner decision **D-043** | V8-13 (tiles show NeedsPermission until decided) |
| T3 | live reorder reflection, toolbar-only restart | V8-13 |
| R3 installer | silent install exit 0 but nothing installed; 380 MB installer; matrix not run | V8-02 |
| R5 README | installer wizard, compact mode, full Light/Dark matrix not captured | V8-22 |
| Q-05 | push / signing decision | V8-23 |
| Health check | today a Home score card; no Microsoft-style check window | V8-06 |
| Circle to Act | hidden until OCR/translate services verified | V8-12 |

---

## 3. LAWS (v7 L1–L10 still apply; v8 adds L11–L15)

- **L1–L10** from v7 §2 (extend don't restart; no stubs/fake data; scan read-only; safety > parity > polish; no telemetry;
  never touch Microsoft PC Manager; when unsure don't delete; honest wording; no RAM/registry-cleaner tricks; safe subset).
- **L11 Never remove an FPM-original feature.** Moving it into a merged section is allowed; deleting it is not.
  Every move keeps a route from the command palette (`Ctrl+K`) and a redirect from the old place for one release.
- **L12 Look like Microsoft, never copy Microsoft.** Layout, spacing rhythm, flow and wording *patterns* may match.
  Code, icons, illustrations, the isometric art, logos, strings and trademarks may not. All art is FPM `Icon3D`/original
  vector. No "PC Manager" text anywhere user-facing except the coexistence card.
- **L13 Debloat is opt-in.** Windows and Android debloat are off by default and invisible until enabled (§13).
- **L14 Every new window derives from `FpmWindow`** (min/max/close, Snap Layouts, remembered geometry per monitor/DPI,
  follows desktops if its owner does, Esc closes when safe).
- **L15 Every "Optimize now / Fix / Apply" goes through the existing review → approval → verify → log → undo path.**
  A pop-up never gets its own shortcut around the approval gate.

---

## 4. BINDING DECISIONS v8 (final — do not re-ask)

| Topic | Decision | Supersedes |
|---|---|---|
| Main window size | **Default 460×680 DIP** (≈ 2:3, matches the reference's ≈ 452×660 DIP). Min 360×520. Remembered per monitor/DPI; clamped to work area. | v7 §3 "560×780" |
| Breakpoints | Compact 360–439 · **Standard 440–640** · Mid 641–959 · Expanded ≥ 960. (Standard starts at 440 so the new default is Standard, not Transition.) | v7 §8.4 |
| Rail | **64 DIP** icon + 11 px label; labels never clip (wrap to two lines → tooltip). Expanded = 220 DIP sidebar unchanged. | v7 72 px |
| Theme default | **System** (follows Windows app mode, live). Choices: System · Sunlit Light · Obsidian & Gold Dark. Existing users keep their saved choice. | v7 "Sunlit Light default" |
| Feature windows | Health check, Process, Deep cleanup, Startup, Disk analysis, Files, Troubleshoot, Restore point, App details open as **separate `FpmWindow`s** (§6). One instance per feature; reopening focuses it. | v7 in-page sub-pages |
| Boost temp files | First Boost asks inline as today, with **"Don't ask again for Safe temp files"**. If ticked, later Boosts release **Safe-tier user temp only** (same engine/SafetyGuard/log). Setting visible and reversible. | v7 §3 "always ask" |
| Debloat visibility | `Features.DebloatWindows` and `Features.DebloatAndroid` default **Off**; nav item, Apps hub card, command-palette entries and `--debloat` CLI hidden/refused while Off. | FreeBuff 00 §6 |
| Installer script | Keep **`installer/FPM.iss`** (CI, docs and the preserved AppId already point at it). Output folder becomes **`installer-output\`**. New `build-installer.ps1` at repo root. | FreeBuff 05 R3 output path |
| Install scope | `PrivilegesRequired=admin` + `PrivilegesRequiredOverridesAllowed=dialog commandline`: admin → `C:\Program Files\FPM`; "only for me" → `%LOCALAPPDATA%\Programs\FPM`. All-users tasks are skipped in per-user mode. | — |
| REA | `reference/rea-rea-agents-6.10.1` is used **only as its own README documents**, for observation of the reference app's UI/behaviour. Its output stays git-ignored. | v7 §4 |
| "Restore agents" | Interpreted as the two Microsoft sections **Restore** and **Agents**, both rebuilt with new content (§11, §12). If the owner meant one combined section, V8-15/16 merge them under "Restore" with an Agents tab. | — |
| Taskbar pin | Unchanged: no silent pin; the tour offers the user-prompted pin step (FreeBuff 05 R3). | — |

---

## 5. CORRECTIONS TO THE REQUEST (read once; these are deliberate)

| Owner said | Reality / risk | What v8 does |
|---|---|---|
| Default size 9:16 | Measured reference ≈ 452×660 DIP = 0.68 ≈ **2:3**. 9:16 would be ~460×818, taller and thinner than Microsoft's. | 460×680 DIP (§4). |
| "Exactly the same as Microsoft PC Manager" | Copying art/code/strings infringes and the AGENTS.md rules forbid it. | Same structure and flow, original gold art (L12). |
| Health check "Optimize now" cleans immediately | Microsoft acts on pre-ticked items. FPM's L3 forbids deletion without review. | Optimize now opens the one consolidated review with the ticked items pre-selected; one Confirm (L15). Counts as one extra tap, not a new flow. |
| "Usage traces to be cleaned" | Traces are personal history (recent files, jump lists). | Shown itemized; only cache-type traces pre-ticked; history-type traces opt-in (§7.1). |
| Process "End" | Microsoft ends immediately. | Graceful close first, End Task only after a second confirm (v7 §9 rule kept, `DEVIATION-SAFETY`). |
| Run REA on Microsoft PC Manager | Observation is fine; decompiling to copy is not. | REA output = observed behaviour, sizes, states. Nothing extracted ships. |
| Pin to taskbar from installer | No supported silent API. | Tour step + finish-page how-to. |
| `installer.iss` | Renaming breaks CI/docs and risks losing the AppId. | Keep `installer/FPM.iss`. |
| "Do all cleanup things" | Registry cleaners/RAM cleaners are prohibited (L9). | Everything else in one place: One-Click Cleanup + Deep cleanup modes (§7.3). |

---

## 6. REA v2 PARITY PASS (card V8-01) + what the screenshots already prove

### 6.1 Procedure
1. Read `reference/rea-rea-agents-6.10.1/README*` and its docs. Record the exact entry point, version, licence and
   what it can observe. **Do not guess its CLI.** If it cannot run on this machine, record why and continue with 6.2.
2. Target: the exact `Microsoft PC Manager Installer.exe` in the repo root (hash, version per v7 §4.1), in **Windows
   Sandbox or a disposable VM** (v7 §4.2). Never on the owner's daily session.
3. Observe and record per window: default/min size in DIP, rail width, title-bar height, card radius/gap/padding, font
   sizes, every state (idle, scanning, result, empty, error, cancelled), stage order and wording pattern, transitions,
   tray/toolbar behaviour, toolbar dock geometry, what Optimize/Boost/End actually change.
4. Output: append a **"v2 (2026-11-29)"** section to `REA_REFERENCE_AUDIT.md` (git-ignored) with the v7 row format,
   plus `docs/dev/POPUP_SPECS.md` (tracked; FPM's own spec derived from observations — no Microsoft text or images).
5. Mismatches feed cards V8-03…V8-16. `NOT TESTABLE` rows use 6.2 as evidence.

### 6.2 Observations from the owner's screenshots (1920×1080 @ 125 %, DIP = px ÷ 1.25)
| # | Surface | Observed | FPM target |
|---|---|---|---|
| O1 | Main window | ≈ 452×660 DIP, portrait, rail ≈ 55 DIP icon+label, title ≈ 36 DIP, content cards on a tinted panel | §4 sizes; 64 DIP rail so labels fit |
| O2 | Home | Tips card (bulb, title, 2-line copy, "Discover more tips ›"), PC boost card (title + "Set Smart boost", released-temp line, two thin vertical bars: memory %, temp size), full-width Boost, 2×2 cards (Health check, Process, Deep cleanup, Startup) with top-right glyph, Circle to Act strip with Capture | Keep v7 §8.6 hierarchy; rocket Boost §7.2 |
| O3 | Health check (running) | Separate **landscape** window ≈ 934×542 DIP; own icon-only rail + hamburger; header "…in progress" + current stage subtitle + **Cancel**; progress hairline under header; isometric illustration with stage callouts that light up; bottom checklist: stage name · description · ✓ | §7.1 |
| O4 | Health check (result) | "PC status is good" + subtitle + **Optimize now**; "Summary" grid of 2-col cards: checkbox · round icon · coloured number + title · subtitle · chevron; healthy cards tinted green; "view the PC health report" link; report block (date, days since last check, OS edition) | §7.1 |
| O5 | Toolbar floating | Pill ≈ 178×66 DIP, grip bar on top, memory ring %, ↑/↓ KB/s stacked, divider, "…" | §10 |
| O6 | Toolbar docked | Snaps to the screen edge as a **vertical** strip: ring, ↑ value, ↓ value, divider, "…", partly tucked into the edge | §10 |
| O7 | Protection | Vertical action rows: icon · title · subtitle · trailing Scan button / status text / chevron / external-link glyph | §8 Protection |
| O8 | Storage | Drive card with segmented bar + legend + used/total; Disk analysis row; Deep cleanup + Scan; Downloaded/Large (drive dropdown)/Duplicate (scope dropdown + "Over X duplicate files")/Storage sense rows | §8 Storage |
| O9 | Apps | Process management (N running), Deep uninstall, Store (external glyph); Process page has back arrow, "End these apps if needed" collapsible, icon · name · "Memory usage" · End | §7.4 |
| O10 | AI Toolbox | "Tools settings" expander (hotkey box with clear ×, Text-select toggle, Show toolbar toggle) + 3-col "All tools" tiles | §9 |
| O11 | Restore | "These default settings were changed" + "Recommend restoring N items", "Manual reset" expander rows with external-link action | §11 |
| O12 | Agents | "Agent Management · Preview", "Agent Security Sandbox" card, two-cube illustration with numbered steps, "Create sandbox and deploy" | §12 |
| O13 | Settings | Collapsible groups: Performance (Smart boost, App usage duration toggles), General (start at sign-in, Appearance, Language) | §14 |

---

## 7. INFORMATION ARCHITECTURE, MERGES AND FEATURE WINDOWS

### 7.0 Navigation and merges (Before → Now)

**Rail (top):** Home · Protection · Storage · Apps · *Debloat (only when enabled)* · AI Tools · Restore · Agents.
**Rail (bottom):** Settings · Feedback. Compact (< 440): bottom bar Home · Protection · Storage · Apps · **More**.

| # | Before | Now (merged section with a chooser) |
|---|---|---|
| M1 | Cleanup lives in four places: Storage Deep cleanup, Cleanup Center page, Home One-Click card, Health Score card. | **Deep cleanup window** with a mode chooser at the top: **One-Click** (everything, one review) · **Quick** (Safe temp/cache) · **AI & Developer** · **Browser & Apps** · **Windows** · **Custom**. Profiles from v7 §10.6 become these modes. Cleanup Center page remains as the window's "Advanced" tab (L11). Every entry point opens this window. |
| M2 | Storage Map, Growth Watch, drive health, treemap are separate Storage cards. | **Disk analysis window** with tabs: **Map** · **Treemap** · **Growth & forecast** · **Drive health**. Storage page shows one "Disk analysis ›" row like the reference. |
| M3 | Downloaded, Large and Duplicate files are separate cards. | Storage keeps three rows (reference look); each opens the shared **Files window** on its tab: **Downloads** · **Large files** · **Duplicates**, with one selection bar and one "Move to Recycle Bin" review. |
| M4 | Boost, Memory page, Memory Relief, Process management are separate. | **Process window** tabs: **Apps** (reference list + End) · **Background** · **Memory** (gauge, relief, snapshots — the Memory page content). Memory page remains reachable via palette and redirects to this tab (L11). |
| M5 | Health Score card on Home + Diagnostics in Settings + network check in Protection. | **Health check window** runs all checks (§7.1); its report tab shows the Health Score with explained deductions. Diagnostics stays in Settings → About & data. |
| M6 | Undo Center (Settings), quarantine (Storage), debloat history (Debloat), Android snapshots (Android), restore point (cleanup flow). | **Restore → Undo & recovery** tab collects all of them with one timeline (§11). Old cards link there. |
| M7 | Network repair, taskbar repair, speed test scattered in Protection. | **Protection → Troubleshoot** hub (§16) with categories; Protection rows stay for reference parity. |
| M8 | Activity, Privacy & Data, Diagnostics pages float outside nav. | **Settings → About & data** group: Activity · Privacy & data · Diagnostics · Logs · About. |
| M9 | Toolbox layout editor in AI Tools, toolbar settings in Settings. | One **"Desktop toolbar" editor** (§10) reachable from AI Tools, Settings and the toolbar "…" menu. |

### 7.1 Health check window (Home → Health check card; also tray, palette, `Ctrl+Alt+Shift+H`)

**Before:** Home shows a Health Score card (0–100, explained deductions) — no running check experience, no pop-up.
**Now:** a landscape `FpmWindow` (default 940×560 DIP, min 640×480, resizable, maximizable) that starts checking the
moment it opens.

- **Layout.** Left icon-only secondary rail (Summary · PC info · Network · Space · Apps · Usage traces · Default
  settings · Report) with a hamburger that expands labels. Right: header row (status icon · title · current-stage
  subtitle · primary/secondary button), a 2 px gold progress hairline, content.
- **Running state.** Title "Health check in progress…", subtitle "Checking {stage}…", **Cancel** (secondary). Content =
  a centre illustration with stage callout chips that change **pending → scanning (gold pulse) → done (✓ + result word)**.
  **Illustration — build the fallback first, upgrade only if it looks right:**
  - *Level 1 (required, card V8-06b):* one `Icon3D.HealthCheck` at Large size (96 DIP) on a soft `App.AccentSoft`
    circle, with the stage chips placed on a ring around it (fixed angles, no layout animation). Ships as the default.
  - *Level 2 (optional, card V8-06d):* an original isometric "PC board" scene assembled from existing Icon3D parts
    (Drive, Network, Memory, Apps, Restore) on a flat isometric tile grid drawn with `Path` geometry. Merge it only if
    the owner approves a capture in Light and Dark; otherwise Level 1 stays. Never trace or approximate Microsoft's art.
  Below the illustration: checklist rows `• Stage · what it checks · ✓/–/!`.
  Stages (each reuses existing read-only services; any stage can be Unavailable with reason):
  1. **PC information** — OS edition/build, uptime, RAM, drive, battery health (T1), thermal (T2 if allowed).
  2. **Network check** — existing network test (adapter, gateway, DNS, reachability). No speed test unless the user asks.
  3. **Space cleanup** — the unified read-only scan (v7 §10.7) in Quick + AI/Dev mode; result = Safe/Caution totals.
  4. **App review** — stale apps from the local usage tracker (suggestions only) + large rarely used apps.
  5. **Usage traces** — measured, itemized: thumbnail/icon cache, Windows Error Reporting archives, shell recent-items
     *count* (history-type), jump lists (history-type), Run MRU (history-type). Cache-type = Safe; history-type = Opt-in.
  6. **Default settings** — existing default-browser/handler drift (§11).
  7. **Startup** — new or high-impact startup entries since the last check.
- **Result state.** Status icon + "Your PC is in good shape" / "A few things need attention" / "Needs attention"
  (derived from Health Score bands, never color-only), subtitle, primary **Optimize now** (disabled when nothing is
  ticked). "Summary" = responsive 2-column grid of **result cards**: checkbox (only for actionable cards) · round
  Icon3D · **bold gold number** + title ("1.0 GB can be freed", "78 usage traces found", "3 apps you rarely use",
  "Default settings unchanged", "Network OK") · subtitle · chevron opening the detail tab. Healthy cards use the
  Success soft surface and no checkbox.
- **Optimize now.** Builds one plan from the ticked cards and opens the **one consolidated review** (Deep cleanup
  window, mode "From Health check") with those rows pre-selected → Confirm → execute → verify → report → result cards
  update in place ("1.0 GB released", measured). Apps card opens Deep uninstall suggestions; never uninstalls.
- **Report tab.** Health Score with deductions, check date, "last check N days ago", OS edition/activation (read-only
  `SoftwareLicensingProduct` only if available, else omitted), export Markdown (redacted). Link "How FPM checks your PC".
- **States.** Cancel → partial result labelled Incomplete. Second open while running → focus. Reduced motion → no pulse.
  Home card shows last check date + status word + "Check now".

### 7.2 Boost — rocket inside the button

**Before:** shared `BoostAnimationHost` morphs the button into a ring, rocket rises above it, count-up, checkmark chip.
**Now:** the whole animation lives **inside the Boost button's bounds** (Home full-width button and toolbar ring):
1. Press (0–150 ms): label slides down and fades; a small `Icon3D.Boost` rocket rises from the bottom edge.
2. Working (real duration): rocket hovers mid-button with a 2-frame flame flicker; the button background fills left→right
   as a gold progress tide driven by the real state machine (indeterminate shimmer when no denominator).
3. Launch on Result: rocket shoots out of the top edge (220 ms) leaving a short fading trail; ✓ + "Boosted" scales in.
4. Result line above the button updates with CountUp: "{X} of temporary files were released · memory {before}% → {after}%"
   or "No measurable change".
5. Settle after 2 s back to "Boost". Error → button shakes, label "Couldn't boost — see details". Cancel → rocket lands.
Clip to the button; RenderTransform/Opacity only; Reduced = fill + ✓ fade; None = text change only. Toolbar ring uses the
same component at 0.6×. Tests: state → visual mapping; settle timer; cancel path; reduced-motion path.

### 7.3 Deep cleanup window (merged cleanup, M1)

**Before:** Cleanup Center is a long Storage section with a 5-column table, command box and checkboxes.
**Now:** portrait `FpmWindow` (default 560×760, maximizable):
- Header: drive chip "Local Disk (C:) · 179.4/197.9 GB" (live), mode chooser (segmented), **Scan** / Cancel.
- Results: **collapsible category groups** (AI & IDE, Developer, Browser, Windows, Logs & crash, Recycle Bin, Old
  downloads) each with a group checkbox, total size and tier badges; rows keep the v7 5-column data in a compact two-line
  row (title + size / path + description), stable `#` numbers, Open folder, copy path, "why safe?" expander.
- Bottom bar (sticky): "{n} selected · {size} potential recovery" · command box (proceed / only / keep) collapsed behind
  "Type a command" for power users · **Clean selected** (gold).
- Confirm sheet: "You are about to clean {n} items, {size}", methods, restore-point toggle, Confirm.
- Report: cleaned vs skipped with reasons, space actually freed, free space before/after per drive, Undo (quarantine),
  Export. Rows dissolve as they finish (U8).
- Advanced tab: the existing Cleanup Center (rule inspector, ledger, history, profiles, whitelist link).

### 7.4 Process window (M4)

**Before:** Apps → Process management sub-page with search/sort/virtualization.
**Now:** portrait `FpmWindow` from Home "Process" card, Apps hub, tray, `Ctrl+Shift+Esc`-style palette entry:
- Tabs **Apps · Background · Memory**. Apps tab = reference layout: back-free header "End app processes to help your PC
  run faster", collapsible **"End these apps if needed"** (top 8 by memory) then "All apps"; row = app icon · name ·
  "Memory usage: 2.2 GB" · CPU % chip · **End** (outlined). Search + sort retained.
- End: graceful close → if still running after the bounded wait, second confirm → End task. Protected list unchanged.
- Memory tab = current Memory page (gauge, pressure, relief selection, snapshots/compare).
- Home card shows "In progress · {n} apps" live.

### 7.5 Startup window

**Before:** Apps page startup card with filter All/Enabled/Disabled; Home card says "Manage startup items in system settings".
**Now:** portrait `FpmWindow`: header "{n} apps start with Windows · last boot {x} s (measured)"; filter chips
All/Enabled/Disabled/New since last check; rows = icon · name · publisher (signed ✓) · impact bar (measured, else labelled
estimate) · toggle with undo toast; "Open Windows startup settings" link for parity. Baseline → "New" badge.

### 7.6 Shared feature-window rules
- Base `FeatureWindow : FpmWindow` with presets `Portrait(560×760)`, `Landscape(940×560)`; single instance per key;
  owned by the main window but **survives main-window hide** (tray/toolbar can open them); geometry remembered per key.
- Opening animation: scale 0.96→1 + fade 140 ms (U8). Taskbar progress for long work (W1). Esc = Cancel when safe.
- Every window has the same header grammar (icon · title · subtitle · primary · secondary) and empty/loading/error states.

---

## 8. IMPROVEMENT CATALOG — "Before → Now" (every item has an ID; cards reference IDs)

Format: **Before** = current FPM (verify in code) · **Now** = what to build · ✔ = acceptance.

### 8.1 Shell, window, theme
- **SH-01 Window size.** Before: first run 560×780. Now: 460×680 DIP (§4), Standard layout at 440+. ✔ first-run capture at 125 % shows no clipping and 2×2 grid intact.
- **SH-02 Rail labels.** Before: 68 px rail clips "Protection/Settings" at 360. Now: 64 DIP rail, 11 px labels, 2-line wrap fallback, tooltip; compact switches to bottom bar + More. ✔ UIA name + capture at 360/460/640.
- **SH-03 Theme.** Before: Sunlit Light default. Now: System default; live follow of `AppsUseLightTheme`; title bar dark mode via DWM; tray icon light/dark variant swaps. ✔ toggling Windows mode updates FPM within 1 s without restart.
- **SH-04 Microsoft-like surface.** Before: cards on warm backdrop. Now: reference rhythm — content sits on one tinted panel with 8 DIP outer radius; cards 8 DIP radius, 8 DIP gaps, 16 DIP padding, 1 px `App.Border`; rail on backdrop. Blue → gold mapping table in §8.13. ✔ side-by-side capture review vs §6.2.
- **SH-05 Title bar.** Before: "FPM" + emblem. Now: emblem + "FPM", and inside feature windows "FPM - {Feature}" (reference pattern). Back arrow appears left of the emblem only in sub-pages.
- **SH-06 Global search.** Before: `Ctrl+K` palette. Now: also a small search icon in the title bar that opens the palette (discoverable for mouse users).
- **SH-07 Remember last page** (on/off in Settings) and restore it on launch.

### 8.2 Home
- **HM-01 Tips.** Before: 3-tip carousel. Now: 12 local tips (keyboard, storage, privacy, FPM features) + data-driven tips from real scans ("Your npm cache is 1.9 GB"); "Discover more tips ›" opens a Tips window; dismiss persists; Settings → Tips on/off.
- **HM-02 PC boost card.** Before: horizontal bars / gauges. Now: reference's two compact metric columns (memory %, temporary files) with thin vertical bars **plus** text; rocket Boost (§7.2); "Set Smart boost" opens Settings → Performance anchored.
- **HM-03 2×2 cards open windows.** Health check → §7.1, Process → §7.4, Deep cleanup → §7.3, Startup → §7.5. Top-right glyph as reference (monitor-pulse, window-grid, broom, power) in Icon3D.
- **HM-04 Circle to Act.** Before: hidden. Now: shown when OCR verified (V8-12); Capture opens the region overlay; shortcut badge shows the configured hotkey.
- **HM-05 One-Click Cleanup** stays (FPM original) as a slim card under the grid; opens Deep cleanup in One-Click mode.
- **HM-06 Live status strip (optional).** Expanded mode only: CPU · RAM · disk · network · battery · temp from the shared sampler, each with source tooltip.
- **HM-07 Coexistence card** only while Microsoft PC Manager is detected; dismissible.

### 8.3 Protection
- **PR-01 Rows match reference** (O7): Virus & threat (Scan button + last result), Windows update (status text + chevron), Default browser (external glyph), Taskbar repair, Restore default apps, Network check, Pop-up management, **Troubleshoot ›** (new, §16).
- **PR-02 Scan progress inline.** Before: status text. Now: row expands to a progress hairline + elapsed + Cancel; result history per row (last 5).
- **PR-03 Status banner** at top: "Your PC is protected" / "1 item needs attention" with the item named and a Fix button that opens the right row.

### 8.4 Storage
- **ST-01 Drive card** (O8): drive dropdown in the card header, segmented bar with legend, "Used x / y", partial-scan badge.
- **ST-02 Rows** exactly as reference order: Disk analysis › · Deep cleanup [Scan] · Downloaded files › · Large files [drive ▾] › · Duplicate files [scope ▾] "Over X duplicates" › · Storage sense ↗. Each opens M2/M3 windows.
- **ST-03 New rows (FPM extras):** One-Click Cleanup · Recycle Bin (size + Empty with confirm) · Growth forecast summary ("C: full in ~41 days, medium confidence") · Cleanup schedule (next run).
- **ST-04 Large files** gets file-type chips (video, archive, installer, disk image, other), "Open file location", multi-select sum.
- **ST-05 Duplicates** gets "keep newest / oldest / in folder" helpers and image thumbnails (local, lazy).
- **ST-06 Downloads** gets "older than 30/90/180 days", installers (`.exe/.msi`) filter, archives that were already extracted (both archive and folder present — suggestion only).

### 8.5 Apps
- **AP-01 Hub rows** (O9): Process management "{n} running" ›, Deep uninstall ›, Microsoft Store ↗, Startup apps ›, **Debloat ›** (only when enabled), **App updates ›** (AP-03).
- **AP-02 Deep uninstall window.** Before: list + uninstall + leftover scan. Now: portrait window, search, sort by size/last used/install date, "Rarely used" chip from the usage tracker, size column, uninstall → wait → leftover review (unchanged safety) → result.
- **AP-03 App updates (spike first).** Detect `winget`; list upgradable apps read-only; user ticks → typed `winget upgrade --id <id> --exact` per app via `ArgumentList` with source agreements shown. If winget output cannot be parsed reliably or winget is absent, the row shows "Unavailable — winget not found" (no fake list). Never auto-update.
- **AP-04 App details sheet**: icon, publisher + signature, install path, size, startup entries, last used (local tracker), actions (Open folder, Uninstall, Disable startup).

### 8.6 Debloat (see §13)
- **DB-01 Hidden by default** behind Settings → Features.
- **DB-02 Guided first screen** instead of a dense list: three big choices — **Recommended (safe)** · **Privacy focus** · **Pick myself** — each shows "what changes / what may break / undo available".
- **DB-03 Categories as cards** with counts and a "currently applied" ratio, then the searchable list.
- **DB-04 Plain-language rows**: title, one-line "what it does", risk badge (text + icon + color), "Applied" badge, info expander with "what breaks".
- **DB-05 Review = diff** ("Taskbar widgets: On → Off"), restore point toggle on by default for Medium/High, Apply, per-item ticks, report, Undo.
- **DB-06 Android tab** onboarding stepper (Enable developer options → USB debugging → connect → authorize) with live detection at each step.

### 8.7 AI Tools (see §9) · 8.8 Toolbar (see §10) · 8.9 Restore (§11) · 8.10 Agents (§12)

### 8.11 Settings, About, Feedback (see §14)
- **FB-01 Feedback** matches reference form (problem type, detail, description, screenshot), adds "Attach diagnostic summary (redacted, preview first)", writes the local bundle, offers "Open GitHub issue" pre-filled (no auto-upload).

### 8.12 Cross-cutting UX
- **UX-01 Undo toasts** for every reversible action (startup toggle, whitelist, debloat item) with 6 s window.
- **UX-02 Empty states** with an Icon3D, one sentence, one action ("No duplicates in Downloads — scan another folder").
- **UX-03 Plain language pass**: every technical term gets a tooltip definition; no jargon in titles.
- **UX-04 Keyboard map** (`?` opens shortcuts sheet).
- **UX-05 Progress honesty**: indeterminate unless the denominator is real; elapsed time always shown.
- **UX-06 Notifications** grouped by type with per-type toggles (scan complete, low disk, cleanup result, drift, updates); quiet mode respected.
- **UX-07 Performance**: feature windows are created lazily and cached hidden after first close for instant reopen; total idle RAM measured and recorded.

### 8.13 Reference blue → FPM gold mapping
| Reference element | FPM token |
|---|---|
| Primary button fill (Boost, Optimize now, Scan) | `App.Accent` with `App.AccentText` (charcoal) |
| Active rail icon + label | `App.Link` label, Icon3D Gold tint, `App.AccentSoft` pill |
| Coloured metric numbers ("1.0GB", "3 apps", "9 Apps") | `App.Link` bold, tabular numerals |
| Links ("Discover more tips ›") | `App.Link` |
| Progress ring / hairline / bars | `App.AccentBar` |
| Healthy card tint (green) | `Semantic.Success.Soft` surface + `Semantic.Success.Text` |
| Window backdrop gradient (light blue) | `App.Backdrop` warm Mica / Dark `#121214` |
| Checkbox checked | `App.Accent` fill + charcoal check |

---

## 9. AI TOOLS v2 (card V8-12)

**Before:** Toolbox page with layout editor and tool tiles; Circle to Act hidden; some tools are launchers.
**Now:**
- **Tools settings expander** (O10): Circle to Act shortcut box (records keys, clear ×, conflict detection, default
  `Ctrl+Alt+Shift+Y`), Text selection toolbar toggle (default Off), **Show toolbar on the desktop** toggle + "Edit
  toolbar ›" (§10).
- **All tools** grid, 3 columns Standard / 4–6 Expanded, tiles = Icon3D + label; right-click/long-press → Pin to
  toolbar / Hide. Category filter chips: Capture · Text · Convert · System · Web.
- Existing tools kept: Circle to Act, Translate, OCR text & table, Screenshot folder, Captions, Notepad, Quick links,
  Translator, Currency converter, Weather, Image search, Calendar, Calculator.
- **New local-first tools** (each built only if it works offline or with a user-configured provider; otherwise not shown):
  | Tool | How (verify APIs by compiling) |
  |---|---|
  | **Color picker** | Region overlay reuse; read pixel from screen capture; copy HEX/RGB/HSL. |
  | **QR / barcode from screen** | Region capture → decoder library added with `dotnet add package` (check licence is GPL-compatible, record in notices). |
  | **File hash checker** | Pick/drop file → SHA-256/SHA-1/MD5, compare with pasted value (great for verifying downloads, incl. FPM's own `SHA256SUMS.txt`). |
  | **Image resize & convert** | WIC/WPF imaging: PNG/JPG/WebP-if-supported, max side, quality; writes a new file, never overwrites. |
  | **Unit converter** | Offline tables (length, mass, temperature, data size, speed). |
  | **Focus timer** | Pomodoro-style timer in the toolbar; respects quiet mode. |
  | **Text cleaner** | Paste → remove line breaks/extra spaces/case change → copy (no clipboard monitoring). |
  | **Clipboard history** | Opens Windows `Win+V` setting/page; FPM never monitors the clipboard. |
- Providers (translate, currency, weather, image search) stay user-configurable with open-in-browser fallback; keys in
  DPAPI; offline state shown.

## 10. DESKTOP TOOLBAR v2 (card V8-13; extends W3–W5, T3)

**Before:** floating toolbar with metrics and tools, edge docking, layout editor in Toolbox.
**Now (reference look O5/O6 + FPM extras):**
- **Pill (floating):** grip bar on top · **ring** (default RAM %, ring fill `App.AccentBar`, threshold text) · two stacked
  metric lines (default ↑ upload, ↓ download KB/s/MB/s, tabular) · divider · **"…"**. Click ring = Boost with the
  in-ring rocket (§7.2). Hover = tooltip with sources and last update.
- **Docked:** within 24 DIP of an edge it snaps and turns **vertical** (ring, metric 1, metric 2, divider, "…"), tucks
  ~40 % into the edge after 1.5 s idle, slides out on hover. Top/bottom edges use the horizontal pill.
- **"…" flyout** (FpmWindow-style popup, scale-in): grid of pinned tools (default: One-Click Cleanup, Screenshot,
  Notepad, Calculator, Task Manager, Open FPM) · quick toggles (Always on top, Lock position) · **Edit toolbar** · Hide.
- **Edit toolbar** (one editor, M9): two lists — *Metrics* (pick **1 ring + up to 3 lines**: RAM, CPU, GPU, disk,
  ↑/↓ network, battery %, battery time, CPU/GPU/laptop temperature) and *Tools* (any implemented tool) — toggles +
  drag reorder + preview of the pill; Reset; Export/Import (existing `toolbox.layout.json`, versioned migration).
  Unavailable metrics are listed disabled with the reason (e.g. "CPU temperature — needs hardware sensors (off)").
- Changes apply instantly (no restart), survive restart and `--toolbar-only`. Opacity, size (S/M/L), click-through
  when locked (optional), hide under fullscreen apps.
- ✔ add/remove/reorder reflected live; docked vertical capture; toolbar-only restart keeps layout; UIA names.

## 11. RESTORE v2 (card V8-15)

**Before:** drift card (default browser etc.), Undo Center lives in Settings.
**Now:** Restore page with two tabs.
- **Default settings** (reference O11): "These default settings were changed · Recommend restoring {n} items";
  expandable rows (default browser, PDF/image/mail handlers, hosts, proxy, new startup entries, Explorer/taskbar
  settings FPM itself changed via Debloat) with **Restore** (open the correct Settings page or apply FPM's own backup),
  **Keep current** (accept as new baseline), "Manual reset" group with external-link rows. Drift checked at startup +
  every 15 min (existing).
- **Undo & recovery** (M6): one timeline of everything FPM changed — cleanup runs (quarantine restore), debloat runs
  (journal undo), Android batches (snapshot restore), startup toggles, hosts block, restore points (list from
  `SystemRestore` read-only + "Open System Restore"). Filter by type/date; each entry shows what, when, size/count,
  and the one undo action available, or "Not reversible — reason".
- **Restore points**: "Create restore point now" (helper, confirmed), last restore point date; warning when System
  Protection is off with "Open System Protection settings".

## 12. AGENTS v2 (card V8-16)

**Before:** Agent Security Sandbox via Windows Sandbox `.wsb` generation; AI tool discovery for cleanup.
**Now:** "Agent management · Preview" page with three cards:
1. **Agent Security Sandbox** (reference O12): original two-cube illustration with steps ① Configure ② Deploy;
   options (folders read-only by default, network off/on, clipboard, vGPU off), **Create sandbox and deploy**; feature
   detection + guided enable via helper + reboot notice (existing).
2. **Detected AI agents & IDEs** (from `IAiToolDiscoveryService`): Antigravity, Freebuff, Omnirush, Cursor, VS Code,
   Windsurf, Claude/ChatGPT desktop, Ollama/LM Studio — per app: version, running state, cache size, startup entry,
   **Run in sandbox** (where it has a portable exe), **Clean cache** (opens Deep cleanup filtered to that app),
   cache budget (AI Workspace Guardian, recommendation-only alerts).
3. **Agent footprint report (read-only)**: which agents start with Windows, which scheduled tasks they own, which
   folders they write to (sizes only), listening local ports owned by agent processes (`GetExtendedTcpTable`),
   exported as redacted Markdown. Never reads config contents, tokens or chats.

## 13. DEBLOAT GATE & UX (card V8-17)

- Settings → **Features**: "Windows debloat" (Off), "Android debloat" (Off). Turning one on shows a one-time explainer
  (what it does, risks, undo, restore point) with **Turn on**.
- While Off: no nav item, no Apps hub row, no palette entries, `FPM.exe --debloat …` exits code 3 with
  "Windows debloat is turned off in Settings → Features." Existing journals/history stay readable in Restore → Undo.
- While On: nav item **Debloat** between Apps and AI Tools; tabs Windows / Android shown only for enabled ones.
- UX per DB-01…DB-06. Keep every existing engine, preset, CLI, journal and test.
- ✔ default-off test (settings default), CLI refusal test, UI visibility test via UIA.

## 14. SETTINGS v2 + ABOUT (card V8-18)

Reference-style collapsible groups with a search box at the top and "Reset this section" in each group:
| Group | Contents |
|---|---|
| Performance | Smart boost (on/off, RAM threshold, temp trigger, cooldown), Boost temp-file behaviour (§4), app usage tracking (local, delete history) |
| General | Start at sign-in (Run value `FPM`), restore toolbar at sign-in, close button minimizes to tray, remember last page, language (English/اردو + others available), splash on/off |
| Appearance | Theme **System**/Light/Dark, reduce motion, tips on/off, density (Comfortable/Compact) |
| Features | Windows debloat (Off), Android debloat (Off), Agents preview (On), Hardware sensors (Off; explains admin + driver; D-043), Text selection toolbar (Off) |
| Desktop toolbar | show, edit toolbar ›, dock behaviour, opacity, size, hide in fullscreen |
| Cleanup | default mode, temp age, quarantine instead of delete, quarantine retention/size, whitelist ›, schedule (scan-only default), dry-run |
| Notifications | per-type toggles, quiet hours, full-screen quiet |
| Privacy & data | what is stored, paths, retention, export, reset app data (FPM only) |
| Help | **Take the tour again**, keyboard shortcuts, open logs, Troubleshoot FPM (maintenance readiness check) |
| About & data | Activity, Diagnostics, **About** |

**About page:** emblem, "FPM", version + commit + build date, channel (Release/Debug/Portable), **Check for updates**
(GitHub Releases, user-started), licence GPL-3.0-or-later with "View licence", **Third-party notices** viewer (from
`THIRD_PARTY_NOTICES.md` embedded), credits (Win11Debloat MIT, UAD GPL-3.0), links (Repository, Report an issue,
Releases, Security policy), disclaimer "Not affiliated with Microsoft or Google. Use at your own risk."

## 15. FIRST-RUN GUIDED TOUR + HELP (card V8-19)

**Before:** one-page onboarding with settings choices only.
**Now:** two parts, both skippable and replayable (Settings → Help).
1. **Welcome (existing page, kept):** theme (System preselected), coexistence note, toolbar opt-in, schedule choice,
   privacy summary — then "Show me around" / "Skip".
2. **Coach-mark tour** (overlay with a spotlight cut-out, 7–9 steps, `Next/Back/Skip`, step dots, Esc exits, keyboard
   and screen-reader friendly, reduced-motion = no spotlight animation): Boost · Health check · Deep cleanup (explains
   review-before-delete) · Storage · Apps/Process · AI Tools & desktop toolbar · Restore & Undo · Settings → Features
   (where Debloat is) · `Ctrl+K`. Optional final step "Pin FPM to taskbar" (user-prompted API if verified, else how-to).
- Tour targets are named anchors (`TourAnchor` attached property); if an anchor is not visible (compact mode, feature
  off) the step is skipped, never pointing at nothing.
- **Contextual help:** "?" in every page header opens a short help sheet for that page. **What's new** sheet once
  after an update (from `CHANGELOG.md` section of that version).

## 16. TROUBLESHOOT (new; card V8-14)

Protection → **Troubleshoot ›** opens a portrait window with category cards. Every fix: explains → shows exactly what
will run → confirm → run (helper if elevated) → verify → log → result. Only typed commands; no `cmd /c`, no scripts.
| Category | Fixes (typed) | Elevation |
|---|---|---|
| Internet | Diagnose (existing network test), Flush DNS, Renew IP, Reset Winsock (reboot notice), Open Windows network troubleshooter page | Winsock: helper |
| Windows Update | Show last error/status, Clear update download cache (existing rule via approval), Restart update services | helper |
| Microsoft Store apps | Reset Store cache (`wsreset.exe`), re-register is **not** offered | none |
| Taskbar & Explorer | Restart Explorer, rebuild icon/thumbnail cache (existing) | none |
| System files | **Check** `sfc /verifyonly` → offer **Repair** `sfc /scannow`; `DISM /Online /Cleanup-Image /ScanHealth` → offer `/RestoreHealth` (long, cancellable, progress from output) | helper |
| Audio / Bluetooth / Printer | Restart the relevant service (`Audiosrv`, `bthserv`, `Spooler`) with confirm; open the matching Settings page | helper |
| Disk | Analyze (read-only optimize status), open Optimize Drives; `chkdsk` scan-only `/scan` online, never `/f /r` silently | helper |
| FPM itself | Maintenance readiness check (existing), reset toolbar position, rebuild FPM caches, open logs, export diagnostic bundle (redacted) | none |
New helper commands (closed set, validated): `RunSfc(VerifyOnly|ScanNow)`, `RunDism(ScanHealth|RestoreHealth)`,
`RestartService(Audiosrv|bthserv|Spooler|wuauserv|bits)`, `ChkdskScan(volume)`. Legacy `msdt` troubleshooters are
deprecated by Windows — do not use them. Each fix has a unit test for argument building and a refusal test.

---

## 17. INSTALLER PIPELINE (card V8-02 — do early; the owner asked for it to be run and verified)

### 17.1 Inspect first (record results in `AGENT_STATE.md`)
Read `app/src/PCManager/PCManager.csproj`, the helper `.csproj`, `Directory.Build.props`, `app/global.json` and the
current `installer/FPM.iss`. Record: `AssemblyName` (expected `FPM`), version source, `TargetFramework`
(`net8.0-windows…`), `ApplicationIcon` path, helper exe name, **the existing AppId GUID** (copy verbatim; never generate
a new one), and anything `[Code]` already does (graceful `--exit`, migration note, user-data prompt) — keep it.

### 17.2 Two findings to fix
1. **Version.** BUILD_STATUS shows FPM built as `3.23.3.0`, which is Microsoft PC Manager's version (v7 §3 forbids
   using it). Set FPM's own version **once** in `Directory.Build.props` (`<Version>1.0.0</Version>` for the first
   public release unless the owner picks another) and let every artifact read it.
   **Upgrade risk:** a machine may already have the `3.23.3.0` build installed, and `1.0.0` compares as *older*.
   Inno Setup does not block the downgrade, but check three places: (a) the app's update check must not offer
   "3.23.3" as newer — compare only against GitHub Release tags, and treat an installed 3.23.3.x as a pre-1.0
   development build; (b) settings/migration code must not key behaviour on the version number going down;
   (c) the installer keeps the same AppId so the upgrade replaces the old Add/Remove Programs entry instead of
   adding a second one.
2. **Installer size 380 MB / portable 360 MB.** Likely cause to check: publishing into `publish\` while earlier outputs
   (`publish\installer\*.exe`, `publish\*.zip`) sit in the same tree, so `[Files] Source: publish\*` with
   `recursesubdirs` packs old installers/zips. Fix: publish into a **dedicated, freshly cleaned `publish\app\`**, outputs
   only in `installer-output\`, drop `*.pdb`. List the 30 largest files in the payload and record the real sizes
   before/after. Do not claim a target size you did not measure.
3. **Silent install "exit 0, nothing installed".** The setup stub elevates via UAC; from a non-interactive agent shell
   the elevated child cannot start, and the stub's exit code is not the child's. Re-test with logging (§17.5).

### 17.3 `build-installer.ps1` (repo root) — reference implementation; verify every path before relying on it
```powershell
#requires -Version 5.1
[CmdletBinding()]
param(
    [string]$Configuration = 'Release',
    [string]$Runtime = 'win-x64',
    [switch]$SkipTests,
    [switch]$Portable
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root       = $PSScriptRoot
$publishDir = Join-Path $root 'publish\app'
$outputDir  = Join-Path $root 'installer-output'
$iss        = Join-Path $root 'installer\FPM.iss'
$appProj    = Join-Path $root 'app\src\PCManager\PCManager.csproj'
$testProj   = Join-Path $root 'app\tests\PCManager.Tests\PCManager.Tests.csproj'
$helperProj = Get-ChildItem (Join-Path $root 'app\src') -Recurse -Filter '*Helper*.csproj' | Select-Object -First 1
if (-not $helperProj) { throw 'Helper project not found under app\src.' }

# Never kill the owner's FPM; ask them to close it.
$running = @(Get-Process -Name 'FPM', 'FPM.Helper' -ErrorAction SilentlyContinue)
if ($running.Count -gt 0) { throw "Close FPM first (PID $($running.Id -join ', ')). This script never ends it." }

function Find-Iscc {
    $cmd = Get-Command 'ISCC.exe' -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $candidates = [System.Collections.Generic.List[string]]::new()
    $candidates.Add((Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'))
    $candidates.Add((Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'))
    $candidates.Add((Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'))
    $keys = @(
        'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 6_is1',
        'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 6_is1',
        'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup 6_is1')
    foreach ($k in $keys) {
        $item = Get-ItemProperty -Path $k -ErrorAction SilentlyContinue
        if ($item -and $item.PSObject.Properties['InstallLocation']) {
            $candidates.Add((Join-Path $item.InstallLocation 'ISCC.exe'))
        }
    }
    foreach ($c in $candidates) { if ($c -and (Test-Path $c)) { return $c } }
    throw 'ISCC.exe not found. Install Inno Setup 6 (winget install --id JRSoftware.InnoSetup -e) and rerun.'
}

Write-Host '== 1/6 Clean'
foreach ($d in @($publishDir, $outputDir)) { if (Test-Path $d) { Remove-Item $d -Recurse -Force } }
New-Item -ItemType Directory -Force -Path $publishDir, $outputDir | Out-Null

Write-Host '== 2/6 Version'
$version = (& dotnet msbuild $appProj -getProperty:Version "-p:Configuration=$Configuration" | Out-String).Trim()
if (-not $version) { throw 'Could not read <Version> (set it in Directory.Build.props).' }
Write-Host "Version $version"

if (-not $SkipTests) {
    Write-Host '== 3/6 Tests'
    & dotnet test $testProj -c $Configuration -nodeReuse:false
    if ($LASTEXITCODE -ne 0) { throw "Tests failed ($LASTEXITCODE)." }
}

Write-Host '== 4/6 Publish (self-contained, no single file)'
foreach ($p in @($appProj, $helperProj.FullName)) {
    & dotnet publish $p -c $Configuration -r $Runtime --self-contained true `
        -p:PublishSingleFile=false -p:PublishReadyToRun=true -o $publishDir -nodeReuse:false
    if ($LASTEXITCODE -ne 0) { throw "Publish failed for $p ($LASTEXITCODE)." }
}
foreach ($exe in 'FPM.exe', 'FPM.Helper.exe') {
    if (-not (Test-Path (Join-Path $publishDir $exe))) { throw "$exe missing from $publishDir." }
}
Get-ChildItem $publishDir -Recurse -Filter '*.pdb' | Remove-Item -Force
$payloadMb = [math]::Round(((Get-ChildItem $publishDir -Recurse -File | Measure-Object Length -Sum).Sum / 1MB), 1)
Write-Host "Payload $payloadMb MB"

Write-Host '== 5/6 Compile installer'
$iscc = Find-Iscc
& $iscc "/DAppVersion=$version" "/DPublishDir=$publishDir" "/O$outputDir" $iss
if ($LASTEXITCODE -ne 0) { throw "ISCC failed ($LASTEXITCODE)." }
$setup = Join-Path $outputDir "FPM-Setup-$version.exe"
if (-not (Test-Path $setup)) { throw "Expected $setup was not produced." }

if ($Portable) {
    $flag = Join-Path $publishDir 'portable.flag'
    Set-Content -Path $flag -Value 'FPM portable' -Encoding ascii
    Compress-Archive -Path (Join-Path $publishDir '*') -DestinationPath (Join-Path $outputDir "FPM-portable-$version.zip")
    Remove-Item $flag
}

Write-Host '== 6/6 Checksums'
$sums = Get-ChildItem $outputDir -File | Where-Object Extension -in '.exe', '.zip' | ForEach-Object {
    '{0}  {1}' -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant(), $_.Name }
Set-Content -Path (Join-Path $outputDir 'SHA256SUMS.txt') -Value $sums -Encoding ascii
Get-ChildItem $outputDir -File | Format-Table Name, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 1) } }
Write-Host "OK: $setup"
```
`.gitignore` must contain `publish/` and `installer-output/` (verify with `git check-ignore -v`).

### 17.4 `installer/FPM.iss` — required shape (edit the existing file; keep its AppId and `[Code]`)
```ini
#ifndef AppVersion
  #define AppVersion "0.0.0-dev"
#endif
#ifndef PublishDir
  #define PublishDir "..\publish\app"
#endif
#define AppUrl "https://github.com/farmanullah1/Farmanullah-PC-Manager"

[Setup]
AppId={{EXISTING-GUID-COPIED-VERBATIM}
AppName=FPM
AppVersion={#AppVersion}
AppVerName=FPM {#AppVersion}
AppPublisher=Farmanullah
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
; VersionInfoVersion must be numeric x.y.z(.w); Inno treats a trailing ';' text as part of the value, so keep comments on their own line
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\FPM
DefaultGroupName=FPM
DisableProgramGroupPage=no
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\installer-output
OutputBaseFilename=FPM-Setup-{#AppVersion}
SetupIconFile=<verified path to fpm.ico>
UninstallDisplayIcon={app}\FPM.exe
UninstallDisplayName=FPM
WizardStyle=modern
WizardImageFile=<existing yellow wizard image>
WizardSmallImageFile=<existing yellow small image>
LicenseFile=..\LICENSE
Compression=lzma2/ultra64
SolidCompression=yes
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "startup"; Description: "Start FPM when I sign in"; Flags: unchecked
Name: "toolbar"; Description: "Show the desktop toolbar when I sign in"; Flags: unchecked

[Files]
Source: "{#PublishDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\FPM"; Filename: "{app}\FPM.exe"; AppUserModelID: "FPM.Desktop.8A4F2C1E"
Name: "{autodesktop}\FPM"; Filename: "{app}\FPM.exe"; Tasks: desktopicon; AppUserModelID: "FPM.Desktop.8A4F2C1E"

[Run]
Filename: "{app}\FPM.exe"; Description: "{cm:LaunchProgram,FPM}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
Filename: "{app}\FPM.exe"; Parameters: "--exit"; Flags: runhidden waituntilterminated; RunOnceId: "StopFPM"
```
- **Startup/toolbar tasks:** do not write HKCU from an elevated setup (it may be a different account). Write the ticked
  choices to `{app}\install-choices.json`; on first launch FPM reads it once and applies them **for the signed-in user**
  through its own `AppStartupService`/toolbar settings, then records that they were applied in the user's settings.
- Finish page note: "To pin FPM, right-click it in Start → Pin to taskbar."
- Uninstall keeps the existing user-data question (default **No**) and never touches Microsoft PC Manager.

### 17.5 Verify (record each line in `BUILD_STATUS.md`)
1. `powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Portable` → exits 0; prints the installer,
   portable zip and `SHA256SUMS.txt`; payload size recorded.
2. **Per-user silent (agent can run, no UAC):** `Start-Process installer-output\FPM-Setup-<v>.exe -ArgumentList
   '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/CURRENTUSER',"/LOG=$env:TEMP\fpm-setup.log" -Wait -PassThru` →
   ExitCode 0, `%LOCALAPPDATA%\Programs\FPM\FPM.exe` exists, uninstall key under HKCU `…\Uninstall\{AppId}_is1` has
   DisplayName/DisplayVersion/DisplayIcon/Publisher. Launch → `--exit` → silent uninstall (`unins000.exe /VERYSILENT`)
   → folder and key gone.
3. **All-users (owner runs from an elevated terminal):** same with `/ALLUSERS` → `C:\Program Files\FPM`, HKLM key,
   Start menu + desktop shortcuts with the AUMID.
4. **Upgrade from the 3.23.3.0 build (per-user; agent can run):** install the old `FPM-Setup-3.23.3.0.exe` with
   `/CURRENTUSER` (or reuse an existing install), change one setting, then install the new build the same way.
   Pass when: exactly **one** FPM entry in Add/Remove Programs with the new version; old files replaced; the changed
   setting survives; the update check does not offer 3.23.3 as an update; the app starts and `--exit` works.
   If the old installer is not available, record this row as open — never fake it.
5. Coexistence with Microsoft PC Manager, Windows 10 + 11, all-users upgrade — owner-run rows; mark open if not run.

---

## 18. README, ABOUT, DESCRIPTION, TOPICS, RELEASE (cards V8-22, V8-23)

**README.md structure** (open-source style; every claim true for the shipped build; real screenshots only):
1. Centered logo (`docs/images/logo.svg`), **FPM**, one-line description, badges: latest release, downloads, licence
   GPL-3.0, CI status, platform Windows 10 | 11, .NET 8.
2. Hero screenshot pair (`<picture>` Light/Dark) of Home at 460×680.
3. Table of contents.
4. **Features** grouped like the app: Home & Boost · Health check · Deep cleanup & One-Click · Storage · Apps & Process ·
   Memory · Protection & Troubleshoot · AI Tools & Desktop toolbar · Restore & Undo · Agents · Debloat (opt-in) ·
   Android debloat (opt-in) · Privacy (no telemetry).
5. **Screenshots** gallery (3-column table): Home Light/Dark, Health check running + result, Deep cleanup review +
   report, Process, Storage, Disk analysis, Toolbar floating + docked, Debloat Windows, Android, Settings, installer wizard.
6. **Install**: download `FPM-Setup-x.y.z.exe` from Releases → run → choose "for all users" or "only for me"; verify
   with `Get-FileHash` against `SHA256SUMS.txt`; SmartScreen note (unsigned build → More info → Run anyway, or wait for
   signing); silent install switches; portable zip; uninstall.
7. **Quick start** (5 steps mirroring the tour) · **Safety model** · **Build from source** (exact commands +
   `build-installer.ps1`) · **Project structure** · **Contributing** · **Roadmap** · **FAQ/Troubleshooting** ·
   **Privacy** · **Licence** · **Acknowledgements** (Win11Debloat MIT, UAD GPL-3.0) · **Disclaimer** (not affiliated with
   Microsoft or Google; works alongside Microsoft PC Manager).

Screenshots: produce with the dev-only capture mode (`--screenshot <page> <theme> <width>` or PrintWindow), < 300 KB
each, `docs/images/`, alt text. Missing captures are listed as missing — **never mock them**.

**GitHub description (≤ 350):** `FPM — free, open-source Windows 10/11 PC manager: Boost, Health check, safe review-first
cleanup (AI IDEs, dev tools, browsers, Windows), storage & RAM insights, desktop toolbar with live stats, Troubleshoot,
and opt-in Windows & Android debloat. Local-first, no telemetry.`
**Topics:** `windows`, `windows-11`, `windows-10`, `pc-manager`, `system-optimizer`, `cleaner`, `disk-cleanup`, `debloat`,
`android-debloat`, `adb`, `privacy`, `system-monitor`, `wpf`, `dotnet`, `csharp`, `fluent-design`, `open-source`, `gpl-3`.
**Website:** the Releases page. **Social preview:** existing 1280×640 banner.
Commands are printed for the owner; run `gh repo edit` only after explicit confirmation (FreeBuff 05 R6).

**Release v1.0.0:** `CHANGELOG.md` section → tag `v1.0.0` → `release.yml` builds, tests, runs `build-installer.ps1`,
uploads `FPM-Setup-1.0.0.exe`, `FPM-portable-1.0.0.zip`, `SHA256SUMS.txt`, release notes from the changelog. Push/tag
**only after the owner confirms** (Q-05). Release notes include install steps and the SmartScreen note.

---

## 19. TASK CARDS v8.1 (in order; one per session; add this wave to `docs/readiness/PHASE2_PLAN.md`)

Every card's Definition of Done = FreeBuff 00 §4 (build 0/0, tests green, Light **and** Dark, 360/460/640/1280,
reduced motion, keyboard + automation names, tokens only, real data, CHANGELOG, commit) **plus** the ✔ lines of the
items it names. Owner-runtime checks that cannot be run are written as open, never as passed.

| ID | Card | Reads | Done when |
|---|---|---|---|
| **V8-00** | Re-baseline: gates green, reconcile §2 with code, mark §8 items already DONE, confirm §19.1 paths, add V8 wave to PHASE2_PLAN | §2, §8, §19.1 | state table and path map match the code |
| **V8-01** | REA v2 observation pass + `docs/dev/POPUP_SPECS.md` | §6 | audit v2 rows written; NOT TESTABLE rows cite §6.2 |
| **V8-02** | Installer pipeline: version fix, `build-installer.ps1`, `FPM.iss` update, size fix, per-user silent + upgrade verify | §17 | script exits 0; per-user install/upgrade/uninstall verified; sizes recorded |
| **V8-03a** | Window 460×680 default, breakpoints 440/641/960, 64 DIP rail, label wrap + tooltip | §4, SH-01, SH-02 | captures at 360/460/640/1280; no clipped labels |
| **V8-03b** | Theme = System (live follow, DWM title bar, tray icon swap); surface rhythm; blue→gold mapping | SH-03, SH-04, §8.13 | Windows mode change reflected < 1 s; contrast script green |
| **V8-03c** | Title-bar search icon → palette; feature-window titles; remember last page | SH-05…07 | UIA names; setting round-trip test |
| **V8-04** | `FeatureWindow` framework + window registry + palette/tray routes | §7.6 | single instance, geometry memory, survives hidden main window (tests) |
| **V8-05** | Rocket-in-button Boost + temp-file consent change (closes U7 leftovers) | §7.2, §4 | state/visual tests; reduced-motion, error and cancel captures |
| **V8-06a** | `HealthCheckRunner`: 7 stages over existing services, cancel → Incomplete, result model (no UI) | §7.1 | tests with fakes: order, cancel, Unavailable stage; runner references no delete API |
| **V8-06b** | Health check window, running state: header, hairline, Level-1 illustration, chips, checklist | §7.1 | running/cancelled captures, both themes, reduced motion |
| **V8-06c** | Result cards, report tab, Optimize now → Deep cleanup review, Home card | §7.1, M5 | Optimize never deletes before Confirm (test); cards update after a verified run |
| **V8-06d** | *(optional)* Level-2 isometric illustration | §7.1 | owner approves capture, otherwise skipped |
| **V8-07** | Process window with Memory tab | §7.4, M4 | End = graceful → confirm → End task; protected-list tests |
| **V8-08a** | Deep cleanup window shell, mode chooser → profiles, scan wiring, every entry point redirected | §7.3, M1 | Home/Storage/tray/toolbar/palette/Health check open the same window (UIA) |
| **V8-08b** | Grouped review (categories, tiers, stable #), sticky selection bar, command box, confirm sheet | §7.3 | parser/approval tests unchanged and green; keyboard selection works |
| **V8-08c** | Report (freed, before/after, skipped reasons), Undo link, Advanced tab = Cleanup Center, row dissolve | §7.3 | report figures come from re-measurement (test) |
| **V8-09** | Startup window | §7.5 | toggles + undo toast; "New" baseline test |
| **V8-10a** | Storage page rows + drive card in reference order; new FPM rows | ST-01…03 | every row routes correctly; captures |
| **V8-10b** | Disk analysis window: Map · Treemap · Growth · Drive health (moves existing cards, L11) | M2 | old cards redirect; tabs load lazily |
| **V8-10c** | Files window: Downloads · Large files · Duplicates, one selection bar, Recycle Bin review | M3, ST-04…06 | Recycle Bin only; never the last duplicate (existing tests green) |
| **V8-11** | Apps v2: hub, Deep uninstall window, app details, App updates spike | AP-01…04 | winget absent → honest Unavailable; no auto-update |
| **V8-12** | AI Tools v2 + new local tools + Circle to Act verification | §9 | each new tool works offline or is not shown |
| **V8-13a** | Toolbar pill redesign (grip, ring, two metric lines, divider, "…"); ring click = Boost | §10 | capture vs §6.2 O5; ring Boost works with main window hidden |
| **V8-13b** | Vertical edge dock + tuck/slide-out; top/bottom stay horizontal | §10 | left/right docked captures; fullscreen hide still works |
| **V8-13c** | "…" flyout + single "Edit toolbar" editor (1 ring + ≤ 3 lines, tools, preview), layout file migration | §10, M9 | live add/remove/reorder; toolbar-only restart keeps layout; migration test |
| **V8-14a** | Protection rows in reference order, inline scan progress, status banner | PR-01…03 | captures; banner names the real item |
| **V8-14b** | Helper: `RunSfc`, `RunDism`, `RestartService`, `ChkdskScan` typed commands + validation | §16 | argument and refusal tests per command; unknown values rejected |
| **V8-14c** | Troubleshoot window: categories, explain → preview → confirm → run → verify → log | §16 | every fix confirmed and logged; declined UAC shows SKIPPED_ELEVATION |
| **V8-15** | Restore v2: Default settings + Undo & recovery timeline + restore points | §11, M6 | every timeline entry shows its real undo or the reason |
| **V8-16** | Agents v2: sandbox, detected agents, footprint report | §12 | report redacted; no config/token reads (test) |
| **V8-17** | Debloat gate (default Off) + guided Debloat UX | §13, DB-01…06 | default-off, CLI refusal and visibility tests |
| **V8-18** | Settings v2 (search, groups, reset section) + About page | §14 | search finds every setting; About shows real version/commit |
| **V8-19** | Guided tour + contextual help + What's new | §15 | tour skips hidden anchors; replay from Settings |
| **V8-20** | Tray, notifications, palette entries for all new windows; Feedback polish | UX-06, FB-01 | every window reachable from palette + tray where listed |
| **V8-21** | Visual/accessibility QA matrix; closes U8–U11 captures; contrast; DPI 100–200 % | §8 | `docs/dev/UI_QA_v8.md` with real captures and open items |
| **V8-22** | README v2, screenshots, About text, description/topics commands | §18 | README links resolve; no mocked images |
| **V8-23** | Release v1.0.0 (owner-confirmed): tag, CI release, download-and-install check from the Release page | §17.5, §18 | Release has setup + portable + checksums; install from download verified |

**Sizing rule:** if a card still cannot finish in one session, stop at a green build, record the split
(`V8-06a1`, `V8-06a2` …) in `AGENT_STATE.md`, and continue next session. Never leave the tree red.

### 19.1 File-location map (where new code goes)

Project folders are the ones that already exist (AGENT_STATE shows `app/src/Core/…` and `app/src/PCManager/…`);
**V8-00 confirms the real folder of each project and corrects this table in `AGENT_STATE.md`** before any card adds
files. Use the existing sub-folders and namespaces; create only the folders named here. Every file < 400 lines;
split XAML into partial user controls under the window's folder.

| Feature | Core (models, rules — no WPF) | Services (I/O, Windows APIs) | ViewModels | Shell (`PCManager`) | Tests |
|---|---|---|---|---|---|
| Feature-window framework | `Windows/FeatureWindowKey.cs` | — | `Windows/FeatureWindowRegistry.cs` | `Controls/FeatureWindow.cs`, `Services/FeatureWindowService.cs` | `FeatureWindowRegistryTests` |
| Boost rocket | `Boost/` (existing state machine) | existing | existing `BoostViewModel` | `Controls/Boost/BoostButton.xaml(.cs)` (inside existing `BoostAnimationHost`) | `BoostVisualStateTests` |
| Health check | `HealthCheck/HealthStage.cs`, `HealthCheckResult.cs`, `UsageTraceRule.cs` | `HealthCheck/HealthCheckRunner.cs`, `UsageTraceScanner.cs` | `HealthCheck/HealthCheckViewModel.cs`, `HealthResultCardViewModel.cs` | `Views/HealthCheck/HealthCheckWindow.xaml`, `RunningView.xaml`, `ResultView.xaml`, `ReportView.xaml` | `HealthCheckRunnerTests`, `UsageTraceScannerTests` |
| Process | — | existing process/memory services | `Process/ProcessWindowViewModel.cs` | `Views/Process/ProcessWindow.xaml`, `AppsTab.xaml`, `BackgroundTab.xaml`, `MemoryTab.xaml` (hosts existing Memory view) | `ProcessWindowViewModelTests` |
| Deep cleanup | `Cleanup/CleanupMode.cs` (maps to existing profiles) | existing coordinator | `Cleanup/DeepCleanupViewModel.cs`, `CleanupGroupViewModel.cs` | `Views/Cleanup/DeepCleanupWindow.xaml`, `ReviewView.xaml`, `ConfirmSheet.xaml`, `ReportView.xaml` | `DeepCleanupViewModelTests` |
| Startup | — | existing startup services | `Startup/StartupWindowViewModel.cs` | `Views/Startup/StartupWindow.xaml` | `StartupWindowViewModelTests` |
| Storage windows | — | existing map/growth/drive/files services | `Storage/DiskAnalysisViewModel.cs`, `FilesWindowViewModel.cs` | `Views/Storage/DiskAnalysisWindow.xaml`, `FilesWindow.xaml` (+ one partial per tab) | `FilesWindowViewModelTests` |
| Apps | `Apps/AppUpdateCandidate.cs` | `Apps/WingetService.cs` | `Apps/DeepUninstallViewModel.cs`, `AppDetailsViewModel.cs`, `AppUpdatesViewModel.cs` | `Views/Apps/DeepUninstallWindow.xaml`, `AppDetailsSheet.xaml` | `WingetParserTests` (recorded fixtures) |
| AI tools | `Tools/UnitTables.cs`, `Tools/TextCleaner.cs` | `Tools/ColorPickerService.cs`, `FileHashService.cs`, `ImageConvertService.cs`, `QrDecodeService.cs` | `Tools/<Tool>ViewModel.cs` | `Views/Tools/<Tool>Window.xaml` | one test class per tool |
| Toolbar v2 | `Toolbar/ToolbarLayout.cs` (versioned) | existing layout service + migration | `Toolbar/ToolbarEditorViewModel.cs` | `Views/Toolbar/ToolbarPill.xaml`, `ToolbarDocked.xaml`, `ToolbarFlyout.xaml`, `ToolbarEditorWindow.xaml` | `ToolbarLayoutMigrationTests` |
| Troubleshoot | `Troubleshoot/TroubleshootFix.cs` | `Troubleshoot/TroubleshootService.cs` | `Troubleshoot/TroubleshootViewModel.cs` | `Views/Troubleshoot/TroubleshootWindow.xaml` | `TroubleshootServiceTests` |
| Helper commands | `Helper/HelperCommand` (extend the existing closed enum + request types) | — | — | — | `HelperCommandValidationTests` (in the existing helper test file if one exists) |
| Restore v2 | `Restore/UndoEntry.cs` | `Restore/UndoTimelineService.cs` (reads existing journals) | `Restore/RestoreViewModel.cs` | `Views/Restore/DefaultsTab.xaml`, `UndoTab.xaml` | `UndoTimelineServiceTests` |
| Agents v2 | `Agents/AgentFootprint.cs` | `Agents/AgentFootprintService.cs` | `Agents/AgentsViewModel.cs` | `Views/Agents/` (existing page split into cards) | `AgentFootprintServiceTests` |
| Debloat gate | `Settings/FeatureFlags.cs` | existing settings service | existing Debloat/Shell VMs read flags | existing nav + Debloat views | `FeatureFlagTests`, `DebloatCliGateTests` |
| Settings / About | `Settings/SettingDescriptor.cs` (searchable index) | `About/BuildInfoService.cs` | `Settings/SettingsSearchViewModel.cs`, `About/AboutViewModel.cs` | `Views/Settings/` groups as partials, `Views/About/AboutView.xaml` | `SettingsSearchTests`, `BuildInfoTests` |
| Tour & help | `Tour/TourStep.cs` | — | `Tour/TourViewModel.cs` | `Controls/Tour/TourOverlay.xaml`, `TourAnchor.cs` (attached property), `Views/Help/` | `TourStepSkippingTests` |
| Installer | — | — | — | — | repo root `build-installer.ps1`, `installer/FPM.iss`, `installer-output/` (ignored) |

Rules: Core never references WPF; Services never reference ViewModels; scanners (incl. `UsageTraceScanner`) stay in
the read-only scanner namespace covered by the existing "scanner has no delete API" reflection test — extend that test
to include the new scanners. New UI strings go to the existing English/Urdu `.resx` files.

**Owner decisions still open (ask once, do not block other cards):** D-043 hardware sensors driver; Q-05 push/signing;
first public version number (default 1.0.0); whether "Restore agents" means one combined section (default: two).

---

## 20. ACCEPTANCE CHECKLIST v8 (adds to v7 §22; report each line with evidence)

**Look & flow**
- [ ] First run opens at 460×680 DIP in Standard layout; System theme followed live; rail labels never clip.
- [ ] Home, Protection, Storage, Apps, AI Tools, Restore, Agents, Settings follow the reference structure (§6.2) in gold;
      no Microsoft art, strings or icons (L12).
- [ ] Health check, Process, Deep cleanup, Startup, Disk analysis, Files, Troubleshoot open as feature windows with
      min/max/close, remembered geometry, single instance.
- [ ] Boost rocket animation stays inside the button; reduced-motion/none variants verified.

**Features**
- [ ] Health check runs 7 stages with Cancel → Incomplete; Optimize now goes through review → Confirm → verified report.
- [ ] Every merged section (M1–M9) has a chooser/tabs, and every old entry point still works or redirects (L11).
- [ ] Toolbar: pill + vertical dock + "…" flyout; metrics and tools editable live; unavailable items disabled with reason.
- [ ] Troubleshoot fixes are typed, confirmed, logged, and tested for argument building and refusal.
- [ ] Restore → Undo & recovery lists every FPM change with its real undo path.
- [ ] Debloat invisible and CLI-refused until enabled; enabled flow is guided with diff review and undo.
- [ ] Guided tour runs on first launch, can be skipped and replayed; contextual help on every page.
- [ ] Settings searchable with reset per section; About shows real version/commit/licence/notices.

**Release**
- [ ] `build-installer.ps1` produces setup + portable + `SHA256SUMS.txt` from a clean tree; FPM's own version everywhere.
- [ ] Per-user silent install/uninstall verified; all-users install verified by the owner or listed open.
- [ ] README has real screenshots, install steps, safety model, credits, disclaimer; description and topics applied
      only after owner confirmation; GitHub Release published only after owner confirmation.

**Final rule (unchanged):** safety first, then measured data, then explicit approval, then verified execution, then
polish. If the code cannot prove an item is safe, it reports it and skips it.

**Begin with card V8-00.**
