# FPM — MASTER PLAN & BUILD PROMPT v8.2
### Microsoft-PC-Manager look and flow (in solar gold) · windows vs in-app pages (screenshot-verified) · merged sections · Troubleshoot · Restore & Agents v2 · Debloat gate · guided tour · installer pipeline (`installer.iss`) · open-source release

Merges and supersedes for the topics it covers: `FPM_Master_Plan_v8.1.md`, `FPM_Master_Plan_v7.md`, `FPM_Master_Prompt_v6.md`,
`docs/freebuff/FPM_FreeBuff_00…05_*.md` and the owner requests of 2026-11-29 (including the 15 reference screenshots).

**What v8.2 changes vs v8.1**
1. **Process management and Startup are in-app pages with a title-bar back arrow, not windows** — the owner's screenshots show it that way (§6.2 O9/O10). Every sub-page gets an optional **Pop-out** (FPM extra). Health check stays a landscape window (O3/O4). §6.3 is the single presentation table; v8.1 §7.4/§7.5 contradicted its own §6.2.
2. **Installer script is root `installer.iss`** (the owner named it), replacing `installer/FPM.iss` via `git mv` + reference sweep; AppId copied verbatim (§17).
3. **Ready-to-paste prompt pack** for FreeBuff (§0.2) and a per-card prompt template (§0.3).
4. **Screenshot reference sheet** (§6.2–§6.5): full anatomy of every captured screen, label policy, list of screens that still need REA, and where the owner puts the screenshots.
5. New open question **Q-H** ("Circle to Act" is a Microsoft feature name) and a note that Microsoft's main window has **no maximize** while FPM keeps it (owner spec).
6. Card list adjusted (V8-04, V8-07, V8-09) and V8-01 narrowed to the screens not yet observed.
7. **Gap fixes (2026-11-29 audit):** §3.1 carried-requirements table (splash, 3D icons incl. Memory, toolbar, virtual desktops, sensors, debloat…), §3.2 status of the earlier `FPM_FreeBuff_v8_00…03` files, cards V8-00b/00c/00d, V8-13d, V8-21a…21d that v8.2 had dropped, §19.3 `.gitignore` audit, "Delete selected" wording restored, size-rule deviations listed in §5.

**Precedence:** v8.2 → `docs/freebuff/FPM_FreeBuff_v8_00…03` (only where §3.2 says *still valid*) → FreeBuff 00–05 → v7 → v6. Anything v8.2 does not mention stays exactly as the older file says
(safety laws, cleanup engine, helper, debloat engine, Android engine, tokens, gates).

---

## 0. HOW TO USE THIS FILE (agent: read §0–§5, then only your current card)

### 0.1 Rules for the agent (they matter most)
1. One card per session. Files < 400 lines. Build `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`
   → **0 warnings / 0 errors**, then tests, `tools/lint-xaml.ps1` (ratchet never raised), `tools/contrast-check.ps1`,
   `IconGen --check`. Paste the last lines into `AGENT_STATE.md`. Never claim success without output.
2. Stop `FPM.exe` before building, but **never close an owner-started `FPM.exe --toolbar-only` to force a capture** —
   ask the owner, or record the capture as open.
3. Context > 70 % → write the handoff and stop. Never leave the tree red.
4. Every "Before" line in §8 came from `AGENT_STATE.md` / `BUILD_STATUS.md`. **Verify it against the code first.** If the
   code already does the "Now", mark it DONE with evidence instead of rebuilding.
5. Evidence is real: build output, test counts, UIA probes, PrintWindow captures. What was not checked is written down.
6. Never invent APIs, paths, package versions or numbers. Never copy Microsoft code, art, icons or marketing text (L12).
   Never remove an FPM-original feature (L11). Never push, tag, rename the repo or change signing without the owner.

### 0.2 Paste-ready prompts (give FreeBuff exactly one of these per session)

**A — Start / continue a card**
> Read `AGENTS.md`, then `FPM_Master_Plan_v8.2.md` §0–§5. Find the first card in §19 that `AGENT_STATE.md` does not mark
> DONE. Read only that card and the sections it links. Verify its "Before" lines in the code, then build the "Now" to the
> Definition of Done (§19 header + the ✔ lines of the items it names). Update `AGENT_STATE.md`,
> `docs/readiness/PROGRESS_LOG.md` and `CHANGELOG.md`, commit with a conventional message, and stop. Do not start a second
> card. Do not push. If something is blocked, write the blocker in `AGENT_STATE.md` and stop.

**B — Resume after a context reset**
> Read `AGENTS.md` and `AGENT_STATE.md` (the "Current card" and "Last handoff" blocks). Run the build and tests to confirm
> the tree is green. Continue exactly at the handoff's "next step". When the card meets its Definition of Done, finish as
> in prompt A.

**C — Evidence-only pass (no new code)**
> Read `FPM_Master_Plan_v8.2.md` §19 and `docs/readiness/PROGRESS_LOG.md`. For card `<ID>` re-run the gates and the runtime
> checks its ✔ lines require (UIA probe, PrintWindow captures at 360/460/640/1280 in Light and Dark). Append what passed and
> what could not be checked. Change no source files.

**D — Screenshot comparison (owner's reference images)**
> The owner's reference screenshots are in `reference/screenshots/` (git-ignored, never commit or embed them). Capture the
> matching FPM screen with the dev capture mode, put both side by side in `artifacts/compare/`, and list differences in
> layout, spacing, row structure, states and flow. Do **not** list colour differences (gold replaces blue) and do **not**
> copy any Microsoft text or art. Write the differences into `docs/dev/POPUP_SPECS.md` as FPM's own spec and fix them.

### 0.3 Per-card prompt template (the agent writes this into `AGENT_STATE.md` at card start)
```
Card: <ID> — <title>
Items: <SH-01, HM-03, …>            Sections read: <§…>
Before (verified in code): <1–3 lines with file paths>
Plan: <numbered steps, each ≤ 1 file or 1 behaviour>
Files to add/change: <paths from §19.1>
Tests to add: <names>
Gates: build 0/0 · tests <n> · lint ≤ baseline · contrast · IconGen · captures <list>
Open after this card: <anything not checked, and why>
```

---

## 1. MISSION v8 (what the owner asked for, in one list)

1. FPM looks and flows like **Microsoft PC Manager** (portrait main window, icon+label rail, card hubs, a landscape Health
   check window, in-app sub-pages with a back arrow) — every blue becomes **solar gold/amber**, every Microsoft asset is
   replaced by an FPM original.
2. Every Home card opens the right surface: **Health check** → window, **Process** → in-app page, **Deep cleanup** → window,
   **Startup** → in-app page — and the same pattern for Storage, Apps, AI Tools, Protection tools (§6.3).
3. **Boost** plays a rocket animation **inside the Boost button**. Theme follows the **Windows setting by default**.
4. **Merge similar features** into one section with a chooser, so the user never hunts for a tool.
5. Storage, Apps, AI Tools gain Microsoft's remaining items plus FPM extras. The desktop toolbar gets a Microsoft-style
   pill, edge docking, and a user-editable set of metrics and tools.
6. Debloat becomes easy to use and is **hidden until the user turns it on in Settings (default Off)**.
7. New **Troubleshoot** section, **Restore v2**, **Agents v2**, richer **Settings**, an in-app **About**.
8. **First-run guided tour** that shows how to use the app.
9. A verified **installer pipeline** (`installer.iss` + `build-installer.ps1`, Inno Setup, self-contained win-x64), GitHub
   **Release**, open-source **README** with real screenshots, description, topics, About.
10. Keep every FPM-original feature (cleanup engine, One-Click Cleanup, Memory, Growth Watch, Health Score, Undo Center,
    command palette, Debloat, Android, sensors, portable mode, …).

---

## 2. PROJECT UNDERSTANDING (snapshot 2026-11-29 — re-verify in card V8-00)

**Stack.** WPF/.NET 8, `app/PCManager.sln` (`PCManager.Core`, `.Services`, `.ViewModels`, `PCManager` shell,
`PCManager.Helper`, `PCManager.Tests`), hand-written Fluent XAML (no Wpf.Ui), CommunityToolkit.Mvvm, DI, xUnit.
Identity `FPM.exe` / `FPM.Helper.exe`, AUMID `FPM.Desktop.8A4F2C1E`, data `%LOCALAPPDATA%\FPM\`. License GPL-3.0-or-later.
Dev machine: Windows 11 **Home** build 26300 (no Windows Sandbox / Hyper-V), 40 Hz display, Antigravity IDE.

**Done (per AGENT_STATE):** G0, R1, R2, R4, U1–U6, U12, W1–W5, T1, D1–D5, A1–A7, R6, v7 §9 Health Score, §14 Storage Map +
Growth Watch, §16 command palette / onboarding (settings-only) / quiet mode / boot time / Undo Center / schedule preview,
§17 diagnostics card, §19 portable mode + settings export/import. Suite ≈ 500 tests, lint baseline 360, 113 Icon3D icons,
CI green on `origin/main` `9cf0849`.

**Partial / open (carried into v8 cards):**
| Item | Open part | v8 card |
|---|---|---|
| U7 Boost | reduced-motion, failure/cancel, settle captures | V8-05 |
| U8–U11 | live visual captures; dense rows; startup filter captures | V8-21 |
| U10 | 360 px rail labels clip (68 px rail, 9.5 px labels); Home stays 2-col at 360 | V8-03a |
| T2 temps | LibreHardwareMonitor in helper needs owner decision **D-043** | V8-13c (tiles show NeedsPermission until decided) |
| T3 | live reorder reflection, toolbar-only restart | V8-13c |
| R3 installer | silent install exit 0 but nothing installed; 380 MB installer; version is Microsoft's `3.23.3.0`; matrix not run | V8-02 |
| R5 README | installer wizard, compact mode, full Light/Dark matrix not captured; URLs say `farmanullah1/FPM` while the repo is `Farmanullah-PC-Manager` | V8-22 |
| Q-05 | push / signing decision | V8-23 |
| Health check | today a Home score card; no Microsoft-style check window | V8-06a–c |
| Circle to Act | hidden until OCR/translate services verified | V8-12 |

---

## 3. LAWS (v7 L1–L10 still apply; v8 adds L11–L15)

- **L1–L10** from v7 §2 (extend don't restart; no stubs/fake data; scan read-only; safety > parity > polish; no telemetry;
  never touch Microsoft PC Manager; when unsure don't delete; honest wording; no RAM/registry-cleaner tricks; safe subset).
- **L11 Never remove an FPM-original feature.** Moving it into a merged section is allowed; deleting it is not.
  Every move keeps a route from the command palette (`Ctrl+K`) and a redirect from the old place for one release.
- **L12 Look like Microsoft, never copy Microsoft.** Layout, spacing rhythm, flow and wording *patterns* may match.
  Code, icons, illustrations, the isometric art, logos, marketing sentences and trademarks may not. All art is FPM
  `Icon3D`/original vector. No "PC Manager" text user-facing except the coexistence card. **Label policy §6.5.**
- **L13 Debloat is opt-in.** Windows and Android debloat are off by default and invisible until enabled (§13).
- **L14 Every new window derives from `FpmWindow`** (min/max/close, Snap Layouts, remembered geometry per monitor/DPI,
  follows desktops if its owner does, Esc closes when safe).
- **L15 Every "Optimize now / Fix / Apply" goes through the existing review → approval → verify → log → undo path.**
  A page or window never gets its own shortcut around the approval gate.

---

## 3.1 CARRIED REQUIREMENTS (earlier owner requests that must stay true — verified, never assumed)

| Requirement (owner) | Where it lives | Status per AGENT_STATE (verify in V8-00) | Verified by |
|---|---|---|---|
| Splash screen with startup animation (`--no-splash` + Settings toggle) | FreeBuff 01 U5 | done | V8-21 captures + reduced-motion run |
| 3D icons on every feature and element, **including the Memory section icon** (page header, Home chip, tray, toolbar tile) | FreeBuff 01 U2/U3, 02 T4 | done (113 icons) | V8-21 UIA + capture sweep; every new v8.2 surface uses `Icon3D` |
| Animations/transitions app-wide; Boost animation | FreeBuff 01 U4/U6–U8, v8.2 §7.2 | partial | V8-05, V8-21 |
| Toolbar stays after the app closes; sticks to screen edges; Boost in the toolbar runs the same animation | FreeBuff 02 W3–W5, v8.2 §10 | done | V8-13a/b |
| App and all pop-ups usable on every virtual desktop; minimize/maximize/close on every window | FreeBuff 02 W1/W2, L14 | built; **real desktop-switch test never run** | **V8-13d** |
| Laptop/CPU/GPU temperature, battery % and remaining time; add/remove in Toolbox | FreeBuff 02 T1–T3, v8.2 §10 | partial (CPU temp needs D-043) | V8-13c |
| Windows debloat = every Win11Debloat feature; Android debloat = every UAD feature | FreeBuff 03/04 | done (no live UAC run, no live phone) | V8-17, V8-21c |
| Cleanup: read-only scan → numbered table → approval → execute → report; One-Click Cleanup; RAM and storage cleanup | v7 §10, §13, §14 | done | V8-08a–c |
| Spacing/padding/gap/colour pass; smooth scrolling and navigation | FreeBuff 01 U1/U9/U10 | partial (lint baseline 360) | V8-21c (X9), V8-21 |
| Open-source hygiene: `.gitignore`, licence, notices, installer, README, release | FreeBuff 05, v8.2 §17–§19.3 | partial | V8-00d, V8-02, V8-22, V8-23 |

If V8-00 finds a row that is not true in the code, it adds a fix card for it before the V8-03 wave.

## 3.2 Status of the earlier v8 FreeBuff files (`docs/freebuff/FPM_FreeBuff_v8_00…03`)

| Earlier item | Status | Now |
|---|---|---|
| v8_01 X1 cleanup flow | superseded | §7.3 (keeps the 5-step stepper header and **Delete selected**) |
| v8_01 X2 compact nav, X5 title bar | superseded | SH-02, SH-05/06 (V8-03a/c) |
| v8_01 X3 sub-navigation, Settings two-pane | superseded | §7.0 tabs, §14 |
| v8_01 X4 notification centre + undo toasts, X6 data-viz controls, X7 StateView, X8 density/shortcuts/context menus/drag-drop, X9 lint to zero | **still valid** | card V8-21c |
| v8_01 X10 capture matrix | still valid | card V8-21 |
| v8_02 F1 Health, F2 AI Tools, F3 Restore, F4 Agents, F5 Feedback, F6 Storage | superseded | §7.1, §9, §11, §12, FB-01, M2/M3 |
| v8_02 F7 catalog gaps + identity + assembly split, F8 remainder, F9 Windows-debloat upgrades, F10 Android upgrades, F11 extras (alerts, battery report, hotkey), F12 Jump List/toast actions/CLI report | **still valid** | card V8-21c |
| v8_03 A1 dev instance, A2 docs refresh | **still valid** | cards V8-00b, V8-00c |
| v8_03 Z1/Z2 SemVer + installer, Z4 README, Z5 REA | superseded | §17, §18, §6 |
| v8_03 Z3 VM matrix, Z6 performance, Z7 accessibility/localization, Z8 security | **still valid** | cards V8-21d, V8-21a, V8-21b, V8-21d |

---

## 4. BINDING DECISIONS v8.2 (final — do not re-ask)

| Topic | Decision | Supersedes |
|---|---|---|
| Main window size | **Default 460×680 DIP** (≈ 2:3). Min 360×520. Remembered per monitor/DPI; clamped to work area. FPM keeps **Maximize** (owner spec) although Microsoft's main window has only Minimize and Close. | v7 "560×780" |
| Breakpoints | Compact 360–439 · **Standard 440–640** · Mid 641–959 · Expanded ≥ 960. | v7 §8.4 |
| Rail | **64 DIP** icon + 11 px label; labels never clip (2-line wrap → tooltip). Expanded = 220 DIP sidebar. | v7 72 px |
| Theme default | **System** (follows Windows app mode live). Choices: System · Sunlit Light · Obsidian & Gold Dark. Existing users keep their saved choice. | v7 "Light default" |
| Surfaces | **§6.3 presentation matrix is authoritative**: Health check = landscape window; Deep cleanup, Disk analysis = portrait windows; Process, Startup, Files, Deep uninstall, Troubleshoot = in-app pages (title-bar back arrow) with a **Pop-out** button. REA (V8-01) may change a row; screenshots already prove Health check and Process. | v8.1 §7.4/§7.5 |
| Boost temp files | First Boost asks inline, with **"Don't ask again for Safe temp files"**. If ticked, later Boosts release **Safe-tier user temp only** through the same engine/SafetyGuard/log; reversible setting. | v7 §3 "always ask" |
| Debloat visibility | `Features.DebloatWindows` / `Features.DebloatAndroid` default **Off**; nav item, Apps hub row, palette entries and `--debloat` CLI hidden/refused while Off. | FreeBuff 00 §6 |
| **Installer script** | **`installer.iss` at the repo root** (owner's name). `git mv installer/FPM.iss installer.iss`, copy the **AppId verbatim**, fix relative paths, update CI/docs/AGENTS (`git grep -n "FPM.iss"` must return nothing). Wizard images stay in `installer\`. Output folder **`installer-output\`**. `build-installer.ps1` at repo root. | v8.1 "keep installer/FPM.iss" |
| Install scope | `PrivilegesRequired=admin` + `PrivilegesRequiredOverridesAllowed=dialog commandline`: admin → `C:\Program Files\FPM`; "only for me" → `%LOCALAPPDATA%\Programs\FPM`. | — |
| Version | FPM's own SemVer in `Directory.Build.props`; first public release `1.0.0` unless the owner picks another. Microsoft's `3.23.3` never appears in FPM artifacts. | v7 §3 |
| REA | `reference/rea-rea-agents-6.10.1` used **only as its own README documents**, for observing the reference app, in a VM (Home edition has no Windows Sandbox). Output git-ignored. Screenshots already in hand are evidence for the screens in §6.2. | v7 §4 |
| "Restore agents" | Two Microsoft sections **Restore** and **Agents**, rebuilt with new content (§11, §12). If the owner meant one combined section, V8-15/16 merge them with an Agents tab. | — |
| Taskbar pin | No silent pin; tour step + Settings → Help button try the user-prompted API if it verifiably works, else show the how-to; installer finish page text. | — |
| Feature name | Keep **"Circle to Act"** per owner spec until **Q-H** is answered (trademark-risk note, §5). | — |

---

## 5. CORRECTIONS TO THE REQUEST (read once; these are deliberate)

| Owner said | Reality / risk | What v8.2 does |
|---|---|---|
| Default size 9:16 | Measured reference ≈ 452×662 DIP (565×828 px at 125 %) = 0.68 ≈ **2:3**. 9:16 would be ~460×818 — taller and thinner. | 460×680 DIP (§4). |
| "Exactly the same as Microsoft PC Manager" | Copying art/code/strings infringes and AGENTS.md forbids it. | Same structure and flow, original gold art, own sentences (L12, §6.5). |
| Popup for **Process** | The screenshots show Process management as an **in-app page with a back arrow**, not a window. Health check is the window. | Follow the screenshots (§6.3); add Pop-out as an FPM extra. |
| Health check "Optimize now" cleans at once | Microsoft acts on pre-ticked items; FPM's L3 forbids deletion without review. | Optimize now opens the one consolidated review with ticked items pre-selected; one Confirm (L15). |
| "Usage traces to be cleaned" | Traces are personal history. | Itemized; only cache-type traces pre-ticked; history-type opt-in (§7.1). |
| Process "End" | Microsoft ends immediately. | Graceful close first, End task only after a second confirm (`DEVIATION-SAFETY`). |
| Run REA on Microsoft PC Manager | Observation is fine; decompiling to copy is not. | REA output = observed behaviour, sizes, states; nothing extracted ships. |
| Pin to taskbar from installer | No supported silent API. | Tour/Settings button + finish-page how-to. |
| `installer.iss` | Renaming touches CI/docs and could lose the AppId. | Rename done carefully with a grep gate; AppId copied verbatim (§17). |
| "Do all cleanup things" | Registry/RAM cleaners are prohibited (L9). | Everything else in one place: One-Click Cleanup + Deep cleanup modes (§7.3). |
| Name "Circle to Act", "Smart copy to PPT" | Microsoft's feature name; PPT export not implemented. | Kept for now (Q-H); "Smart copy to PPT" **not shown** unless implemented. |
| Compact 360–430, Standard 480–640, rail 72 px | The reference window is ~452 DIP wide, which falls in the gap between your compact (≤ 430) and standard (≥ 480) ranges, so the default window would land in neither. The existing 68 px rail also clipped its labels at 360. | Compact ends at 439, Standard starts at 440, rail 64 DIP with wrapping labels. Say "use 72" and V8-03a changes one token. |

---

## 6. REA v2 PASS (card V8-01) AND THE SCREENSHOT REFERENCE SHEET

### 6.1 Procedure
1. **Screenshots:** the owner places the reference images in `reference/screenshots/` (git-ignored; never committed,
   never embedded in README). Suggested names, one per distinct screen: `01-health-result`, `02-home-in-context`,
   `03-home`, `04-home-moved`, `05-toolbar-docked-vertical`, `06-protection`, `07-storage`, `08-health-running`,
   `09-apps-hub`, `10-process`, `11-ai-toolbox`, `12-settings`, `13-restore`, `14-agents`. (Duplicates ignored.)
2. Read `reference/rea-rea-agents-6.10.1/README*` and its docs. Record entry point, version, licence, what it can observe.
   **Do not guess its CLI.** If it cannot run here, record why and use screenshots + §6.4 manual observation.
3. Target: the exact `Microsoft PC Manager Installer.exe` in the repo root (hash, version per v7 §4.1) **in a VM**
   (v7 §4.2). Never on the owner's daily session. REA only needs to cover the screens in **§6.4**.
4. Output: append **"v2 (2026-11-29)"** to `REA_REFERENCE_AUDIT.md` (git-ignored) using the v7 row format, plus the tracked
   `docs/dev/POPUP_SPECS.md` (FPM's own spec — no Microsoft text or images).
5. Mismatches feed cards V8-03…V8-16; `NOT TESTABLE` rows cite §6.2.

### 6.2 Observations from the owner's screenshots (1920×1080 @ 125 %; DIP = px ÷ 1.25)
| # | Surface | Anatomy (what was seen) | FPM target |
|---|---|---|---|
| O1 | **Main window** | ≈ 452×662 DIP portrait; title bar with emblem + title and **only Minimize + Close**; icon-over-label rail (~56 DIP) with Home · Protection · Storage · Apps · AI Tools · Restore · Agents at top and Settings · Feedback at the bottom; content on a tinted panel with rounded top-left corner; rail icon turns accent-coloured with a vertical pill on its left edge when selected | §4 sizes, 64 DIP rail, Maximize kept |
| O2 | **Home** | Tips card (bulb badge, bold title, two-line copy, "Discover more tips ›"); **PC boost** card (rocket + title left, "Set Smart boost" pill + speedometer right; one status line "N KB of temporary files were released"; two columns: thin vertical bar + bold value + caption for **memory usage %** and **temporary files size**; full-width primary **Boost**); 2×2 cards (Health check "Last check <date>", Process "In progress · N Apps", Deep cleanup "Local Disk (C:) used/total", Startup "Manage startup items in system settings") with a top-right line glyph; **Circle to Act** strip (icon, title, subtitle, outlined **Capture**) | §8 HM-01…07; rocket Boost §7.2 |
| O3 | **Health check — running** | Separate **landscape** window (~934×542 DIP, title "<product> - Health check", **min / max / close**); own icon-only rail (7 icons, selected one has a left pill) with a hamburger at the bottom; header: laptop icon, **"Health check in progress…"**, subtitle with the current stage, **Cancel** (outlined) right; thin progress line under the header; centre: soft isometric illustration with **stage callout chips** (pending = grey, active = white + "Scanning…", done = "Normal") with connector lines; bottom card: checklist rows `• Stage · short description · ✓ / grey dot` | §7.1 |
| O4 | **Health check — result** | Header: laptop icon with a "!" badge, **"PC status is good"**, one-sentence subtitle, primary **Optimize now** (top-right); "Summary" heading; **2-column result cards**: [checkbox] · round icon · **coloured number + title** ("1.0GB space can be freed up", "78 usage traces to be cleaned", "3 apps recommended for uninstallation") · subtitle · chevron; healthy cards ("Default settings normal", "Network normal") have **green-tinted surface, no checkbox**, subtitle "Status is excellent"; centred link "Click to view the PC health report and learn more ⓘ"; **report block**: clipboard icon, title, "Health check date: <date> (Last check N days ago)", "Operating system: <edition> (Activated)", illustration with result chips ("Normal" / "Can be optimized") | §7.1 |
| O5 | **Toolbar — floating** | Pill ≈ 178×66 DIP, grip bar on the top edge, **ring with %** (memory), two stacked lines "↑ value unit/s", "↓ value unit/s", divider, **"…"**; always on top (it draws above other windows) | §10 |
| O6 | **Toolbar — docked** | Snapped to a screen edge as a **vertical strip**: ring, value ↑, value ↓, divider, "…", grip bar on the side facing the screen interior | §10 |
| O7 | **Protection** | Title "System protection"; full-width rows: icon · title · subtitle · trailing control — **Scan** (primary button), status text + chevron, external-link glyph, or chevron; rows: Virus & threat protection · Windows update ("Updated: <timestamp>" + "Available") · Set Edge as default browser · Taskbar repair · Restore default apps · Pop-up management ("Blocked **0** pop-up(s) in the last 30 days", number in accent) · Network check ("Network speed test & troubleshooting") | §8 PR-01…03 |
| O8 | **Storage** | Title "Storage management"; drive card: name, "Used a / b" right, **segmented bar** (User Files · Application Files · System Files · Recycle Bin · Other + legend), divider, "Disk analysis ›"; rows: **Deep cleanup** [Scan] · Downloaded files › · Large files [drive ▾] › · Duplicate files ("Over **1.7GB** duplicate files", [scope ▾]) › · Storage sense ↗ | §8 ST-01…06 |
| O9 | **Apps hub** | Title "App management"; rows: Process management ("**10** running" in accent) › · Deep uninstall ("Uninstall apps, remove leftovers and registry") › · Store ↗ | §8 AP-01 |
| O10 | **Process management** | **In-app page**: title-bar **back arrow** left of the emblem; page title + one-line subtitle; collapsible card **"End these apps if needed ⌃"**; rows: app icon · name · "Memory usage: 2.2GB" · outlined **End**; sorted by memory; list continues below the fold | §7.4 |
| O11 | **AI Toolbox** | Title "AI Toolbox"; **Tools settings** expander: shortcut box with an info icon and clear ⊗, "Text selection toolbar" with a trigger toggle (off), "Show toolbar on the desktop" toggle (on); **All tools** 3-column tiles: Circle to Act, Translate, OCR text & table, Screenshot folder, Captions, Notepad, Edge quick links, Bing translator, Currency converter, Weather, Image search, Calendar | §9 |
| O12 | **Settings** | Collapsible groups: **Performance settings** (Smart boost + description + toggle with "On" label; Application usage duration + toggle), **General settings** (start at sign-in + toggle, Appearance dropdown [System], Language dropdown + restart note) | §14 |
| O13 | **Restore** | Title "These default settings were changed", subtitle "Recommend restoring N items", section "Manual Reset", expandable row (icon, title, description, ⌃) with an inner row action + external-link glyph | §11 |
| O14 | **Agents** | Title "Agent Management" + **Preview** pill; card "Agent Security Sandbox" with a two-sentence description and info icon, illustration of two cubes numbered ①②, outlined full-width **"Create sandbox and deploy"** | §12 |
| O15 | **Z-order** | The floating toolbar stays above the Health check window and the main window | §10 |

### 6.3 Presentation matrix (authoritative)
| Feature | Surface | Basis | Pop-out |
|---|---|---|---|
| Health check | **Landscape window** 940×560, own rail | O3/O4 verified | — |
| Deep cleanup | **Portrait window** 560×760 | REA to confirm (default window) | — |
| Disk analysis | **Portrait window** | REA to confirm (default window) | — |
| Process management | **In-app page**, back arrow | O10 verified | ✔ |
| Startup | In-app page (Apps › Startup) + "Open Windows startup settings" link | FPM-original (Microsoft only opens Settings) | ✔ |
| Downloaded / Large / Duplicate files | In-app **Files** page with tabs | REA to confirm | ✔ |
| Deep uninstall, App updates | In-app pages | REA to confirm | ✔ |
| Troubleshoot | In-app page under Protection | FPM-original | ✔ |
| Restore, Agents, AI Tools, Settings, Feedback | Main-window pages | O11–O14 verified | — |
| App details, restore-point, confirm sheets | Sheets | FPM | — |
| Toolbar flyout / editor | Popup / small window | O5/O6 + FPM | — |
| Tour | Overlay | FPM | — |
**Rule:** if REA shows a different surface for a "REA to confirm" row, change the row and the card, not the code first.

### 6.4 Screens that are **not** in the screenshots (REA targets, in priority order)
Deep cleanup (scan, result, empty) · Disk analysis · Downloaded files · Large files · Duplicate files · Deep uninstall ·
Boost in progress/result · Toolbar "…" flyout and its settings · Tray menu · Circle to Act overlay + OCR/Translate tools ·
Health check cancelled/error · Network check page · Pop-up management page · Windows update row action · "Discover more tips" ·
Smart boost settings · Feedback form · Restore with zero items · Agents create flow · first-run behaviour.

### 6.5 Label policy (L12)
Generic navigation and function labels **may match**: Home, Protection, Storage, Apps, AI Tools, Restore, Agents, Settings,
Feedback, Boost, Scan, Health check, Process, Deep cleanup, Startup, Disk analysis, Large/Duplicate/Downloaded files,
Storage sense, Deep uninstall, Capture, Cancel, End. **Descriptive sentences, marketing copy, illustration labels and
brand text are rewritten** in FPM's own voice (e.g. "Your PC is in good shape", "Needs a little attention",
"Nothing to change"). No "Microsoft", "PC Manager", "Copilot" or Windows-logo art in the UI (coexistence card excepted).

---

## 7. INFORMATION ARCHITECTURE, MERGES AND SURFACES

### 7.0 Navigation and merges (Before → Now)

**Rail (top):** Home · Protection · Storage · Apps · *Debloat (only when enabled)* · AI Tools · Restore · Agents.
**Rail (bottom):** Settings · Feedback. Compact (< 440): bottom bar Home · Protection · Storage · Apps · **More**.

| # | Before | Now (merged section with a chooser) |
|---|---|---|
| M1 | Cleanup lives in four places: Storage Deep cleanup, Cleanup Center page, Home One-Click card, Health Score card. | **Deep cleanup window** with a mode chooser: **One-Click** · **Quick** · **AI & Developer** · **Browser & Apps** · **Windows** · **Custom** (+ "From Health check"). Profiles from v7 §10.6 become these modes. Cleanup Center remains as the window's **Advanced** tab (L11). Every entry point opens this window. |
| M2 | Storage Map, Growth Watch, drive health, treemap are separate Storage cards. | **Disk analysis window** tabs: **Map** · **Treemap** · **Growth & forecast** · **Drive health**. Storage shows one "Disk analysis ›" row. |
| M3 | Downloaded, Large and Duplicate files are separate cards. | Storage keeps three reference rows; each opens the shared **Files page** on its tab (**Downloads · Large files · Duplicates**) with one selection bar and one "Move to Recycle Bin" review. |
| M4 | Boost, Memory page, Memory Relief, Process management are separate. | **Process page** tabs: **Apps** (reference list + End) · **Background** · **Memory** (gauge, relief, snapshots). The Memory page stays reachable via palette and redirects to this tab (L11). |
| M5 | Health Score card on Home + Diagnostics in Settings + network check in Protection. | **Health check window** runs all checks (§7.1); its report tab shows the Health Score with deductions. Diagnostics stays in Settings → About & data. |
| M6 | Undo Center (Settings), quarantine (Storage), debloat history, Android snapshots, restore point. | **Restore → Undo & recovery** tab with one timeline (§11). Old cards link there. |
| M7 | Network repair, taskbar repair, speed test scattered in Protection. | **Protection → Troubleshoot** hub (§16); Protection rows stay for parity. |
| M8 | Activity, Privacy & Data, Diagnostics float outside nav. | **Settings → About & data**: Activity · Privacy & data · Diagnostics · Logs · About. |
| M9 | Toolbox layout editor in AI Tools, toolbar settings in Settings. | One **"Desktop toolbar" editor** (§10) reachable from AI Tools, Settings and the toolbar "…" menu. |

### 7.1 Health check window (Home → Health check card; also tray, palette, `Ctrl+Alt+Shift+H`)

**Before:** Home shows a Health Score card (0–100, explained deductions) — no running experience, no window.
**Now:** landscape `FpmWindow` (default 940×560 DIP, min 640×480, resizable, maximizable), title **"FPM - Health check"**,
starts checking the moment it opens.

- **Layout (O3/O4).** Left icon-only secondary rail (Summary · PC info · Network · Space · Apps · Usage traces · Default
  settings · Report) with a hamburger at the bottom that expands labels; selected icon = gold pill on the left edge.
  Right: header row (status icon · title · stage subtitle · primary/secondary button), a 2 px gold progress hairline, content.
- **Running state.** Title "Checking your PC…", subtitle "Checking {stage}…", **Cancel** (outlined, right). Content =
  centre illustration with stage chips: **pending (grey) → scanning (white chip, gold pulse, "Scanning…") → done (✓ + result
  word)**. **Illustration — build the fallback first:**
  - *Level 1 (required, V8-06b):* one `Icon3D.HealthCheck` Large (96 DIP) on a soft `App.AccentSoft` circle, stage chips on
    a ring around it at fixed angles with connector lines (no layout animation). Ships by default.
  - *Level 2 (optional, V8-06d):* an original isometric "PC board" scene assembled from existing Icon3D parts on a flat
    isometric tile grid (`Path` geometry). Merge only if the owner approves Light + Dark captures. Never trace or approximate
    Microsoft's art.
  Bottom card: checklist rows `• Stage · what it checks · ✓ / – / !` for **all 7** stages (scrolls if the window is short).
  Stages (each reuses existing read-only services; any can be Unavailable with a reason):
  1. **PC information** — OS edition/build, uptime, RAM, drive, battery health (T1), thermal (T2 if allowed).
  2. **Network check** — existing network test (adapter, gateway, DNS, reachability). No speed test unless asked.
  3. **Space cleanup** — unified read-only scan (v7 §10.7) in Quick + AI/Dev mode; result = Safe/Caution totals.
  4. **App review** — stale apps from the local usage tracker (suggestions only) + large rarely used apps.
  5. **Usage traces** — measured, itemized: thumbnail/icon cache, WER archives (cache-type = Safe); shell recent-items
     *count*, jump lists, Run MRU (history-type = Opt-in).
  6. **Default settings** — existing drift check (§11).
  7. **Startup** — new or high-impact startup entries since the last check.
- **Result state (O4).** Status icon (+ "!" badge when attention needed) + FPM-worded title ("Your PC is in good shape" /
  "A few things need attention" / "Needs attention" — from Health Score bands, never colour-only), one-sentence subtitle,
  primary **Optimize now** (disabled when nothing is ticked). "Summary" = responsive **2-column result cards**: [checkbox,
  actionable cards only] · round Icon3D · **bold number in `App.Warning` text** + title ("1.0 GB can be freed", "78 usage
  traces found", "3 apps you rarely use") · subtitle · chevron into the detail tab. Healthy cards use the Success soft
  surface, no checkbox, subtitle "Nothing to change". Centred link "View the full report ⓘ".
- **Optimize now.** Builds one plan from the ticked cards and opens the **one consolidated review** (Deep cleanup window,
  mode "From Health check") with those rows pre-selected → Confirm → execute → verify → report → result cards update in
  place ("1.0 GB released", measured). The apps card opens Deep uninstall suggestions; it never uninstalls.
- **Report tab (O4).** Health Score with deductions, check date, "last check N days ago", OS edition/activation (read-only
  licensing query if available, else omitted), export Markdown (redacted), "How FPM checks your PC".
- **States.** Cancel → partial result labelled Incomplete. Reopen while running → focus. Reduced motion → no pulse.
  Home card shows last check date + status word + "Check now".

### 7.2 Boost — rocket inside the button

**Before:** shared `BoostAnimationHost` morphs the button into a ring, rocket rises above it, count-up, checkmark chip.
**Now:** the whole animation lives **inside the Boost button's bounds** (Home full-width button and toolbar ring):
1. Press (0–150 ms): label slides down and fades; a small `Icon3D.Boost` rocket rises from the bottom edge.
2. Working (real duration): rocket hovers mid-button with a 2-frame flame flicker; the button background fills left→right
   as a gold progress tide driven by the real state machine (indeterminate shimmer when no denominator).
3. Result: rocket shoots out of the top edge (220 ms) leaving a short fading trail; ✓ + "Boosted" scales in.
4. The status line above updates with CountUp: "{X} of temporary files were released · memory {before}% → {after}%" or
   "No measurable change".
5. Settle after 2 s back to "Boost". Error → shake, label "Couldn't boost — see details". Cancel → rocket lands.
Clip to the button; RenderTransform/Opacity only; Reduced = fill + ✓ fade; None = text change only. Toolbar ring uses the
same component at 0.6×. Tests: state → visual mapping; settle timer; cancel path; reduced-motion path.

### 7.3 Deep cleanup window (merged cleanup, M1)

**Before:** Cleanup Center is a long Storage section with a 5-column table, command box and checkboxes.
**Now:** portrait `FpmWindow` (default 560×760, maximizable), title "FPM - Deep cleanup":
- Header: drive chip "Local Disk (C:) · used/total" (live), mode chooser (segmented), **Scan** / Cancel; slim 5-step progress header `Scan → Review → Confirm → Clean → Report`.
- Results: **collapsible category groups** (AI & IDE, Developer, Browser, Windows, Logs & crash, Recycle Bin, Old downloads)
  each with a group checkbox, total size and tier badges; rows keep the v7 5-column data in a compact two-line row (title +
  size / path + description), stable `#`, Open folder, copy path, "why safe?" expander.
- Sticky bottom bar: "{n} selected · {size} potential recovery" · "Type a command" (proceed / only / keep) for power users ·
  **Delete selected ({n} · {size})** (gold; label updates live; disabled at 0 selected). This button is the primary path; the command box is the Advanced path and must produce the identical `ApprovedPlan` (test).
- Confirm sheet: "You are about to delete {n} items, {size}", methods, restore-point toggle, Confirm.
- Report: cleaned vs skipped with reasons, space actually freed, free space before/after per drive, Undo (quarantine),
  Export. Rows dissolve as they finish (U8).
- **Advanced** tab: the existing Cleanup Center (rule inspector, ledger, history, profiles, whitelist link).

### 7.4 Process page (in-app, M4, O10)

**Before:** Apps → Process management sub-page with search/sort/virtualization.
**Now:** in-app page opened from the Home "Process" card, the Apps hub, the palette and the tray. Title bar shows the
**back arrow** (SH-05). Tabs **Apps · Background · Memory**.
- Apps tab = reference layout: page title, subtitle "End apps you don't need to free memory", collapsible
  **"End these apps if needed"** (top 8 by memory) then "All apps"; row = app icon · name · "Memory usage: 2.2 GB" ·
  CPU % chip · outlined **End**. Search + sort kept. **Pop-out** icon opens the same page in a `FeatureWindow`.
- End: graceful close → if still running after the bounded wait, second confirm → End task. Protected list unchanged.
- Memory tab = current Memory page (gauge, pressure, relief selection, snapshots/compare).
- Home card shows "In progress · {n} apps" live.

### 7.5 Startup page (in-app)

**Before:** Apps page startup card with filter All/Enabled/Disabled; Home card says "Manage startup items in system settings".
**Now:** in-app page (Apps › Startup, Home card, palette): header "{n} apps start with Windows · last boot {x} s (measured)";
filter chips All/Enabled/Disabled/New since last check; rows = icon · name · publisher (signed ✓) · impact bar (measured,
else labelled estimate) · toggle with undo toast; link "Open Windows startup settings" (parity). Baseline → "New" badge.
Pop-out available.

### 7.6 Shared surface rules
- **`FeatureWindow : FpmWindow`** presets `Portrait(560×760)`, `Landscape(940×560)`; single instance per key; owned by the
  main window but **survives main-window hide** (tray/toolbar can open it); geometry remembered per key; opening animation
  scale 0.96→1 + fade 140 ms; taskbar progress for long work; Esc = Cancel when safe.
- **`SubPage`** = in-app page with title-bar back arrow (history stack), breadcrumb, header grammar (icon · title · subtitle ·
  primary · secondary), optional **Pop-out** (hosts the same view in a `FeatureWindow`; page and window share one ViewModel).
- Every surface has empty/loading/error/partial states (X7) and works Light + Dark at 360/460/640/1280.

---

## 8. IMPROVEMENT CATALOG — "Before → Now" (every item has an ID; cards reference IDs)

Format: **Before** = current FPM (verify in code) · **Now** = what to build · ✔ = acceptance.

### 8.1 Shell, window, theme
- **SH-01 Window size.** Before: first run 560×780. Now: 460×680 DIP (§4), Standard layout at 440+. ✔ first-run capture at 125 % shows no clipping and the 2×2 grid intact.
- **SH-02 Rail labels.** Before: 68 px rail clips "Protection/Settings" at 360. Now: 64 DIP rail, 11 px labels, 2-line wrap, tooltip; compact → bottom bar + More. ✔ UIA names + captures at 360/460/640.
- **SH-03 Theme.** Before: Sunlit Light default. Now: System default; live follow of `AppsUseLightTheme`; DWM dark title bar; tray icon light/dark swap. ✔ toggling Windows mode updates FPM within 1 s without restart.
- **SH-04 Microsoft-like surface.** Before: cards on warm backdrop. Now: reference rhythm — one tinted content panel (rounded top-left), cards 8 DIP radius, 8 DIP gaps, 16 DIP padding, 1 px `App.Border`; rail on the backdrop. Blue→gold map §8.13. ✔ side-by-side capture review vs §6.2 (prompt D).
- **SH-05 Title bar.** Before: "FPM" + emblem. Now: emblem + "FPM"; **back arrow left of the emblem on sub-pages (O10)**; feature windows read "FPM - {Feature}".
- **SH-06 Global search.** Before: `Ctrl+K` palette. Now: also a search icon in the title bar that opens it.
- **SH-07 Remember last page** (setting) and restore it on launch.

### 8.2 Home
- **HM-01 Tips.** Before: 3-tip carousel. Now: 12 local tips (keyboard, storage, privacy, FPM features) + data-driven tips from real scans; "Discover more tips ›" opens a Tips window; dismiss persists; Settings → Tips on/off.
- **HM-02 PC boost card.** Before: horizontal bars/gauges. Now: reference's two compact metric columns (memory %, temporary files) with thin vertical bars **plus** text; rocket Boost (§7.2); "Set Smart boost" opens Settings → Performance anchored.
- **HM-03 2×2 cards.** Health check → window (§7.1) · Process → in-app page (§7.4) · Deep cleanup → window (§7.3) · Startup → in-app page (§7.5). Top-right glyphs as reference (monitor-pulse, window-grid, broom, power) in Icon3D.
- **HM-04 Circle to Act.** Before: hidden. Now: shown once OCR is verified (V8-12); Capture opens the region overlay; shortcut badge shows the configured hotkey.
- **HM-05 One-Click Cleanup** stays (FPM original) as a slim card under the grid; opens Deep cleanup in One-Click mode.
- **HM-06 Live status strip (optional).** Expanded mode only: CPU · RAM · disk · network · battery · temp from the shared sampler, each with source tooltip.
- **HM-07 Coexistence card** only while Microsoft PC Manager is detected; dismissible.

### 8.3 Protection
- **PR-01 Rows match reference (O7):** Virus & threat (Scan + last result) · Windows update (status text + chevron) · Default browser (external glyph) · Taskbar repair · Restore default apps · Pop-up management · Network check · **Troubleshoot ›** (new, §16).
- **PR-02 Scan progress inline.** Before: status text. Now: row expands to a progress hairline + elapsed + Cancel; last 5 results.
- **PR-03 Status banner**: "Your PC is protected" / "1 item needs attention" naming the item with a Fix button that opens the right row.

### 8.4 Storage
- **ST-01 Drive card (O8):** drive dropdown in the header, segmented bar with legend, "Used x / y", partial-scan badge.
- **ST-02 Rows in reference order:** Disk analysis › · Deep cleanup [Scan] · Downloaded files › · Large files [drive ▾] › · Duplicate files [scope ▾] "Over X duplicates" › · Storage sense ↗.
- **ST-03 FPM extras:** One-Click Cleanup · Recycle Bin (size + Empty with confirm) · Growth forecast summary · Cleanup schedule (next run).
- **ST-04 Large files** adds type chips (video, archive, installer, disk image, other), "Open file location", multi-select sum.
- **ST-05 Duplicates** adds keep newest/oldest/in-folder helpers and local lazy thumbnails.
- **ST-06 Downloads** adds older than 30/90/180 days, installers (`.exe/.msi`), archives already extracted (suggestion only).

### 8.5 Apps
- **AP-01 Hub rows (O9):** Process management "{n} running" › · Deep uninstall › · Microsoft Store ↗ · Startup apps › · **Debloat ›** (only when enabled) · **App updates ›** (AP-03).
- **AP-02 Deep uninstall page.** Search, sort by size/last used/install date, "Rarely used" chip from the usage tracker, size column, uninstall → wait → leftover review (unchanged safety) → result.
- **AP-03 App updates (spike first).** Detect `winget`; list upgradable apps read-only; user ticks → typed `winget upgrade --id <id> --exact` per app via `ArgumentList`. If output can't be parsed reliably or winget is absent: "Unavailable — winget not found". Never auto-update.
- **AP-04 App details sheet**: icon, publisher + signature, install path, size, startup entries, last used, actions.

### 8.6 Debloat (§13)
- **DB-01** Hidden by default behind Settings → Features.
- **DB-02** Guided first screen: **Recommended (safe)** · **Privacy focus** · **Pick myself**, each with "what changes / what may break / undo available".
- **DB-03** Categories as cards with counts and "currently applied" ratio, then the searchable list.
- **DB-04** Plain-language rows: title, one-line effect, risk badge (text + icon + colour), "Applied" badge, "what breaks" expander.
- **DB-05** Review = diff ("Taskbar widgets: On → Off"), restore-point toggle on by default for Medium/High, per-item ticks, Apply, report, Undo.
- **DB-06** Android tab onboarding stepper (developer options → USB debugging → connect → authorize) with live detection per step.

### 8.7 AI Tools (§9) · 8.8 Toolbar (§10) · 8.9 Restore (§11) · 8.10 Agents (§12)

### 8.11 Settings, About, Feedback (§14)
- **FB-01 Feedback** matches the reference form (problem type, detail, description, screenshot), adds "Attach diagnostic summary (redacted, preview first)", writes the local bundle, offers "Open GitHub issue" pre-filled (no auto-upload).

### 8.12 Cross-cutting UX
- **UX-01** Undo toasts (6 s) for every reversible action. **UX-02** Empty states: Icon3D + one sentence + one action.
- **UX-03** Plain-language pass + tooltip definitions. **UX-04** `?` opens the keyboard map.
- **UX-05** Progress honesty: indeterminate unless the denominator is real; elapsed time always shown.
- **UX-06** Notifications grouped by type with per-type toggles; quiet mode respected.
- **UX-07** Performance: windows/pages created lazily, cached hidden after first close; idle RAM measured and recorded.

### 8.13 Reference blue → FPM gold mapping
| Reference element | FPM token |
|---|---|
| Primary button fill (Boost, Optimize now, Scan) | `App.Accent` with `App.AccentText` (charcoal) |
| Active rail icon + label | `App.Link` label, Icon3D Gold tint, `App.AccentSoft` pill, left-edge gold pill |
| Coloured numbers ("1.0GB", "3 apps", "10 running", "0 pop-ups") | `App.Link` bold; attention numbers in result cards `App.Warning` text; tabular numerals |
| Links ("Discover more tips ›") | `App.Link` |
| Progress ring / hairline / bars | `App.AccentBar` |
| Healthy card tint (green) | `Semantic.Success.Soft` surface + `Semantic.Success.Text` |
| Window backdrop gradient (light blue) | `App.Backdrop` warm Mica / Dark `#121214` |
| Checkbox checked / toggle on | `App.Accent` fill + charcoal glyph |

---

## 9. AI TOOLS v2 (card V8-12)

**Before:** Toolbox page with layout editor and tool tiles; Circle to Act hidden; some tools are launchers.
**Now:**
- **Tools settings expander (O11):** Circle to Act shortcut box (records keys, info icon, clear ×, conflict detection, default
  `Ctrl+Alt+Shift+Y` — never `Ctrl+Shift+A`), Text selection toolbar toggle (default Off), **Show toolbar on the desktop**
  toggle + "Edit toolbar ›" (§10).
- **All tools** grid, 3 columns Standard / 4–6 Expanded, tiles = Icon3D + label; right-click → Pin to toolbar / Hide.
  Category chips: Capture · Text · Convert · System · Web.
- Existing tools kept: Circle to Act, Translate, OCR text & table, Screenshot folder, Captions, Notepad, Quick links,
  Translator, Currency converter, Weather, Image search, Calendar, Calculator.
- **New local-first tools** (each built only if it works offline or with a user-configured provider; otherwise not shown):
  | Tool | How (verify APIs by compiling) |
  |---|---|
  | **Color picker** | Region overlay reuse; read pixel from the capture; copy HEX/RGB/HSL. |
  | **QR / barcode from screen** | Region capture → decoder package added with `dotnet add package` (licence must be GPL-compatible; record in notices). |
  | **File hash checker** | Pick/drop file → SHA-256/SHA-1/MD5, compare with a pasted value (verifies downloads incl. FPM's `SHA256SUMS.txt`). |
  | **Image resize & convert** | WIC imaging: PNG/JPG/WebP-if-supported, max side, quality; writes a new file, never overwrites. |
  | **Unit converter** | Offline tables (length, mass, temperature, data size, speed). |
  | **Focus timer** | Pomodoro timer in the toolbar; respects quiet mode. |
  | **Text cleaner** | Paste → remove line breaks/extra spaces/case → copy (no clipboard monitoring). |
  | **Clipboard history** | Opens the Windows `Win+V` setting; FPM never monitors the clipboard. |
- Providers (translate, currency, weather, image search) stay user-configurable with open-in-browser fallback; keys in DPAPI; offline state shown.

**Status (2026-12-05): DONE** as code commit `a02da69`, gates re-run on HEAD `a370fe6` (runtime fixes `b338771`);
**693 tests**, build 0/0, lint 289/11, contrast OK both themes, IconGen 113/213. Implemented: O11
settings/grid, local hash/resize/units/text/color/OCR/focus/clipboard, Circle to Act capture, browser
fallbacks and toolbar pins. Runtime follow-up: the Home Circle-to-Act strip, Circle tool window and region
overlay were captured in Light and Dark, and the Dark tab body was fixed. **Open:** QR was not shown because
no decoder package was added; provider-key DPAPI configuration, global-hotkey registration (V8-21c) and a
real text-selection toolbar surface remain; no 360/460/640/1280 or non-125 % DPI matrix was run. **Next open
card: V8-15 — Restore v2.**

## 10. DESKTOP TOOLBAR v2 (card V8-13; extends W3–W5, T3)

**Before:** floating toolbar with metrics and tools, edge docking, layout editor in Toolbox.
**Now (reference O5/O6/O15 + FPM extras):**
- **Pill (floating):** grip bar on top · **ring** (default RAM %, fill `App.AccentBar`, threshold text) · two stacked metric
  lines (default ↑ upload, ↓ download, tabular) · divider · **"…"**. Click ring = Boost with the in-ring rocket (§7.2).
  Hover tooltip lists sources and last update. Always on top, including above feature windows.
- **Docked:** within 24 DIP of a left/right edge it snaps and turns **vertical** (ring, line 1, line 2, divider, "…", grip
  on the interior side), tucks ~40 % into the edge after 1.5 s idle, slides out on hover. Top/bottom edges keep the pill.
- **"…" flyout** (popup, scale-in): grid of pinned tools (default One-Click Cleanup, Screenshot, Notepad, Calculator, Task
  Manager, Open FPM) · quick toggles (Always on top, Lock position) · **Edit toolbar** · Hide.
- **Edit toolbar** (one editor, M9): *Metrics* (pick **1 ring + up to 3 lines**: RAM, CPU, GPU, disk, ↑/↓ network, battery %,
  battery time, CPU/GPU/laptop temperature) and *Tools* (any implemented tool) — toggles + drag reorder + live preview of
  the pill; Reset; Export/Import (`toolbox.layout.json`, versioned migration). Unavailable metrics are listed disabled with
  the reason (e.g. "CPU temperature — needs hardware sensors (off)").
- Instant apply (no restart); survives restart and `--toolbar-only`. Opacity, size (S/M/L), click-through when locked
  (optional), hide under fullscreen apps.
- ✔ add/remove/reorder live; vertical docked capture; toolbar-only restart keeps layout; UIA names.

**Status (2026-12-05): V8-13a runtime-verified.** Code `26cfde7`; startup and Dark-tab fixes `b338771`;
gates re-run on HEAD `a370fe6`.
The floating pill measured **223 × 83 px = 178 × 66 DIP** at 125 % DPI with its grip, live ring, two metric
lines, divider and ellipsis; the open drawer measured **223 × 289 px**. A `--portable --toolbar-only` run
showed only the toolbar window and its ring ran Boost (108 working sets trimmed, logged). Light and Dark
captures are in `artifacts/v8-13a/`. Vertical dock/tuck, fullscreen hide and the desktop-switch matrix remain
with V8-13b/d.

## 11. RESTORE v2 (card V8-15)

**Before:** drift card (default browser etc.), Undo Center in Settings.
**Now:** Restore page, two tabs.
- **Default settings (O13):** title "These default settings were changed", "Recommend restoring {n} items"; "Manual reset"
  expandable rows (default browser, PDF/image/mail handlers, hosts, proxy, new startup entries, Explorer/taskbar settings
  FPM changed via Debloat) with **Restore** (open the right Settings page or apply FPM's own backup), **Keep current** (accept
  as baseline), external-link rows. Drift checked at startup + every 15 min.
- **Undo & recovery (M6):** one timeline of everything FPM changed — cleanup runs (quarantine restore), debloat runs (journal
  undo), Android batches (snapshot restore), startup toggles, hosts block, restore points (read-only list + "Open System
  Restore"). Filter by type/date; each entry shows what/when/size, and the one undo action, or "Not reversible — reason".
- **Restore points:** "Create restore point now" (helper, confirmed), last restore point date; warning when System Protection
  is off with "Open System Protection settings".

**Status (2026-12-05): V8-15 runtime-verified.** Code `68a2790` (continues checkpoint `2b6e691`).
The Restore page measures a persisted baseline for browser/PDF/image/mail, proxy, startup, hosts and
Debloat-journal Explorer/taskbar changes; it refreshes at startup and every 15 minutes, keeps current
values as the baseline, and confirms proxy and restore-point writes. The timeline combines bounded
cleanup/quarantine, Debloat, startup-journal, Android-snapshot, hosts and restore-point entries with
type/date filters; each row has a real undo or names its owner. Gates: build **0/0**, **700 tests**,
lint **289/11**, contrast **OK both**, IconGen **113/213**. A non-elevated read of the Windows
restore-point list returns access denied on this PC, so the page states that and keeps both System
Protection/System Restore routes; creation still needs UAC and was not pressed live.

## 12. AGENTS v2 (card V8-16)

**Before:** Agent Security Sandbox via Windows Sandbox `.wsb`; AI tool discovery for cleanup.
**Now:** "Agent management · Preview" with three cards:
1. **Agent Security Sandbox (O14):** original two-cube illustration with steps ① Configure ② Deploy; options (folders
   read-only by default, network, clipboard, vGPU off), **Create sandbox and deploy**; edition + feature detection (Home =
   honest "not available on Windows Home" with VM guidance), guided enable via helper + reboot notice.
2. **Detected AI agents & IDEs** (`IAiToolDiscoveryService`): Antigravity, Freebuff, Omnirush, Cursor, VS Code, Windsurf,
   Claude/ChatGPT desktop, Ollama/LM Studio — version, running state, cache size, startup entry, **Run in sandbox** (where
   possible), **Clean cache** (opens Deep cleanup filtered to that app), cache budget (recommendation-only alerts).
3. **Agent footprint report (read-only):** agents that start with Windows, scheduled tasks they own, folders they write to
   (sizes only), local listening ports owned by agent processes, exported as redacted Markdown. Never reads configs, tokens
   or chats.

**Acceptance (2026-12-05, code `0c74d1b`, evidence `36e477f`):** implemented and observed live. The page measured **3 installed · 2 running ·
408.57–409.29 MB in supported caches** (Antigravity 2.33.0 not running, 1.1 MB; Freebuff 0.0.208.0 running 6 processes, 212.26 MB;
VS Code 1.149.0 running 12 processes, 195.2 MB) and a **5 folder / 5 listening-port / 1.22 GB** footprint with 0 startup
items. UIA exposed named agent and folder rows (no CLR type names). On this **Windows 11 Home (`EditionID=Core`)** the card
states `Not available on Windows Home`, disables creation and offers only guidance plus Windows Features; no sandbox was
faked or launched. The typed `EnableSandboxFeature` helper path and its confirmation are unit-tested; no UAC prompt was
pressed. Clean cache opened Deep cleanup filtered to Freebuff (`1 measured cache row(s), 25.95 MB`). Gates on the final
tree: build **0/0**, **712 tests**, lint **289/11**, contrast **OK both themes**, IconGen **113/213**.

## 13. DEBLOAT GATE & UX (card V8-17)

- Settings → **Features**: "Windows debloat" (Off), "Android debloat" (Off). Turning one on shows a one-time explainer
  (what it does, risks, undo, restore point) with **Turn on**.
- While Off: no nav item, no Apps hub row, no palette entries, `FPM.exe --debloat …` exits code 3 with "Windows debloat is
  turned off in Settings → Features." Existing journals/history stay readable in Restore → Undo.
- While On: nav item **Debloat** between Apps and AI Tools; tabs Windows / Android shown only for enabled ones.
- UX per DB-01…DB-06; keep every existing engine, preset, CLI, journal and test.
- ✔ default-off test, CLI refusal test, UIA visibility test.

## 14. SETTINGS v2 + ABOUT (card V8-18)

Reference-style collapsible groups (O12) with a search box and "Reset this section" per group:
| Group | Contents |
|---|---|
| Performance | Smart boost (on/off, RAM threshold, temp trigger, cooldown), Boost temp-file behaviour (§4), app usage tracking (local, delete history) |
| General | Start at sign-in (Run value `FPM`), restore toolbar at sign-in, close button minimizes to tray, remember last page, language (English/اردو + others), splash on/off |
| Appearance | Theme **System**/Light/Dark, reduce motion, tips on/off, density (Comfortable/Compact) |
| Features | Windows debloat (Off), Android debloat (Off), Agents preview (On), Hardware sensors (Off; explains admin + driver; D-043), Text selection toolbar (Off) |
| Desktop toolbar | show, edit toolbar ›, dock behaviour, opacity, size, hide in fullscreen |
| Cleanup | default mode, temp age, quarantine instead of delete, quarantine retention/size, whitelist ›, schedule (scan-only default), dry-run |
| Notifications | per-type toggles, quiet hours, full-screen quiet |
| Privacy & data | what is stored, paths, retention, export, reset app data (FPM only) |
| Help | **Take the tour again**, **Pin FPM to taskbar** (user-prompted API if verified, else how-to), keyboard shortcuts, open logs, Troubleshoot FPM |
| About & data | Activity, Diagnostics, **About** |

**About page:** emblem, "FPM", version + commit + build date, channel (Release/Debug/Portable), **Check for updates**
(GitHub Releases, user-started), licence GPL-3.0-or-later + "View licence", **Third-party notices** viewer, credits
(Win11Debloat MIT, UAD GPL-3.0), links (Repository, Report an issue, Releases, Security policy), disclaimer "Not affiliated
with Microsoft or Google. Use at your own risk."

## 15. FIRST-RUN GUIDED TOUR + HELP (card V8-19)

**Before:** one-page onboarding with settings choices only.
**Now:** two parts, skippable and replayable (Settings → Help).
1. **Welcome (existing, kept):** theme (System preselected), coexistence note, toolbar opt-in, schedule choice, privacy
   summary, then "Show me around" / "Skip".
2. **Coach-mark tour** (spotlight overlay, 7–9 steps, Next/Back/Skip, step dots, Esc exits, keyboard + screen-reader
   friendly, reduced motion = no spotlight animation): Boost · Health check · Deep cleanup (explains review-before-delete) ·
   Storage · Apps/Process · AI Tools & desktop toolbar · Restore & Undo · Settings → Features (where Debloat is) · `Ctrl+K`.
   Optional final step "Pin FPM to taskbar" (user-prompted API if verified, else how-to).
- Targets are `TourAnchor` attached properties; if an anchor isn't visible (compact mode, feature off) the step is skipped.
- **Contextual help:** "?" in every page header opens a short help sheet. **What's new** sheet once after an update (from
  `CHANGELOG.md`).

## 16. TROUBLESHOOT (card V8-14)

Protection → **Troubleshoot ›** (in-app page, pop-out available) with category cards. Every fix: explains → shows exactly
what will run → confirm → run (helper if elevated) → verify → log → result. Typed commands only; no `cmd /c`, no scripts.
| Category | Fixes (typed) | Elevation |
|---|---|---|
| Internet | Diagnose (existing network test), Flush DNS, Renew IP, Reset Winsock (reboot notice), open Windows network troubleshooter page | Winsock: helper |
| Windows Update | Show last status/error, Clear update download cache (existing rule via approval), Restart update services | helper |
| Microsoft Store apps | Reset Store cache (`wsreset.exe`); re-register is **not** offered | none |
| Taskbar & Explorer | Restart Explorer, rebuild icon/thumbnail cache (existing) | none |
| System files | **Check** `sfc /verifyonly` → offer **Repair** `sfc /scannow`; `DISM /Online /Cleanup-Image /ScanHealth` → offer `/RestoreHealth` (long, cancellable, progress from output) | helper |
| Audio / Bluetooth / Printer | Restart the service (`Audiosrv`, `bthserv`, `Spooler`) with confirm; open the matching Settings page | helper |
| Disk | Analyze (read-only optimize status), open Optimize Drives; `chkdsk /scan` online only, never `/f /r` silently | helper |
| FPM itself | Maintenance readiness check, reset toolbar position, rebuild FPM caches, open logs, export diagnostic bundle (redacted) | none |
New helper commands (closed set, validated): `RunSfc(VerifyOnly|ScanNow)`, `RunDism(ScanHealth|RestoreHealth)`,
`RestartService(Audiosrv|bthserv|Spooler|wuauserv|bits)`, `ChkdskScan(volume)`. Legacy `msdt` troubleshooters are
deprecated by Windows — do not use them. Each fix has tests for argument building and for refusal.

---

## 17. INSTALLER PIPELINE (card V8-02 — do early; the owner asked for it to be run and verified)

### 17.1 Inspect first (record results in `AGENT_STATE.md`)
Read `app/src/PCManager/PCManager.csproj`, the helper `.csproj`, `Directory.Build.props`, `app/global.json` and the current
`installer/FPM.iss`. Record: `AssemblyName` (expected `FPM`), version source, `TargetFramework` (`net8.0-windows…`),
`ApplicationIcon` path, helper exe name, **the existing AppId GUID** (copy verbatim; never generate a new one), the wizard
image file names, and everything `[Code]` does (graceful `--exit`, migration note, user-data prompt) — keep it.

### 17.2 Findings to fix
1. **Version.** BUILD_STATUS shows FPM built as `3.23.3.0`, Microsoft PC Manager's version (v7 §3 forbids it). Set FPM's own
   version **once** in `Directory.Build.props` (`<Version>1.0.0</Version>` unless the owner picks another); every artifact
   reads it. **Upgrade risk:** a machine may have the `3.23.3.0` build installed and `1.0.0` compares as older. Inno does not
   block it, but check (a) the update check compares only against GitHub Release tags and never offers "3.23.3" as newer;
   (b) settings/migration code does not key behaviour on the version number going down; (c) the same AppId makes the upgrade
   replace the old Add/Remove Programs entry instead of adding a second one.
2. **Installer size 380 MB / portable 360 MB.** Likely cause: publishing into `publish\` while earlier outputs
   (`publish\installer\*.exe`, `publish\*.zip`) sit in the same tree, so the `[Files]` wildcard packs old installers/zips.
   Fix: publish into a **dedicated, freshly cleaned `publish\app\`**, outputs only in `installer-output\`, drop `*.pdb`. List
   the 30 largest payload files and record real sizes before/after. Do not claim a size you did not measure.
3. **Silent install "exit 0, nothing installed".** The setup stub elevates via UAC; from a non-interactive agent shell the
   elevated child cannot start and the stub's exit code is not the child's. Re-test with logging (§17.5).
4. **Rename** `installer/FPM.iss` → root `installer.iss` with `git mv`; fix every relative path (`LicenseFile=LICENSE`,
   `SetupIconFile=<verified>`, `OutputDir=installer-output`, wizard images `installer\<name>`); update CI workflows,
   README, AGENTS.md, docs; gate: `git grep -n "FPM.iss"` returns nothing.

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
$iss        = Join-Path $root 'installer.iss'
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
if ($version -notmatch '^\d+\.\d+\.\d+(\.\d+)?$') { throw "Version '$version' must be numeric x.y.z for VersionInfoVersion." }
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
`.gitignore` must contain `publish/` and `installer-output/` (verify with `git check-ignore -v`). If the first
`dotnet test` fails because a test host is locked, wait ~45 s (IDE BuildHost) and rerun; never kill the IDE.

### 17.4 `installer.iss` (repo root) — required shape (edit the moved file; keep its AppId and `[Code]`)
```ini
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef PublishDir
  #define PublishDir "publish\app"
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
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\FPM
DefaultGroupName=FPM
DisableProgramGroupPage=no
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=installer-output
OutputBaseFilename=FPM-Setup-{#AppVersion}
SetupIconFile=<verified path to fpm.ico>
UninstallDisplayIcon={app}\FPM.exe
UninstallDisplayName=FPM
WizardStyle=modern
WizardImageFile=installer\<existing yellow large image>
WizardSmallImageFile=installer\<existing yellow small image>
LicenseFile=LICENSE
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
- `VersionInfoVersion` must be numeric (the script enforces it). With `/DPublishDir` containing spaces ISCC still receives it as
  one argument.
- **Startup/toolbar tasks:** do not write HKCU from an elevated setup (it may be a different account). Write the ticked
  choices to `{app}\install-choices.json`; on first launch FPM reads it once and applies them **for the signed-in user**
  through its own `AppStartupService`/toolbar settings, then records them as applied.
- Finish page note: "To pin FPM, right-click it in Start → Pin to taskbar." (Windows has no silent pin API.)
- Uninstall keeps the existing user-data question (default **No**) and never touches Microsoft PC Manager.
- Add/Remove Programs entry (name, version, publisher, icon, uninstaller, support/update URLs) comes from `[Setup]`.

### 17.5 Verify (record each line in `BUILD_STATUS.md`)
1. `powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Portable` → exits 0; ISCC log ends with
   "Successful compile"; prints installer, portable zip and `SHA256SUMS.txt`; payload size recorded.
2. **Per-user silent (agent can run, no UAC):** `Start-Process installer-output\FPM-Setup-<v>.exe -ArgumentList
   '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/CURRENTUSER',"/LOG=$env:TEMP\fpm-setup.log" -Wait -PassThru` → ExitCode 0,
   `%LOCALAPPDATA%\Programs\FPM\FPM.exe` exists, HKCU `…\Uninstall\{AppId}_is1` has DisplayName/DisplayVersion/DisplayIcon/
   Publisher. Launch → `--exit` → `unins000.exe /VERYSILENT` → folder and key gone.
3. **All-users (owner runs from an elevated terminal):** same with `/ALLUSERS` → `C:\Program Files\FPM`, HKLM key, Start-menu +
   desktop shortcuts with the AUMID.
4. **Upgrade from the 3.23.3.0 build (per-user; agent can run):** install the old `FPM-Setup-3.23.3.0.exe` with `/CURRENTUSER`
   (or reuse an install), change one setting, install the new build the same way. Pass when: exactly **one** FPM entry in
   Add/Remove Programs with the new version; files replaced; the setting survives; the update check does not offer 3.23.3;
   the app starts and `--exit` works. No old installer → record the row open — never fake it.
5. Coexistence with Microsoft PC Manager, Windows 10 + 11, all-users upgrade — owner-run rows; mark open if not run.

---

## 18. README, ABOUT, DESCRIPTION, TOPICS, RELEASE (cards V8-22, V8-23)

**README.md structure** (open-source style; every claim true for the shipped build; real screenshots only):
1. Centered logo block (`<p align="center"><img src="docs/images/logo.svg" width="140"></p>`), then `# FPM`, one-line
   description, badges: latest release, downloads, licence GPL-3.0, CI status, platform Windows 10 | 11, .NET 8.
2. Hero screenshot pair (`<picture>` Light/Dark) of Home at 460×680.
3. Table of contents.
4. **Features** grouped like the app: Home & Boost · Health check · Deep cleanup & One-Click · Storage · Apps & Process ·
   Memory · Protection & Troubleshoot · AI Tools & Desktop toolbar · Restore & Undo · Agents · Debloat (opt-in) · Android
   debloat (opt-in) · Privacy (no telemetry).
5. **Screenshots** gallery (3-column table): Home Light/Dark, Health check running + result, Deep cleanup review + report,
   Process, Storage, Disk analysis, Toolbar floating + docked, Debloat Windows, Android, Settings, installer wizard.
6. **Install**: download `FPM-Setup-x.y.z.exe` from Releases → run → "for all users" or "only for me"; verify with
   `Get-FileHash` against `SHA256SUMS.txt`; SmartScreen note (unsigned → More info → Run anyway, or wait for signing);
   silent install switches; portable zip; uninstall.
7. **Quick start** (5 steps mirroring the tour) · **Safety model** · **Build from source** (exact commands +
   `build-installer.ps1`) · **Project structure** · **Contributing** · **Roadmap** · **FAQ/Troubleshooting** · **Privacy** ·
   **Licence** · **Acknowledgements** (Win11Debloat MIT, UAD GPL-3.0) · **Disclaimer** (not affiliated with Microsoft or
   Google; works alongside Microsoft PC Manager).

Screenshots: produce with the dev-only capture mode (`--screenshot <page> <theme> <width>` or PrintWindow), < 300 KB each,
in `docs/images/`, with alt text. Missing captures are listed as missing — **never mock them**. Microsoft's screenshots in
`reference/screenshots/` are never used in the README.

**GitHub description (≤ 350):** `FPM — free, open-source Windows 10/11 PC manager: Boost, Health check, safe review-first
cleanup (AI IDEs, dev tools, browsers, Windows), storage & RAM insights, desktop toolbar with live stats, Troubleshoot,
and opt-in Windows & Android debloat. Local-first, no telemetry.`
**Topics:** `windows`, `windows-11`, `windows-10`, `pc-manager`, `system-optimizer`, `cleaner`, `disk-cleanup`, `debloat`,
`android-debloat`, `adb`, `privacy`, `system-monitor`, `wpf`, `dotnet`, `csharp`, `fluent-design`, `open-source`, `gpl-3`.
**Website:** the Releases page. **Social preview:** existing 1280×640 banner.
Commands are printed for the owner; run `gh repo edit` only after explicit confirmation.

**Release v1.0.0:** `CHANGELOG.md` section → tag `v1.0.0` → `release.yml` builds, tests, runs `build-installer.ps1`, uploads
`FPM-Setup-1.0.0.exe`, `FPM-portable-1.0.0.zip`, `SHA256SUMS.txt`, notes from the changelog (install steps + SmartScreen
note). Push/tag **only after the owner confirms** (Q-05). After publishing, download the installer from the Release page
and verify its hash and a per-user install.

---

## 19. TASK CARDS v8.2 (in order; one per session; add this wave to `docs/readiness/PHASE2_PLAN.md`)

Every card's Definition of Done = FreeBuff 00 §4 (build 0/0, tests green, Light **and** Dark, 360/460/640/1280, reduced
motion, keyboard + automation names, tokens only, real data, CHANGELOG, commit) **plus** the ✔ lines of the items it names.
Owner-runtime checks that cannot be run are written as open, never as passed.

| ID | Card | Reads | Done when |
|---|---|---|---|
| **V8-00** | Re-baseline: gates green, reconcile §2 with code, mark §8 items already DONE, confirm §19.1 paths, add V8 wave to PHASE2_PLAN, point AGENTS.md at v8.2 | §2, §8, §19.1 | state table and path map match the code |
| **V8-00b** | Dev-instance isolation (`--dev`: own data folder, mutex, pipe, AUMID, "DEV" badge, build output in `artifacts/dev/`) + capture harness (`tools/capture-matrix.ps1`, `tools/uia-probe.ps1`) — carried from v8_03 A1; every later capture uses it | v8_03 A1 | dev instance runs beside the owner's `FPM.exe --toolbar-only`; captures made without touching it |
| **V8-00c** | Docs refresh: PROJECT_SPEC rewritten for FPM, BUILD_STATUS current snapshot + archive, CHANGELOG consolidated, `docs/readiness/ACCEPTANCE_RUNS.md` ledger — carried from v8_03 A2 | v8_03 A2 | docs describe the real build; every unchecked runtime item is in the ledger |
| **V8-00d** | `.gitignore` + repo hygiene audit (§19.3) | §19.3 | forbidden-file check, secret scan, tracked-file report written; nothing pushed |
| **V8-01** | REA v2 pass on the §6.4 screens + `docs/dev/POPUP_SPECS.md` (seeded from §6.2) + screenshot compare (prompt D) | §6 | audit v2 rows written; §6.3 rows confirmed or changed; NOT TESTABLE rows cite §6.2 |
| **V8-02** | Installer pipeline: version fix, `git mv` to `installer.iss`, `build-installer.ps1`, size fix, per-user silent + upgrade verify | §17 | script exits 0; ISCC success; per-user install/upgrade/uninstall verified; sizes recorded; `git grep FPM.iss` empty |
| **V8-03a** | Window 460×680 default, breakpoints 440/641/960, 64 DIP rail, label wrap + tooltip | §4, SH-01, SH-02 | captures at 360/460/640/1280; no clipped labels |
| **V8-03b** | Theme = System (live follow, DWM title bar, tray icon swap); surface rhythm; blue→gold mapping | SH-03, SH-04, §8.13 | Windows mode change reflected < 1 s; contrast script green |
| **V8-03c** | Title-bar back arrow + search icon → palette; window titles; remember last page | SH-05…07 | UIA names; setting round-trip test |
| **V8-04** | `FeatureWindow` + `SubPage` (back arrow, Pop-out) + window registry + palette/tray routes | §7.6, §6.3 | single instance, geometry memory, survives hidden main window; page↔window share one VM (tests) |
| **V8-05** | Rocket-in-button Boost + temp-file consent change (closes U7 leftovers) | §7.2, §4 | state/visual tests; reduced-motion, error and cancel captures |
| **V8-06a** | `HealthCheckRunner`: 7 stages over existing services, cancel → Incomplete, result model (no UI) | §7.1 | tests with fakes: order, cancel, Unavailable stage; runner references no delete API |
| **V8-06b** | Health check window, running state: header, hairline, Level-1 illustration, chips, 7-row checklist | §7.1 | running/cancelled captures, both themes, reduced motion |
| **V8-06c** | Result cards, report tab, Optimize now → Deep cleanup review, Home card | §7.1, M5 | Optimize never deletes before Confirm (test); cards update after a verified run |
| **V8-06d** | *(optional)* Level-2 isometric illustration | §7.1 | owner approves capture, otherwise skipped |
| **V8-07** | Process page (in-app, back arrow, Pop-out) with Memory tab | §7.4, M4 | End = graceful → confirm → End task; protected-list tests; capture vs O10 |
| **V8-08a** | Deep cleanup window shell, mode chooser → profiles, scan wiring, every entry point redirected | §7.3, M1 | Home/Storage/tray/toolbar/palette/Health check open the same window (UIA) |
| **V8-08b** | Grouped review (categories, tiers, stable #), sticky selection bar with **Delete selected**, Advanced command box, confirm sheet | §7.3 | parser/approval tests unchanged and green; keyboard selection works |
| **V8-08c** | Report (freed, before/after, skipped reasons), Undo link, Advanced tab = Cleanup Center, row dissolve | §7.3 | report figures come from re-measurement (test) |
| **V8-09** | Startup page (in-app) | §7.5 | toggles + undo toast; "New" baseline test |
| **V8-10a** | Storage page rows + drive card in reference order; new FPM rows | ST-01…03 | every row routes correctly; captures vs O8 |
| **V8-10b** | Disk analysis window: Map · Treemap · Growth · Drive health (moves existing cards, L11) | M2 | old cards redirect; tabs load lazily |
| **V8-10c** | Files page: Downloads · Large files · Duplicates, one selection bar, Recycle Bin review | M3, ST-04…06 | Recycle Bin only; never the last duplicate (existing tests green) |
| **V8-11** | Apps v2: hub, Deep uninstall page, app details, App updates spike | AP-01…04 | winget absent → honest Unavailable; no auto-update; capture vs O9 |
| **V8-12** | AI Tools v2 + new local tools + Circle to Act verification | §9 | **DONE 2026-12-04** — O11 settings expander with shortcut record/clear/conflict check, text-selection and desktop-toolbar toggles, category chips, 3/4–6-column grid and right-click pin/hide; local hash, resize, units, text cleaner, color picker, focus timer, clipboard settings and Windows OCR/Circle to Act. Code commit `a02da69`. **Runtime follow-up 2026-12-05 (`a370fe6`):** Home Circle-to-Act strip, Circle tool window and region overlay captured Light/Dark; built-output UIA returned each tool card’s `AutomationProperties.Name`/`HelpText`; the accessibility item is complete; Dark tab body fixed in `b338771`. **Open:** QR omitted (no decoder package), provider-key DPAPI UI/global hotkey/selection toolbar not present, no 360/460/640/1280 matrix |
| **V8-13a** | Toolbar pill redesign (grip, ring, two metric lines, divider, "…"); ring click = Boost | §10 | **DONE 2026-12-05** — code `26cfde7`; runtime fixes `b338771`; gates re-run on HEAD `a370fe6` (0/0, 693 tests, lint 289/11, contrast OK both, IconGen 113/213); pill 178×66 DIP / drawer 178×231 DIP at 125 % DPI, Light+Dark captures, Home strip and Circle tool verified; portable `--toolbar-only` ring Boost logged 108 working sets trimmed with only the toolbar present |
| **V8-13b** | Vertical edge dock + tuck/slide-out; top/bottom stay horizontal | §10 | left/right docked captures vs O6; fullscreen hide still works |
| **V8-13c** | "…" flyout + single "Edit toolbar" editor (1 ring + ≤ 3 lines, tools, preview), layout migration | §10, M9 | live add/remove/reorder; toolbar-only restart keeps layout; migration test |
| **V8-13d** | Virtual-desktop test: runbook `docs/dev/VIRTUAL_DESKTOP_TEST.md` (3 desktops, 2 monitors: toolbar, feature windows, main window with "show on all desktops" on and off); agent prepares, owner runs, results go to ACCEPTANCE_RUNS | FreeBuff 02 W2, L14 | results recorded; failures become fix cards; no pass claimed without the run |
| **V8-14a** | Protection rows in reference order, inline scan progress, status banner | PR-01…03 | captures vs O7; banner names the real item |
| **V8-14b** | Helper: `RunSfc`, `RunDism`, `RestartService`, `ChkdskScan` typed commands + validation | §16 | argument and refusal tests per command; unknown values rejected |
| **V8-14c** | Troubleshoot page: categories, explain → preview → confirm → run → verify → log | §16 | every fix confirmed and logged; declined UAC shows SKIPPED_ELEVATION |
| **V8-15** | Restore v2: Default settings + Undo & recovery timeline + restore points | §11, M6 | **DONE 2026-12-05** — code `68a2790`; baseline + 15-min drift, real proxy write, startup journal, timeline type/date filters, confirmed restore-point request; build 0/0, 700 tests, lint 289/11, contrast OK both, IconGen 113/213; restore-point list access-denied state stated honestly |
| **V8-16** | Agents v2: sandbox (edition-aware), detected agents, footprint report | §12 | **DONE 2026-12-05** — code `0c74d1b`, evidence `36e477f`; live page measured 3 installed / 2 running / 408.57–409.29 MB caches and a 5-folder, 5-port, 1.22 GB footprint; Home sandbox state honest; typed helper enable path + confirmation tested; redacted Markdown; UIA names; build 0/0, 712 tests, lint 289/11, contrast OK both, IconGen 113/213 |
| **V8-17** | Debloat gate (default Off) + guided Debloat UX | §13, DB-01…06 | **DONE 2026-12-06** — code `bba062e`; both modules Off by default with a one-time inline explainer + **Turn on**; off-state UIA shows no rail item/Apps row/palette entry and `--debloat` exits 3 with the exact refusal; enabled rail sits between Apps and AI Tools and tabs follow Windows/Android enablement; 715 tests, build 0/0, lint 289/11, contrast OK both, IconGen 113/213. No live debloat apply/UAC run or Android device action |
| **V8-18** | Settings v2 (search, groups, reset section) + About page | §14 | **DONE 2026-12-06** — code `4d44c3e`; ten searchable collapsible groups with per-section reset, keyword reach for every control, expansion restore and no-results state; About reads real version, commit, build date, channel and runtime. Live search/collapse/reset/About evidence and Light/Dark captures `artifacts/v8-18/`; 757 tests, build 0/0, lint 265/10, contrast OK both, IconGen 113/213. External links, every reset path and the full responsive matrix remain open. |
| **V8-19** | Guided tour + contextual help + What's new + Pin-to-taskbar button | §15 | **DONE 2026-12-06** — code `987bd3b`; welcome hands off to a nine-step anchor-driven tour with Back/Next/Skip, dots and no spotlight animation; hidden anchors are skipped (compact verified at 360 DIP); shell **?**/F1 opens page help; What's New reads the shipped CHANGELOG once per build; Settings → Help replays the tour and gives the manual taskbar-pin step. 769 tests, build 0/0, lint 265/10, contrast OK both, IconGen 113/213; Light/Dark captures `artifacts/v8-19/`. Keyboard event delivery, screen-reader session and the full responsive/DPI matrix remain open. |
| **V8-20** | Tray, notifications, palette entries for all new surfaces; Feedback polish | UX-06, FB-01 | **DONE 2026-12-06** — code `427c2bd`; tray **Pages**/**Windows** catalogs cover every page (Debloat gated) and all 11 feature windows with a `--tray-smoke` audit; Notifications has per-type switches for the three real producers and quiet-mode suppression with logged reasons; Feedback adds the local redacted bundle and pre-filled issue with no upload; palette reaches Feedback. 780 tests, build 0/0, lint 265/10, contrast OK both, IconGen 113/213; Light/Dark captures in `artifacts/v8-20/` at 125 % DPI. Shell balloon capture, real tray click, Boost/cleanup producers and the 360/460/640/1280 matrix remain open. |
| **V8-21** | Visual/accessibility QA matrix; closes U8–U11 captures; contrast; DPI 100–200 % | §8 | **DONE 2026-12-07** — code `5a0441d`; 150 real captures (16 pages × 4 widths × Light/Dark + 11 windows × both), 86 UIA dumps, contact sheets, contrast OK both themes; fixed 360 DIP Storage glyphs, Deep uninstall/Agents reflow, header wrapping, Toolbox columns and Files bar; 780 tests, build 0/0, lint 265/10, IconGen 113/213; `docs/dev/UI_QA_v8.md` records open DPI 100/150/200 %, screen reader/keyboard-only and U8/U9 motion items |
| **V8-21a** | Performance measurement (40 Hz-aware: cold/warm start, idle RAM full app and `--toolbar-only`, scan files/s, dropped frames vs the refresh interval, 1 h soak) — carried from v8_03 Z6 | v8_03 Z6 | **DONE 2026-12-07** — code `d10af36`; Release startup p50 1.72 s/p95 1.78 s, idle private 83.5–94.6 MB full / 54.9–67.8 MB toolbar-only, warm scan p50 1.38 s/94k files/s, 40 Hz scan p50 23–29.7 ms/p95 45.7–67.9 ms; **60-min soak** WS 249→241.9 MB, private 162.2→140.2 MB, no crash/unbounded growth. Idle-RAM and frame budgets logged as misses; .NET runtime-dialog build fix `c1c410a`; evidence in `docs/dev/PERFORMANCE_v8.md` |
| **V8-21b** | Accessibility + localization: UIA probe for every control, Narrator smoke test (Home, Deep cleanup, Settings), high contrast, keyboard-only cleanup run, Urdu RTL review per page, `lint-i18n` ratchet — carried from v8_03 Z7 | v8_03 Z7 | **DONE 2026-12-09 (automation) / PARTIAL overall** — 15 RTL pages at 460/1280, 11 windows, palette/help/tour/toolbar captured; tour mirror, Protection subtitle, compact Storage header, duplicate Start label and rail labels fixed; 100 % + 125 % DPI captured; reduced motion and scroll/back-to-top/scroll-memory driven live; guarded a11y **0 unnamed / 0 focus escape** on Home/Settings/Deep cleanup; 788 tests, Debug+Release 0/0, lint 265/10, i18n 0 literals, contrast OK, IconGen 113/213. **Human-blocked:** Narrator/NVDA speech, DPI 150/200 % (owner display scale), subjective visual taste. Evidence: `docs/dev/UI_QA_v8.md` addendum. |
| **V8-21c1** | Notification centre + undo toasts (X4/UX-01) | §3.2 X4, UX-01 | **DONE 2026-12-09**: 50-entry settings-backed history behind the title-bar bell, named flyout rows, mark-all-read/clear, unread badge; global 6-second undo toast for Startup toggles with Escape/outside-click close. **797 tests**, Debug+Release 0/0, lint 263/10, i18n 1,043 keys/0 literals, contrast OK, IconGen 113/213, a11y 0 unnamed/0 escape. Live: real Undo click reverted OneDrive and marked the journal undone; auto-dismiss logged **6000 ms**; Esc and outside click closed without undo; unread badge survived restart, read state stayed read, and clear stayed empty after restart. Final OneDrive Off, journal all undone, history empty. Not checked: notification-centre Escape/outside close, new-surface RTL/screen-reader. Evidence: `artifacts/v8-21c1/`, `docs/dev/UI_QA_v8.md`. |
| **V8-21c** | Carried feature sweep (split into V8-21c1… per the sizing rule): the "still valid" rows of §3.2 — notification centre + undo toasts, Sparkline/RadialGauge/SegmentedBar, StateView, density/shortcuts overlay/context menus/drag-drop, lint to zero; catalog gaps + identity flow + assembly split, scheduler/portable/focus mode/usage tracker, Windows-debloat upgrades (Appx journal, presets, timeline), Android upgrades, toolbar alerts/battery report/hotkey, Jump List/toast actions/CLI report | §3.2 | each sub-card meets its v8_0x acceptance lines |
| **V8-21d** | Security + supply chain + VM matrix: vulnerable-package check, CodeQL, gitleaks history scan, helper pipe/replay tests, notices refresh, SBOM, SHA256SUMS, installer matrix in a VM (owner provides) — carried from v8_03 Z3/Z8 | v8_03 Z3, Z8 | results in ACCEPTANCE_RUNS; open rows listed |
| **V8-22** | README v2, screenshots, About text, description/topics commands | §18 | README links resolve; no mocked images; repo URL consistent |
| **V8-23** | Release v1.0.0 (owner-confirmed): tag, CI release, download-and-install check from the Release page | §17.5, §18 | Release has setup + portable + checksums; install from download verified |

**Sizing rule:** if a card still cannot finish in one session, stop at a green build, record the split (`V8-06a1`,
`V8-06a2` …) in `AGENT_STATE.md`, and continue next session. Never leave the tree red.

### 19.1 File-location map (where new code goes)

Project folders are the ones that already exist (AGENT_STATE shows `app/src/Core/…` and `app/src/PCManager/…`);
**V8-00 confirms the real folder of each project and corrects this table in `AGENT_STATE.md`** before any card adds files.
Use existing sub-folders and namespaces; create only the folders named here. Files < 400 lines; split XAML into partial
user controls under the surface's folder.

| Feature | Core (models, rules — no WPF) | Services (I/O, Windows APIs) | ViewModels | Shell (`PCManager`) | Tests |
|---|---|---|---|---|---|
| Window/page framework | `Windows/FeatureWindowKey.cs` | — | `Windows/FeatureWindowRegistry.cs`, `SubPageHost.cs` | `Controls/FeatureWindow.cs`, `Controls/SubPage.cs`, `Services/FeatureWindowService.cs` | `FeatureWindowRegistryTests`, `SubPagePopOutTests` |
| Boost rocket | `Boost/` (existing state machine) | existing | existing `BoostViewModel` | `Controls/Boost/BoostButton.xaml(.cs)` (inside `BoostAnimationHost`) | `BoostVisualStateTests` |
| Health check | `HealthCheck/HealthStage.cs`, `HealthCheckResult.cs`, `UsageTraceRule.cs` | `HealthCheck/HealthCheckRunner.cs`, `UsageTraceScanner.cs` | `HealthCheck/HealthCheckViewModel.cs`, `HealthResultCardViewModel.cs` | `Views/HealthCheck/HealthCheckWindow.xaml`, `RunningView.xaml`, `ResultView.xaml`, `ReportView.xaml` | `HealthCheckRunnerTests`, `UsageTraceScannerTests` |
| Process | — | existing process/memory services | `Process/ProcessPageViewModel.cs` | `Views/Process/ProcessPage.xaml`, `AppsTab.xaml`, `BackgroundTab.xaml`, `MemoryTab.xaml` | `ProcessPageViewModelTests` |
| Deep cleanup | `Cleanup/CleanupMode.cs` (maps to existing profiles) | existing coordinator | `Cleanup/DeepCleanupViewModel.cs`, `CleanupGroupViewModel.cs` | `Views/Cleanup/DeepCleanupWindow.xaml`, `ReviewView.xaml`, `ConfirmSheet.xaml`, `ReportView.xaml` | `DeepCleanupViewModelTests` |
| Startup | — | existing startup services | `Startup/StartupPageViewModel.cs` | `Views/Startup/StartupPage.xaml` | `StartupPageViewModelTests` |
| Storage | — | existing map/growth/drive/files services | `Storage/DiskAnalysisViewModel.cs`, `FilesPageViewModel.cs` | `Views/Storage/DiskAnalysisWindow.xaml`, `FilesPage.xaml` (+ partial per tab) | `FilesPageViewModelTests` |
| Apps | `Apps/AppUpdateCandidate.cs` | `Apps/WingetService.cs` | `Apps/DeepUninstallViewModel.cs`, `AppDetailsViewModel.cs`, `AppUpdatesViewModel.cs` | `Views/Apps/DeepUninstallPage.xaml`, `AppDetailsSheet.xaml` | `WingetParserTests` (recorded fixtures) |
| AI tools | `Tools/UnitTables.cs`, `Tools/TextCleaner.cs` | `Tools/ColorPickerService.cs`, `FileHashService.cs`, `ImageConvertService.cs`, `QrDecodeService.cs` | `Tools/<Tool>ViewModel.cs` | `Views/Tools/<Tool>Window.xaml` | one test class per tool |
| Toolbar v2 | `Toolbar/ToolbarLayout.cs` (versioned) | existing layout service + migration | `Toolbar/ToolbarEditorViewModel.cs` | `Views/Toolbar/ToolbarPill.xaml`, `ToolbarDocked.xaml`, `ToolbarFlyout.xaml`, `ToolbarEditorWindow.xaml` | `ToolbarLayoutMigrationTests` |
| Troubleshoot | `Troubleshoot/TroubleshootFix.cs` | `Troubleshoot/TroubleshootService.cs` | `Troubleshoot/TroubleshootViewModel.cs` | `Views/Troubleshoot/TroubleshootPage.xaml` | `TroubleshootServiceTests` |
| Helper commands | `Helper/HelperCommand` (extend the closed enum + request types) | — | — | — | `HelperCommandValidationTests` |
| Restore v2 | `Restore/UndoEntry.cs` | `Restore/UndoTimelineService.cs` (reads existing journals) | `Restore/RestoreViewModel.cs` | `Views/Restore/DefaultsTab.xaml`, `UndoTab.xaml` | `UndoTimelineServiceTests` |
| Agents v2 | `Agents/AgentFootprint.cs` | `Agents/AgentFootprintService.cs` | `Agents/AgentsViewModel.cs` | `Views/Agents/` (existing page split into cards) | `AgentFootprintServiceTests` |
| Debloat gate | `Settings/FeatureFlags.cs` | existing settings service | existing Debloat/Shell VMs read flags | existing nav + Debloat views | `FeatureFlagTests`, `DebloatCliGateTests` |
| Settings / About | `Settings/SettingDescriptor.cs` (searchable index) | `About/BuildInfoService.cs` | `Settings/SettingsSearchViewModel.cs`, `About/AboutViewModel.cs` | `Views/Settings/` groups as partials, `Views/About/AboutView.xaml` | `SettingsSearchTests`, `BuildInfoTests` |
| Tour & help | `Tour/TourStep.cs` | — | `Tour/TourViewModel.cs` | `Controls/Tour/TourOverlay.xaml`, `TourAnchor.cs`, `Views/Help/` | `TourStepSkippingTests` |
| Installer | — | — | — | — | repo root `installer.iss`, `build-installer.ps1`, `installer-output/` (ignored) |

Rules: Core never references WPF; Services never reference ViewModels; scanners (incl. `UsageTraceScanner`) stay in the
read-only scanner namespace covered by the existing "scanner has no delete API" reflection test — extend that test to the new
scanners. New UI strings go to the existing English/Urdu `.resx` files.

### 19.3 `.gitignore` and repo hygiene audit (card V8-00d — before anything is pushed)

1. Run `git status`, `git ls-files`, `git ls-files -z | xargs -0 ls -l` (files > 1 MB) and write `docs/dev/REPO_AUDIT.md`.
2. **Must be ignored** (add if missing, then `git rm --cached` anything already tracked): `publish/`, `installer-output/`,
   `artifacts/`, `bin/`, `obj/`, `.vs/`, `TestResults/`, `*.user`, `*.log`, `Data/` (portable data),
   `/reference/` (third-party source and the owner's screenshots), `Microsoft PC Manager Installer.exe`,
   `REA_REFERENCE_AUDIT.md`, `/rea/`, `AGENT_STATE.md`, `docs/freebuff/`, `FPM_Master_Plan_*.md`, `FPM_Master_Prompt_*.md`,
   `*Master_Prompt*.md`, agent folders (`.antigravity/`, `.freebuff/`, `.omnirush/`, `.cursor/`, `.claude/`, `.gemini/`),
   signing material (`*.pfx`, `*.p12`, `*.snk`, `*.pem`, `.env*`), local app data (`cleanup_log.txt`, `debloat_log.txt`,
   `android_actions.log`, `journal/`, `backups/`, `quarantine/`).
3. **Must stay tracked:** source, `app/PCManager.sln`, `.csproj`, `Directory.Build.props`, `installer.iss`,
   `build-installer.ps1`, the installer wizard images, `Assets/`, `docs/images/`, `README.md`, `LICENSE`,
   `THIRD_PARTY_NOTICES.md`, `CHANGELOG.md`, `AGENTS.md`, `tools/`, tests and small fixtures. The owner decides whether
   `docs/readiness/` stays public (default: keep, after confirming it contains no secrets or personal paths).
4. **Prove it:** `git check-ignore -v` on a sample path for every rule above; `git ls-files` must list none of the
   forbidden items. Run `gitleaks detect` on the working tree and history.
5. If a secret or a forbidden large/proprietary file is in **history**, stop and tell the owner — rewriting history is
   destructive and needs approval; rotate any leaked secret.

**Owner decisions still open (ask once, do not block other cards):** D-043 hardware sensors driver · Q-05 push/signing ·
first public version number (default 1.0.0) · "Restore agents" = two sections (default) or one · **Q-H** keep the name
"Circle to Act" (default keep until V8-22, then re-decide; alternative "Capture & Act") · place the reference screenshots in
`reference/screenshots/` (§6.1).

---

## 20. ACCEPTANCE CHECKLIST v8.2 (adds to v7 §22; report each line with evidence)

**Look & flow**
- [ ] First run opens at 460×680 DIP in Standard layout; System theme followed live; rail labels never clip.
- [ ] Home, Protection, Storage, Apps, AI Tools, Restore, Agents, Settings follow the reference structure (§6.2) in gold;
      no Microsoft art, sentences or icons (L12, §6.5).
- [ ] Surfaces follow §6.3: Health check and Deep cleanup are windows; Process and Startup are in-app pages with a back arrow
      and Pop-out; all windows have min/max/close, remembered geometry, single instance.
- [ ] Boost rocket animation stays inside the button; reduced-motion/none variants verified.

**Features**
- [ ] Health check runs 7 stages with Cancel → Incomplete; Optimize now goes through review → Confirm → verified report.
- [ ] Every merged section (M1–M9) has a chooser/tabs, and every old entry point still works or redirects (L11).
- [ ] Toolbar: pill + vertical dock + "…" flyout; metrics and tools editable live; unavailable items disabled with reason.
- [ ] Troubleshoot fixes are typed, confirmed, logged, tested for argument building and refusal.
- [ ] Restore → Undo & recovery lists every FPM change with its real undo path.
- [ ] Debloat invisible and CLI-refused until enabled; enabled flow is guided with diff review and undo.
- [x] Guided tour runs on first launch, can be skipped and replayed; contextual help on every page.
      Done in V8-19 (`987bd3b`): welcome hand-off, nine anchors with compact skipping, shell `?` help and replay.
- [ ] Settings searchable with reset per section; About shows real version/commit/licence/notices.

**Release**
- [ ] `build-installer.ps1` produces setup + portable + `SHA256SUMS.txt` from a clean tree; FPM's own version everywhere;
      `installer.iss` is the only script name referenced.
- [ ] Per-user silent install/upgrade/uninstall verified; all-users install verified by the owner or listed open.
- [ ] README has real screenshots, install steps, safety model, credits, disclaimer; description and topics applied only
      after owner confirmation; GitHub Release published only after owner confirmation and its download verified.

**Carried requirements and hygiene**
- [ ] Every row of §3.1 is verified with evidence (splash, 3D icons incl. Memory, motion, toolbar survive/dock/Boost, virtual-desktop test, sensors, Toolbox editing, debloat features); rows not run are listed as open.
- [ ] `.gitignore` audit (§19.3) done; `git ls-files` free of forbidden items; gitleaks clean.
- [ ] Dev-instance isolation exists and every capture was taken with it.
- [ ] The "still valid" items of §3.2 are done or listed open in ACCEPTANCE_RUNS.

**Final rule (unchanged):** safety first, then measured data, then explicit approval, then verified execution, then polish.
If the code cannot prove an item is safe, it reports it and skips it.

**Begin with card V8-00.**
