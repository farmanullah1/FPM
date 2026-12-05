# Build status and runtime footprint

Owner: Agent. Build/test gates re-verified 2026-12-04 (V8-11); runtime sections keep their measured dates.

## Build

| Gate | Command | Result |
|---|---|---|
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900` | **0 warnings, 0 errors** (NU1900 is the offline vulnerability-feed warning) |
| Tests | `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **671 passed**, 0 failed (2026-12-04) |
| XAML lint | `tools/lint-xaml.ps1` | 290 literals / 11 files, none above the 351 baseline (2026-12-04) |
| Contrast | `tools/contrast-check.ps1` | all pairs pass in both themes (2026-12-04) |
| Icons | `dotnet run --project tools/IconGen -- --check` | 113 icons, 213 geometries, up to date (2026-12-04) |

## Apps v2 (V8-11, measured 2026-12-04)

Code commits `758e4bd` and `1271df1` (registry icon-index normalization before signature inspection).

The Apps page is a six-row hub over the live running count and the dedicated Deep uninstall,
Microsoft Store, Startup and App updates routes. Deep uninstall reads the real Uninstall registry and
keeps the existing bounded uninstall wait plus `IAppLeftoverScanner` review; it searches, sorts by
size/install date/last used, shows install date and size, and opens a sheet with the real executable
icon, publisher, Authenticode signer, install path, size, matching startup entries, last-used state and
actions. App updates detects `winget`, parses its captured upgrade table, lists packages read-only and
updates only ticked packages through typed `ArgumentList` commands after confirmation. Missing or
unparseable winget is Unavailable, never an empty success.

**Not checked:** no local usage tracker exists yet, so last-used and the Rarely-used filter are disabled
and labelled unavailable (V8-21c); no live uninstall, leftover clean or update was run; no
360/460/640/1280 Light/Dark captures, keyboard traversal or non-125 % DPI evidence.

## Files page (V8-10c, measured 2026-12-04)

Code commit `270e741`.

Downloads, Large files and Duplicates share the in-app Files page. Downloads uses real `FileInfo`
lengths and timestamps (newest first); Large files uses the real `StorageAnalyzer` through
`StorageService`, records the scanner's modified time (not the scan clock), shows the containing
folder and sorts by size/name/date/location; Duplicates uses the existing exact-size + full SHA-256
finder and keeps the oldest copy. Every action is Recycle Bin only through the existing
`IFileRecycler` / `IDuplicateRemovalService`; a single-copy group is refused. The real-disk tests
cover threshold filtering, all four sorts, duplicate grouping and the last-copy refusal.

**Not checked:** the live Files-page tab route, scan, Recycle Bin review and Confirm were not driven
in a running app; no 360/460/640/1280 Light/Dark captures were taken; non-125 % DPI is open.

## Toolbar-only footprint (W3)

Measured after `FPM.exe --toolbar-only` had been running for 8 s, tray icon and toolbar visible, no
main window (`Get-Process` → `WorkingSet64` / `PrivateMemorySize64`):

| Metric | Value |
|---|---|
| Working set | **124.6 MB** |
| Private memory | **50.2 MB** |
| Main window handle | none |
| Visible windows | `FPM Toolbar` |

This is above what “lightweight” suggests; recorded honestly in `RISKS.md` (R-19). No CPU figure is
recorded because a single idle sample would not be meaningful without a sampling window.

## Frame pacing (W1)

The development display runs at 40 Hz, so 16 ms frames cannot occur here. Measured traces and the
accepted gate are in `PROGRESS_LOG.md` and `DECISIONS.md` (D-027, D-028).

## Installer pipeline (V8-02, measured 2026-11-30)

| Step | Command | Measured result |
|---|---|---|
| Version source | `app/Directory.Build.props` | `1.0.0`; installed `FPM.exe` FileVersion `1.0.0.0`, ProductVersion `1.0.0+<commit>` |
| Build | `powershell -NoProfile -ExecutionPolicy Bypass -File .uild-installer.ps1 -Portable` | exit 0; tests 527 passed; payload **174,235,307 B (166.2 MB)**; ISCC "Successful compile (65.578 sec)" |
| Installer | `installer-output\FPM-Setup-1.0.0.exe` | **51,897,841 B (49.5 MB)** — the old setup was 379,895,612 B |
| Portable | `installer-output\FPM-portable-1.0.0.zip` | **72,387,529 B (69.0 MB)** |
| Per-user silent install | `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER` | exit **0**; `%LOCALAPPDATA%\Programs\FPM\FPM.exe` (170.4 MB tree, 0 `.pdb`); HKCU ARP `FPM (Current user)` 1.0.0, exactly one FPM entry |
| Launch | `FPM.exe`, then `FPM.exe --exit` | window title `FPM`; after `--exit` 0 FPM processes |
| Installer tasks | choices file `{"startup": true, "toolbar": true}` then first launch | HKCU Run `"...\FPM.exe" --toolbar-only`, `ShowFloatingToolbar=true`, marker written |
| Upgrade | install 1.0.1 over 1.0.0 (`/CURRENTUSER`) | exit **0**; file version 1.0.0.0 → **1.0.1.0**; ARP 1.0.1, still one entry; `SmartBoostThresholdPercent=66` survived; launch/exit clean |
| Silent uninstall | `unins000.exe /VERYSILENT` | exit **0**; install folder and ARP key gone; `%LOCALAPPDATA%\FPM\settings.json` kept (the interactive prompt stays, default No) |
| Signing | `-Sign -CertificateThumbprint` | **not run** — no certificate (AR-35); unsigned setups trip SmartScreen ("More info → Run anyway") |

The first uninstall run exposed a real defect: a silent uninstall auto-answered the data prompt with
YES and deleted `%LOCALAPPDATA%\FPM`. `[Code]` now guards it with `not UninstallSilent`, and
`[UninstallDelete]` removes `install-choices.json`/`.applied` so no empty folder is left behind.

## Shell layout (V8-03a, measured 2026-11-30)

| Fact | Verified value |
|---|---|
| Default window | 460×680 DIP in `MainWindow.xaml` and `AppSettings` (test asserts both); min 360×520 kept |
| Breakpoints | `ResponsiveLayout`: Compact <440 · Standard 440–640 · Mid 641–959 · Expanded ≥960; boundary tests 439/440/640/641/959/960 |
| Rail | 64 DIP, 11 px labels, two-line wrap with the existing tooltip; compact replaces it with the bottom bar (Home · Protection · Storage · Apps · More); expanded is a 220 DIP sidebar |
| Captures | 8 PNGs at 360/460/640/1280 × Light/Dark (61–162 KB); “Protection” fits on one line at 460 after the rail padding was tightened to 1 DIP |
| Gates | build 0/0 (clean rebuild) · **543 tests** · lint 360 · contrast OK · IconGen 113/213 |
| Not fixed here | Home cards still clip horizontally in compact (<440) until HM-03/04 restructure them |

## Theme follow (V8-03b, measured 2026-11-30)

| Fact | Verified value |
|---|---|
| Rule | `ThemeResolution`: System/Default follow Windows, an explicit Light/Dark choice wins, `--dev --theme` override wins and blocks follow (4 tests) |
| Live follow | dev instance + Windows app-mode flip + WM_SETTINGCHANGE: window brightness **247.7 → 35.1 in 760 ms**, restored to 247.7 after the setting was put back |
| DWM frame | `DWMWA_USE_IMMERSIVE_DARK_MODE` read back **0 → 1 → 0** across the same flip |
| Tray | `Icon3D`-rendered tray icon re-created on every swap; log: “Tray icon refreshed for the dark theme.” / “… light theme.” |
| Surface | one content panel (`Surface.2`, `Radius.Panel` 10,0,0,0, 1 px `App.Border`); cards keep 8 DIP radius / 8 gaps / 16 padding |
| Blue→gold | `App.Link` token added (light 5.02:1, dark 11.10:1 on `Surface.1`) and used for the Home tip link |
| Gates | clean rebuild 0/0 · **548 tests** · lint 360 · contrast OK · IconGen 113/213 |
| Not checked | tray pixels in the real taskbar, native frame visuals (custom chrome), macOS/Windows 10 follow |

## Shell follow-up (V8-03c, measured 2026-11-30)

| Fact | Verified value |
|---|---|
| Title bar | back arrow **left of the emblem**, hidden on Home, shown on every other page (Settings included); `Ctrl+K` text chip replaced by a search icon that opens the same palette command |
| Titles | feature windows read `FPM - Toolbar`, `FPM - Welcome`, `FPM - Exit`, `FPM - Icons`; the main window stays `FPM` (`FPM DEV` for the dev instance) |
| Remember last page | setting on by default; clicking Memory wrote `LastPageKey=memory`, a relaunch opened Memory with the arrow present, and the arrow returned Home (key back to `home`, arrow hidden) |
| Setting off | with `RememberLastPage=false` and `LastPageKey=memory` the app opened Home |
| Automation | `Search`, `Back to Home`, `Remember last page` are the UIA names used by the run above |
| Gates | clean rebuild 0/0 · **553 tests** · lint **359** (baseline lowered) · contrast OK · IconGen 113/213 · 8 matrix captures + Settings/Memory 460 |
| Not checked | 640/1280 title-bar look (captures exist but were not inspected), the arrow's hover/focus ring, the Settings toggle clicked by hand (driven through settings JSON only) |

## Feature windows (V8-04, measured 2026-12-01)

| Fact | Verified value |
|---|---|
| Single instance | second open from the palette: `windows=1`, focus moved to `FPM - Health score` |
| Geometry | moved to `320,180 620x700`, closed, reopened: `320,180 620x700`; a later launch reused `80,60 575x850` saved by the capture run |
| Tray | `--dev --tray-smoke` (dev-only diagnostic that hides the shell and performs the menu items): `main-visible: 0`, `health-windows: 1`, `growth-windows: 1`, `alive: True` |
| Page ↔ window | Growth watch opened from Storage's Pop out; the main back arrow returned Home (`homeSelected=True arrowPresent=False`) while the window stayed open |
| Tests | 6 registry/placement tests (`FeatureWindowTests`), 559 total |
| Gates | clean rebuild 0/0 · 559 tests · lint 359 · contrast OK · IconGen 113/213 |
| Not checked | Esc-to-close, taskbar progress, 640/1280 window captures, reduced-motion entrance, live DPI change |

## Health check runner (V8-06a, measured 2026-12-01)

| Fact | Verified value |
|---|---|
| Runner | `Core/Health/HealthCheckRunner`: canonical stage order, duplicate rejection, per-stage isolation, cancellation → partial report labelled Incomplete |
| Stages wired | PC information · network diagnostics · unified scan totals · installed apps · measured shell history · default-settings drift (V8-15 baseline) · startup entries |
| Boundary | Core-only runner (test asserts no `PCManager.Services` reference, no `Delete*` method) |
| Tests | 6 new (`HealthCheckRunnerTests`), **585 total** |
| Gates | build 0/0 · 585 tests · lint 357 · contrast OK · IconGen 113/213 |
| Not checked | no UI in this card; cold-cache timings unmeasured |

## Boost (V8-05, measured 2026-12-01)

| Fact | Verified value |
|---|---|
| In-button control | one `BoostButton` on Home and the docked toolbar; fill, flying rocket, `✓ Boosted`, shake and label all inside the button's bounds |
| Consent | first Boost with reclaimable safe temp asks inline; allowing with “Don't ask again” persisted `BoostTempConsent=1` (SafeOnly) and removed the seeded 3-day-old file; the next Boost did not ask; declining kept the file and left Home responsive |
| Busy | UIA sampled `Optimizing…` with the button disabled during the run |
| Cancel | `--dev --boost-slow` run + `Cancel Boost` → `Boost cancelled.` on the card and in the footer, button back to `Boost` |
| Error | `--dev --boost-fail` run → `Couldn't boost — see details`, card line `Boost failed — nothing was trimmed.`, log `[ERROR] Boost failed.` |
| Result wording | `2 KB of temporary files were released · memory 25% → 23%` (or `No temporary files were released …`) |
| Width/theme matrix | 48 state captures inspected via six contact sheets: 360/460/640/1280 × light/dark for idle, consent, busy, complete, cancel and error; no clipping, tick, fill or contrast defects |
| Toolbar UIA | undecided consent → `panel=True files-before-answer=24`, decline → `files-kept=24` + “No temporary files were released”; allow → `408 B … released`, labels `Optimizing…`; remembered answer → `asked=False files 24->0` in light and dark; press again → `Optimizing… → Boost`, `completedSeen=False` |
| Mid-run | `--boost-slow` samples at 380–3420 ms: `label='Optimizing…'` throughout working, then `Boosted`; three mid-run stills show the tide and label inside the button |
| Settings UIA | combo opened and changed by automation: Never → `stored=2`, next Boost `asked=False files-kept=24`; Ask → `stored=0`, next Boost `asked=True` |
| Tests | `BoostVisualPolicyTests` (10) + `TempConsentTests` (8) + coordinator/consent additions, **579 total** |
| Gates | clean rebuild 0/0 · 579 tests · lint 357 · contrast OK · IconGen 113/213 |
| Not checked | animation smoothness between samples (stills), non-125 % DPI |

## Health check window (V8-06b, measured 2026-12-02)

| Fact | Verified value |
|---|---|
| Window | `FeatureWindow` with `OwnChrome` (the shared feature header is not used), landscape 940×560, min 640×480, title `FPM - Health check`; it starts the run in `Loaded` and cancels it in `Unloaded` |
| Rail | eight icon items (Summary · PC information · Network · Space · Apps · Usage traces · Default settings · Report); selected = accent wash + left pill + gold icon; a stage icon highlights its checklist row; the hamburger expands labels (UIA: the Report button widens **55 → 156 px**, `Summary` text count **1 → 2**) |
| Header | status icon, `Checking your PC…`, `Checking {stage}…`, outlined Cancel while running, `Check again` once finished, and a 2 px `App.AccentBar` hairline that shows stage progress from the seven known stages |
| Illustration (Level 1) | one `Icon3D.HealthCheck` 96 DIP on a 124 DIP `App.AccentSoft` disc; seven chips on a fixed 440×196 ellipse through geometry built in code (no culture-parsed path string); no layout animation |
| Checklist | seven rows (stage · what it reads · status word · glyph); answers fill live as each stage reports (UIA at 2 s: PC information + Network `Normal`, Space `Scanning…`, rest `Waiting`); cancel leaves `Check incomplete`, 2 of 7 answered, Space `Stopped`, rest `Not run` |
| Reduced motion | with `ReduceMotion=true` the chip keeps its state outline and loses the gold pulse; the view model sets `PulseEnabled=false` on every row |
| Routes | Home health-check tile (previously opened Protection) opens this window, tray `Health check`, palette `Open health check window`; the global hotkey stays with V8-21c because no hotkey service exists |
| Captures | `artifacts/captures/v806b-{light,dark}-{running,cancelled}, …-min.png` (rendered from the live visual tree because the locked desktop blocks screen capture; 940×560 at 125 % DPI) and `v806b-light-reduced-running.png`; all inspected |
| Repairs | (1) checklist titles clipped to `PC…` because the label sat in the 24 px glyph column → `Grid.Column=1`; (2) the rail had no selection or label triggers → DataTemplate triggers added; (3) earlier stages stayed `Scanning…` until the whole run ended → the runner reports each stage's answer, and the view model ignores a late progress report after the final one; (4) V8-06a's coordinator asked for the concrete `CleanupScanner`/`CleanupExecutor` that DI never registered → both registered with their interfaces pointing at the same instances (this window is the first code path that resolved `IHealthCheckService` in the running app) |
| Tests | `HealthCheckViewModelTests` (7) and the runner progress rewrite, **595 total** |
| Gates | clean rebuild 0/0 · 595 tests · lint 357 · contrast OK · IconGen 113/213 |
| Not checked | pulse smoothness (stills cannot record motion), global hotkey, non-125 % DPI, the Home tile clicked with the shell visible |

## Health check result (V8-06c1, measured 2026-12-02)

| Fact | Verified value |
|---|---|
| Split | **Optimize now** opens the consolidated review in the Deep cleanup window, which §19 schedules as V8-08a *after* this card. The result state ships now (`c1`); card selection, the plan and the review handoff are `c2` after V8-08a. No inert button is shipped |
| Verdict | `HealthVerdict`: score bands ≥85 / ≥70 / ≥50 / below, with an incomplete report always winning; the header reads the FPM title (`Your PC is in good shape`) instead of `Check complete`; UIA at 92: `Your PC is in good shape | The score found no major issue; the cards show what can be tidied.` |
| Cards | seven, from the measured stages: `PC information read` (2 drives · 10 % free on C:\ · 31.33 GB RAM, 46 % in use), `Network is healthy`, `2.64 GB can be freed` (12 candidates), `75 app(s) installed`, `72 usage trace(s) found`, `Default settings` (Unavailable with its reason) and `170 startup entr(ies) enabled` (170 of 215). Healthy cards use the success border; problem numbers use the warning colour; no checkbox yet |
| Report tab | score `92 Good`, `-8 point(s)` drive space, three `No deduction` rows, `Unavailable` boot and thermal, check date, previous check (`Incomplete` from the cancelled shot), “How FPM checks your PC”, and a redacted Markdown export (installed app names are never written; unit-tested) |
| Home card | the run writes `LastHealthCheckUtc/Title/Status`; the Home tile reads `Checked today at 14:25 · Good shape` in both themes (captures) |
| Captures | `artifacts/captures/v806c-{light,dark}-{result,result-min,report,home}.png` (940×560, 640×480, and the saved shell size) and `v806c-uia.txt`; all inspected |
| Fixes | (1) `HasFinished` did not raise `IsResultVisible`/`IsRunningVisible`, so the result and report panels never appeared and the ring never hid → it raises both; (2) the network card required the detail to start with `Normal`, painting a healthy `Internet connection is active` red → only an explicit `no internet` is a problem; (3) result-card containers announced their record's `ToString()` → their automation name is the title; (4) a run with no answered stage no longer overwrites the last-check record |
| Tests | `HealthCheckResultTests` (verdict bands, incomplete, cards, Markdown, finished and cancelled view-model) and the updated `HealthCheckViewModelTests` | **606 passed** |
| Gates | clean rebuild · tests · lint · contrast · IconGen | **0/0** · **606** · **357** · OK · **113/213** |
| Not checked | card selection and Optimize → review (V8-06c2, blocked on V8-08a); card detail tabs; OS edition/activation (no licensing read, omitted per spec); non-125 % DPI; the Home tile with the shell visible during a run |

## Deep cleanup window (V8-08a, measured 2026-12-02)

| Fact | Verified value |
|---|---|
| Window | portrait `FeatureWindow` with `OwnChrome`, 560×760, minimum 460×640, title `FPM - Deep cleanup`; one instance per key with remembered geometry, a 140 ms entrance and Esc-to-close (§7.6) |
| Header | live drive chip `Local Disk (C:) · 180.8 GB used of 197.86 GB`; five modes mapped to `CleanupProfileCatalog` — One-Click (Safe), AI & Developer, Browser & Apps, Windows, Custom (Safe + Caution); Scan/Cancel; Scan→Review→Confirm→Clean→Report with the current step in the accent colour |
| Scan | one read-only `ICleanupScanner` pass on open (also the Scan button); the dev machine measured 13 rows in 5 groups — AI & IDE 68.73 MB (4 rows), Developer, Browser & apps, Windows, Logs & crash |
| Groups and rows | collapsible category cards with a tri-state tick, size, row count, worst-tier badge and `{n} of {m} ticked`; rows show stable `#n`, title, tier, size, first path + `+n more`, one-line detail, Open / Copy path and an expanding why-safe note |
| Selection and approval | `11 selected · 2 GB potential recovery` after One-Click (13 rows, both Opt-in rows clear); the primary reads `Delete selected (11 · 2 GB)`; the primary and the `proceed`/`only`/`keep` box share `ICleanupCommandParser`, and only the review's single Confirm calls the executor |
| Review | `You are about to delete 11 items, 2 GB` with every item's size and tier, a caution/opt-in count, Back, and `Confirm · delete 11 item(s), 2 GB`; after a run the executor summary stays above the bar and the Report step lights |
| Routes | Home Deep-cleanup tile, One-Click card and tip link · Storage Cleanup Center primary · tray `Deep cleanup` · toolbar context menu · palette `Open Deep cleanup window` — all `FeatureWindows.Show(FeatureSurfaces.DeepCleanup)`. The health-check Optimize handoff is V8-06c2 |
| UIA | `v808a-uia.txt`: window title, modes, steps, group titles, `Select every row in …`, every row's `#n Title`, Open folder, Copy path, why-safe and the primary button are named |
| Captures | `artifacts/captures/v808a-{light,dark}-{results,review,min}.png` at 560×760 and 460×640; all inspected |
| Repairs | (1) the caption and drive chip collided and the caption clipped → header split into two rows; (2) multi-root rows printed every path and grew to five lines → first path + `+n more`, single line with a tooltip; (3) “Open / Copy path / Why is it safe?” clipped inside the fixed 32 px `CaptionButton` → new auto-sized `LinkButton`; (4) the bar's summary and controls fought for one line → summary wraps above a control row; (5) item containers announced `ToString()` → `ItemContainerStyle` automation names; (6) ticks depended on the scanner's pre-ticked rows → the scan applies One-Click deterministically |
| Tests | `DeepCleanupTests`: group order and worst tier, mode ticks, chooser contents, scan/ticks, group and row selection, review plan, command/button plan identity, Back, unreadable command | **616 passed** |
| Gates | clean rebuild · tests · lint · contrast · IconGen | **0/0** · **616** · **357** · OK · **113/213** |
| Not checked | a live Confirm run in the window (the destructive path is unit-tested only); 360 px (window minimum 460); non-125 % DPI; keyboard-only traversal; the Advanced tab and the polished confirm sheet, which are V8-08b |

## Health check Optimize handoff (V8-06c2, measured 2026-12-03)

| Fact | Verified value |
|---|---|
| Cards | only the Space card gets a checkbox (`HealthCleanupSelection.IsActionable`); it starts ticked. `v806c2-{light,dark}-result.png` shows `2.73 GB can be freed` with its checkbox, the other six cards without one |
| Primary | the header reads `Optimize now · 1 · 2.73 GB`; unticking the card returns `Optimize now` and disables the command (unit-tested); both themes captured at 940×560 |
| Handoff | new `FeatureWindows.Show(key, argument)` overload; `HealthCleanupRequest` carries the ticked stages, count and bytes. The window shows `From Health check · 1 card ticked`, ticks 11 rows / 2.73 GB (Safe + Caution only, Opt-in untouched) and adds the from-health note; a second handoff reticks the open window instead of opening a duplicate |
| Nothing deleted | the handoff only ticks rows; the existing review and single Confirm remain the only executor call. Tests assert `RecordingExecutor.Plans` is empty after the handoff and until Confirm |
| Deviation | usage-history cleaning has no executor in this build, so only Space is actionable; the Apps and Startup cards stay informational until V8-11/V8-09 |
| Captures | `artifacts/captures/v806c2-{light,dark}-{result,handoff}.png` at 940×560 and 560×760, plus the 640×480 result shot; all inspected |
| Tests | `HealthOptimizeTests`: only the actionable card, ticked default and word, Safe/Caution selection, button label, Optimize handoff request, handoff ticks and executes nothing before Confirm | **622 passed** |
| Gates | clean rebuild · tests · lint · contrast · IconGen | **0/0** · **622** · **357** · OK · **113/213** |
| Not checked | a full click-through of the handoff window (captures render the live visual tree but do not press Confirm); non-125 % DPI; the Apps/Startup destinations |

## Process page (V8-07, measured 2026-12-03)

| Fact | Verified value |
|---|---|
| Surface | in-app page `PageKeys.Process`, rail label **Process** (the old Memory key redirects to its Memory tab), breadcrumb `Home › Process`, back arrow and Pop out; the Pop-out (`FeatureSurfaces.Process`, landscape, own chrome) shares the page's view model and hides its own Pop-out button |
| Tabs | `Apps · Background · Memory`; each button is named for UIA. The Memory tab hosts the existing `MemoryView`/`MemoryViewModel` unchanged |
| Apps tab | heaviest eight under “End these apps if needed”, then “All apps”; rows read name, `PID n · Memory usage: x`, CPU chip and outlined **End**; search and sort (Memory/CPU/Name) filter both tabs; summary `5 apps · 314.93 MB in use` |
| Background tab | measured non-system processes without a main window, each with its own End; same two-step rule |
| End safety | `IProcessManager.RequestClose` asks the window to close and waits 5 s, never terminates; a refusal (critical, session 0, FPM/PC Manager, own process) never reaches the confirm; only `EndProcessAsync` kills, and only after the explicit **End task** |
| Empty/partial states | first CPU sample reports `0.0%` (documented delta behaviour); an unreadable list says so in the summary and logs the error |
| Captures | `artifacts/captures/v807-{light,dark}-{apps,background,memory}.png` at 1280×800 and `v807-{light,dark}-apps-640.png`; all inspected. The first attempt exposed the maximized window ignoring Width (fixed by resetting `WindowState`), and rows of same-name processes were indistinguishable (fixed by adding the PID to the row) |
| Tests | `ProcessPageTests` (8): split by window/system, suggested eight in order, search/sort, footprint text, ignored close → one confirm then End, graceful close → no confirm, keep running, Memory tab route | **630 passed** |
| Gates | clean rebuild · tests · lint · contrast · IconGen | **0/0** · **630** · **352** · OK · **113/213** |
| Not checked | a live End against a real app; the Pop-out window rendered; the 360 px layout (rail goes compact, not captured); keyboard-only traversal; non-125 % DPI |
| Deviation | **closed in V8-08b**: the tray now has a **Process page** item (`OpenProcessPageFromTray` → show + select `PageKeys.Process`), and the Home Process card reads the live `In progress · {n} apps` |

## Cleanup review sheet and Advanced tab (V8-08b, measured 2026-12-03)

| Fact | Verified value |
|---|---|
| Review sheet | `ReviewRows` grouped by category (`CollectionViewSource` + `PropertyGroupDescription`); each row shows `#n · tier · method`, its size and its own checkbox. `Confirm · delete {n} item(s), {size}` follows the ticks | 8 rows in 3 groups on the dev machine, all ticked |
| Unticking | clearing a row sets the same `CleanupCandidate.IsSelected` the list uses, then re-parses `proceed`, so the sheet, the command box and the primary button produce one plan; zero ticks disable Confirm with “Nothing is selected on this sheet” | test `Unticking_a_sheet_row_rebuilds_the_plan_and_zero_rows_disable_confirm` |
| Methods | per row: `Quarantine (restorable)`, `Delete permanently`, or `Empty Recycle Bin`; the **Keep a restorable copy** toggle rewrites every row's method and passes `quarantine: true` to `ICleanupExecutor` | test `Confirm_quarantines_when_asked_and_reports_the_restore_point` asserts the flag reached the executor |
| Restore point | **Create a System Restore point first** calls the existing `IRestorePointService.CreateAsync()` (elevated helper, `Checkpoint-Computer`) before the executor; success reads `Restore point created.` at the head of the result, a failure is reported and the cleanup continues | fake service in the test; the real helper path is the one the CLI and Debloat already use |
| Persistence | `AppSettings.CleanupQuarantineByDefault` and `CleanupCreateRestorePoint` are written on change and read when the window opens | test `The_sheet_settings_round_trip_through_the_settings_service` (2 saves, reopened window reads them back) |
| Refusals surfaced | the sheet never restates the executor's outcome: a plan whose items were skipped as protected reads the executor's own summary and is stored in history | test `A_refused_protected_item_is_reported_instead_of_claimed_as_cleaned` |
| Advanced tab | `Views/CleanupCenterView` is the Storage page's Cleanup Center markup unchanged, bound to the same `StorageViewModel`; the window's **Cleanup · Advanced** tabs swap it in, and `FeatureWindows.Show(DeepCleanup, CleanupWindowSection.Advanced)` opens that tab (Storage card and palette keep working) | Advanced capture shows the rule inspector, profiles, approval gate and schedule preview at 1280×800 in both themes |
| Captures | `artifacts/captures/v808b-{light,dark}-{sheet,advanced}.png` at 1280×800 and `v808a-{light,dark}-review.png` at 560×760 | inspected; the 560 sheet exposed the unseparated footer (fixed with a raised bordered footer and a new `Thickness.Top.2` token) |
| Repairs | `Run.Text` rejected the two-way binding and crashed the sheet on open → `Mode=OneWay`; rows ran under the toggles with no edge → bordered footer; the Cleanup Center's motion moved with its markup (`CleanupCenterView.xaml.cs` shimmers the icon and staggers rows) | each fix visible in the final captures |
| Lint | `tools/xaml-lint-baseline.json` re-baselined because the Cleanup Center's 41 pre-existing literals moved with the markup from `StorageView` into the new view; the repository total is unchanged | **351** (was 352) |
| Cancel path | `Cancelling_the_sheet_executes_nothing_and_keeps_the_ticks_it_showed` opens the sheet, unticks a row, enables the restore point, then backs out: no plan reaches the executor, `Quarantines` stays empty, `IRestorePointService` is never called, Confirm is disabled, the list keeps the tick state the sheet showed, and approving again executes only the kept row | discarded intent stays discarded |
| Refusal proof | real `CleanupExecutor` + `SafetyGuard` over a temp folder named `node_modules`: the file survives, the report holds 0 bytes/0 files, the item outcome is `SkippedProtected`, and the sheet result says `1 item(s) skipped` | fixed a real bug found by the test: a refused root used to be reported `Deleted` (“Nothing matched the rule…”) because `eligible == 0` was checked before the skip outcomes |
| Keyboard | sheet rows are checkboxes (Space toggles the same two-way `IsSelected` the tests drive) and the sheet binds **Escape** to `BackCommand`; rows, toggles and buttons carry automation names | traversal itself was not driven; synthetic input is not permitted on this machine |
| AGENT_STATE.md | `git log --all -- AGENT_STATE.md` is empty and `git ls-files` does not know the path, so it was **never tracked** (git-ignored per `AGENTS.md`); `d10a609` and its predecessors kept it local | this card stays consistent: the file is updated in the workspace, not force-added |
| Tests | 8 new DeepCleanup cases: sheet rows/methods, untick rebuild and zero-tick guard, quarantine + restore point, protected refusal, settings round-trip, Advanced tab swap, cancel path, real-executor refusal | **638 passed** |
| Gates | clean rebuild · tests · lint · contrast · IconGen | **0/0** · **638** · **351** · OK · **113/213** |
| Not checked | pressing Confirm inside the live window (the unit tests cover the plan, quarantine flag, restore point and refusal reporting); the tray **Process page** item driven in a running shell; the Home card's new wording in a capture; keyboard-only traversal; non-125 % DPI; 360 px |

## AI Tools v2 (V8-12, measured 2026-12-04)

| Fact | Verified value |
|---|---|
| Surface | `PageKeys.Toolbox` renders **AI Toolbox**; the **Tools settings** expander, category chips, tool grid and **Desktop toolbar** editor are all on the existing in-app page. No page key or nav route changed |
| Settings | `CircleToActShortcut` defaults to `Ctrl+Alt+Shift+Y`; the shortcut box records a key chord, rejects `Ctrl+Shift+A`/reserved chords, can be cleared, and persists via `AppSettings`. Text-selection toolbar defaults off; desktop toolbar is the existing switch; **Edit toolbar ›** expands the existing layout editor |
| Grid | Real `ToolboxService` catalog; `AiToolFilter.Filter` applies category/hidden state; the `UniformGrid` column count follows content width at 3, 4, 5 or 6. Right-click pin/hide persists `PinnedAiToolIds`/`HiddenAiToolIds`; pinned tools render in the floating toolbar and launch service tools or the local tool window |
| Local tools | `FileHashService` (SHA-256/SHA-1/MD5, real stream), `ImageResizeService` (real image, aspect-preserving max side, new PNG/JPG/BMP, refuse overwrite/source), `UnitConverter` (offline tables + C/F/K), `TextCleaner`, `ColorFormats`, `OcrService` (Windows.Media.Ocr via fixed PowerShell script with typed path), `FocusTimerService` shared by the tool window and toolbar |
| OCR / Circle to Act | The Home **Circle to Act** strip opens the region overlay; the tool window previews the crop and runs OCR. The test generates a real bitmap reading `FPM OCR TEST 123` and asserts the recognized text |
| Providers | Translate/Translator/Currency/Weather/Image search use browser URLs and report that no provider key is configured; no provider key, response or data is fabricated. QR/barcode is not in the catalog because no decoder package was added |
| Tests | `AiToolTests` (9): shortcut validation, units/temperature, text cleanup, color formats, real file hash, real image resize/never-overwrite, real Windows OCR, catalog/no QR, real category/hidden filter. Full suite **680 passed, 0 failed** |
| Gates | solution build **0 warnings / 0 errors** with `-p:NoWarn=NU1900`; XAML lint **290 literals / 11 files** (baseline 351); contrast **OK both themes**; IconGen **113 icons / 213 geometries** unchanged |
| Not checked | page, local-tool window, region overlay and toolbar were not driven in a running app; no 360/460/640/1280 Light/Dark captures, keyboard traversal, motion smoothness or non-125 % DPI. QR, provider-key DPAPI configuration, global hotkey (V8-21c) and a real text-selection toolbar surface stay open |

## V8-13a runtime acceptance (measured 2026-12-05 on HEAD `a370fe6`)

| Fact | Verified value |
|---|---|
| Code | V8-13a `26cfde7`; runtime fixes `b338771`; gates re-run on HEAD `a370fe6` |
| Pill | `FPM - Toolbar` at 125 % DPI: **223 × 83 px = 178 × 66 DIP**; grip, live ring (30–37 %), stacked ↑/↓, divider, `…` |
| Drawer | **223 × 289 px**; Shot, Note, Calc, Task, Links, Open, Edit toolbar, Hide and Focus |
| Home strip | Circle to Act strip visible at 900 × 760 after scrolling the real Home pane to 55 %; Health score below it |
| Circle tool | OCR tab with **Capture region**, preview and **Copy text**; Light and Dark captures inspected |
| Region overlay | Real frozen-screen overlay with the drag/Esc hint; closed through the window pattern |
| Accessibility | Built-output UIA returned Name + HelpText for every tool card; full dump `artifacts/v8-13a/toolbox-a11y.txt` |
| Toolbar-only Boost | `--portable --toolbar-only`: only `FPM - Toolbar` existed; ring Boost logged **108 working sets trimmed**, 1,658,256 bytes temp removed |
| Gates | build **0/0**; **693 passed**; lint **289 / 11**; contrast **OK both themes**; IconGen **113 / 213** |
| Fixed this pass | startup prewarm crash for `TroubleshootViewModel`; Dark `AiToolWindow` white tab body and unreadable selected tab |
| Not checked | 360/460/640/1280 × Light/Dark, keyboard traversal, reduced motion, non-125 % DPI, dock/tuck, fullscreen hide, 3-desktop owner run |

Evidence files: `artifacts/v8-13a/final-pill-{light,dark}.png`,
`final-drawer-{light,dark}.png`, `final-home-strip-{light,dark}.png`,
`final-circle-tool-{light,dark}.png`, `final-region-overlay-light.png`,
`final-portable-pill-light.png`, `portable-boost-log.txt`.

## V8-15 runtime acceptance (measured 2026-12-05 on HEAD `eb4bd0a`)

| Fact | Verified value |
|---|---|
| Code | V8-15 `eb4bd0a`, continuing the preserved checkpoint `2b6e691` |
| Page | Restore opened from the rail at 1400×1050; title, breadcrumb, both tabs, heading, recommendation, `Manual reset`, rows and restore-point card rendered |
| Baseline | First live read captured and saved a baseline; subsequent reads showed `No default-setting drift from the accepted baseline.` |
| Rows | Browser `BraveHTML`, PDF `MSEdgePDF`, image/mail ProgIds, proxy `Direct connection`, 215 startup entries/0 new, hosts 0; Explorer/taskbar disabled with its no-journal reason |
| Timeline | 19 real quarantine rows with size, date and enabled **Restore**; type and date filters rendered. No Debloat/Android/startup-journal/hosts/restore-point rows existed in this dev profile |
| Restore points | Non-elevated WMI list returned `Access denied`; the page states an administrator is required and keeps **Open System Protection** / **Open System Restore**. No zero-point claim |
| Fixed this pass | `MainWindow.GetPageView` now maps `RestoreViewModel`, removing the prewarm `No view is registered` crash |
| Gates | build **0/0**; **700 passed**; lint **289 / 11**; contrast **OK both themes**; IconGen **113 / 213** |
| Not checked | creating a restore point (UAC not pressed), the elevated restore-point list, live Android/startup/hosts/restore-point timeline rows, Dark render of this page, keyboard traversal |
