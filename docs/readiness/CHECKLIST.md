# Ordered checklist (Phase 1 → Phase 2)

Order matters: each item's verification is the next item's prerequisite. Estimates are focused
working time for one agent session, not calendar time. `☑` = verified, `☐` = pending, `⛔` = blocked.

## Phase 1 — readiness

| # | Item | Estimate | Completion criterion | State |
|---|---|---|---|---|
| 1.1 | Read the working protocol and all plan documents | 1.5 h | Notes exist; card list extracted; no invented requirements | ☑ |
| 1.2 | Inspect the repository, git state and existing docs | 0.5 h | `BASELINE.md` §1/§4 written from commands | ☑ |
| 1.3 | Record toolchain versions and compatibility | 0.5 h | `TOOLS.md` §1–§3 filled; gaps flagged | ☑ |
| 1.4 | Reproduce the baseline gates (build/tests/lint/contrast) | 0.5 h | Output pasted in `BASELINE.md` §3 | ☑ |
| 1.5 | Skill inventory + gap analysis (`/find-skills`) | 1 h | `SKILLS.md` lists available skills, gaps, search results | ☑ |
| 1.6 | Install the two project skills | 0.25 h | Installed **or** blocker recorded with resolution (currently blocked: library 50/50) | ⛔ |
| 1.7 | Sandbox-test the skill content | 0.25 h | Commands/paths in both skills resolve; no destructive step; result logged | ☑ |
| 1.8 | Scope and success criteria | 0.5 h | `README.md` §2–§3 approved | ☑ |
| 1.9 | Single source of truth | 0.25 h | `README.md` §1 + `AGENTS.md` point here | ☑ |
| 1.10 | Decision log and risk register | 0.75 h | `DECISIONS.md`, `RISKS.md` complete | ☑ |
| 1.11 | Definition of done (task + gate) | 0.25 h | `README.md` §4–§5 | ☑ |
| 1.12 | Version control, backup, rollback | 0.25 h | `README.md` + `BASELINE.md` procedure; baseline tag made | ☑ |
| 1.13 | Review checkpoints and approvers | 0.25 h | `README.md` §4 approved (Q-07) | ☑ (D-021 default cadence) |
| 1.14 | Traceability matrix | 1 h | `TRACEABILITY.md` maps every plan area to cards/files/criteria | ☑ |
| 1.15 | Stakeholders and communication cadence | 0.25 h | `README.md` §4; owner + agent roles explicit | ☑ |
| 1.16 | Effort estimates for every checklist item | 0.5 h | this table has an estimate per row | ☑ |
| 1.17 | Phase-gate acceptance criteria | 0.5 h | `README.md` §4 + `PHASE2_PLAN.md` wave gates | ☑ |
| **1.G** | **Phase 1 gate** | — | All rows ☑ or owner-accepted ⛔; owner approval recorded in `DECISIONS.md` | ☑ 2026-11-27 — D-015; 1.6 owner-accepted repo-only (D-017) |

## Phase 2 — document review and execution setup

| # | Item | Estimate | Completion criterion | State |
|---|---|---|---|---|
| 2.1 | Read v7 and all six FreeBuff documents in full | 2 h | Section map + card dependencies recorded | ☑ |
| 2.2 | Reconcile plan v7 cards with FreeBuff cards | 1 h | One ordered backlog in `PHASE2_PLAN.md`, no duplicates | ☑ |
| 2.3 | Identify prerequisites/blockers per wave | 0.5 h | Wave table has entry conditions | ☑ |
| 2.4 | Ask the owner the seven open questions | 0.5 h | Answers recorded in `DECISIONS.md` | ☑ — D-016…D-021; Q-07 answered by default |
| 2.5 | Approve the wave plan | 0.25 h | G-2 recorded | ☑ — D-016 execution order |
| 2.6 | Execute wave 1, one card per session | 20–30 h | Each card's DoD + acceptance evidenced | ☐ (R2, R4, W1–W5, T1, D1–D5, A1–A7, U7–U12, T3–T4 implemented; remaining are runtime captures/acceptance for U7–U11/T3–T4, R3 installer matrix and R5 screenshot matrix; T2 unprivileged done, LHM/helper pending owner) |
| 2.7 | D4 advanced debloat | 6–8 h | Typed target, hive unload, presets, drift, CLI, tests, probe, docs | ☑ 2026-11-28 — 260 tests, probe exit 0, build 0/0, lint 367, contrast OK; live UAC run not approved (R-33) |
| 2.8 | D5 Windows debloat tests | 4–6 h | Schema, revert/detect, gating, conflicts, journal, denylist and parity all covered; no live registry touched | ☑ 2026-11-28 — 267 tests, build 0/0, lint 367, contrast OK; dry-run 0 files; 16/16 exclusions; live UAC gaps remain (R-28/R-33) |
| 2.9 | A1 ADB service | 4–6 h | Locate/consent/download/verify adb, devices parsing, onboarding, device info, 2 s visible polling; unsigned adb rejected; no bundling | ☑ 2026-11-28 — 287 tests (20 A1), build 0/0, lint 367, contrast OK, IconGen 113; UIA probe exit 0 with real signed adb + NoDevice; no physical phone/live download (R-38/R-39) |
| 2.10 | A2 package lists | 3–5 h | Typed model + schema/validator for `uad_lists.json`; user-initiated update with diff/hash; embedded fallback | ☑ 2026-11-28 — `e33b5cb`; 302 tests (15 A2), embedded 2,400/2,394/6 + SHA-256, fake-source update/cache/diff, build 0/0, lint 367, contrast OK, IconGen 113; probe read embedded counts; no live upstream fetch (R-44) |
| 2.11 | A3 package engine | 4–6 h | State computation, typed commands, batch results, verify, dependency warnings; command builder rejects injection; continue on failure | ☑ 2026-11-28 — `3946e1d` + `0c50c62`; 321 tests (19 A3), fake-state/mutation tests, build 0/0, lint 367, contrast OK, IconGen 113, A2-tab probe exit 0; no live device or package mutation (R-47) |
| 2.12 | A6 multi-user/device/wireless | 3–5 h | Private-IP wireless pairing/connect/disconnect, per-device/user state, health pre-check and no cross-device actions | ☑ 2026-11-28 — 339 tests, private-IP/serial guards, selected-device/user scope, honest unavailable unlock status, build 0/0, lint 367, contrast OK, Android NoDevice probe; no live phone |
| 2.13 | A7 Android tests | 4–6 h | Recorded parsers, command/state safety, denylist, undo, snapshots, update/signature, parity and no real device | ☑ 2026-11-28 — 341 tests, 0/0 build, lint 367, contrast OK, IconGen 113, Android UIA probe, UAD parity and multi-device isolation tests |
| 2.14 | R3 professional installer | 6–10 h | Self-contained publish, Inno tasks, close/uninstall, portable ZIP, optional signing and SHA-256; test matrix | ☐ PARTIAL 2026-11-28 — publish/portable/installer compile, 341 tests, graceful --exit; clean/silent/upgrade/uninstall/coexistence matrix not proven |
| 2.15 | R5 README and screenshots | 4–8 h | Proper README, original logo/banner, real running-app captures and truthful gaps | ☐ PARTIAL 2026-11-28 — README/assets and Home/Storage/Memory/Debloat captures exist; installer wizard and full responsive/theme matrix remain unverified |
| 2.16 | R6 repository description/topics | 0.5 h | Description ≤350 chars and exact topics prepared or applied | ☑ 2026-11-28 — auth verified, metadata read, exact `gh repo edit` command prepared; external edit deferred |
| 2.17 | U7 shared Boost animation | 3–5 h | Shared state host, cancel, 2 s settlement, Reduced Motion and live visual capture | ☐ PARTIAL 2026-11-28 — cancel/CTS/settle implemented; 343 tests, 8 Boost tests; live Reduced/Failure/Cancel captures not run |
| 2.18 | U8 other animation states | 4–6 h | Real scan/loading, row stagger, cleanup/dialog/sensor/debloat motion with Reduced guard | ☐ PARTIAL 2026-11-28 — Storage/Debloat busy shimmer and cleanup stagger wired; live cleanup/toast/dialog/sensor matrix remains unverified |
| 2.19 | U9 scrolling and navigation | 3–5 h | Smooth wheel/keyboard, overlay scrollbar/back-to-top, history, shortcuts, scroll memory and focus | ☐ PARTIAL 2026-11-28 — history/shortcuts/scroll memory/back-to-top/wheel easing implemented; 345 tests; live nested-wheel/focus/offset retention remain unverified |
| 2.20 | U10 spacing and localization foundation | 4–6 h | Page spacing audit, token pass, `.resx` foundation, English/Urdu RTL and 360/560/1280 review | ☐ PARTIAL 2026-11-28 — Settings 31→24, baseline 367→360, English/Urdu resources and startup RTL hook; live widths/complete UI translation remain unverified |
| 2.21 | U11 existing-feature sweep | 6–10 h | Improve named existing features with real data, tests and honest gaps | ☐ PARTIAL 2026-11-29 — Apps process search/sort/virtualization plus startup All/Enabled/Disabled filter; 356 tests; broader feature sweep and live visual matrix remain open |
| 2.22 | U12 app cleanup | 4–6 h | Remove dead code, duplicate styles/resources/packages, format, warnings and docs refresh | ☑ 2026-11-28 — package inventory, TODO/HACK/stub scan, analyzer and format verification, 16 whitespace fixes, 350-test gate |
| 2.23 | T3 toolbox layout | 3–5 h | Layout editor/persistence, toolbar and optional Home wiring, reset/export/import | ☐ PARTIAL 2026-11-28 — typed 9-entry layout, editor, enablement, move/reset/export/import, 354 tests; live reorder/toolbar-only/Home not verified |
| 2.24 | T4 Memory icon/polish | 2–3 h | Icon surfaces plus gauge count/progress and process stagger, no RAM-rule change | ☐ PARTIAL 2026-11-28 — real progress/row stagger wired; live gauge/process/icon matrix not captured |
| 2.25 | Settings export/import (v7 §9) | 2–3 h | Versioned allow-listed JSON, validate-before-apply, Settings UI and focused tests; no secrets or machine-specific paths | ☑ 2026-11-29 — 8 focused tests, 364 total, build 0/0, lint 360, contrast OK, IconGen 113; live dialogs/visual review not captured |
| 2.26 | Command palette completion (v7 §9) | 2–3 h | Missing Android/whitelist/quarantine/reports/settings-transfer/action destinations, ranked search and empty state; focused tests | ☑ 2026-11-29 — 4 focused tests, 368 total, build 0/0, lint 360, contrast OK, IconGen 113; live Ctrl+K keyboard/visual capture not run |
| 2.27 | Cleanup schedule preview (v7 §16.15 / §9 item 8) | 3–5 h | Persisted cadence/time/pause/skip state, next-run calculation, scan-only scope, categories and run-now wiring; no Windows task created | ☑ 2026-11-29 — 13 focused tests, 381 total, build 0/0, lint 360, contrast OK, IconGen 113; scheduler `\FPM\` registration and live card capture remain open |
| 2.28 | First-run onboarding (v7 §16.2 / §9 item 7) | 2–3 h | One-page theme, coexistence, toolbar opt-in, scan-only schedule, privacy and skip; Finish applies draft choices and persists completion | ☑ 2026-11-29 — 4 focused tests, 385 total, build 0/0, lint 360, contrast OK, IconGen 113; live first-run/Dark/360/560/1280 capture not run |

| 2.29 | Storage Map card (v7 §14 / §9 item 6) | 3–5 h | Top-N folder sizes for the current root, drill-down, drive-root Up guard, case-insensitive name filter, Explorer hand-off, honest empty/error states, focused tests | ☑ 2026-11-29 — 8 focused tests, 393 total, build 0/0, lint 360, contrast OK, IconGen 113; live 360/560/1280 Light/Dark capture and a real full-drive measurement not run |

| 2.30 | Quiet/Focus mode (v7 §16.3 / §9 item 7) | 2–3 h | Persisted quiet hours with wrap-around, full-screen/presentation detection through the documented shell query, notification suppression at the tray path, Settings card with validation and a live status line; focused tests | ☑ 2026-11-29 — 13 focused tests, 406 total, build 0/0, lint 360, contrast OK, IconGen 113; live full-screen run, Dark/360/560/1280 capture and the separate low-disk/scan/memory/cleanup alert categories remain open |

| 2.31 | Boot-time tracking (v7 §16.4 / §9 item 7) | 2–3 h | Read Windows diagnostics event 100 read-only, newest-first history, last/average/trend labelled measured, honest none/unavailable states, Apps card with refresh; focused tests | ☑ 2026-11-29 — 10 focused tests, 416 total, build 0/0, lint 360, contrast OK, IconGen 113; a live event-log read on this PC and the Dark/360/560/1280 capture remain unverified |

| 2.32 | Undo Center consolidation (v7 §16.5) | 3–4 h | One surface for quarantine contents with restore, restore instructions, protected paths, Recycle Bin size with open action and recent cleanup runs; reuses existing services, honest empty/error states; focused tests | ☑ 2026-11-29 — 10 focused tests, 426 total, build 0/0, lint 360, contrast OK, IconGen 113; live restore of a real quarantined file, a real Recycle Bin read and the Dark/360/560/1280 capture remain unverified |
| 2.33 | Portable mode (v7 §19) | 4–6 h | `portable.flag` or `--portable` selects `.\Data` as the data root before DI, an unwritable folder falls back with the reason stated, the startup Run-value toggle is disabled with a tooltip and refused in the service, Settings shows the mode and root; nothing is moved or deleted; focused tests | ☑ 2026-11-29 — 10 focused tests, 436 total, build 0/0, lint 360, contrast OK, IconGen 113; a real portable-flag run and the packaged portable zip (R3/R4 release packaging) remain unverified |
| 2.34 | Health Score card (v7 §9) | 4–6 h | Deterministic 0–100 score on Home from the PC's own readings — lowest drive headroom, RAM load, quarantine backlog, cleanup recency, last boot, thermal zone — with every deduction explained, unavailable factors stated with their reason, and an unscored state when nothing answers; reads only | ☑ 2026-11-29 — 29 focused tests, 465 total, build 0/0, lint 360, contrast OK, IconGen 113; live readings on this PC and the Dark/360/560/1280 capture remain unverified |
| 2.35 | Growth Watch & forecast (v7 §14) | 5–7 h | Optional local free-space snapshots with 7/30/90/unlimited retention, pause, clear and export; text-only unusual-growth and budget alerts; low-space forecast with confidence only when the samples support it; per-volume minimum-free and used-budget settings | ☑ 2026-11-29 — 23 focused tests, 488 total, build 0/0, lint 360, contrast OK, IconGen 113; real multi-day snapshot accrual and the Dark/360/560/1280 capture remain unverified |
| 2.36 | FPM diagnostics card (v7 §17) | 2–4 h | Settings → FPM diagnostics: this app's own CPU (second sample only), working set, private bytes, threads, handles, managed heap, GC counts and uptime; every counter guarded with an honest unavailable state; refresh on demand | ☑ 2026-11-29 — 12 focused tests, 500 total, build 0/0, lint 360, contrast OK, IconGen 113. **Deferred (owner runtime):** the p50/p95 startup, idle-RAM and 60 fps budgets and the 1-hour soak; scan-worker queue/timer instrumentation is not present and the card says so |


| V8-00 | Re-baseline for v8.2 | 2–3 h | Fresh gates; §2 snapshot verified against the code; §19.1 path map confirmed; V8 wave added to `PHASE2_PLAN.md`; AGENTS.md points at v8.2 | ☑ 2026-11-29 — build 0/0, 509 tests, lint 360, contrast OK, IconGen 113. Corrections: theme default is already System, suite is 509 (not ≈500), history/reports now resolve under `%LOCALAPPDATA%\FPM`, `installer.iss`/`build-installer.ps1` still absent, version still `3.23.3`. **Not verified:** CI status of `origin/main` from this machine, and every capture/REA row |

| V8-00b | Dev instance + capture tools | 4–6 h | `FPM.exe --dev` with its own data root, mutex, pipe, AUMID, title and DEV badge; `tools/capture-matrix.ps1` (360/460/640/1280 × Light/Dark) and `tools/uia-probe.ps1` | ☑ 2026-11-30 — dev root `%LOCALAPPDATA%\FPM-dev`; normal instance (pid 29288) stayed alive with the same window handle and identical settings SHA-256 while dev ran, and survived dev's exit; 8 real PNGs and 182 UIA rows produced; 523 tests; build 0/0; lint 360; contrast OK; IconGen 113. **Not verified:** production-instance captures on the owner's installed exe, and the tools at 125 %/200 % DPI scaling |

| V8-00c | Docs refresh for the real build | 3–5 h | `PROJECT_SPEC.md`, `BUILD_STATUS.md` snapshot + archive, consolidated `CHANGELOG.md`, `docs/readiness/ACCEPTANCE_RUNS.md` ledger | ☑ 2026-11-30 — spec rewritten; status re-snapshotted at `e307b89` with gates; 26 runtime rows, 3 PASS (dev coexistence, capture matrix, UIA probe), rest OPEN/BLOCKED. **Not verified:** every OPEN/BLOCKED row stays open |

| V8-00d | `.gitignore` + repo hygiene audit | 1–2 h | §19.3 checklist: tracked/ignored state, large files, secrets, history, fresh-clone risks; fixes in the tree; audit written | ☑ 2026-11-30 — 14 ignore rules added, agent files root-scoped, `git ls-files -ci` empty, `docs/dev/REPO_AUDIT.md` written. **Not verified:** gitleaks history scan (tool absent) and the history rewrite for the installer blob — AR-27/AR-28 |

| V8-01 | REA v2 + POPUP_SPECS + compare | 6–10 h | Observe the §6.4 screens, write FPM's own specs, compare screenshots | ☑ 2026-11-30 — 17 owner screenshots (12 distinct) found in `Screenshots/` and compared with 460 DIP Light dev captures for Home, Protection, Storage, Apps, Settings, Toolbox; `docs/dev/POPUP_SPECS.md` §14 records each difference and the card it feeds (including the 460 DIP rail-label clipping and two overlap defects); 18 unobserved screens stay unguessed. **Not verified:** the reference application in a VM (AR-33) and the §6.3 REA-to-confirm rows (AR-34) |

| V8-02 | Installer pipeline | 8–12 h | Root `installer.iss`, `build-installer.ps1`, one SemVer, real install/upgrade | ☑ 2026-11-30 — v1.0.0 setup **51,897,841 B** (payload 174.2 MB, portable 72,387,529 B), per-user silent install exit 0 into `%LOCALAPPDATA%\Programs\FPM`, launch + `--exit` clean, 1.0.0→1.0.1 upgrade kept a changed setting with one ARP entry, silent uninstall removed the folder and key while keeping user data; 527 tests, lint 360, contrast OK, IconGen 113/213. **Not verified:** Authenticode signing (AR-35, no certificate), all-users install (AR-36), upgrade from the old 3.23.3.0 build (AR-37) |

| V8-03a | Window 460×680, breakpoints, 64 DIP rail | 6–10 h | Resize handling and labels at 360/460/640/1280 | ☑ 2026-11-30 — `ResponsiveLayout` tested at every boundary (439/440/640/641/959/960), 460×680 default in XAML + `AppSettings`, 64 DIP rail with 11 px two-line labels (tooltip kept), compact bottom bar, 220 DIP expanded sidebar; captures 360/460/640/1280 both themes. **Not verified:** keyboard focus order of the bottom bar, content cards still clip below 440 (HM-03/04) |

| V8-03b | System theme live follow, DWM, tray, surface, gold map | 6–10 h | Toggle Windows mode, check every surface and the frame | ☑ 2026-11-30 — measured **760 ms** from the OS broadcast to the dark UI (brightness 247.7 → 35.1) and back; DWM attribute 0 → 1 → 0; tray icon re-rendered per theme (log); one tinted content panel + `App.Link` (5.02/11.10:1); 548 tests, lint 360, contrast OK. **Not verified:** taskbar tray pixels not captured, custom chrome has no visible native frame (attribute only), explicit Light pick ignoring system change covered by unit test only |

| V8-03c | Title-bar arrow, search icon, window titles, remember page | 4–6 h | Navigate, relaunch, check the arrow and titles | ☑ 2026-11-30 — arrow left of the emblem only off Home, search icon opens the palette, windows read "FPM - {Feature}", remember-last-page restores Memory across a relaunch and the arrow returns Home. UIA-driven run + 5 tests (553 total). **Extra fix:** seven read-only `Run.Text` bindings in four views (Settings crashed on `SizeText`) now bind OneWay |

| V8-04 | FeatureWindow, SubPage, registry, palette/tray routes | 10–14 h | Open from palette and tray, reopen, hide the shell | ☑ 2026-12-01 — one window per key (second open focuses), geometry survives close/reopen and sessions, tray opens both windows with the main window hidden; 559 tests including registry/placement; 460 captures of each window in both themes inspected. **Not verified:** Esc-to-close and taskbar progress by hand |

| V8-05 | Rocket-in-button Boost + temp-file consent | 8–12 h | Boost and consent work in the running app | ☑ 2026-12-01 — `BoostButton` replaces the host plus button on Home and the toolbar. Every state captured and inspected at **360/460/640/1280 × light/dark** (idle, consent, busy, complete, cancel, error, toolbar): compact labels scale so nothing truncates, the busy rocket no longer covers the label, `✓ Boosted` and the error/toolbar pills all fit. UIA: first Boost asks, allow+remember persists `SafeOnly` and deletes the seeded files, the next Boost does not ask, decline keeps files and reports “No temporary files were released”. The toolbar hands an undecided consent to Home, releases only when remembered, and a second press cancels (labels `Optimizing… → Boost`, no `Boosted`). `--boost-slow` mid-run samples show the working state rendering as `Optimizing…` with the tide, matching `BoostVisualPolicy`; the Settings combo was changed by automation Never→Ask and each choice governed the next Boost. 579 tests. **Not verified:** the smoothness of the animation between samples (screenshots cannot record motion), non-125 % DPI |

## Waves (details in `PHASE2_PLAN.md`)

| Wave | Cards | Estimate | Gate |
|---|---|---|---|
| W0 Foundations | R2 licence/notices, R4 CI, gitleaks, SDK pin | 8–10 h | **done**: workflow validated, every job command run locally green, history scan clean, SDK pinned |
| W1 UI finish | U7, U8, U9, U10, U11, U12 (+ localization foundation in U10) | 30–40 h | All screens at 3 widths, reduced motion, 16 ms budget |
| W2 Windows | W1, W2, W3, W4, W5 | 20–28 h | Window lifecycle + toolbar survive close; tests |
| W3 Sensors/toolbox | T1, T2, T3, T4 | 16–20 h | Real readings or `Unavailable`; no fabricated values |
| W4 Windows debloat | D1–D5 | 30–40 h | Catalog parity, journal/undo, no real-registry tests |
| W5 Android debloat | A1–A7 | 30–40 h | Typed ADB only, denylist, snapshot/undo |
| W6 Release | R3 installer, R5 README/screenshots, R6 metadata | 12–16 h | Test matrix, signed-or-documented, truthful README |
