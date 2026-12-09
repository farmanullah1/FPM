# Phase 2 — execution plan

Built from `FPM_Master_Plan_v7.md` §21–§22, `FPM_FreeBuff_00_START_HERE.md` §5, and the six
FreeBuff documents. Where the FreeBuff cards cover a topic they win; v7 remains authoritative for
everything they do not cover. No card is started before its dependencies and entry gate are met.

## 1. Current position

Committed: **G0, R1, R2, R4, U1–U12, W1–W5, T1, D1–D5, A1–A7** plus the typed T3–T4
layout/memory polish and R3/R5/R6 release work. Several UI cards remain **partial** on runtime
evidence, not missing code. T2 is partial: the unprivileged path ships; LHM/helper awaits D-043.
Remaining acceptance is runtime evidence: U7–U11/T3–T4 live captures, the R3 installer matrix
and the R5 screenshot matrix. A user-owned
`FPM.exe --toolbar-only` process was running during the 2026-11-29 check, so those live gates were
not forced. The unblocked code work continues in the U11 sweep (startup filter added 2026-11-29).
The v7-only backlog in §9 is partially started: settings export/import, command palette completion,
the cleanup schedule preview and first-run onboarding shipped 2026-11-29; the remaining items are
still unscheduled. The Windows Task Scheduler registration (`\FPM\`) is still open. Owner-gated:
D-043 (LHM), Q-05 (push/signing).

## 2. Wave 0 — release foundations (est. 8–12 h)

| Card | Depends on | Work | Acceptance |
|---|---|---|---|
| **R2** Licence + notices + community files | — | GPL-3.0 text, SPDX headers policy, `THIRD_PARTY_NOTICES.md` (Win11Debloat MIT verbatim, UAD GPL link, NuGet licences, LHM later), `CONTRIBUTING`, `CODE_OF_CONDUCT`, `SECURITY`, issue/PR templates, CODEOWNERS, dependabot. | Files exist, licence text is complete, every dependency listed, README disclaimer. |
| **R4** CI + secret scan | R2 | `ci.yml` (restore, build warnings-as-errors, tests, lint, contrast, CodeQL, dependency review), `release.yml` skeleton, install `gitleaks` locally and in CI, optional `global.json` SDK pin. | CI green on the commit; gitleaks clean on tree and history. |

**Wave gate:** a pushed-or-local CI run proves build/tests/lint/contrast/secret scan; owner has
authorised (or explicitly deferred) pushing.

## 3. Wave 1 — window chrome and performance (est. 8–12 h)

| Card | Depends on | Work | Acceptance |
|---|---|---|---|
| **W1** `FpmWindow` base chrome | Wave 0 | Base window (WindowChrome, 40 px title bar, caption buttons 46×36, Snap Layouts `HTMAXBUTTON`, Alt+Space, per-monitor size/position, DPI clamp), migrate MainWindow first; **replace `AllowsTransparency` with DWM rounded corners** if Q-04 approves. | All windows pass min/max/close + automation names; frame trace measured again and recorded; visual regression captures. |

**Wave gate:** frame budget re-measured; if ≥ 60 fps not reachable, the cause and numbers are
recorded and the owner accepts or rejects the remaining gap.

## 4. Wave 2 — UI completion (est. 30–40 h)

| Card | Depends on | Work | Acceptance |
|---|---|---|---|
| **U7** Boost animation (shared host) | W1, U4 | `BoostAnimationHost` driven by the real Boost state machine (Idle → Measuring → Working → Result), rocket/flame, count-up, result chip, cancel/error shake, toolbar reuse at 0.6×. **Partial 2026-11-28** — cancel/settle implemented and tested; live Reduced/Failure captures pending. | Real measurements only; duplicate clicks disabled; reduced motion path captured; state-machine tests. |
| **U8** Other animations | U7 | Scan radar/counter/chips, cleanup row dissolve + count-up, card/list stagger, toggle spring, slider/progress easing, toasts, dialogs, shimmer/empty states, sensor value cross-fade. **Partial 2026-11-28** — real Storage/Debloat busy shimmer and 12-item cleanup stagger wired. | Each effect uses the motion kit; reduced motion verified; no fake progress. |
| **U9** Scrolling + navigation system | U8 | Inertial wheel/keyboard scrolling, thin overlay scrollbar, sticky headers, back-to-top, scroll memory, history stack/Back/Forward, keyboard shortcuts, focus restoration. **Partial 2026-11-28** — shell history/shortcuts/scroll memory/back-to-top/wheel easing implemented. | Keyboard-only pass; nested lists don't trap; focus restored. |
| **U10** Padding/margin/gap + localization foundation | U9 | Page-by-page spacing audit (`docs/dev/UI_SPACING_AUDIT.md`), 360/560/1280 fixes (known overlaps), `.resx` foundation + English keys (Urdu RTL when Q-03 allows). **Partial 2026-11-28** — Settings token pass and English/Urdu resource startup foundation. | Lint count falls (baseline updated downward), no clipping at three widths, all new strings keyed. |
| **U11** Existing-feature improvement sweep | U10 | Table in `01-U11` applied (Home, health, processes, startup, storage, files, cleanup, protection, network, settings, tray, errors, QoL). **Partial 2026-11-28** — process search/sort/virtualization implemented and tested. | Each improvement real-data, tested; no dead controls. |
| **U12** App cleanup | U11 | Dead code/usings/resources/packages, duplicate styles/converters, naming, `dotnet format`, warnings; docs refreshed. **Done 2026-11-28** — package inventory, TODO/HACK/stub scan, analyzer/format verification and 16 whitespace fixes. | Tests green before/after; behaviour unchanged; docs current. |

**Wave gate:** Light/Dark + 360/560/1280 captures for every screen; reduced motion; keyboard;
contrast and lint gates; frame budget evidence.

## 5. Wave 3 — windows, toolbar, sensors, toolbox (est. 36–48 h)

| Card | Depends on | Work | Acceptance |
|---|---|---|---|
| **W2** Virtual-desktop follow | W1 | `IVirtualDesktopManager` follower, settings, polling budget. | 3-desktop test notes; no undocumented APIs. |
| **W3** Toolbar survives close | W1 | Close-to-tray, exit dialog, `--toolbar-only`, single-instance handoff, persistence. | Lifecycle tests + manual; memory/CPU overhead recorded. |
| **W4** Edge docking | W3 | Snap/stick, slim bar, expand/collapse, multi-monitor/DPI, fullscreen auto-hide, opacity/pin/reset. | Persistence per monitor/DPI; never steals focus. |
| **W5** Toolbar boost | U7, W3 | Same host at compact scale; works hidden/toolbar-only. | Same state machine and confirmation rule. |
| **T1** Sensor service + battery | W3 | Typed readings with `Unavailable` reasons; battery time/health; shared sampler cadence. | Fixtures + no-battery path; honest labels. |
| **T2** CPU/GPU/laptop temperatures | T1 | LHM inside helper (opt-in), NVML/ADLX, thermal zones, thresholds, °C/°F. | Licence reviewed; failure modes tested; never labelled “CPU” for an ACPI zone. |
| **T3** Toolbox customization | T1, T2, W4 | Widget editor, layout file, toolbar + Home wiring, import/export. **Partial 2026-11-28** — layout persistence/editor/toolbar enablement and 354 tests; live reorder/toolbar-only/Home pending. | Persists across restart/toolbar-only; unavailable tiles disabled with reason. |
| **T4** Memory icon + polish | T3 | `Icon3D.Memory` in header/chips/tray/toolbar, gauge count-up, list stagger. **Partial 2026-11-28** — progress/process stagger wired; live capture pending. | Captures; no rule changes. |

**Wave gate:** sensors report real or explicitly unavailable values; toolbar lifecycle proven;
memory overhead recorded in `BUILD_STATUS.md`.

## 6. Wave 4 — Windows debloat (est. 30–40 h)

| Card | Depends on | Work | Acceptance |
|---|---|---|---|
| **D1** Catalog port | W1, R2, reference | Read `reference/win11debloat`, write `docs/dev/win11debloat-feature-map.md`, `Assets/debloat/catalog.json` with typed actions and OS gating. | Every reference tweak mapped or intentionally excluded with reason. |
| **D2** Engine | D1, helper | Planner (dependencies/conflicts/OS), executor via helper, journal/undo, restore point, `.reg` backup, idempotency, report codes. | Fake-registry tests; failure isolation; dry-run writes nothing. |
| **D3** UI (Debloat → Windows) | D2, U10 | Presets, categories, search, risk/applied badges, apps tab, diff preview, apply, report, undo, history. | Keyboard accessible; typed plan == UI selection; no free-form commands. |
| **D4** Advanced | D3 | Other user / Default hive, CLI (`--debloat`), preset export/import, drift check (report-only). **Done 2026-11-28** — see `PROGRESS_LOG.md`; live UAC target run remains R-33. | Hive always unloaded; CLI exit codes documented. |
| **D5** Tests | D4 | Schema, revert/detect presence, gating, conflicts, journal, denylist, parity. **Done 2026-11-28** — planner conflict refusal, shared restore guard, 16/16 exclusion parity, dry-run 0 files; see `PROGRESS_LOG.md`. | All green (266 tests); no real registry touched. |

**Wave gate:** safety checklist per card; catalogue parity report; no untyped actions possible.

## 7. Wave 5 — Android debloat (est. 30–40 h)

| Card | Depends on | Work | Acceptance |
|---|---|---|---|
| **A1** ADB service | R2 | Locate/consent/download/verify adb, devices parsing, onboarding, device info, polling. **Done 2026-11-28** — pinned 35.0.2, real signed adb locator, 20 A1 tests, Android tab probe; see `PROGRESS_LOG.md`. | Unsigned adb rejected; no bundling; 287 tests; probe exit 0 (no physical phone/download: R-38/R-39). |
| **A2** Package lists | A1 | Typed model + schema + validator for `uad_lists.json`; user-initiated update with diff/hash. **Done 2026-11-28 (`e33b5cb`)** — embedded 2,400/2,394/6, SHA-256; fake-source update/cache/diff; 15 tests; see `PROGRESS_LOG.md`. | Schema tests; embedded fallback; no live upstream fetch (R-44). |
| **A3** Package engine | A2 | State computation, typed commands, batch results, verify, dependency warnings. **Done 2026-11-28 (`3946e1d` + `0c50c62`)** — 19 A3 tests, fake executor, denylist/Expert gate, disconnect stop; see `PROGRESS_LOG.md`. | Command builder rejects injection; continue-on-failure; no live device or package mutation (R-47). |
| **A4** UI (Debloat → Android) | A3, U10 | Device/user selectors, filters, virtualized list, review/confirm, denylist UX, report, undo. **Done 2026-11-28** — controls, safety acknowledgement, Expert confirmation, batch review/apply/undo and UIA probe; see `PROGRESS_LOG.md`. | Expert typed confirmation; first-run warnings; no live device. |
| **A5** Backup/restore/log/export | A4 | Pre-apply snapshot, restore, append-only log, selection export/import (UAD-compatible). **Done 2026-11-28** — snapshot JSON, restore mapping, hashed rotated log, text/JSON selection and Recommended preset. | Snapshot restore verified with fakes; no personal data in logs. |
| **A6** Multi-user/device/wireless | A5 | Profiles, multiple devices, `adb pair/connect` UI, health pre-check. **Done 2026-11-28** — private-IP/serial guards, per-device/user state, health display and 339 tests. | Private-IP validation; no cross-device actions; no live phone. |
| **A7** Tests | A6 | Parsers, state, denylist, undo inverse, snapshots, signature check, parity. **Done 2026-11-28** — 341 tests, multi-device serial isolation and UAD parity test. | All green; no real device. |

**Wave gate:** safety checklist; typed ADB only; snapshot/undo proven; reference parity map.

## 8. Wave 6 — release (est. 12–16 h)

| Card | Depends on | Work | Acceptance |
|---|---|---|---|
| **R3** Installer | W6 everything | Inno Setup updates (tasks, AUMID, close running instances, uninstall data prompt, silent install, portable zip, signing hook, SHA256SUMS). **Partial 2026-11-28** — publish/installer/portable compile; live matrix pending. | Test matrix recorded in `BUILD_STATUS.md`. |
| **R5** README + screenshots | R3 | Logo/banner, real Light/Dark screenshots of every screen, sections, safety model, credits, build commands. **Partial 2026-11-28** — README/assets and core screen captures; matrix/wizard pending. | No mockups; links valid; every claim true. |
| **R6** Repo description/topics | R5 | Apply description/topics or print exact `gh` commands. **Done 2026-11-28** — exact command prepared; external edit deferred. | Description ≤ 350 chars; topics set. |

## 9. v7-only backlog (not covered by FreeBuff cards)

These remain required by v7 §22 and must be scheduled after the listed waves unless the owner
deprioritises them in writing:

1. Localization (English/Urdu RTL/Hindi/Arabic) — partially in U10 (Q-03).
2. Cleanup rule packs A–K, approval grammar, quarantine, one-click coordinator, ledger,
   recommendations, Cleanup Center, Activity, Privacy, Diagnostics pages (v7 §10, §16).
3. Health check page, boot time, health score (§9).
4. Protection additions: real Defender scan, default-browser guard, popup/hosts, network test (§9).
5. Restore/drift, AI Tools/OCR, Agents sandbox, Feedback (§9).
6. Storage Map (**done 2026-11-29**), growth watch and forecast (**done 2026-11-29**, text-only
   alerts), drive health, DISM analyse (§14).
7. Command palette completion (**done 2026-11-29**), first-run onboarding (**done 2026-11-29**),
   quiet/focus mode (**done 2026-11-29**; the separate low-disk, scan-complete, memory and
   cleanup-result alert categories remain), boot-time tracking (**done 2026-11-29**, §16.4),
   Undo Center (**done 2026-11-29**; consolidation reuses the Storage quarantine path) and
   maintenance readiness (§16, already implemented); the **Health Score card** (§9) is
   **done 2026-11-29** on Home.
8. Settings export/import (**done 2026-11-29**), cleanup schedule preview (**done 2026-11-29**;
   scheduler `\FPM\` registration remains), portable mode (**done 2026-11-29**, §19; the packaged
   portable zip is release-packaging work, not runtime code).
9. Performance pass with measured p50/p95 and soak test (§17) — **owner-runtime**: the FPM
   diagnostics card (own CPU/RAM/threads/handles/heap/uptime) is **done 2026-11-29**; the budgets
   and soak need the running app on the owner's laptop.
10. Accessibility pass (screen reader, high contrast, focus ≥ 3:1) (§18).

## 10. Working mechanics

- Read START §1–§4 + the card section only; update `AGENTS.md`/`PROGRESS_LOG.md` after each card.
- Stop `FPM.exe` before builds; run the gates in `fpm-wpf-verification`; never raise the lint
  baseline; never push without the owner.
- Commit each green card; tag checkpoints at phase gates (`git tag phase-<n>`).
- If context reaches ~70 %, write a handoff in `AGENT_STATE.md` (done / half-done / exact next
  command) and stop.
- Ask the owner only for irreversible/destructive decisions; everything else is decided here.

## 10. V8 wave (FPM_Master_Plan_v8.2.md §19) — current position

One card per session, in order. Definition of Done = FreeBuff 00 §4 gates **plus** the card's ✔ lines.
Owner-runtime checks are recorded open, never as passed.

| ID | Card | Status |
|---|---|---|
| V8-00 | Re-baseline: gates, §2 vs code, §19.1 path map, AGENTS.md → v8.2, V8 wave here | **DONE 2026-11-29** — build 0/0, 509 tests, lint 360, contrast OK, IconGen 113; corrections recorded in AGENT_STATE |
| V8-00b | Dev instance (`--dev`) + capture harness | **DONE 2026-11-30** — `--dev` gets `%LOCALAPPDATA%\FPM-dev`, its own mutex/pipe/AUMID and an `FPM DEV` title + badge; verified beside a live normal instance (pid 29288 alive, same handle, settings SHA-256 unchanged). `tools/capture-matrix.ps1` wrote 8 PNGs (360/460/640/1280 × Light/Dark); `tools/uia-probe.ps1` wrote 182 element rows (154 named) for Home. 523 tests, 0/0 build, gates at baseline |
| V8-00c | Docs refresh (PROJECT_SPEC, BUILD_STATUS, ACCEPTANCE_RUNS) | **DONE 2026-11-30** — `PROJECT_SPEC.md` rewritten for the real build; `BUILD_STATUS.md` re-snapshotted at `e307b89` with the 2026-11-23 file archived; `docs/readiness/ACCEPTANCE_RUNS.md` holds 26 runtime rows with quoted PASS evidence for AR-06–AR-08 |
| V8-00d | `.gitignore` + repo hygiene audit (§19.3) | **DONE 2026-11-30** (`e773337`) — `docs/dev/REPO_AUDIT.md` rewritten: 511 tracked files, 6.2 MB tree, none >1 MB, no secrets in the tree, no case/space/symlink issues. Fixed: 14 missing ignore rules plus root-scoped agent files (the tracked `docs/readiness/BUILD_STATUS.md` was tracked-and-ignored). Recorded as AR-27…AR-31: installer blob `b2b6cc9…` in history (owner rewrite decision), gitleaks absent, no `Directory.Build.props`, no installer pipeline, fresh-clone build not run |
| V8-01 | REA v2 pass + POPUP_SPECS + screenshot compare | **DONE 2026-11-30** — 17 owner screenshots found in `Screenshots/` (12 distinct, 5 duplicates; now ignored) and compared against real 460 DIP Light dev captures for six built surfaces; `docs/dev/POPUP_SPECS.md` §14 lists the differences and which card each feeds, §15 keeps the unobserved screens unguessed; `REA_REFERENCE_AUDIT.md` v2 written. The reference *application* observation still needs a VM (AR-33) and the §6.3 REA-to-confirm rows stay (AR-34) |
| V8-02 | Installer pipeline (`installer.iss`, `build-installer.ps1`, version, size) | **DONE 2026-11-30** — root `installer.iss` (AppId preserved) + `build-installer.ps1`; SemVer `1.0.0` in `app/Directory.Build.props`; setup 51,897,841 B / payload 174,235,307 B (old setup 379,895,612 B); per-user silent install, launch, 1.0.0→1.0.1 upgrade with settings kept and silent uninstall all exit 0; signing BLOCKED (AR-35) |
| V8-03a | Window 460×680, breakpoints 440/641/960, 64 DIP rail, label wrap + tooltip | **DONE 2026-11-30** — `ResponsiveLayout` (Compact <440 · Standard 440–640 · Mid 641–959 · Expanded ≥960), 460×680 default, 64 DIP rail with 11 px wrapping labels, compact bottom bar, 220 DIP expanded sidebar; 8 captures 360/460/640/1280 × Light/Dark with no clipped labels; 543 tests |
| V8-03b | Theme = System (live follow, DWM title bar, tray icon swap); surface rhythm; blue→gold mapping | **DONE 2026-11-30** — `ThemeResolution` (System follows, explicit choice wins), live OS follow measured at **760 ms** (window brightness 247.7 → 35.1 and back), DWM attribute 0 → 1 → 0, tray icon re-rendered per palette, one tinted content panel (`Radius.Panel`), `App.Link` 5.02:1 / 11.10:1; 548 tests, lint 360, contrast OK |
| V8-03c | Title-bar back arrow + search icon → palette; window titles; remember last page | **DONE 2026-11-30** — back arrow moved left of the emblem and shown only away from Home, Ctrl+K chip replaced by a search icon (same command), feature windows titled "FPM - {Feature}", `RememberLastPage` setting (default on) restores the last page. UIA proof: Memory → relaunch opens Memory with the arrow → arrow returns Home with history empty. 553 tests, lint 359 |
| V8-04 | `FeatureWindow` + `SubPage` framework | **DONE 2026-12-01** — registry (one window per key), per-surface remembered geometry, palette and tray routes, shared page↔window view models; 559 tests |
| V8-05 | Rocket-in-button Boost + temp consent | **DONE 2026-12-01** — `BoostButton` owns fill, rocket, tick, shake and in-button cancel inside its bounds (motion policy in Core, 10 tests); §4 consent asks once inline, remembers SafeOnly/Never, reversible in Settings, Safe-tier user temp only (8 tests); **579 tests**; UIA/dev proof at 360/460/640/1280 in both themes for idle/consent/busy/complete/cancel/error, floating-toolbar consent hand-off, mid-run slow samples and the Settings round-trip |
| V8-06a | `HealthCheckRunner`: 7 stages, cancel → Incomplete, result model | **DONE 2026-12-01** — canonical-order runner with per-stage isolation (throw → Unavailable + reason), cancel → partial report labelled Incomplete, progress per stage; seven read-only probes wired (PC info, network, space, apps, usage traces, defaults, startup); defaults stage honest Unavailable until V8-15; 6 tests (585 total), Core has no Services reference |
| V8-06b | Health check window, running state | **DONE 2026-12-02** — own-chrome landscape window (940×560, min 640×480), eight-item icon rail with label toggle, header with Cancel → `Check incomplete`, determinate hairline, Level-1 disc with seven fixed chips, seven-row checklist answering live, reduced motion drops the pulse; Home/tray/palette routes; repaired V8-06a's scanner/executor DI registration; running/cancelled/min captures in light/dark + reduced; 595 tests |
| V8-06c1 | Result state: verdict, cards, report tab, Home card | **DONE 2026-12-02** — finished run swaps the ring for the score-worded verdict (incomplete wins) and seven measured cards, Unavailable stages keep their reason; Report tab with score, deductions, date, previous check and redacted Markdown export; Home tile reads the last check; result/report/min/Home captures in light and dark; fixed the missing `HasFinished` notifications, the network verdict and card container names; 606 tests |
| V8-06c2 | Card selection + **Optimize now** → consolidated review | **DONE 2026-12-03** — actionable result cards carry a checkbox and start ticked; `Optimize now · {n} · {size}` is disabled at zero and opens the Deep cleanup window with a `HealthCleanupRequest` through the new `FeatureWindows.Show(key, argument)` overload. The window shows a **From Health check** chip, ticks exactly the rows the card measured (Safe + Caution, never Opt-in) and keeps the one review and single Confirm; a second handoff reticks the open window. Only the Space card is actionable in this build (usage-history cleaning has no executor yet; Apps/Startup stay informational until V8-11/V8-09). 6 tests, **622 total** |
| V8-06d | Optional Level-2 isometric illustration | open — merge only after owner-approved captures |
| V8-07 | Process page + Memory tab | **DONE 2026-12-03** — in-app Process page (rail, Home card, palette, Pop-out) with Apps · Background · Memory tabs; the heaviest eight then all apps with name, PID, memory, CPU chip and End; End = graceful close (5 s) → explicit second End task, protected list unchanged; Memory page routes select the tab; 8 tests, **630 total**; Apps/Background/Memory captured at 1280 and 640 in both themes |
| V8-08a | Deep cleanup window shell, mode chooser → profiles, scan wiring, every entry point redirected | **DONE 2026-12-02** — portrait own-chrome `FeatureWindow` 560×760 (min 460×640, title `FPM - Deep cleanup`): live drive chip, five-mode chooser mapped to the existing profiles, Scan/Cancel, the Scan→Review→Confirm→Clean→Report header, one read-only scan grouped into collapsible categories with a tri-state group tick, size and worst-tier badge, compact rows (stable `#`, first path + `+n more`, open/copy, why-safe), a sticky bar with `{n} selected · {size}`, the `proceed`/`only`/`keep` command box and one primary button, plus an in-window review and the single Confirm through the existing executor; Home, Storage, tray, toolbar and palette all open it; 10 tests, 616 total; captures light/dark at 560×760 and 460×640; UIA names on every container |
| V8-08b | Review and confirm sheet polish (per-row review, methods, restore-point toggle), Advanced tab hosting the Cleanup Center | **DONE 2026-12-03** — grouped review sheet with a tick per row (unticking rebuilds the plan through the same parser), `#`/category/tier/size/method per row, quarantine and System Restore point toggles persisted in settings, raised footer with Back/Confirm; the Cleanup Center moved out of Storage into the window's **Advanced** tab (`CleanupCenterView`, palette and Storage-card routes land on that tab); 6 new tests, **636 total**; sheet and Advanced captured at 1280×800 plus the 560×760 sheet in both themes |
| V8-08c | Cleanup report (cleaned vs skipped, per-drive free space, Undo/quarantine, Export) | **DONE 2026-12-04** — the Deep cleanup window's report now uses the executor's real before/after `DriveMeasurements` (an injected free-space probe proves the freed figure is re-measured, not the scan estimate), keeps skipped rows with the executor's reasons, restores quarantined entries through `IQuarantineService` with a refusal path, exports the same report to Markdown/CSV, and dissolves each sheet row as its item finishes under the motion policy; 658 tests |
| V8-09 | Startup page | **DONE 2026-12-03** — dedicated in-app Startup page, real entry filters, persisted New baseline, boot-time header, toggle undo, Windows settings link, Home/Apps/palette/Pop-out routes, and Pop-out feature registration; 641 tests |
| V8-10a | Storage page rows and drive card | **DONE 2026-12-03** — Storage management drive dropdown, real used/free values, honest unavailable category state, reference-order routes and FPM extras; 644 tests |
| V8-10b | Disk analysis window (Map, Treemap, Growth, Drive health) | **DONE 2026-12-03** — one lazy-loaded landscape feature window, existing Map/Growth services retained, Treemap and Drive health wired to existing probes, Storage redirects and palette route; 645 tests |
| V8-10c | Files page | **DONE 2026-12-04** — shared Downloads · Large files · Duplicates page: real Downloads `FileInfo` size/date and newest-first order, real large-file scans with the selected drive, fixed modified timestamps, location text and size/name/date/location sorting, and real size + full SHA-256 duplicate groups with oldest-copy retention and per-group totals. One sticky selection bar and one Recycle Bin review; actions use the existing `IFileRecycler`/`IDuplicateRemovalService`, never a permanent delete, and a group’s only copy is refused. 662 tests including real temp-file threshold/sort/grouping and never-last-copy coverage; build 0/0, lint 321 (baseline 351), contrast OK both themes, IconGen 113/213. Code commit `270e741`. Live UI/captures and a destructive Confirm remain open |
| V8-11 | Apps v2 (hub, deep uninstall, updates) | **DONE 2026-12-04** — the Apps page is a six-row hub (Process management with the live running count, Deep uninstall, Microsoft Store, Startup apps, Debloat gated by `IsDebloatEnabled`, App updates); the new Deep uninstall page reads the real Uninstall registry, supports search and size/install-date/last-used sorting, keeps the existing uninstall → wait → leftover-review flow through `IInstalledAppService`/`IAppLeftoverScanner`, shows a size column and adds a details sheet with the real executable icon, publisher, Authenticode signer, install path, size, matching startup entries, last-used state and actions. App updates detects `winget`, parses its real upgrade table, lists packages read-only and runs one typed `upgrade --id <id> --exact` command per ticked package after confirmation; missing, failed or unparseable winget is an honest Unavailable. Pop-out pages, palette routes and the missing Startup/Files/Disk prewarm cases are registered. **671 tests** (9 new), build 0/0, lint 290/11 (baseline 351), contrast OK both themes, IconGen 113/213. Code commits `758e4bd` and `1271df1` (registry icon-index normalization before signature inspection). **Open:** last-used and the Rarely-used chip stay disabled/unavailable until the V8-21c usage tracker exists; no live uninstall/leftover/update run or 360/460/640/1280 Light/Dark captures were taken; keyboard traversal and non-125 % DPI remain open |
| V8-12 | AI Tools v2 + new local tools + Circle to Act | **DONE 2026-12-04** (`a02da69`), runtime follow-up **2026-12-05** (`b338771`, gates `a370fe6`) — AI Toolbox settings expander (recorded shortcut, clear, reserved-chord check, text-selection and desktop-toolbar toggles, Edit toolbar link), category chips and responsive 3/4–6-column grid with right-click pin/hide; pinned tools and focus timer in the toolbar. Local tools are real: SHA-256/SHA-1/MD5 file hashing, image resize/convert to a new PNG/JPG/BMP, offline unit tables, text cleaner, color picker over a screen-region overlay and Windows OCR with a real generated-bitmap test. Circle to Act opens the region overlay and reads text through Windows OCR; the Home strip shows the configured shortcut. Browser fallbacks remain for translate/currency/weather/image search. **693 tests**, build 0/0, lint 289/11, contrast OK both themes, IconGen 113/213. Runtime evidence: Home strip, Circle tool window and region overlay captured in Light and Dark; built-output UIA returns each tool card’s `AutomationProperties.Name`/`HelpText` (accessibility item complete); Dark tab body fixed. **Open:** QR was not shown because no decoder package was added; provider-key DPAPI/configuration and the global hotkey/selection-toolbar surfaces are not in this build; no 360/460/640/1280 capture matrix, keyboard traversal or non-125 % DPI verification |
| V8-13a | Toolbar pill redesign | **DONE 2026-12-05** — code `26cfde7`, runtime fixes `b338771`, gates re-run on HEAD `a370fe6`; grip, live memory ring/Boost, two stacked upload/download lines, divider and ellipsis quick-tools redesign. Runtime: pill 223×83 px (178×66 DIP) and drawer 223×289 px at 125 % DPI; Light/Dark captures; portable `--toolbar-only` ring Boost logged 108 working sets trimmed with only the toolbar window present; 693 tests, build 0/0, lint 289/11, contrast OK, IconGen 113/213 |
| V8-13b | Vertical edge dock + tuck/slide-out | **DONE 2026-12-04** — left/right edges use a 66×178 vertical expanded shell; top/bottom keep the horizontal pill; hover/collapse and fullscreen hide remain |
| V8-13c | Toolbar editor and layout migration | **DONE 2026-12-04** — live preview, one-ring/three-line limit, unavailable metrics, reset/export/import, ellipsis Edit/Hide routes, existing migration and toolbar-only layout persistence; 686 tests |
| V8-13d | Virtual-desktop test | **DONE 2026-12-04** — runbook and owner acceptance ledger prepared; implementation now starts desktop followers for feature windows; live 3-desktop/2-monitor run remains owner-blocked |
| V8-14a | Protection rows, inline scan progress, status banner | **DONE 2026-12-04** — full-width reference rows, real Defender/Update attention banner, item-specific Fix routing, quick-scan progress/cancel/history |
| V8-14b | Helper typed troubleshoot commands | **DONE 2026-12-04** — closed RunSfc/RunDism/RestartService/ChkdskScan protocol, fixed process arguments and allow-list validation; 690 tests |
| V8-14c | Troubleshoot page | **DONE 2026-12-04** — category cards, exact preview, confirm/run/verify/log flow, closed helper integration and declined-UAC status; 693 tests |
| V8-15 | Restore v2 | **DONE 2026-12-05** — code `68a2790` (checkpoint `2b6e691`); persisted default-settings baseline with startup + 15-minute checks, current/baseline values and Keep current, confirmed proxy and restore-point writes, combined undo timeline with type/date filters and real/owner-routed actions, startup journal, bounded Android/hosts/restore-point rows; page runtime-verified at 1400×1050 with 700 tests, build 0/0, lint 289/11, contrast OK both, IconGen 113/213. Restore-point list needs admin and says so; creation UAC not pressed |
| V8-16 | Agents v2 | **DONE 2026-12-05** — code `0c74d1b`; edition-aware Sandbox card with graded Home/FeatureOff/Available states and a confirmed typed helper enable path, 10-app read-only AI agent/IDE discovery with version, running state, supported cache, startup entry, Run in sandbox and Clean cache → filtered Deep cleanup, recommendation-only cache budget, and a redacted Markdown footprint report of startup items, scheduled tasks, folder sizes and owned listening ports; live page at 1400×820 logical measured 3 installed / 2 running / 408.57–409.29 MB caches and 5 folders / 5 ports / 1.22 GB, UIA-named rows, Light+Dark captures; build 0/0, 712 tests, lint 289/11, contrast OK both, IconGen 113/213. Home sandbox launch and helper UAC remain unexercised |
| V8-17 | Debloat gate | **DONE 2026-12-06** — code `bba062e`; both modules persist Off by default with a one-time inline explainer and explicit **Turn on**; while Windows is Off the rail item, Apps hub row, palette entries, Ctrl+7 route and `--debloat` CLI are absent/refused (exit 3 with the exact message), while Restore keeps existing journals readable; enabling puts Debloat between Apps and AI Tools and the page shows only enabled Windows/Apps or Android tabs, choosing Android when it is the only module. Live UIA verified off, Windows-only, both, Android-only and off-again states on the built app; build 0/0, 715 tests, lint 289/11, contrast OK both, IconGen 113/213. No live debloat apply/UAC run or Android device action was attempted |
| V8-18 | Settings v2 + About | **DONE 2026-12-06** — code `4d44c3e`; ten searchable, collapsible groups with per-section reset (General, Performance, Appearance, Features, Desktop toolbar, Cleanup, Notifications, Privacy & data, Help, About & data), keyword coverage for every control, expansion restored when search clears, a real no-results state, and section views split under the file-size rule. Added restore-toolbar-at-sign-in, cleanup quarantine/restore-point defaults, System/Light/Dark theme choice, language choice and the AI Tools toolbar route. The in-app About page reads assembly version, SDK commit, build date, runtime and Release/Debug/Portable channel, with licence, third-party notices, Releases, issue link and no-telemetry disclaimer. Live at 125 % DPI: five search terms each revealed only the owning section, General collapsed 489→60 px and back, Reset Notifications restored its defaults, and About showed `Version 1.0.0 · Commit 4dc4df2 · 2026-12-06 19:16 · Debug`; Light/Dark captures `artifacts/v8-18/`. Build 0/0, **757 tests**, lint **265/10** (baseline lowered), contrast OK both, IconGen 113/213. External-link buttons were not pressed; full 360/460/640/1280 matrix, keyboard traversal, non-125 % DPI and each section's reset path remain open |
| V8-19 | Guided tour + help | **DONE 2026-12-06** — code `987bd3b`; the welcome screen now offers **Show me around** or **Skip**, and Show me around applies the draft choices then starts a nine-step coach-mark tour (Boost, Health check, Deep cleanup, Storage, Process, AI Tools, Restore, Settings → Features, `Ctrl+K`). Every step opens its page, highlights a `TourAnchor`, and is skipped when the anchor is hidden; at 360 DIP compact mode the five rail steps were skipped and the tour landed on step 9. The overlay has Back/Next/Skip, dots, Esc/arrow handling, a focusable automation-named card and no animation. The shell **?**/F1 opens a contextual help sheet; **What's New** reads the shipped `CHANGELOG.md` once per build; Settings → Help replays the tour and explains the manual taskbar-pin step. Build 0/0, **769 tests**, lint **265/10**, contrast OK both, IconGen 113/213. Live: all nine steps traversed and Finish returned Home from the first-run tour; replay from Settings → Help worked; Light/Dark captures in `artifacts/v8-19/`. Keyboard event delivery, screen-reader session, full responsive matrix and non-125 % DPI remain open |
| V8-20 | Tray/notifications/palette | **DONE 2026-12-06** — code `427c2bd`; the tray exposes every page (Debloat only when enabled) and all eleven feature windows through **Pages** / **Windows** submenus generated from a Core catalog, with a `--tray-smoke` audit that invokes every route; Settings → Notifications has per-type switches for the three real producers (Boost, completed health check, confirmed cleanup), and quiet mode is applied before any balloon, logging held reasons; Feedback is a rail page with problem type, summary, description, optional screenshot, a redacted diagnostic preview, a local Markdown bundle and a pre-filled GitHub issue with no upload. Live at 125 % DPI: all 16 visible page routes and 11 window routes matched, palette → Feedback landed, the bundle carried the previewed diagnostics without a user name or local path, and a real health check produced shown, type-off-held and quiet-hours-held log entries; Light/Dark captures `artifacts/v8-20/`. Build 0/0, **780 tests**, lint **265/10**, contrast OK both, IconGen 113/213. Shell balloon capture, a real tray click, Boost/cleanup producers, the issue button and the responsive matrix remain open |
| V8-21 | Visual/accessibility QA matrix | **DONE 2026-12-07** — code `5a0441d`; 16 pages × 4 widths × Light/Dark plus all 11 feature windows × both themes = **150 real captures**; 86 UIA dumps and contact sheets under git-ignored `artifacts/v8-21/`; all documented contrast pairs pass both themes; **441 unnamed focusable** elements recorded for V8-21b. The pass fixed real 360 DIP defects (Storage glyphs, Deep uninstall/Agents reflow, header wrapping, Toolbox columns, Files action bar, long labels). Build 0/0, **780 tests**, lint **265/10**, contrast OK both, IconGen 113/213. DPI 100/150/200, screen-reader/keyboard-only and live U8/U9 motion/scroll evidence remain open; `docs/dev/UI_QA_v8.md` has the matrix and open items |
| V8-21a | Performance measurement | **DONE 2026-12-07** — code `d10af36`; Release startup p50 **1.72 s**/p95 **1.78 s**; idle private **83.5–94.6 MB** full / **54.9–67.8 MB** toolbar-only; warm scan p50 **1.38 s**/p95 **1.44 s** at 90–94k files/s after 9.7 s cold-data; 40 Hz scan frames p50 **23.0–29.7 ms**/p95 **45.7–67.9 ms** with 10.7–16.9 % slow; **60-min soak** completed with no crash or unbounded growth. Idle-RAM and frame budgets are logged misses, not passes. The .NET runtime-dialog build defect found during the run is fixed (`c1c410a`). |
| V8-21b | Accessibility + localization | **DONE for code/automation 2026-12-09 / PARTIAL overall** — 15 RTL pages at 460/1280, 11 windows, palette/help/tour/toolbar captured; tour mirror, Protection subtitle, compact Storage header, duplicate Start label and rail labels fixed; 100 % + 125 % DPI captured; reduced motion and scroll/back-to-top/scroll-memory driven live; guarded a11y **0 unnamed / 0 focus escape** on Home/Settings/Deep cleanup; **788 tests**, Debug+Release 0/0, lint 265/10, i18n 0 literals, contrast OK, IconGen 113/213. **Human-blocked:** Narrator/NVDA speech, DPI 150/200 % (owner display scale), subjective visual taste. Evidence: `docs/dev/UI_QA_v8.md` addendum. |
| V8-21c1 | Notification centre + undo toasts | **DONE 2026-12-09** — settings-backed **50-entry** notification history behind a title-bar bell with unread badge, named flyout rows, empty state, mark-all-read and clear; opening marks read. `TrayNotificationService` records every allowed notification. A global **6-second** undo toast appears for Startup toggles through the existing undo command, with Escape and outside-click close. **797 tests** (3 new in this proof), Debug+Release 0/0, lint **263/10**, i18n **77/1,043/0**, contrast OK, IconGen 113/213, guarded a11y **0 unnamed / 0 focus escape**. Live: real toast Undo reverted OneDrive + journal; auto-dismiss logged **6000 ms**; Esc/outside closed without undo; unread badge survived restart, read state stayed read, and clear stayed empty after restart. Final OneDrive Off, journal undone, history empty. **Not checked:** notification-centre Escape/outside close, new-surface RTL/screen-reader. Evidence: `artifacts/v8-21c1/`, `docs/dev/UI_QA_v8.md`. |
| V8-21c2 | Carried sweep, security remainder | open — after V8-21c1 |
| V8-22 | README v2 + screenshots + About text | open |
| V8-23 | Release v1.0.0 | open — owner confirmation required |

**Next card:** V8-21c2. The only V8-21b items left are human-blocked: Narrator/NVDA speech, DPI 150/200 % and subjective visual taste.
