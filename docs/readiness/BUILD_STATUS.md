# Build status and runtime footprint

Owner: Agent. Build/test gates re-verified 2026-12-02 (V8-06c1); runtime sections keep their measured dates.

## Build

| Gate | Command | Result |
|---|---|---|
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings, 0 errors** |
| Tests | `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj -c Release -nodeReuse:false` | **606 passed**, 0 failed (2026-12-02) |
| XAML lint | `tools/lint-xaml.ps1` | 357 literals / 10 files, within baseline (2026-12-02) |
| Contrast | `tools/contrast-check.ps1` | all pairs pass in both themes (2026-12-02) |
| Icons | `dotnet run --project tools/IconGen -- --check` | 113 icons, 213 geometries, up to date (2026-12-02) |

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
| Stages wired | PC information · network diagnostics · unified scan totals · installed apps · measured shell history · startup entries; default settings Unavailable until the V8-15 drift check |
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
