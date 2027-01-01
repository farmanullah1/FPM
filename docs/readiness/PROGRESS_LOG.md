# Progress log

Only verified work is recorded here. Each entry: date, item, command/evidence, result.

## 2026-11-27 — Phase 1

| Step | Evidence | Result |
|---|---|---|
| Read the working protocol (`START` §1–§4) and all six plan documents; read v7 in full | `FPM_FreeBuff_0*.md`, `FPM_Master_Plan_v7.md` | Card list, laws, DoD and safety rules extracted (see `TRACEABILITY.md`) |
| Inspected repository state | `git rev-parse --abbrev-ref HEAD` → `main`; `git rev-parse --short HEAD` → `ccdbff4`; `git status --porcelain` → 0 | Clean tree at the U6 commit; 276 tracked files; no tags; not pushed |
| Recorded toolchain | `dotnet --list-sdks` → 8.0.428, 10.0.404; PowerShell 5.1.26100.10068; Git 2.56.0; Node 22.23.5; Bun 1.4.2 | Documented in `BASELINE.md`; `pwsh` absent, gitleaks absent, Inno not verified |
| Reproduced baseline gates | `dotnet build app/PCManager.sln … --no-restore` → 0 warnings/0 errors; `dotnet test` → 166 passed; `lint-xaml.ps1` → 380/10 files; `contrast-check.ps1` → OK | Baseline is green; recorded in `BASELINE.md` §3 |
| Checked required release artefacts | `ls` probes for LICENSE, THIRD_PARTY_NOTICES, CI workflows | Missing: license, notices, CI, community files (R2/R4 scope) |
| Located reference material | `reference/win11debloat`, `reference/universal-android-debloater` | Present and read-only; installer script present in `installer/` |
| Skill inventory | account library list (50 enabled) | No WPF/.NET desktop skill exists; web/cloud skills dominate |
| Skill discovery | `npx skills find wpf`, `dotnet`, `windows desktop` | Only vendor/low-install skills; none suitable (details in `SKILLS.md` §4) |
| Authored two project skills | `docs/readiness/skills/fpm-wpf-verification.md`, `fpm-safety-contract.md` | Written |
| Attempted skill installation | `cloud_manage_skills save` ×2 | **Blocked:** “Your library is full at 50 skills.” Recorded in `SKILLS.md` §5 / R-06 |
| Sandbox-tested skill content | copied both files to `.tmp-skill-sandbox/`; resolved every path/command; scanned for destructive verbs; removed sandbox | 2 files, all paths and commands resolve, no destructive verbs, `Stop-Process` scoped to FPM only; sandbox removed |
| Wrote readiness artefacts | `docs/readiness/*.md`, `AGENTS.md` | README, baseline, skills, tools, decisions, risks, checklist, traceability, phase-2 plan |
| Phase 1 gate | This log + owner confirmation | **Pending owner** (Q-02 and Q-07) |

## 2026-11-27 — Phase 1 gate approved, R2 complete

| Step | Evidence | Result |
|---|---|---|
| Owner answers recorded | owner replies to Q-01…Q-06; Q-07 defaulted | D-015…D-021 written in `DECISIONS.md` |
| **Phase 1 gate (G-1)** | approval of the readiness pack | **approved** |
| R2 licence text | copied the GPL-3.0 text from the read-only UAD reference (`LICENSE`, 674 lines, verified header and tail; gnu.org was unreachable) | `LICENSE` added; “or later” stated in README/notices |
| R2 notices | `dotnet list package` on 2026-11-27; Win11Debloat `LICENSE` read from the reference | `THIRD_PARTY_NOTICES.md` lists the MIT notice verbatim, UAD GPL reference, platform-tools note and all 10 resolved packages |
| R2 community files | files written and staged | `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1), `SECURITY.md`, `.github/ISSUE_TEMPLATE/{bug,feature}.yml`, `PULL_REQUEST_TEMPLATE.md`, `dependabot.yml`, `CODEOWNERS` |
| R2 README disclaimer | patched the outdated “personal and educational” licence section | GPL-3.0-or-later, risk warning, non-affiliation, trademark attribution |
| R2 gate evidence | `dotnet build …` → 0 warnings/0 errors; `dotnet test` → 166 passed | docs-only card, gates re-run and green |

**Next card: R4** (CI workflow, secret scan tool, SDK pin).

## 2026-11-27 — R4 complete (CI + secret scanning + SDK pin)

| Step | Command / evidence | Result |
|---|---|---|
| Installed gitleaks 8.30.1 | release zip from `github.com/gitleaks/gitleaks` + `checksums.txt`; `sha256sum -c` reported **OK**; binary at `%LOCALAPPDATA%\FPM\tools\gitleaks\gitleaks.exe` | `gitleaks version` → **8.30.1** |
| Secret scan, full history | `gitleaks git . --redact --no-banner --verbose --log-opts=--all --report-format json` | **all commits scanned (78 at the R4 commit), no leaks found**, exit 0 |
| Committed scanner wrapper | `tools/secret-scan.ps1` (pinned 8.30.1, checksum-verified download, redacted output, exit code preserved) | CI and local run the identical command |
| Scanner fresh-install branch | temp `-ToolsRoot`, empty tools folder | downloaded, checksum verified, **installed under temp root: True**, scan clean |
| Installed actionlint 1.7.12 | release zip from `github.com/rhysd/actionlint` | `actionlint --version` → 1.7.12 |
| Workflow validation | `actionlint -no-color -oneline .github/workflows/ci.yml` | **exit 0**, no findings |
| CI job 1: restore | `dotnet restore app/PCManager.sln` | exit 0 |
| CI job 1: build | `dotnet build app/PCManager.sln -c Release --no-restore -nodeReuse:false -m:1 -warnaserror` | **Build succeeded, 0 warnings, 0 errors**, exit 0 |
| CI job 1: tests | `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj -c Release --no-build -nodeReuse:false` | **166 passed**, 0 failed, 0 skipped, exit 0 |
| CI job 2: lint | `powershell … tools/lint-xaml.ps1` | OK: 380 literals / 10 files, none above baseline, exit 0 |
| CI job 2: contrast | `powershell … tools/contrast-check.ps1` | OK: every pair meets its ratio in both themes, exit 0 |
| CI job 2: icons | `dotnet run --project tools/IconGen -- --check` | “113 icons, 213 geometries, up to date”, exit 0 |
| CI job 3: secret scan | `powershell … tools/secret-scan.ps1` | gitleaks 8.30.1, 78 commits, **no leaks**, exit 0 |
| Working-tree scan (extra) | `gitleaks dir . --redact` | **2 findings**, both `jwt` matches inside `investigation.cany/evidence/…` — an ignored path (`.gitignore:92`), never committed (`git log --all -- investigation.cany` empty). Not a repository leak; see R-16. |
| SDK pin | `global.json` → 8.0.428, `rollForward: latestFeature`; `dotnet --version` in repo | **8.0.428**; restore, Release build (`-warnaserror`) and 166 tests re-run green under the pin |

Not executed locally, by nature: the `actions/checkout` and `actions/setup-dotnet` steps (GitHub-hosted actions). Every `run:` command of every job was executed here with the results above, and the workflow passes actionlint.

**R4 gate: met.** Next card: **W1** (window chrome + frame budget), per the approved order.

## 2026-11-27 — W1 implementation (frame gate blocked by the display)

| Step | Evidence | Result |
|---|---|---|
| Shared base | new `Views/FpmWindow.cs`: DWM rounded corners (Win11) with square fallback, dark system frame that follows the app theme, Alt+Space system menu, WM_NCHITTEST → `HTMAXBUTTON` for Snap Layouts | builds 0/0 |
| Layered window removed | `MainWindow` no longer sets `AllowsTransparency`; background is the solid `App.Background`; the clipped shell drop shadow is gone | composition no longer software-forced |
| Chrome metrics | title bar 40 px, caption buttons 46×36 with automation names `Minimise` / `Maximize or restore` / `Close` | verified by UI Automation |
| Windows on the base | `MainWindow` and `IconGalleryWindow`; splash and floating toolbar stay borderless by design | — |
| Window controls | UIA invoke: maximize → `IsZoomed=True` (700→1936 px), restore → `False`, minimise → `IsIconic=True` | pass |
| Nav automation names | were the CLR type name (`PCManager.ViewModels.NavigationItem`); now `Home … Settings` via the container style | defect found and fixed |
| 560 px overlap | “Start with Windows” and “Smart Boost” toggles overlapped their text at 560 px; cards now use two columns | defect found and fixed |
| Visual regression | Light/Dark at 560 and 1280; both themes render correctly, no clipping after the fix | reviewed |
| Frame trace | `PCMANAGER_FRAME_TRACE=1`, page switches: 9–14 frames per ~280 ms, worst frame 32.0 / 32.1 / 42.9 / 91.6 / 275.3 ms | **over the 16 ms budget** |
| Why | `Render tier 2; DWM composition on.` but `Win32_VideoController.CurrentRefreshRate = 40` (AMD Radeon, 1920×1080) | 25 ms per refresh: 16 ms is unreachable on this panel |
| Gates | build 0/0, 166 tests, lint **376** (baseline ratcheted), contrast OK, IconGen unchanged | pass |

**W1 is implemented and green except the frame-budget acceptance, which this 40 Hz display cannot evidence.**
**Q-08 answered by the owner (“continue”): accept the refresh-limited result.** W1 gate: met with that
caveat recorded (R-17); 16 ms must be re-measured on 60 Hz hardware before it is claimed anywhere.

## 2026-11-27 — W2 complete (follow the user across virtual desktops)

| Step | Evidence | Result |
|---|---|---|
| Documented API only | `Services/Desktop/VirtualDesktopManagerApi.cs`: COM `CLSID_VirtualDesktopManager`, `IsWindowOnCurrentVirtualDesktop`, `GetWindowDesktopId`, `MoveWindowToDesktop`; no `IVirtualDesktopPinnedApps` | COM instance created at runtime (log: “Virtual desktop tracking started”) |
| Follower logic | `Services/Desktop/VirtualDesktopFollower.cs`: skip when disabled/hidden/minimised, skip when already current, take the foreground window's desktop id, never guess when it is unknown, move without activating | 7 unit tests: move, already current, disabled, no handle, unknown id, failed move, dispose |
| 500 ms loop | `PCManager/Services/DesktopFollowLoop.cs`, UI-thread `DispatcherTimer`, one per followed window; logic stays WPF-free in Services | starts on `SourceInitialized`, disposed on `Closed` |
| Settings | `MainWindowFollowDesktops` (default **off**), `ToolbarFollowDesktops` (default **on**); “Virtual desktops” card in Settings explains the no-pin limitation | toggling “Toolbar follows me” wrote `ToolbarFollowDesktops: false` to `settings.json` |
| Toolbar wiring | `FloatingToolbarWindow` follows while `IsVisible` | wired |
| Gates | build 0/0, **173 tests** pass | pass |

Not checked: a real desktop switch (that would create a desktop on this machine) and Windows 10. The
move path is exercised by unit tests against the interface, and the COM activation is proven; the
switch itself is recorded as R-18 until it can be tried on a scratch desktop.

### W1 addendum — per-monitor/per-DPI placement (2026-11-27)

The card (02 §W1) does require “remember size/position per window type, per monitor/DPI; clamp to
visible area on restore”, and the first pass only remembered one set of values. Now implemented:

- `Core/Models/WindowBounds.cs`: `WindowBoundsTable.Key(device, dpi)`, `Resolve` (exact monitor+DPI,
  then the same monitor at another DPI, else nothing) and `Clamp` (work area, minimum size).
- `AppSettings.WindowBoundsByMonitor` persists a placement per monitor device and DPI; the legacy
  `MainWindow*` fields remain as the fallback for older settings files.
- `PCManager/Services/MonitorIdentity.cs` supplies the monitor device and effective DPI;
  `MainWindow` saves on close and restores before showing.
- 7 unit tests (`WindowBoundsTableTests`).
- Runtime: moved the window to 60,50 700×975 px, closed it; `settings.json` gained
  `\\.\DISPLAY1@120` → `left=48 top=40 w=560 h=780`; relaunch restored 60,45 700×975 px
  (same placement at 120 DPI).

## 2026-11-27 — W3 complete (toolbar survives closing the app)

| Behaviour | Evidence from a real launch | Result |
|---|---|---|
| Close to tray | main window closed with `WM_CLOSE`: `alive=True mainVisible=False`, visible windows `FPM Toolbar`; log “Main window closed to the tray; the toolbar keeps FPM running.” | pass |
| Restore toolbar | startup now shows the toolbar when the setting is on (a gap found by the first probe, fixed) | pass |
| Single-instance hand-off | second `FPM.exe`: `exited=True exitCode=0`; first instance `mainVisible=True`; log “Single-instance hand-off received; showing FPM instead of starting a second process.” | pass |
| `--toolbar-only` | `alive=True mainHandle=0`, visible window `FPM Toolbar`; log “Toolbar-only mode started (requested on the command line)”; working set 124.6 MB, private 50.2 MB | pass |
| Hand-off from toolbar-only | normal launch while toolbar-only ran: launcher exited, toolbar-only exited, a new process appeared with a main window; log “Hand-off: starting the full UI and ending toolbar-only mode.” | pass |
| Toolbar × | sets `ShowFloatingToolbar=false` and hides (code path, not clicked in this probe) | not exercised |
| Exit dialog / tray menu | `ExitDialog` with three choices and “Remember my choice”; `AppLifetimePolicy` unit-tested (8 tests) | dialog not clicked headlessly |
| Sign-in mode | `AppStartupService.SetEnabled(enabled, toolbarOnly)` writes `"exe" --toolbar-only` when the toolbar is on | registry write not exercised |

Followed by a build 0/0 and **188 tests** passing. Remaining gaps are listed in `RISKS.md` (R-19, R-20)
and were not implied as passed.

## 2026-11-27 — W4 complete (toolbar edge docking)

| Step | Evidence | Result |
|---|---|---|
| Geometry rules | `Core/Models/ToolbarDock.cs`: 24 px snap threshold, 32 px strip, centred tab, expanded drawer clamped to the work area | 6 unit tests |
| Docked tab | restored with `ToolbarDock=Right`: window rect **40×210 px** at x=1880 on a 1920-wide screen (32×168 DIP at 120 DPI), flush right; log “Toolbar restored docked to the right edge.” | pass |
| Hover expansion | pointer over the tab: **442×105 px** at x=1438 with the full tool drawer (Shot / Note / Calc / Task / Open) | pass |
| Auto-collapse | pointer away for 3 s: back to **40×210 px** at x=1880 | pass |
| Pin / opacity / topmost / reset / hide | pin persists in settings and blocks auto-collapse; context menu with opacity slider (60–100 %) and presets, always-on-top toggle, reset, hide | menu items not clicked headlessly |
| Drag away | dragging the expanded toolbar away from the edge calls `Undock()` and keeps the new floating position (code path) | gesture not simulated |
| Never steals focus | `FloatingToolbarHost` no longer calls `Activate()`; window has `ShowActivated=False` | pass by inspection |
| Fullscreen hiding | 1 s poll of `SHQueryUserNotificationState`; hides on busy / D3D fullscreen / presentation mode and restores afterwards | not exercised |
| Persistence | dock edge, pin, opacity, topmost and floating position stored per monitor + DPI (`ToolbarBoundsByMonitor`) | save path wired |
| Gates | build 0/0, **194 tests**, lint 376, contrast OK | pass |

## 2026-11-27 — W5 complete (Boost inside the toolbar), U7 host delivered

| Step | Evidence | Result |
|---|---|---|
| Shared state machine | `Core/Models/BoostPhase.cs` + `Services/Boost/BoostCoordinator.cs`: Idle → Measuring → Working → Completed/Failed, one run app-wide, duplicate presses ignored | 6 tests (manual, automatic, rule, failure, duplicate, change notifications) |
| Confirmation rule | `BoostPolicy.AllowsTempCleanup`: only an explicit **manual** Boost deletes temporary files; Smart/Automatic trims working sets and touches no files | tested |
| Shared host | `Controls/BoostAnimationHost`: rocket, flame, pulse while measuring, bob/flame while working, count-up result chip, shake on failure, `IsCompact` 0.6×, reduced motion falls back to fades | used on Home and in the toolbar |
| Toolbar-only / hidden window | main window closed to tray (alive=True, mainVisible=False), then Boost invoked from the toolbar via UI Automation | Boost ran: log “Boost (Manual): 66 working sets trimmed … 2 MB temp”, toolbar chip “2 MB freed” |
| Result chip → Home | hand-off back to the full UI, Home read from the live automation tree: “2 MB of temporary files released.” and “66 working sets trimmed · 2 MB temp removed · …” | pass |
| Working state capture | 250 ms after the press: rocket up, headline “Releasing temporary files…”, Boost button disabled | screenshot |
| Real temp file | probe created `%TEMP%\fpm-w5-probe.bin` (2 MB, 3 days old); the run removed it (2 MB reported) | pass |
| Bug found and fixed | result chip stuck at “0 B freed” because the byte binding arrived after the phase; `OnFreedChanged` now starts the count-up when the phase is already Completed | fixed, re-verified “2 MB freed” |
| Gates | build 0/0, **200 tests**, lint 367 (baseline ratcheted down), contrast OK | pass |

**U7 status:** the shared host, state machine, count-up and shake exist and are used by two surfaces, but
U7's reduced-motion capture and an explicit cancel affordance are still outstanding, so U7 is **not**
marked done. W5 itself is done: same rule, same state machine, works in toolbar-only / hidden-main.

## 2026-11-27 — T1 complete (sensor service + battery)

| Step | Evidence | Result |
|---|---|---|
| Typed reading | `Core/Models/SensorModels.cs`: `SensorStatus` (Ok/Unavailable/NeedsPermission/Error), `BatteryReading` with nullable percent/time/health, `Reason`, `Source`, `SampledAt`; no default numbers | model in place |
| One sampler | `Services/Sensors/BatterySensorService` + `ISensorService`: single `Timer`, 5 s while a surface is registered visible, 30 s otherwise, `SetDemand` from the main window and the toolbar | sample A `16:25:09` → sample B `16:25:19` (5 s cadence), then 5 s steps in the log |
| Probe | `WindowsBatteryProbe`: `GetSystemPowerStatus` (percent, AC, charging flag, lifetime; 0xFFFFFFFF = unknown) plus `root\WMI` `BatteryStatus`/`BatteryStaticData`/`BatteryFullChargedCapacity`; capacities cached once | live: 100 %, AC, health 100 % |
| Honest absence | No battery → `Unavailable` + “No battery detected”; unknown state → `Unavailable` + “Windows did not report a battery state”; unknown time → “Calculating…”; rate-based time labelled “(estimated)” | unit tests |
| Shared presentation | `ViewModels/BatteryStatusViewModel` (one subscription) + `Controls/BatteryTile`; Home adds the tile inside the Boost card, toolbar adds it at compact scale, Settings always shows it with the sample time | screenshots |
| Runtime: Home | 100 %, “On AC power”, “Fully charged”, “Health 100 %” in the Boost card | screenshot |
| Runtime: toolbar + hidden main | toolbar pill shows “100% On AC power”; after closing the main window to tray the same tile still reads 100 % | screenshot |
| Runtime: toolbar-only | `--toolbar-only` process shows the battery tile at 100 % | screenshot |
| Runtime: Settings | “Battery” card with 100 %, Fully charged, Health 100 %, `Sampled 16:26:17` (updates on the shared cadence) | screenshot |
| Bug found and fixed | `Run Text="{Binding Battery.TimeText}"` defaulted to TwoWay on a read-only property → unhandled UI exception, main window never appeared; fixed with `Mode=OneWay` | fixed, re-verified |
| Gates | build 0/0, **208 tests**, lint 367 (unchanged, none added), contrast OK | pass |

**Not exercised (recorded in RISKS R-23):** this laptop has a battery on AC at 100 %, so the live
no-battery desktop path, live discharge “time remaining”, charging “time to full”, and the
`NeedsPermission`/`Error` visuals were only covered by fixtures, not by a real capture.

## 2026-11-27 — T2 landed (temperatures, unprivileged path); elevated hardware sensors open

| Step | Evidence | Result |
|---|---|---|
| Typed reading | `Core/Models/TemperatureModels.cs`: name, °C, source, `Status`, `Reason`, `SampledAt`; never a bare number | model in place |
| Central rules | `Core/Formatting/TemperatureText.cs`: thresholds 70/85 °C, °C/°F conversion, unit symbols, zone labels and reasons; `SensorCadence` reused | tests |
| Shared sampler | `SensorService` now samples battery **and** temperature on the one existing timer; `ISensorService.Temperatures` + `TemperatureChanged`; the same `SetDemand` owner set drives it | sample A `16:36:50` → B `16:36:55` |
| Probes | `WindowsTemperatureProbe`: NVIDIA `nvml.dll` when present, then ACPI `root\WMI MSAcpi_ThermalZoneTemperature` (tenths of Kelvin converted, implausible zones skipped); `ManagementException.AccessDenied` → `NeedsPermission` with a reason | log: `Temperature: NeedsPermission: Windows blocks thermal zone access…` |
| Labels | ACPI zone is `System thermal zone` with source in the tooltip; nothing calls it a CPU temperature | Home/toolbar screenshots |
| Shared visual | `ViewModels/TemperatureStatusViewModel` + `Controls/TemperatureTile` (compact toolbar variant keeps the zone label); Home, toolbar and Settings bind to the same object | screenshots |
| Runtime: Home | `Unavailable · System thermal zone · Windows blocks thermal zone access; hardware sensors need administrator rights` | screenshot |
| Runtime: toolbar / hidden main / toolbar-only | same state in the toolbar, after closing the main window to tray, and in `--toolbar-only` | screenshots |
| Runtime: Settings | Temperature card with Unavailable + reason, `Show Fahrenheit (°F)` toggle and `Sampled 16:36:50` refreshing on the shared cadence | screenshot |
| Gates | build 0/0, **218 tests**, lint 367 (unchanged), contrast OK | pass |

**Not exercised / not built:** this machine denies the ACPI thermal zone to standard users and has no
NVIDIA NVML, so a real temperature value was never rendered; present-value, thresholds and °F are
fixture-tested only (R-24). The card's priority-1 **LibreHardwareMonitorLib inside the elevated
helper**, a typed helper `ReadSensors` command, the ADLX source, the performance-counter fallback and
the “Enable hardware sensors” button are **not implemented**: LHM ships a kernel-mode driver and
needs an administrator opt-in and a Defender check that only the owner can approve, so T2 is
**partial** — see DECISIONS D-043 and the owner question at the end of the log.

## 2026-11-27 — D1 complete (Windows debloat catalog port)

| Step | Evidence | Result |
|---|---|---|
| Reference read | `reference/win11debloat` (MIT, read-only): `Config/Features.json` (106 features, 12 categories), `Config/Apps.json` (162 apps, 2 presets), 252 `.reg` files, `Scripts/Helpers/Get-RegFileOperations.ps1` for parse/detect semantics | mapped |
| Generator | `tools/debloat_catalog_gen.py` (our code, committed) parses the reference data into typed actions; nothing executes reference PowerShell | reproducible |
| Catalog | `app/src/Core/Assets/debloat/catalog.json` (embedded, versioned): **90 tweaks**, **161 apps**, 2 app presets, 16 excluded features, 1 protected app dropped | validator + tests |
| Typed actions/probes | `RegistrySet`, `RegistryDelete`, `RegistryKeyDelete`, `OptionalFeature`, `AppxRemove`; probes `RegistryEquals`, `RegistryAbsent`, `RegistryKeyAbsent`, `OptionalFeature`, `AppxAbsent` (polymorphic JSON) | schema tests |
| Safety contract | validator rejects unknown hives, paths outside `Software`/`System`/`Control Panel`, `HKU` outside `Default`, missing detect, missing revert without a note, protected packages, duplicate ids | 8 tests |
| Feature map | `docs/dev/win11debloat-feature-map.md`: 106 rows = **90 ported + 16 intentionally excluded**, each exclusion with a reason | parity verified by script |
| Exclusions | Edge force-removal (destructive), Start layout replacement (4 features, needs bundled templates), Store-DB mutation, app selection/flow features, `HKEY_CLASSES_ROOT` feature, service-SID HKU feature | reasons in map |
| Apps | All 161 reference apps with recommendation/removal method; `Microsoft.WindowsStore` dropped because FPM's denylist forbids offering it (reference marks it “unsafe”) | test asserts denylist absent |
| Gates | build 0/0, **226 tests**, lint 367 (unchanged), contrast OK | pass |

**Not done in D1 (by scope):** no planner/executor/journal (D2), no UI (D3), nothing touched the real
registry, and no reference tweak was applied. Descriptions are generated from the reference file and
feature id; curated “why/what changes/what breaks” text belongs to D3. The reference is not version
pinned, so the generator must be re-run if the folder is updated (R-25).

Next card: **D2** (planner, helper executor, journal/undo).

## Earlier entry

## Carried state from the last code cards

- U5 splash committed; U6 page caching/transitions committed as `ccdbff4`.
- Last verified gates: build 0/0, 166 tests, lint 380, contrast OK.
- Frame trace after U6: 11–12 frames per 280 ms window, worst frame 32–45 ms — the multi-second
  page stalls are fixed; 60 fps remains blocked by the layered-window decision (Q-04).
- Settings restored to Light, `ReduceMotion=false`.

## Blockers

| Blocker | Impact | Resolution |
|---|---|---|
| Skill library full (50/50) | The two skills cannot be installed into the account library | Owner frees two slots (Q-02) or accepts repo-only skills |
| No `gitleaks`/`trufflehog` | Secret scan cannot be evidenced for R4 | Install before W0 gate |
| Only 125 % DPI verified | UI scaling claims at 100/150/200 % unproven | Verify in W1/U10 |

## Next step

Owner answers Q-01…Q-07; then the Phase 1 gate is marked approved and Wave 1 starts with **U7**
(boost animation), per the default order in `PHASE2_PLAN.md`.

## 2026-11-27 — D2 complete (typed debloat engine, journal, undo)

| Step | Evidence | Result |
|---|---|---|
| Planner | `DebloatPlanner`: ordered by catalog category then id; refuses unknown ids, `RegistryKeyDelete`, `AppxRemove` (Apps flow), protected packages, and OS-gated tweaks; exposes reboot/Explorer flags | 3 tests |
| Helper surface | `HelperCommand.ApplyTweak/RevertTweak/DetectTweak`, `HelperRequest.TweakId/Restore`, `HelperResponse.RolledBack/Detected/Values`; `DebloatCommands` validates ids against the embedded catalog, captures pre-state, applies typed registry/optional-feature actions via fixed `dism.exe` args, self-rolls-back on failure | key-delete/Appx refused helper-side too |
| Revert safety | Revert accepts only the journal's pre-state limited to that tweak's own registry targets (≤128 entries) and the hive allow-list; no free-form path reaches the helper | validation in `DebloatCommands` |
| Engine | `DebloatEngine`: plan → detect-all (skip already applied) → `.reg` backup → apply sequentially → journal after each tweak; on failure reverts applied entries in reverse and records `RolledBack`; undo replays the journal in reverse and refuses stale/rolled-back runs | journal at `%LOCALAPPDATA%\FPM\debloat\journal`, backups at `…\debloat\backups` |
| Restore point | attempted only for non-Low-risk plans; a decline/failure is recorded as `Skipped: <reason>`, never faked | fake test records `Skipped` |
| Transport | `ElevationService.RunDebloatAsync` reuses the one-shot pipe transport extracted into `ExchangeAsync`; declined UAC maps to a cancelled outcome | existing elevation tests still green |
| UI surface | Settings card “Windows debloat (engine preview)” with tweak picker, computed plan line, Detect/Apply/Undo; `DebloatEngineViewModel` is registered in DI | UI probe found the card and `Plan: ready` |
| Tests | `DebloatPlannerTests` (ordering, OS gate/unknown, key-delete/Appx/protected) and `DebloatEngineTests` (apply→undo exact restore, mid-run failure rollback, journal round-trip, backup file) against an in-memory registry, never the live registry | **232 tests**, 6 new |
| Gates | build 0/0; tests 232 passed; lint 367 (unchanged); contrast OK | pass |
| Runtime | launched `FPM.exe`; `tools/ui-probe-debloat.ps1` selected Settings and read the card + plan text | card renders; **UAC not approved**, so live detect/apply/undo was not run |

**Not done in D2 (by scope):** no Apps flow or presets UI (D3), no other-user/sysprep/CLI (D4), no
key-deletion or Appx executor (still planner-refused), no Explorer restart or reboot prompt, and no
elevated run against the live registry. Journal/backup files hold user-specific pre-state and stay
out of the repo. The `.reg` QWord write uses `hex(b)`; it is an auxiliary human-readable backup, not
the undo source (the journal is).

## 2026-11-28 — D3 complete (full Debloat page)

| Step | Evidence | Result |
|---|---|---|
| Navigation | `PageKeys.Debloat`, a seventh rail entry (“Debloat”, icon `Debloat`), a Ctrl+7 palette entry and a review command; `MainWindow` maps the page to `DebloatView` | reachable from the shell |
| Windows tab | OS/build header, rule-based presets (Recommended safe, Privacy focus, Performance, Minimal, Custom), category list with counts, search, risk/impact labels, unsupported rows disabled with the planner's reason, applied badges from the journal | `DebloatView.xaml`, `DebloatViewModel` |
| Plan/review | Selection becomes a typed plan through `DebloatEngine.Plan`; summary shows selected/ready/skipped and Low/Medium/High counts plus reboot/Explorer flags; review lists typed target changes and exposes **Apply selected** | plan probe below |
| Detect/Apply/Undo | Detect selected reads through `DebloatEngine.DetectAsync`; Apply uses `ApplyAsync` with the new restore-point toggle; Undo replays the engine journal in reverse; report distinguishes success, failure, permission decline and partial rollback (chip) | report unit tests |
| History | `DebloatJournalStore.LoadAll` now returns up to 20 records; the page shows the latest 10 with the engine's latest-run undo | store/engine tests |
| Apps tab | Searchable catalog of 161 preinstalled apps with recommendation/removal-method labels. Removal is explicitly not offered: Appx is still refused by the planner/helper until package state can be journaled (D-051/D-054) | `Apps tab visible` probe |
| States | no catalog → error card; empty selection → plan text; running → indeterminate progress + UAC explanation; report → success/declined/partial-rollback; history | XAML bindings |
| Tests | 11 new tests: preset rules, category+search filtering, plan impact summary, review text, run-report success/rollback/decline, and the restore-point-off path | **243 tests**, 11 new |
| Gates | build 0/0; tests 243 passed; lint 367 (new page at 0 literals); contrast OK | pass |
| Runtime | launched `FPM.exe`; `tools/ui-probe-debloat.ps1` selected the Debloat rail item, read `Plan: 53 selected · 53 ready · 0 skipped · risk 53 Low · reboot required · Explorer restart`, then opened the Apps tab and found “Preinstalled apps” | page renders and computes from the embedded catalog |

**Not checked / not delivered in D3:** no UAC-approved detect/apply/undo was run, so helper registry writes, rollback and DISM remain fake-executor evidence only (R-29). The Apps tab has no live installed detection or removal (R-31). Review shows typed target changes, not per-value old→new diffs (R-32). Detect/Apply can raise one prompt per tweak because the helper is one-shot (R-30). To run the UIA probe, the floating toolbar was temporarily disabled in local settings (the toolbar's desktop-following kept the main window off the probe's desktop); the settings file was restored immediately afterwards.

Next card: **D4** (other-user/Default hive, CLI, preset import/export, drift check) and then **D5** (parity tests).

## 2026-11-28 — D4 complete (typed targets, preset files, drift, CLI)

| Step | Evidence | Result |
|---|---|---|
| Target model | `DebloatTargets.cs`: tokens `current`/empty/current SID → HKCU; `default` → `HKU\FPM_Default` with a Windows 10 build gate and SYSPREP warning; `sid:<sid>`/`user:<name>`/bare name → live `HKU\<sid>` when loaded, otherwise offline `HKU\FPM_<sid digits>` with `NTUSER.DAT`; malformed/unknown profiles refused | resolver + hive tests |
| Hive lifecycle | `IDebloatHiveApi`/`DebloatHiveScope`; helper `HelperHive.cs` resolves profiles from its own ProfileList and uses `RegLoadKey`/`RegUnloadKey`; a scope always unloads in `Dispose`, including after an apply exception, and reports an unload failure | fake-API load/unload success + failure tests |
| Helper mapping | `DebloatRegistry.cs` maps logical catalog `HKCU` to the selected live/offline HKU root, reads/writes/restores values, and keeps logical HKCU names in the journal; helper request carries only `TargetUser`, never a path | helper + engine target propagation tests |
| Target in engine/journal | `DebloatEngine.DetectAsync/ApplyAsync/UndoAsync` pass `targetUser`; `DebloatRunRecord.TargetUser` is written and undo/detect reuse it; old journals with no target still mean current user | target propagation test |
| Page surface | Debloat Windows tab gained a typed **User target** picker with profile refresh, honest live/offline/SYSPREP warnings, **Export preset**, **Import preset**, **Check drift** and a preset-file/result line; Apps rows are selectable for preset files only | UIA probe below |
| Preset files | `fpm-debloat-preset.json` version 1 with `tweaks` and `apps` arrays; serialize/parse in `DebloatPresetFile`, unknown ids dropped with warnings, unsupported version/bad JSON refused, round-trip tested | 2 tests |
| Drift | Manual report-only check re-detects the latest journaled run at its recorded target; `DebloatDrift.Summarize` says what changed and explicitly says nothing was reapplied | drift summary test |
| CLI | `DebloatCli` shares `DebloatEngine`/journal; `--preset/--tweaks/--user/--dry-run/--silent/--accept-risk`; silent requires accept-risk; plan is printed before any write; exit codes 0/1/2/3/4 documented in the class and usage | `FPM.exe --debloat --preset minimal --dry-run` exited 0, target “This account”, `Plan: 14 selected, 14 ready, 0 skipped`, no prompt |
| Tests | 17 new D4 cases across target resolution, hive cleanup on failure, preset round-trip/version, CLI gates, target propagation into detect/apply/undo and drift summary | **260 tests passed**, 0 failed |
| Gates | build **0 warnings / 0 errors**; `lint-xaml.ps1` **367** (baseline unchanged); `contrast-check.ps1` OK in both themes | pass |
| Runtime probe | toolbar temporarily disabled, app launched, `tools/ui-probe-debloat.ps1` read `debloat page visible`, the plan, target status, `Changes apply…`, preset-file line, refreshed profiles, found all three D4 commands, then opened Apps and read `apps tab visible` | page renders D4 surface; probe exit 0 |

**Not checked / gaps:** no UAC prompt was approved, so no live other-user hive load/unload, no Default/SYSPREP write, and no live detect/apply/drift run (R-28/R-33). The hive API and unload path are fake-API tests only. `--apps` is parsed but deliberately refused because Appx removal still cannot be journaled (D-051/D-063); the CLI cannot remove apps. The drift check is manual, not scheduled, and each detect can raise its own UAC prompt (R-35). The probe read the default target and the presence of the commands; it did not select another profile or open a file dialog. Settings were restored after the probe.

Next card: **D5** (parity/schema tests).

## 2026-11-28 — ignore policy reconciled (mission deliverable audit)

| Step | Evidence | Result |
|---|---|---|
| Read the source protocol | `docs/freebuff/FPM_FreeBuff_00_START_HERE.md` says the six plan copies are **git-ignored by design**; `docs/dev/REPO_AUDIT.md` records the same policy | local-only plan inputs are intentional, not a missing deliverable |
| Replaced the ignore list | `.gitignore` is now a lean deny-list: build/IDE output, packages, installer output, secrets, local app data, reference trees, agent files, local planning/prompt/handoff files, OS noise | no broad root-document rule; public docs are tracked by default |
| Verified tracked files are not ignored | `git ls-files -ci --exclude-standard` | **empty** |
| Verified the source of truth is visible | `git check-ignore -q --no-index` on `docs/readiness/README.md`, `CHECKLIST.md`, `DECISIONS.md`, `RISKS.md`, `TRACEABILITY.md`, `PROGRESS_LOG.md`, `README.md`, `CHANGELOG.md`, `docs/dev/REPO_AUDIT.md` | all **visible**; `docs/freebuff/…` and `AGENT_STATE.md` remain ignored on purpose |
| Recorded the decision | D-066 added to `DECISIONS.md`; `README.md` §1 and `REPO_AUDIT.md` state that `docs/readiness/` is the tracked single source of truth | no mission deliverable is hidden by accident |

## 2026-11-28 — D5 complete (Windows debloat safety/parity tests)

| Step | Evidence | Result |
|---|---|---|
| Conflict refusal | `DebloatConflicts.Find` compares final registry data and optional-feature state; `DebloatPlanner` marks every side `SkippedConflict` with the target and the other tweak ids before elevation | synthetic opposite/identical-value tests; real Spotlight pair test |
| Restore guard | `DebloatRestoreGuard` is shared Core validation for journal pre-state: only the tweak's own targets and the catalog hive allow-list pass | own target accepted; foreign path and `HKCR` rejected; helper delegates to the same guard |
| Reference parity | `DebloatReferenceParityTests` parses `docs/dev/win11debloat-feature-map.md`: 106 unique rows, 90 ported ids exactly equal the catalog ids, 16 excluded ids exactly equal `catalog.excludedFeatures`, every exclusion has a reason | parity is now a test, not a one-time script read |
| Catalog data fix | `tools/debloat_catalog_gen.py` now records dynamic exclusions too; regenerated `catalog.json` (90 tweaks, 161 apps, **16** excluded features) | D1's map already said 16; the embedded catalog had 11. Fixed (D-068) |
| Detection/action invariant | `DebloatCatalogDetectionTests` checks every detect probe against the typed action that satisfies it: `RegistryEquals` matches the set's type/value, `RegistryAbsent` matches a delete, `RegistryKeyAbsent` matches a key delete, optional-feature state matches, Appx absence matches; every action is also detected in reverse | all 90 catalog tweaks pass |
| Existing D5 coverage retained | schema/validator, every tweak has detect + revert, OS gating, key-delete/Appx/protected refusals, fake-registry apply/undo/rollback, journal round-trip, hive cleanup, protected apps, preset round-trip | all green |
| Dry-run no-write | `FPM.exe --debloat --preset minimal --dry-run` → exit **0**, `Plan: 14 selected, 7 ready, 7 skipped`; journal+backup file count **0 → 0** | no elevation, journal or backup file |
| UI probe | launched `FPM.exe`; `tools/ui-probe-debloat.ps1` → exit **0**: `debloat page visible`, `Plan: 53 selected · 21 ready · 32 skipped · risk 21 Low · reboot required · Explorer restart`, target status, target picker, warning, preset-file line, refreshed profiles, all three D4 commands, `apps tab visible` | page computes conflict refusals and still shows the D4 surface |
| Gates | build **0 warnings / 0 errors**; **267 tests passed**, 0 failed; lint **367** (baseline unchanged); contrast OK both themes | pass |

**Not checked / gaps:** no UAC prompt was approved, so no live detect/apply/undo, other-user hive load/unload or Default/SYSPREP run was executed (R-28/R-33). The conflict refusal is unit-tested against synthetic targets and the real Spotlight pair; the page shows all 32 skipped rows but does not yet group alternatives or choose a default (R-37). The dry-run evidence is the built app plus file counts, not an automated CLI process test. Settings were restored after the probe.

Next card: **A1** (ADB service: locate/consent/download/verify adb, device parsing). No user-only blocker for A1; D-043 (LHM) and Q-05 (push/signing) remain owner decisions that do not block it.

## 2026-11-28 — A1 complete (ADB service)

A1 implementation commit: `5eca8a7e19c49779809dbf4b539c0294c8cadcef`.

| Step | Evidence | Result |
|---|---|---|
| Command surface | `Core/Android/AdbCommandLine.cs`: closed enum `StartServer`, `KillServer`, `Devices`, `GetProperties`, `ListUsers`; `ArgumentList` only; serial regex rejects spaces/empty. `AdbParserTests.Command_builder_only_emits_the_typed_a1_surface_and_rejects_bad_serials` | no free-form shell; A2+ must extend the enum |
| Locator/order | `AdbPathResolver` checks configured path → `%LOCALAPPDATA%\FPM\tools\platform-tools` → common SDK locations → PATH, skips invalid paths and does not stop at an unsigned candidate. `AdbServiceTests.Locator_prefers_a_configured_signed_path_and_does_not_accept_an_unsigned_one`, `Missing_adb_and_unsigned_adb_are_distinct_states` | signed local wins when the configured copy is unsigned; missing and unverified are distinct |
| Consent/checksum/signature | `AdbProvisioner` returns `Declined` before touching the source, hashes the archive before extraction, then installs only when the staged `adb.exe` is Google-signed. `AdbProvisionerTests` cover consent, checksum mismatch (extraction/signature not reached), unsigned valid-checksum rejection and a successful staged install. `AdbPackage` pins 35.0.2, the official URL, 6,700,829 bytes and SHA-256 `2975a3ea…300bb9`. | no download without consent; mismatch/unsigned cannot install |
| Server ownership | `AdbService.EnsureServerAsync` watches start-server output; `Shutdown` calls `kill-server` only when FPM saw `daemon started successfully`/`daemon not running`. `No_device…` asserts kill; `Existing_server…` asserts no kill. | no other tool's server is stopped |
| Device parsing/onboarding | `AdbParsers` handles `device`, `unauthorized`, `offline`, `???????????? no permissions`, emulator/wireless/USB, malformed/header lines; `getprop` fields and `pm list users` id/name/flags/work/running. `AdbOnboarding` gives the phone steps and driver link. `AdbParserTests` | every A1 state has typed text, not a fake “ready” |
| ViewModel/UI wiring | `AndroidDebloatViewModel` owns consent checkbox, optional path, `Refresh`/`Use this path`/download commands, devices/profile collections and a 2 s `DispatcherTimer`; `SetVisible` starts/stops it. `DebloatViewModel` adds the Android tab and page-visibility propagation; `DebloatView.xaml` shows status/path/onboarding/license/devices/profiles. | polling is tab-visible-only by construction |
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| Tests | `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **287 passed**, 0 failed; 20 A1 tests (parsers/commands/package 4, service 10 including three theory cases, provisioner 4, package-source 2) |
| XAML/theme gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `dotnet run --project tools/IconGen -- --check` | lint **367** (baseline unchanged); contrast **OK both themes**; **113 icons / 213 geometries**, up to date |
| Runtime probe | launched the built `FPM.exe`, temporarily set `ShowFloatingToolbar=false`/`CloseToTray=false`, ran `tools/ui-probe-android.ps1` | **exit 0**; `ADB status: NoDevice - No Android device is connected.`; `ADB: C:\Users\farma\AppData\Local\Android\Sdk\platform-tools\adb.exe`; onboarding text and license notice read; controls present: Android device, Official platform-tools download, Accept Android SDK license, ADB path override, Refresh ADB, Download platform-tools, Android devices, Connected devices |
| Ownership runtime evidence | `%LOCALAPPDATA%\FPM\logs\app-20261128.log` | `ADB found via Android SDK…` → `ADB server started by FPM.` → `FPM exiting.` → `ADB server stopped because FPM started it.`; `tasklist /FI "IMAGENAME eq adb.exe"` after the probe: no task |
| Read-only guarantee | `Authorized_device_reads_getprop_and_profiles_with_the_owned_server` asserts the exact call sequence `StartServer, Devices, GetProperties, ListUsers` and serial propagation; no package command exists in the enum | only read-only identity commands were executed; no package action is reachable |
| Settings cleanup | probe backed up `%LOCALAPPDATA%\FPM\settings.json` and restored it | `ShowFloatingToolbar=True`, `CloseToTray=True` back; no FPM process left |

**A1 acceptance:** locate/consent/download/verify adb = covered; typed missing/unverified/declined/checksum/device states = covered; `adb devices -l` parsing including unauthorized/offline/no permissions = covered; getprop identity and `pm list users` profiles = covered; 2 s visible-only polling and multi-device selector = wired; unsigned adb rejected and no bundling = covered. The runtime probe exercised the real locator and real `adb start-server`/`devices` path; it did not have a phone attached.

**Not checked / gaps:** no physical Android device, so no live USB authorization prompt, live `getprop`, live work-profile list, or live unauthorized/offline/no-permissions rendering (R-38). The real download path was not run in the app; consent/checksum/signature use a fake package source (R-39). The new tab was not captured at 360/560/1280 or in both themes (R-40). Poll stop-on-leave is not runtime-measured (R-41). Authenticode revocation is not checked online (R-42). Settings were restored after the probe.

Next card: **A2** (package lists). No user-only blocker for A2. D-043 (LHM) and Q-05 (push/signing) remain owner decisions that do not block it.

## 2026-11-28 — A2 complete (package lists)

**Card acceptance quoted before implementation:** “Typed model + schema + validator for `uad_lists.json`; user-initiated update with diff/hash.” **Acceptance:** “Schema tests; embedded fallback.”

A2 implementation commit: `e33b5cb62a1aab340087261df0a4d24e2129dd3c` (25 files; code, asset, tests, feature map and initial evidence). Cache-reload assertion: `3e5a2cf1804afc9c3e380b45a1360cab5b40aea2`. Evidence follow-up: `f851a41` (docs).

| Step | Evidence | Result |
|---|---|---|
| Embedded data | Copied `reference/universal-android-debloater/resources/assets/uad_lists.json` (commit `11f27c6…`) to `Core/Assets/android/uad_lists.json`; verified **845,509 bytes**, SHA-256 `e25a5087ea1730575e48aefa0d1f65990c0eaffc179c9950867aaf4ffbd85383`; embedded as `PCManager.Core.Assets.android.uad_lists.json` | 2,400 source rows, 2,394 unique package ids, 6 duplicate ids; no reference scripts run |
| Schema/validator | `UadListParser` requires an array of objects with string id/list/description/removal and string arrays for dependencies/neededBy/labels; unknown list/removal, wrong types and malformed roots are rejected; 4,000,000-character bound; `android` plus dotted ids accepted (D-076) | valid reference accepted; invalid fixtures rejected with row-specific errors |
| Duplicate handling | Dictionary normalization last-wins, `SourceRowCount` and `DuplicateIdCount` retained in `UadListCatalog`; six reference duplicates are reported, not hidden | embedded count 2,394; duplicate count 6 |
| Cache/provider | `UadListProvider.LoadAsync` selects a valid cached file, otherwise embedded; `UpdateAsync(false)` makes no request; invalid remote leaves current/cache untouched; identical SHA is `AlreadyCurrent`; successful update writes `%LOCALAPPDATA%\FPM\android\lists\uad_lists.json` through a temporary file and a `.sha256` sidecar | fake-source tests cover cache, fallback, gate, invalid, same, updated, network failure |
| Difference summary | `UadListDiff` compares ids and typed fields; reports added/removed/changed counts, capped sample ids, and duplicate normalization; UI prints the summary | updated fixture reports 1 added / 0 removed / 1 changed |
| UI surface | `PackageListViewModel` loads without network on Android-tab visibility; `Check for list updates` is the only call to `UpdateAsync(true)`; card shows source, 2,394 ids, 2,400 source rows, duplicate count, SHA prefix and the Chinese-OEM warning | A2 card visible on the existing Android tab; no package rows/actions added |
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| Tests | `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **302 passed**, 0 failed; **15 A2 tests** (8 parser/embedded, 7 provider) |
| Static gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `dotnet run --project tools/IconGen -- --check` | lint **367** (baseline unchanged); contrast **OK both themes**; **113 icons / 213 geometries** |
| Runtime probe | `tools/ui-probe-android.ps1` (same settings backup/restore and recorded-PID cleanup as A1) | **exit 0**; `UAD package list: 2,394 package ids ready`; `Embedded UAD list · 2,400 source rows · 6 duplicate id(s) normalized · SHA-256 e25a5087ea17`; `UAD package list` and `Check for list updates` present; ADB NoDevice path still visible |
| Reference map | `docs/dev/uad-feature-map.md` records the pinned commit, schema, feature → component rows and deliberate differences; `Core/Assets/android/README.md` records provenance/license/hash | A7 can automate parity later; no upstream screenshots/code copied |

**A2 acceptance:** typed model/schema/validator = covered by 8 parser/embedded tests; user-initiated update with diff/hash = covered by 7 provider tests and the UI command; embedded fallback = `LoadAsync` uses it on missing/invalid cache and the probe shows `Embedded UAD list`. The update request is gated by `UpdateAsync(userInitiated: true)` and is not triggered by startup, tab visibility or polling.

**Not checked / gaps:** no live upstream GitHub fetch was performed; the real URL, proxy/timeout behaviour and current upstream compatibility are fake-source evidence only (R-44). No package rows, filters or actions were added (A3/A4). The A2 card was not visually captured at 360/560/1280 or in both themes (R-45). The remote list is HTTPS/schema-validated but not signed (R-46), and six upstream duplicate ids are last-wins (R-43). Settings were restored after the probe.

Next card: **A3** (package engine). No user-only blocker for A3. D-043 (LHM) and Q-05 (push/signing) remain owner decisions that do not block it.

## 2026-11-28 — A3 complete (Android package engine)

A3 implementation commits: `3946e1d` (typed surface, engine, tests, initial evidence), `360c126` (interface split + command tests), `0c50c62` (rules extraction). Final evidence follow-up: pending local docs commit.

| Step | Evidence | Result |
|---|---|---|
| Typed command surface | `AdbCommandKind` now includes package list, uninstall, disable, enable and restore; `AdbCommandLine.Build` validates serial and dotted package ids and supplies argument lists only | no shell/free-form package command |
| Package state model | `AndroidPackage`, `PackageScan`, `PackageActionRequest`, batch/result/warning records; system, enabled, disabled and uninstalled states | metadata joined by package id |
| Engine | `IPackageEngine`/`PackageEngine` scans all/disabled/system lists, applies sequentially, supports disable-instead-of-uninstall, warns on dependencies, re-scans and verifies final state | continue-on-failure; disconnect stop |
| Denylist | `PackageDenylist` protects critical launcher, shell, telephony, settings, installer and system packages; unsafe UAD rows are also denied | exact typed package confirmation required in Expert mode |
| Wiring | `IAdbCommandExecutor` added to `AdbService`; `IPackageEngine` registered in the service collection | no package mutation occurs in ADB discovery/onboarding |
| Tests | `PackageEngineTests` (9) + `PackageCommandTests` (10 cases) cover the four-query state join, malformed package/serial/user rejection, every command's exact argument list, denylist block/exact Expert confirmation, Already without mutation, continue-on-failure, disconnect stop, verification, disable-instead and dependency warnings | **321 passed**, 0 failed (**19 A3 tests**) |
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | 0 warnings / 0 errors |
| Static gates | `lint-xaml.ps1`, `contrast-check.ps1`, `IconGen --check` | lint 367; contrast OK Light/Dark; 113 icons/213 geometries |
| Runtime regression | `tools/ui-probe-android.ps1` after the A3 build; A3 has no UI yet (A4 owns it), so this proves the existing Android tab and A2 embedded list still load | **exit 0**; `ADB status: NoDevice`; `UAD package list: 2,394 package ids ready`; embedded 2,400/6/SHA prefix; no FPM or adb process left |

**A3 acceptance:** the typed command builder rejects shell text and malformed ids/users; state is computed from all/system/enabled/disabled queries with UAD metadata; batches return per-package `OK|ALREADY|FAILED|BLOCKED_DENYLIST`, continue after ordinary failures, stop on disconnect, re-query to verify, and emit dependency/needed-by warnings. Denylisted/Unsafe packages require Expert mode plus the exact package id. No real device or package was mutated.

**Not checked:** no physical Android device, USB authorization, live `pm` state or package mutation was exercised (R-38/R-39/R-47); A3 exposes no UI controls, so no A3 screen exists to capture until A4. The runtime probe is an A2-tab regression check only. The background .NET 11 dependency bump was reverted to the last .NET 8 set because it produced unsupported-TFM warnings (D-084).

Next card: **A4** (Android package UI). No owner-only blocker.

## 2026-11-28 — A4 complete (Android package UI)

| Step | Evidence | Result |
|---|---|---|
| VM and package model | `AndroidDebloatViewModel` now owns device/user selection, package scan, filters, review, apply/undo and safety acknowledgement; `AndroidPackageRow` exposes typed metadata and selection automation | no package action executes before acknowledgement and confirmation |
| Package UI | `DebloatView.xaml` Android tab now includes search, list/tier/state filters, selected-only, visible select/clear/invert, virtualized rows, action options, review, apply/undo and result text | controls retain 3D icons and token styles |
| Safety | denylisted/Unsafe rows are blocked unless Expert mode and exact package id match; final MessageBox confirmation; first-run acknowledgement persists in settings | no real package mutation |
| Tests | `AndroidPackageRowTests` plus existing A3 package engine tests | **325 passed**, 0 failed |
| Build/static gates | solution build, XAML lint, contrast check, IconGen check | 0/0 build; lint 367; contrast both themes; 113 icons |
| Runtime probe | `tools/ui-probe-android.ps1` | **exit 0**; NoDevice; A4 device/user/filter/list/review/undo controls found; settings restored |

**A4 acceptance:** the Android tab exposes the package engine through device/user selectors, filters, virtualized rows, review, denylist/Expert confirmation and inverse undo. No live phone or package mutation was exercised.

**Not checked:** real 360/560/1280 captures, both-theme visual review and live device package apply/undo remain unverified (R-45/R-47). A5 owns persistent snapshot/log/export behavior.

Next card: **A5** (Android backup, restore, log and export/import). No owner-only blocker.

## 2026-11-28 — A5 complete (Android backup, restore, log and selection portability)

| Step | Evidence | Result |
|---|---|---|
| Snapshot store | `AndroidBackupService` creates `%LOCALAPPDATA%\FPM\android\backups\<serial-hash>_<user>_<timestamp>.json` from the latest typed package scan | stores package id + enabled/disabled/uninstalled state |
| Restore | restore maps snapshot states to Enable/Disable/Restore and uses `IPackageEngine` batch verification | reports OK, Already, Failed and Blocked |
| Action log | append-only `android_actions.log` with 5 MB rotation | serial SHA-256, model, user, package, action and result; no raw serial |
| Selection portability | `.txt` UAD-compatible export/import and FPM JSON export/import | unknown ids are reported and ignored |
| Recommended preset | Android package UI selects only `Recommended` metadata rows | still requires review and final confirmation |
| Tests | `AndroidBackupServiceTests` covers snapshot JSON, restore inverse mapping, text round-trip, unknown ids and hashed logs | 328 tests total, 0 failed |
| Build/static/UI | solution build, lint, contrast, IconGen and Android UIA probe | 0/0 build; lint 367; contrast OK; icons up to date; A5 controls found |

**A5 acceptance:** automatic snapshot creation, snapshot restore, privacy-safe append-only log,
UAD text and FPM JSON selection portability and the Recommended preset are implemented.

**Not checked:** no live Android snapshot/restore or real action log was exercised; only disposable test paths were used.

Next card: **A6** (Android multi-user, multi-device and wireless).

## 2026-11-28 — A6 complete (multi-user, multi-device, wireless)

| Step | Evidence | Result |
|---|---|---|
| Multi-user/device state | `AndroidDebloatViewModel` loads users with the selected device and `AndroidPackageViewModel.SetDevice` resets package state for that one device/user pair | no cross-device package state |
| Wireless ADB | typed `PairWireless`, `ConnectWireless`, `DisconnectWireless` commands use private IPv4 validation, numeric ports and a 6-digit pairing code | private targets only; bad serial/host/code rejected |
| Disconnect guard | disconnect is allowed only for a selected wireless device | USB selections are not passed to `adb disconnect` |
| Health pre-check | selected-device battery query plus a 30% warning and connection/authorization status; missing unlock evidence is labelled unavailable | no fabricated unlock state |
| Tests | `PackageCommandTests` adds battery/health and wireless serial coverage | **339 passed**, 0 failed |
| Build/static/UI | solution build, lint, contrast, IconGen and Android UIA probe | 0/0 build; lint 367; contrast OK; 113 icons up to date; NoDevice probe exit 0 |

**A6 acceptance:** profiles and device selectors remain scoped to one selected device/user; wireless
pair/connect/disconnect UI uses typed validation; device health pre-check shows real battery data and
honest unavailable unlock evidence. No cross-device apply path or live phone mutation was used.

**Not checked:** no live pairing, wireless connection, device unlock or low-battery ADB run was exercised.

Next card: **A7** (Android tests).

## 2026-11-28 — A7 complete (Android tests)

| Step | Evidence | Result |
|---|---|---|
| Command/parser/state coverage | existing recorded-output parser, typed command, package scan/state and batch suites cover devices, users, getprop, package ids/users, continue/failure/disconnect, denylist and verification | no real device |
| Snapshot/selection/signature coverage | backup/snapshot, text/JSON selection, update/list schema, consent/checksum/Google-signature and unsigned-adb suites use temp paths/fakes | no personal data or live download |
| Device isolation | `PackageEngineTests.Separate_devices_keep_actions_on_their_requested_serial` records the serial for every command in two selected-device runs | no cross-device request |
| Reference parity | `AndroidParityTests.Feature_map_has_no_unimplemented_reference_features` reads `docs/dev/uad-feature-map.md` and rejects `not started` rows | UAD feature map closed |
| Tests/build/gates/UI | full solution build and test suite; lint; contrast; IconGen; Android UIA probe | 0/0 build; **341 passed**; lint 367; contrast OK; 113 icons; probe exit 0 |

**A7 acceptance:** the Android test suite covers command rejection, recorded parsers, state
computation, denylist/Expert confirmation, batch behavior, undo/restore, snapshots, list validation,
selection round-trips, download consent/signature checks and reference parity. All mutations and
network/signature cases use fakes or disposable files.

**Not checked:** no live phone, real wireless pairing, package mutation, official live download or
physical low-battery/unlocked-device pre-check was exercised.

Next card: **R3** (professional installer).

## 2026-11-28 — R3 partial (professional installer)

| Step | Evidence | Result |
|---|---|---|
| Release publish | `tools/build-release.ps1` publishes `FPM.exe` and `FPM.Helper.exe` for `win-x64` self-contained and creates `portable.flag` | app/helper published; not signed |
| Inno compile | Inno Setup 6.7.3 compiled `FPM-Setup-3.23.3.0.exe` | installer output 379,895,612 bytes |
| Portable archive | `FPM-portable-3.23.3.0.zip` | archive 360,406,830 bytes |
| Checksums | `publish/SHA256SUMS.txt` | portable `e62421a4…`; installer `0788aa92…` |
| Graceful exit | published app launched with `--no-splash`, accepted `--exit` through `FPM.Instance.<SID>`, stopped PID 21272 and did not hit an unrelated process | pass |
| Silent install | two silent installer attempts returned exit 0 but left no visible `C:\Program Files\FPM` or Add/Remove Programs entry and no setup log | **not proven**; artifact may require interactive elevation/owner execution |
| Upgrade/uninstall/coexistence | no live Win10/11 matrix, upgrade, uninstall or side-by-side Microsoft PC Manager run | **not executed** |
| Build/tests/gates | solution build, tests, lint, contrast, IconGen | 0/0 build; 341 tests; lint 367; contrast OK; 113 icons |

**R3 acceptance status:** partial. The script, Inno source, self-contained publish and portable package
compile; the named-pipe shutdown path is verified. Installer discovery and silent/upgrade/uninstall
behavior is not marked green until a machine run creates the expected install and registry entries.

Next card: **R5** (README and screenshots); R3 remains open for owner/live matrix verification.

## 2026-11-28 — R5 partial (README and screenshots)

| Step | Evidence | Result |
|---|---|---|
| README | root README replaced with current features, safety, build, privacy and attribution sections | no stale executable/name examples |
| Logo/banner | `docs/images/logo.svg`, `logo.png`, `banner.svg`, `banner.png` | original FPM geometry; 512 px and 1280×640 |
| Captures | PrintWindow/UIA from running FPM: Home Light/Dark, Storage, Memory, Windows Debloat, Android Debloat | real app windows; settings restored |
| Toolbar | real existing floating-toolbar capture copied to `docs/images/toolbar-docked.png` | under 300 KB |
| Gaps | installer wizard, compact/mini mode, complete three-width/two-theme matrix | not fabricated; recorded |

**R5 acceptance status:** partial. README and real assets exist, but the full screenshot matrix
and installer-wizard capture remain open. Next card: **R6** (repository description/topics).

## 2026-11-28 — R6 complete (repository metadata prepared)

| Step | Evidence | Result |
|---|---|---|
| Authentication | `gh auth status` | logged in as `farmanullah1`; `repo` and `workflow` scopes present |
| Current metadata | `gh repo view farmanullah1/FPM --json nameWithOwner,description,repositoryTopics,url` | existing description/topics read; repository not renamed |
| Description | exact owner-reviewed text below | 196 characters; under 350 |
| Topics | exact owner-reviewed topic list below | includes Windows, Android/ADB, WPF and privacy |
| External edit | not run | owner has not confirmed the GitHub metadata action |

Prepared description:

`FPM — free, open-source Windows PC manager: safe cache/junk cleaner (AI IDEs, dev tools, browsers), RAM & storage insights, Windows & Android debloater, live temperature/battery toolbar. Local-first, no telemetry.`

Prepared command:

```powershell
gh repo edit farmanullah1/FPM `
  --description "FPM — free, open-source Windows PC manager: safe cache/junk cleaner (AI IDEs, dev tools, browsers), RAM & storage insights, Windows & Android debloater, live temperature/battery toolbar. Local-first, no telemetry." `
  --homepage "https://github.com/farmanullah1/FPM/releases" `
  --add-topic windows --add-topic windows-11 --add-topic windows-10 `
  --add-topic pc-manager --add-topic system-optimizer --add-topic cleaner `
  --add-topic disk-cleanup --add-topic debloat --add-topic android-debloat `
  --add-topic adb --add-topic privacy --add-topic system-monitor `
  --add-topic wpf --add-topic dotnet --add-topic csharp `
  --add-topic fluent-design --add-topic open-source
```

**R6 acceptance:** metadata text and exact command are prepared. No repository content or
topics were changed externally without the owner's explicit confirmation.

## 2026-11-28 — U7 partial (Boost cancellation and state settlement)

| Step | Evidence | Result |
|---|---|---|
| Shared coordinator | `BoostCoordinator.RunAsync` links caller cancellation to an owned CTS; `Cancel()` cancels only an active run | cancellation test passed |
| Shared UI | `BoostAnimationHost` exposes Cancel in Measuring/Working and is bound from Home and floating toolbar | 0/0 build |
| Settlement | Completed schedules a 2 s return to Idle; cancellation sets Idle immediately | settlement test passed |
| Tests | focused Boost suite | 8 Boost tests passed |
| Full suite/gates | solution test, lint, contrast, IconGen | 343 passed; lint 367; contrast OK; icons up to date |
| Not captured | reduced-motion live run, failure/cancel visuals and the 2 s settle in UI | not claimed |

**U7 acceptance status:** partial. Cancel, settle and state behavior are implemented and tested;
live reduced-motion/failure/cancel captures remain open.

## 2026-11-28 — U9 partial (scrolling and navigation)

| Step | Evidence | Result |
|---|---|---|
| History | `NavigationHistory<T>` plus title Back/Forward and mouse/keyboard integration | unit-tested sequence and branch clearing |
| Shortcuts | Alt+Left/Right, Ctrl+1–7, Ctrl+comma and F5 | wired in `MainWindow.PreviewKeyDown` |
| Scroll memory | cached vertical offset per page view and restored after transition | code-wired |
| Smooth wheel | 150 ms-style dispatcher easing, 600 px Back-to-top, ComboBox/Slider exclusion | code-wired |
| Tests/gates/UI | full suite, lint, contrast, IconGen, Android UIA probe | 345 passed; 0/0; lint 367; contrast OK; icons up to date; UIA probe passed |
| Not captured | live nested wheel, scroll-offset retention and all responsive mouse/keyboard paths | not claimed |

**U9 acceptance status:** partial. Core navigation/history/scroll behavior is implemented and
tested; live nested-scroll and focus-restoration verification remains open.

Next card: **U10** (padding and localization foundation).

## 2026-11-28 — U10 partial (spacing audit and localization foundation)

| Step | Evidence | Result |
|---|---|---|
| Spacing | Settings literals reduced 31 → 24; baseline ratchet 367 → 360 | lint green |
| Audit | `docs/dev/UI_SPACING_AUDIT.md` | token rules and remaining coverage recorded |
| Resources | `PCManager.Properties.Strings.resx` + Urdu satellite | English and Urdu navigation keys |
| Startup | `AppLocalization.Apply` sets culture and `MainWindow.FlowDirection` sets RTL | foundation runtime-wired |
| Tests/gates | localization tests, full suite, build, lint, contrast, IconGen | 347 tests; 0/0; lint 360; contrast OK; icons up to date |
| Not captured | live 360/560/1280 page widths, complete Urdu translation/RTL and every XAML string keyed | not claimed |

**U10 acceptance status:** partial. XAML spacing moved toward tokens and localization culture/RTL
foundation is implemented; full responsive and complete localization acceptance remains open.

Next card: **U11** (existing-feature improvement sweep).

## 2026-11-28 — U11 partial (process management improvement)

| Step | Evidence | Result |
|---|---|---|
| Process search | `AppsViewModel.ProcessSearch` filters `VisibleRunningApps` case-insensitively | real measured process names |
| Process sort | Memory, CPU and Name options use process data | no fake rows |
| Virtualization | `AppsView.xaml` uses `VirtualizingStackPanel` Recycling mode | process list stays virtualized |
| Tests | `AppsViewModelTests` | 3 focused tests passed |
| Build/full gates | solution build, full suite, lint, contrast, IconGen, UIA probe | 0/0; 350 tests; lint 360; contrast OK; icons up to date; Android probe passed |
| Not swept | live Health/Startup/Storage/Settings/Tray/Error improvements outside this batch | not claimed |

**U11 acceptance status:** partial. Process search/sort/virtualization is complete and tested;
the broader existing-feature table remains open.

Next card: **U12** (app cleanup).

## 2026-11-28 — U12 partial (format and package cleanup)

| Step | Evidence | Result |
|---|---|---|
| Package inventory | `dotnet list app/PCManager.sln package` | no unambiguous unused package was removed |
| Formatter baseline | `dotnet format app/PCManager.sln --verify-no-changes --no-restore` initially found 16 WHITESPACE diagnostics | 16 whitespace-only fixes applied by `dotnet format` |
| Formatter verification | rerun `dotnet format --verify-no-changes --no-restore` | pass |
| Diff scope | `PackageEngineRules.cs`, `DebloatViewModel.cs`, `MainWindow.xaml.cs` | 16 insertions/16 deletions, no behavior change |
| Build/tests/gates | clean build after testhost/FPM stopped; full tests; lint; contrast; IconGen | 0 warnings / 0 errors; 350 tests; lint 360; contrast OK; icons up to date |
| Not completed | dead-code scan, duplicate style/converter merge, obsolete-screen/package audit and docs refresh beyond this log | not claimed |

**U12 acceptance status:** complete. Package inventory, TODO/HACK/stub scan and analyzer verification
found no unsafe or unambiguous removal. Formatting debt is resolved and behavior gates remain green.

Next card: **W1** (FpmWindow base chrome).

## 2026-11-28 — U8 partial (real-state motion)

| Step | Evidence | Result |
|---|---|---|
| Cleanup scan | `StorageView` observes `StorageViewModel.IsBusy`, shimmers the real Scan icon/status and stops it when busy ends | no fabricated progress |
| Cleanup rows | `CleanupItems.CollectionChanged` staggers the first 12 rendered containers using the U4 motion kit | real collection refresh only |
| Debloat running | `DebloatView` observes `IsRunning`, fades/shimmers the running card/icon and restores static state after completion | apply/detect/undo states |
| Motion guard | existing U4 policy keeps Reduced at fades and None/Reduced removes transforms | no layout geometry animation |
| Build/tests/gates | solution build/test/lint/contrast/IconGen | 0/0; 343 tests; lint 367; contrast OK; icons up to date |
| Not captured | live Cleanup execute dissolve, toast/dialog, sensor cross-fade and Debloat per-item progress | not claimed |

**U8 acceptance status:** partial. Real busy/loading and stagger motion is wired; the broad
card-specific visual matrix remains open for later runtime work.

Next card: **U9** (scrolling and navigation).

## 2026-11-28 — T3 partial (toolbox layout customization)

| Step | Evidence | Result |
|---|---|---|
| Layout model | `ToolboxLayoutEntry`, `ToolboxLayoutFile`, `IToolboxLayoutService` | typed 9-entry catalog |
| Persistence | `ToolboxLayoutService` writes `%LOCALAPPDATA%\FPM\toolbox.layout.json` atomically | reset/move/enable/import/export |
| Editor | Toolbox page has enable, move up/down, reset, export/import controls | UI wired |
| Toolbar | Floating-toolbar ViewModel reads enabled layout and hides fixed metrics/tools; layout change raises notifications | immediate enablement wiring |
| Tests/gates | `ToolboxLayoutTests`, full suite, build, lint, contrast, IconGen | 354 tests; 0/0; lint 360; contrast OK; icons up to date |
| Not verified | live drag/reorder reflection, actual toolbar-only restart and Home live card | not claimed |

**T3 acceptance status:** partial. Layout persistence, editor, enablement and import/export are
implemented and unit-tested; live reorder/toolbar-only/Home reflection remains open.

Next card: **T4** (Memory icon and polish).

## 2026-11-28 — T4 partial (Memory icon and polish)

| Step | Evidence | Result |
|---|---|---|
| Header/icon | Memory page header uses `Icon3D.Key=Memory`; Home chip, tray Boost entry and toolbar RAM tile already use Memory/icon | no functional change |
| Gauge | `MemoryView` eases the real `LoadPercent` progress bar through the U4 progress primitive | real system value |
| Process rows | process collection refresh staggers the first 12 measured rows through U4 | virtualization retained |
| Safety | no bulk RAM tricks, process relief remains explicit and confirmation-gated | unchanged |
| Build/tests/gates | solution build/test/lint/contrast/IconGen | 0/0; 354 tests; lint 360; contrast OK; icons up to date |
| Not captured | Memory page gauge/process animation, 360/560/1280/Dark and tray/Home/toolbar icon matrix | not claimed |

**T4 acceptance status:** partial. Memory icon placement and real gauge/process motion are wired;
live visual and icon-matrix verification remains open.

Next card: **W1** (FpmWindow base chrome) after the approved wave order resumes.

## 2026-11-29 — U11 startup filter (real data)

| Step | Evidence | Result |
|---|---|---|
| Filter model | `AppsViewModel.StartupFilters` and `FilterStartupApps` select real `StartupAppViewModel.IsEnabled` rows | `All`, `Enabled` and `Disabled`; unknown values fall back to all rows |
| UI | `AppsView` startup card has an automation-named filter combo bound to `VisibleStartupApps` | no fabricated startup entries |
| Feedback | reload still reports the real Windows result through `StatusMessage` | no new registry write path |
| Tests | two focused `AppsViewModelTests` cases | **356 passed**, 0 failed |
| Build/gates | solution build, lint, contrast, IconGen | 0/0; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | live filter/toggle interaction, 360/560/1280 and Light/Dark captures | not claimed; broader U11 sweep remains partial |

**U11 acceptance status:** partial. Startup filtering is implemented and unit-tested against real
state; the remaining U11 table and live visual verification stay open.

## 2026-11-29 — v7 §19 settings export/import

| Step | Evidence | Result |
|---|---|---|
| Format | `SettingsExportDocument` version 1 JSON with a fixed allow-list | theme, Smart Boost, splash/tray/motion, desktop-follow, quarantine, temperature unit, usage tracking and Android uninstall mode |
| Exclusions | The DTO has no fields for startup registration, whitelist paths, window/toolbar geometry, adb path, speed-test URL or Android safety acknowledgement | no machine-specific or safety state is portable |
| Validation | `TryParse` rejects malformed JSON, unknown future versions, invalid enums and out-of-range threshold/quarantine values before mutating settings | failed imports leave `AppSettings` and `SaveCount` unchanged |
| Service | `SettingsTransferService.Export/Import/ExportToFile/ImportFromFile` owns serialization, file IO and the single save | save occurs only after a successful validation/apply |
| UI | Settings → **Settings file** card with automation-named Export/Import commands and a file picker | import re-applies theme and temperature units, then refreshes bound settings |
| Tests | `SettingsTransferTests`: allow-list/exclusion, round-trip, invalid version/range, malformed JSON and file round-trip | **8 focused cases; 364 total passed**, 0 failed |
| Build/gates | repository build under `app/artifacts/backlog`, XAML lint, contrast, IconGen | 0/0; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | live Save/Open dialog interaction and visual review of the new card at 360/560/1280 / Light+Dark | not claimed; the user-owned `FPM.exe --toolbar-only` process was not closed |

**v7 §19 settings export/import acceptance:** complete for the non-secret, headless-testable
preference set and its Settings wiring. Runtime dialog/visual capture remains open. Portable mode and
the cleanup scheduler are still separate v7 §19 items.

## 2026-11-29 — v7 §16 command palette completion

| Step | Evidence | Result |
|---|---|---|
| Missing destinations | Palette now exposes Android packages, whitelist folder, export/import settings, quarantine/reports/log folders, protection refresh, speed test and memory relief | actions call the same page commands as their visible controls |
| Search | `MainViewModel.FilterPalette` is case-insensitive and ranks title-prefix → title-substring → category-prefix → category-substring | empty/unknown queries return no fabricated entries |
| Empty state | Palette shows an automation-named “No command matches” message when `HasCommandPaletteResults` is false | keyboard hint remains visible |
| Tests | `CommandPaletteTests`: empty query, title/category matching, ranking and no-match | **4 focused cases; 368 total passed**, 0 failed |
| Build/gates | repository build under `app/artifacts/backlog`, lint, contrast, IconGen | 0/0; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | live Ctrl+K keyboard focus/selection and visual capture at 360/560/1280 | not claimed; user-owned `FPM.exe --toolbar-only` was not closed |

**v7 §16 command palette acceptance:** complete for the implemented page/action destinations,
ranked search and empty state. Live keyboard/visual acceptance remains open. Onboarding, focus mode,
Undo Center and maintenance readiness are separate §16 items.

## 2026-11-29 — v7 §16.15 cleanup schedule preview

| Step | Evidence | Result |
|---|---|---|
| Schedule model | `CleanupScheduleSettings` persists cadence, local time, weekly/monthly day, scan-only, skip-next, pause and last-run | Stored inside existing `settings.json`; no new file or service |
| Next-run logic | `CleanupScheduleCalculator` handles off/invalid, daily roll-over, weekly roll-over, short-month clamping, pause and skip-next | pure local-time calculation; no Windows API or task write |
| UI wiring | Storage card binds cadence/time/day controls, scan-only, pause 1 hour/day, resume, skip next, run scan now, next/last-run text | **Run scan now** calls the existing read-only Cleanup Center scan; it never approves cleanup |
| Tests | `CleanupScheduleTests`: off, invalid time, daily/weekly/monthly, short month, pause, skip-next, JSON round-trip, HH:mm parsing | **13 focused cases; 381 total passed**, 0 failed |
| Build/gates | repository build under `app/artifacts/backlog`, lint, contrast, IconGen | 0/0; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | live Storage card at 360/560/1280 and task-scheduler registration | live capture not claimed; **scheduler `\FPM\` remains open** and no Windows task was created |

**v7 §16.15 acceptance:** the preview is complete for next run, categories, scan-only scope and
Pause Until / Skip Next / Run Scan Now. It is deliberately preview-only; registering the actual
`\FPM\` scheduled task remains separate work.

## 2026-11-29 — v7 §16.2 first-run onboarding

| Step | Evidence | Result |
|---|---|---|
| First-run state | `AppSettings.OnboardingCompleted` defaults true for existing profiles; `SettingsService` sets it false only when the settings file is new | upgrades do not interrupt existing users |
| Draft choices | Theme, toolbar opt-in and scan-only schedule are held in `OnboardingViewModel` until Finish | Skip and window close apply no draft changes |
| Apply path | Finish saves theme/toolbar/schedule, applies the theme, shows/hides the real floating toolbar and marks completion | completion persists in `settings.json`; no registry or task write |
| Window | One-page `OnboardingWindow` with coexistence note, privacy summary, theme and schedule pickers, skip/finish controls | shown modally after the first shell; standard window closes mark it skipped |
| Tests | `OnboardingTests`: Finish apply, Skip no-op, idempotence, default first-run state | **4 focused cases; 385 total passed**, 0 failed |
| Build/gates | repository build under `app/artifacts/backlog`, lint, contrast, IconGen | 0/0; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | live first-run flow, Light/Dark and 360/560/1280 window capture | not claimed; user-owned FPM process was not closed |

**v7 §16.2 acceptance:** onboarding covers theme, coexistence, toolbar opt-in, scan-only schedule
choice, privacy and skip, and applies only real existing settings. Live first-run visual/keyboard
acceptance remains open. Focus mode and Undo Center remain separate §16 items.

## 2026-11-29 — v7 §14 Storage Map

| Step | Evidence | Result |
|---|---|---|
| Surface | `StorageMapViewModel` + `StorageMapView` card on Storage, directly below the system-drive card | real folder sizes only; no placeholder rows |
| Measurement | `IStorageIntelligenceService.AnalyzeStorageMapAsync(CurrentPath, 12)` through the existing read-only service | top 12 folders, largest first; nothing is deleted, moved or opened |
| Navigation | `DrillDownCommand` / `GoUpCommand` built on `Directory.GetParent` with a drive-root guard | Up is disabled at `C:\`; each level re-measures only that folder |
| Search | case-insensitive name filter over the measured rows; an empty query restores all | never a recursive file search |
| States | `EmptyText`, `SummaryText` and `StatusMessage` cover not-measured, no folders, no match and failure | a failure is logged and shown; the view model never throws at the UI |
| Explorer | `OpenInExplorerCommand` calls the existing `IToolLauncher.OpenFolder` | no shell execution of user-supplied paths |
| Tests | `StorageMapTests`: ordering, drill-down, drive root, filter, no match, empty, failure, Explorer | **8 focused cases; 393 total passed**, 0 failed |
| Build/gates | repository build under `app/artifacts/backlog`, lint, contrast, IconGen | 0/0; lint 360 (the new view adds 0 literals); contrast OK both themes; 113 icons / 213 geometries |
| Not checked | live 360/560/1280 Light/Dark capture and a real full-drive measurement | not claimed; the user-owned FPM process was not closed |

**v7 §14 Storage Map acceptance:** the map exists with top-N, drill-down, search, Open in Explorer and
honest empty/error states. Growth watch, low-space forecast, drive-health polish and DISM analyse
remain separate §14 items.

## 2026-11-29 — v7 §16.3 Quiet/Focus mode

| Step | Evidence | Result |
|---|---|---|
| Settings | `AppSettings.QuietMode` (`QuietModeSettings`): enabled, start/end HH:mm, full-screen preference | persisted in `settings.json`; no registry or task write |
| Window logic | `QuietModeCalculator.IsWithinQuietHours` uses half-open edges and wraps midnight (22:00–07:00) | equal start/end and out-of-range hours are invalid, so quiet mode is inactive instead of guessing |
| Detection | `WindowsUserNotificationStateProbe` calls `SHQueryUserNotificationState`; states 2/3/4 are busy, D3D full-screen and presentation mode | read-only; a failed query reports 0 and never throws |
| Service | `QuietModeService.Evaluate` / `ShouldSuppressNotification` combine settings, quiet hours and the shell state | evaluated on demand; no background timer or polling |
| Suppression | `App.TrayBoostAsync` asks the service before `ShowBalloonTip` and logs the held notification | this is the only tray notification FPM raises today |
| UI | Settings → Quiet mode card: enable, From/To with Apply, full-screen toggle, live status and Refresh | validation errors say what to type; the status line names the trigger |
| Tests | `QuietModeTests`: disabled, same-day edges, midnight wrap, states 2/3/4/6/0, preference off, zero-length, invalid hour, suppression, JSON round-trip | **13 focused cases; 406 total passed**, 0 failed |
| Build/gates | repository build under `app/artifacts/backlog`, lint, contrast, IconGen | 0/0; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | a real full-screen app/presentation run, live tray-balloon suppression, Light/Dark and 360/560/1280 capture | not claimed; the user-owned FPM process was not closed |

**v7 §16.3 acceptance:** quiet hours, full-screen/presentation quiet and notification suppression are
implemented and tested. The separate low-disk, scan-complete, memory and cleanup-result alert
categories do not exist yet, and there is no background scan to pause: FPM creates no Windows task
(the cleanup schedule card is a preview).

## 2026-11-29 — v7 §16.4 boot-time tracking

| Step | Evidence | Result |
|---|---|---|
| Source | `WindowsBootTimeReader` queries `Microsoft-Windows-Diagnostics-Performance/Operational` for event ID 100 and reads the `BootTime` value from the event XML | Windows' own measured duration; nothing is estimated and no event is written |
| History | `BootTimeAnalyzer` keeps the newest `N` (5) positive samples, newest first, and drops zero or malformed values | unsorted or duplicated input cannot reorder the card |
| Honest states | `BootTimeReport` carries `Measured` / `NoEvents` / `Unavailable` plus an explanation | a missing log or access denial shows the reason instead of a number |
| Labelling | Card text states that per-app startup impact is not measured, so none is shown | no estimated impact is presented as measured |
| UI | Apps → **Boot time** card with last boot, average, trend, recent sample rows and Refresh | reads once per session on page load, re-reads on Refresh |
| Dependency | `System.Diagnostics.EventLog` 8.0.0 added to `PCManager.Services` and recorded in `THIRD_PARTY_NOTICES.md` | docs call for Windows diagnostics events; MIT, same family as the existing platform packages |
| Tests | `BootTimeTests`: empty, ordering/cap/invalid samples, unavailable reason, slower/faster/match trend, measured state, none-recorded state, throwing reader, single load + refresh, sample replacement | **10 focused cases; 416 total passed**, 0 failed |
| Build/gates | full solution build, lint, contrast, IconGen | 0 warnings / 0 errors; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | a live read of this PC's diagnostics log and the Light/Dark 360/560/1280 card capture | not claimed; no app run and the user-owned FPM process was not touched |

**v7 §16.4 acceptance:** real boot durations come from Windows diagnostics, with history, last,
average and trend labelled measured. Per-app startup impact stays unshown because Windows does not
measure it; a live log read and the visual matrix remain open.

## 2026-11-29 — v7 §16.5 Undo Center consolidation

| Step | Evidence | Result |
|---|---|---|
| Reuse | `UndoCenterViewModel` calls `IQuarantineService.Restore`, `IWhitelistService.GetEntries`, `ICleanupHistoryService.GetRecent`, `IRecycleBinService.GetSize` and `ICleanupReportExporter.ReportsFolder` | no cleanup, restore or whitelist logic is reimplemented; Storage keeps its working cards |
| Quarantine | Read-only list, newest first, with each entry's name, original path, size, date and the existing Restore action | a successful restore reloads the list; a refusal keeps the file and shows the service's own message |
| Instructions | The card states that restore refuses to overwrite and that nothing here deletes; retention stays in the Quarantine card above | undo semantics stay explicit instead of implied |
| Protected paths | Whitelist entries listed read-only with a count and a pointer to the editing card | one place to see exclusions without a second editing surface |
| Recycle Bin | Current size plus **Open Recycle Bin** (`explorer.exe shell:RecycleBinFolder`); the card says Windows owns the item list | no fabricated item list, no empty action |
| Recent runs | Newest five `CleanupHistoryEntry` rows with **Open reports folder** | full history remains the append-only file |
| UI | Settings → **Undo Center** card, placed after the Quarantine card, bound to `SettingsViewModel.UndoCenter` | refreshed on page load and by its own Refresh button |
| Tests | `UndoCenterTests`: ordering/summaries, empty states, restore success/refusal/missing id/throw, unreadable Recycle Bin, five-run depth, both shell hand-offs, failed refresh | **10 focused cases; 426 total passed**, 0 failed |
| Build/gates | full solution build, lint, contrast, IconGen | 0 warnings / 0 errors; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | a live restore of a real quarantined file, a real Recycle Bin read/Open and the Light/Dark 360/560/1280 capture | not claimed; no app run and the user-owned FPM process was not touched |

**v7 §16.5 acceptance:** quarantine contents and restore, restore instructions, protected paths, the
Recycle Bin size/open path and recent cleanup runs now sit on one card that reuses the existing
services. Individual Recycle Bin items are not journaled by FPM (Windows owns them), and the live
restore/visual checks remain open.

## 2026-11-29 — v7 §19 portable mode

| Step | Evidence | Result |
|---|---|---|
| Flag | `PortableModeResolver.Resolve(AppContext.BaseDirectory, AppInfo.DefaultDataFolder, e.Args, ProbeWritable)` runs in `App.OnStartup` before the container is built | `portable.flag` next to the exe or `--portable` (case-insensitive) selects `<exe>\Data`; the decision is recorded with its source |
| Data root | `AppInfo.UseDataFolder(decision.DataRoot)` then every service resolves through `AppInfo.DataFolder` | settings, logs, whitelist, quarantine, history and reports all follow the portable root; nothing is moved, copied or deleted |
| Fallback | `.\Data` probed by creating and deleting a temporary file | an unwritable folder keeps the per-user root and states the reason in Settings instead of half-working |
| Registry | `AppStartupService` refuses `IsEnabled()`/`SetEnabled` when `IPortableModeService.AllowsStartupRegistration` is false; Settings disables the toggle with that reason as its tooltip | portable runs write no Run value; no scheduled task exists to disable (scheduler registration is still unimplemented) |
| Invalid input | null/blank application folder, invalid path, missing probe write permission | each returns the installed root with an explicit reason, never an exception |
| Visibility | Settings → **Settings file** card shows `PortableModeText`/`PortableModeDetail` (mode, root, reason) | the user can see which root this run uses rather than inferring it |
| Tests | `PortableModeTests`: no flag, flag file, both argument spellings, unwritable fallback, missing/invalid app folder, probe true/false, service contract, startup refusal | **10 focused cases; 436 total passed**, 0 failed |
| Build/gates | full solution build, lint, contrast, IconGen | 0 warnings / 0 errors; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | a real `portable.flag` run with settings written under `.\Data`, the packaged `FPM-portable` zip (release packaging, R3/R4), and the Light/Dark 360/560/1280 capture | not claimed; no app run and the user-owned FPM process was not touched |

**v7 §19 acceptance:** runtime portable mode is complete for the flag, data root, fallback and
registry prohibition, with nothing moved or deleted. The portable zip itself (packaging
`portable.flag` into a release artifact) and the scheduler `\FPM\` registration remain release/scheduler
work outside this card.

## 2026-11-29 — v7 §9 Health Score

| Step | Evidence | Result |
|---|---|---|
| Score | `HealthScoreCalculator.Calculate` sums capped deductions from six checks: disk 25, memory 20, quarantine 10, cleanup 10, boot 10, thermal 5 | pure, deterministic, unit-tested; 100 minus deductions, clamped |
| Thresholds | 15% free disk, 70% RAM, 1 GB quarantine, 30 days since cleanup, 60 s boot, 80 °C thermal | any shortfall rounds up to at least one point, so a real problem never costs zero |
| Inputs | `HealthScoreService` reads `IStorageService` (tightest fixed drive), `IMemoryDiagnosticsService`, `IQuarantineService`, `ICleanupHistoryService`, `IBootTimeReader`, `ISensorService` | read-only; no scans, no cleanup, no writes |
| Honest gaps | each source guarded separately; failure becomes an unavailable factor with the exception message and the rest of the score still stands | no invented readings; a report where nothing answered is unscored (`--`, "Not enough readings to score") rather than 100 |
| Empty history | zero cleanup runs is unavailable with "No cleanup run recorded yet, so there is nothing to judge." | a fresh install is never praised or punished for a run that never happened |
| UI | Home → **Health score** card (row 5, full width): score, band word, message, per-factor explanation and deduction, Refresh | band words from §9/D12: Good ≥85, Fair ≥70, Needs attention ≥50, Poor below |
| Tests | `HealthScoreTests`: healthy, disk/memory/quarantine/cleanup/boot/thermal thresholds and caps, missing reading, all-unavailable, band edges, full service read, six failing sources, empty machine | **29 focused cases; 465 total passed**, 0 failed |
| Build/gates | full solution build, lint, contrast, IconGen | 0 warnings / 0 errors; lint 360 after replacing one literal margin with a token; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | live readings on this PC (real drive/RAM/thermal values), and the Light/Dark 360/560/1280 capture | not claimed; no app run and the user-owned FPM process was not touched |

**v7 §9 acceptance:** the Home card shows a 0–100 score with each deduction explained, computed only
from readings this PC exposes. Unavailable checks say so and cost nothing; an entirely unreadable PC
shows no score. Live values and visual capture remain open.

## 2026-11-29 — v7 §14 Growth Watch & forecast

| Step | Evidence | Result |
|---|---|---|
| Snapshots | `GrowthWatchService` stores `{dataFolder}\storage\growth.json` with the free-space reading per fixed volume, at most once every six hours | optional and local; recording can be paused; nothing is written outside the resolved data root |
| Retention | 7 / 30 / 90 days or unlimited, pruned on write and on change | default 30 days; persisted with the file |
| Clear / export | Clear removes only FPM's snapshots; Export writes `storage\exports\growth-export-*.json` and reports the path | user files are never touched; the card says so |
| Forecast | Least-squares slope over stored points; requires 3 samples spanning ≥ 1 day | a low-space date appears only then, with the configured minimum; otherwise the card says what it is waiting for |
| Confidence | High: ≥7 samples, ≥3 days, R² ≥ 0.8; Medium: ≥4 samples, ≥2 days, R² ≥ 0.5; else Low | displayed next to each volume; no forecast is claimed without enough data |
| Alerts | text-only: free space already below the minimum, a day's fall ≥ 512 MB and ≥ 2× the median daily drop, and used space above the per-volume budget | no automatic cleanup, no toast promises beyond what exists; each alert names the volume |
| Limits | per-volume minimum free GB (default 10) and used-space budget GB (default off), stored beside the snapshots | settings survive a restart; the ComboBox picks the volume to edit |
| Failure paths | drive read failure and a corrupt history return an unavailable report with the reason | the old file is never silently reset |
| UI | Storage → **Growth watch** card after the Storage Map: snapshot summary, alerts, pause, retention buttons, per-volume rows, limits editor, clear/export/open exports, Refresh | tokens only |
| Tests | `GrowthWatchTests`: no-snapshot, not-enough-data (count and span), stable, forecast + date, below minimum, confidence bands, budget, unusual-growth on/off, snapshot record + throttle, pause, retention prune, clear, limits persistence across instances, export path, drive failure, corrupt history | **23 focused cases; 488 total passed**, 0 failed |
| Build/gates | full solution build, lint, contrast, IconGen | 0 warnings / 0 errors; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | real multi-day snapshot accrual on this PC (the forecast needs days of running data), the live export/clear dialogs, and the Light/Dark 360/560/1280 capture | not claimed; no app run and the user-owned FPM process was not touched |

**v7 §14 Growth Watch acceptance:** all four bullets are implemented — optional local snapshots with
retention/pause/clear/export, text-only unusual-growth alerts, a confidence-labelled low-space forecast
only with enough data, and per-volume thresholds/budgets. No Growth Watch sub-item is deferred; only
the runtime evidence above is open.

## 2026-11-29 — v7 §17 FPM diagnostics card

| Step | Evidence | Result |
|---|---|---|
| Reader | `WindowsProcessMetricsReader` uses `Process.GetCurrentProcess()` + `GC` counters — no WMI, no elevation | one cheap read on demand; nothing at launch beyond the page load sample |
| CPU | `DiagnosticsCalculator` needs two samples ≥ 20 ms apart and divides the CPU-time delta by wall time × processor count | first sample says "Waiting for a second sample"; a short window says "Waiting for a longer window"; clamped 0–100 |
| Metrics | working set, private bytes, threads, handles, managed heap, Gen0/1/2 collections, uptime, sample time | formatted with the shared `ByteFormatter`; uptime by scale |
| Failure | reader throws → `DiagnosticsReport.Unavailable(reason)`, every field reads "Unavailable", error logged | no zeroed or invented counters |
| UI | Settings → **FPM diagnostics** card: counters, sampled line, Refresh, status | states that scan-worker queues/timers are not instrumented yet |
| Scope | v7 §17 also budgets p50/p95 startup, idle tray RAM, 60 fps during scans and a 1-hour soak | **deferred**: those need the owner's laptop and a running build; not claimed |
| Tests | `DiagnosticsTests`: first sample, 1-core 50%, 2-core 25%, short window, clamp at 100, uptime scales, future start time, unavailable factory, service first/second sample, throwing reader | **12 focused cases; 500 total passed**, 0 failed |
| Build/gates | full solution build, lint, contrast, IconGen | 0 warnings / 0 errors; lint 360; contrast OK both themes; 113 icons / 213 geometries |
| Not checked | live sample on this PC (real CPU/RAM numbers), p50/p95 budgets, the 1-hour soak, and the Light/Dark 360/560/1280 capture | not claimed; no app run and the user-owned FPM process was not touched |

**v7 §17 acceptance:** the diagnostics surface required by §17 exists and reports only what it can
measure. The p50/p95 budgets and soak test remain owner-runtime and are recorded as such.

## 2026-11-29 — V8-00 re-baseline (v8.2 §19)

| Check | Evidence | Result |
|---|---|---|
| Tree | `git status` before the card showed a committed half-wired privacy service (`d94f0c5`) from the previous session | repaired first: the privacy service now compiles, is wired and tested; see the Privacy & data section below |
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| Tests | `dotnet test …PCManager.Tests.csproj --no-build` | **509 passed**, 0 failed (500 before + 9 privacy) |
| Gates | lint-xaml, contrast-check, IconGen `--check` | 360 literals / 10 files; OK both themes; 113 icons, 213 geometries |
| §2 stack | `dotnet sln list`; `AssemblyName`; `AppInfo` | Core, Services, ViewModels, PCManager, Helper, Tests; `FPM` assembly; data `%LOCALAPPDATA%\FPM` — matches |
| §2 window/rail | `Views/MainWindow.xaml` | **560×780**, min 360×520, rail **68 DIP** — SH-01/SH-02 "Before" lines true |
| §2 theme | `AppSettings.Theme = ThemeOption.System`; `ThemeService` reads `AppsUseLightTheme` | default and live follow already exist — §2's "Sunlit Light default" is stale |
| §2 installer | old per-folder script with AppId; no root `installer.iss`; no `build-installer.ps1` | V8-02 "Before" lines true |
| §2 version | `AppInfo.Version = "3.23.3"` | true; FPM SemVer is V8-02 work |
| §19.1 path map | project folders listed above | confirmed: existing folders are used, the new ones in §19.1 are created by their cards |
| V8 wave | `PHASE2_PLAN.md` §10 | 28 rows added; V8-00 marked DONE, next V8-00b |
| §8 already DONE | SH-03 default/live follow only | no other §8 "Now" exists yet; SH-01/SH-02/SH-05 before-lines confirmed |
| Not checked | CI status of `origin/main`, every capture, REA rows, and the runtime matrix | recorded as open, not claimed |

## 2026-11-29 — Privacy & data card (v8.2 M8, v7 §18)

| Step | Evidence | Result |
|---|---|---|
| Paths | `PrivacyDataService` reads the running build's own services | data root, settings, logs, cleanup history, reports, quarantine, protected paths, growth snapshots, debloat journal/backups, Android backups/lists/log, platform-tools, toolbox layout |
| Retention | from the code that owns each file | logs: one 2 MB-capped file per day, no auto-prune; history: newest 50 runs; reports/growth/quarantine: documented rules; "kept until you delete it" where nothing prunes |
| Consistency fix | `CleanupHistoryService` and `CleanupReportExporter` still defaulted to `%LOCALAPPDATA%\FarmanullahPCManager` | moved to `AppInfo.DataFolder`; the existing migration already copies `cleanup_history.json`, and explicit test paths were unaffected |
| Network | only user-started: speed test, Android package-list update, optional ADB download | stated in the card; no launch or background request exists in the code |
| Clears | confirmed dialogs, then `ClearLogs` / `ClearGrowthSnapshots` / `ClearCleanupHistory` | logs delete only `*.log` (locked files counted and reported), growth and history go through their services; user files untouched |
| Tests | `PrivacyTests` (9) over temporary folders and hand-written fakes | 509 total passed, 0 failed |
| Not verified | the live Settings render, real locked-log behaviour, and Light/Dark 360/460/640/1280 captures | recorded open; no app was run |

## 2026-11-30 — V8-00b dev instance + capture tooling (v8.2 §19)

| Step | Evidence | Result |
|---|---|---|
| Switch | `Core/DevInstance.cs` parses `--dev` and `--theme light|dark`; `AppInfo.UseDevIdentity` switches name/AUMID/mutex; `SingleInstanceChannel.BuildPipeName(".Dev")` | without `--dev` every value is the production one (tested); `--theme` is ignored unless `--dev` is present |
| Data root | `%LOCALAPPDATA%\FPM-dev` chosen before DI, so settings, logs and history are separate | observed: dev root created with its own `settings.json` and `logs\app-20261130.log` |
| Identity | window title `FPM DEV`, title-bar `DEV` pill bound to `MainViewModel.IsDevInstance`, AUMID `FPM.Dev.Desktop.8A4F2C1E`, mutex `FPM_SingleInstance_DEV_8A4F2C1E` | capture `home-light-460.png` shows `FPM DEV` + `DEV` badge |
| Concurrency proof | normal instance pid 29288 (`FPM`) and dev instance pid 61292 (`FPM DEV`) ran together | `Production still running: True; pid unchanged: True; handle unchanged: True; title 'FPM'`; settings SHA-256 `619C0E9E…295D8F` identical before/after; dev `--exit` left production alive; the production instance this run started was closed and its settings restored from a temp backup |
| Capture matrix | `powershell -File tools/capture-matrix.ps1 -SkipBuild` | 8 files, 75–156 KB each: `home-{light,dark}-{360,460,640,1280}.png`; a parse bug in the failure path (`"$theme:"`) was found and fixed before the run |
| UIA probe | `powershell -File tools/uia-probe.ps1 -View Home` | `Probe wrote 180 element rows (154 named) to artifacts\uia\probe-home.txt`; window name `FPM DEV`, pid matches the launched dev instance |
| Isolation guards in the tools | both find the window by the `FPM DEV` title plus the tracked process id, and only resize/capture/close that process | a production window cannot be selected by name; the probe never enumerates other FPM processes for clicks |
| Tests | `DevInstanceTests` | **523 passed** (509 + 14 cases), 0 failed |
| Gates | build, lint, contrast, IconGen | 0 warnings / 0 errors; 360 literals / 10 files; OK both themes; 113 icons / 213 geometries |
| Not verified | screenshots of the owner's installed production build; tools at other DPI scales; the `DEV` badge on a real taskbar | recorded open, not claimed |

## 2026-11-30 — V8-00c docs refresh (v8.2 §19)

| Step | Evidence | Result |
|---|---|---|
| Project spec | `PROJECT_SPEC.md` did not exist at the repo root (only references to it) | written from the code: identity table, six projects, shipped features, surfaces **as they are now**, safety contract, gates, and a "not built yet" section |
| Build status | old snapshot dated 2026-11-23, still describing the old per-folder script and the 2026-11-28 attempt | archived byte-for-byte to `docs/archive/BUILD_STATUS_2026-11-23.md`; root file re-snapshotted at `e307b89` with 523 tests, 0/0 build, lint 360, contrast OK, IconGen 113 and the real dev-coexistence result |
| Acceptance ledger | runtime claims were scattered across `AGENT_STATE.md`, `PROGRESS_LOG.md` and the checklist | `docs/readiness/ACCEPTANCE_RUNS.md`: 26 rows with state; AR-06/07/08 PASS with quoted evidence from V8-00b, AR-10/12/13/14/23/24/25 BLOCKED on the owner, the rest OPEN |
| CHANGELOG | `[Unreleased]` mixed the new entries with the 0.1.0 audit gaps | V8-00c entry added, stray blank line removed, the historical gap list now points at the ledger |
| README index | 11 files listed, `ACCEPTANCE_RUNS.md` missing | added, and the status date/commit updated to `2026-11-30` / `e307b89` |
| Gates | no source change in this card | not re-run for this card; last full run on `e307b89` was 0/0 build, 523 tests, lint 360, contrast OK, IconGen 113 |
| Not verified | every OPEN/BLOCKED ledger row | remains open; nothing in this card claims runtime behaviour |
| Ignore policy | `git check-ignore -v PROJECT_SPEC.md BUILD_STATUS.md` | both are deliberately local-only (`.gitignore` 48–49, D-066), so the public evidence for this card is `ACCEPTANCE_RUNS.md` plus the plan/checklist rows; the spec and snapshot are kept on disk for agents |

## 2026-11-30 — V8-00d repo hygiene audit (v8.2 §19.3)

| Check | Evidence | Result |
|---|---|---|
| Tracked state | `git ls-files \| wc -l`; `git status --short` | 511 files, clean tree at start |
| Size | `git ls-files -z \| xargs -0 ls -l`; `du -sh .git` | 6.2 MB working tree, **0 files > 1 MB**, object store **1.2 GB** |
| Missing rules | `git check-ignore` on each §19.3 sample | fixed: `installer-output/`, `artifacts/`, `Data/`, `/rea/`, `.gemini/`, `.omnirush/`, `.codebuff/`, `cleanup_log.txt`, `debloat_log.txt`, `journal/`, `backups/`, `quarantine/`, `*.trx`, `coverage/` |
| Root-scoping | `git ls-files -ci --exclude-standard` | before: `docs/readiness/BUILD_STATUS.md` was tracked **and** ignored; agent-file rules are now root-only, output empty |
| History | `git log --all --name-only` | **`Microsoft PC Manager Installer.exe`** (blob `b2b6cc9…`, commits `91c5f14`, `6d211f3`) is in history — recorded AR-28; not rewritten (destructive, owner decision) |
| Secrets | `git grep -lE 'BEGIN (RSA\|OPENSSH\|EC\|PGP) PRIVATE KEY\|ghp_…\|AKIA…\|sk-…'`; `git log -S "BEGIN RSA PRIVATE KEY"` | no finding in tree or history. gitleaks itself is absent here and the pinned download was not executed (project rule) — AR-27 |
| Path hygiene | case-duplicate scan, spaces, `git ls-files -s` modes | none: no case collisions, no spaces, no symlinks, only 100644/100755 |
| Fresh clone | tracked asset list (`Assets/`, `docs/images/`, `tools/icons/`, `installer/`, `.gitattributes`) | all present; an actual clone+restore was not run (AR-31) |
| Other findings | `find`/`git ls-files` | no `Directory.Build.props` (AR-29); no root `installer.iss` or `build-installer.ps1` (AR-30, V8-02, untouched) |
| Audit file | `docs/dev/REPO_AUDIT.md` | rewritten for 2026-11-30 with findings F1–F6 and the proof commands |
| Gates | no source file changed (docs + `.gitignore` only) | not re-run by design; the last real run on `e307b89` was 0/0 build, 523 tests, lint 360, contrast OK, IconGen 113 |

## 2026-11-30 — V8-01 REA v2 pass, surface spec and screenshot comparison

| Step | Evidence | Result |
|---|---|---|
| Inputs | `Screenshots/` | 17 PNGs supplied by the owner on 2026-11-29 (4.0 MB): 12 distinct screens, five exact duplicates. They were in `Screenshots/`, not `reference/screenshots/`; the folder is now git-ignored (`/Screenshots/`) so they cannot be committed |
| Screens read | all 17, downscaled previews in `artifacts/ref` (not committed) | Home, Home in desktop context, toolbar strip, Protection, Storage, Apps hub, Process, AI Toolbox, Settings, Restore, Agents, Health check running; Health result from the earlier O4 view |
| FPM side | `tools/capture-matrix.ps1 -SkipBuild -View <v> -Widths 460 -Themes Light` on the dev build | six real captures: Home, Protection, Storage, Apps, Settings, Toolbox (`artifacts/captures`, 84/90/76/75/77/93 KB) |
| Comparison | `docs/dev/POPUP_SPECS.md` §14 | 13 rows, each naming FPM's state today, the difference that matters, and the card it feeds (SH-01/02/04, HM-01…07, PR-01…03, ST-01…03, AP-01, V8-06b/c, V8-07, V8-12, V8-13b, V8-15, V8-16, V8-18) |
| FPM defects seen | the six captures | rail labels clip at 460 ("rotectic", "ettings"); Protection status pill overlaps the "Protection tools" heading; Apps header overlaps its subtitle — recorded for SH-02/PR-01/AP-01, not fixed in a docs card |
| Unobserved rows | §15 of the spec, `REA_REFERENCE_AUDIT.md` v2 | 18 screens (Deep cleanup, Disk analysis, Files, Deep uninstall/App updates, boost, flyout/tray, Circle to Act, cancelled/error states, …) remain "REA to confirm"; no code built against a guess |
| Tool record | `reference/rea-rea-agents-6.10.1/{package.json,mcp.json,LICENSE}` | `rea-agents` **6.10.1**, MIT; MCP `npx -y rea-agents@6.10.1 mcp`, CLI bin `rea` → `scripts/rea.mjs`; recorded, not executed (no VM) |
| Recorded | AR-32 PASS; AR-33, AR-34 BLOCKED | AR-33 needs a disposable VM (Windows Home has no Sandbox); AR-34 depends on it |
| Gates | docs and `.gitignore` only, no source/XAML change | not re-run; last real run on `e307b89`: build 0/0, 523 tests, lint 360, contrast OK, IconGen 113 |
| Card state | plan + checklist | **DONE**: audit v2 written, §6.3 rows confirmed or left REA-to-confirm, NOT TESTABLE rows cite §6.2, comparison recorded |


## 2026-11-30 — V8-02 installer pipeline (real build, install, upgrade, uninstall)

| Step | Evidence | Result |
|---|---|---|
| Version source | `app/Directory.Build.props` created with `<Version>1.0.0</Version>`; version properties removed from both project files; `AppInfo.Version` now reads the assembly informational version | installed `FPM.exe` FileVersion **1.0.0.0**, ProductVersion `1.0.0+d719d26`; no `3.23.3` left in source or the manifest |
| Script move | `git mv`-equivalent: old per-folder script removed, root `installer.iss` added; `tools/build-release.ps1` and every tracked doc reference updated | `git grep "FPM\.iss"` → **0 matches** (AR-30) |
| Installer script | root `installer.iss`: AppId `{8A4F2C1E-…}` verbatim, `VersionInfoVersion`, `PrivilegesRequiredOverridesAllowed=commandline`, AUMID shortcuts, `[UninstallDelete]`, graceful `--exit`, silent-safe uninstall | ISCC compiled with **"Successful compile (65.578 sec)"** |
| Pipeline | `build-installer.ps1`: clean → version → tests → self-contained publish of app+helper → drop `.pdb` → ISCC → optional portable zip → SHA256SUMS; optional `-Sign -CertificateThumbprint` | exit **0**; payload **174,235,307 B (166.2 MB)**; installer **51,897,841 B (49.5 MB)** (old setup 379,895,612 B); portable **72,387,529 B (69.0 MB)** |
| Installer tasks | `{app}\install-choices.json` written by setup; new `Services/Install/InstallChoices` applies once at first launch (4 tests) | with both ticked: HKCU Run `"…\FPM.exe" --toolbar-only`, `StartWithWindows=true`, `ShowFloatingToolbar=true`, marker written |
| Per-user silent install | `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER` | exit **0**; `%LOCALAPPDATA%\Programs\FPM\FPM.exe`, 170.4 MB tree, **0 `.pdb`**; one HKCU ARP entry `FPM (Current user)` 1.0.0 |
| Launch | installed exe, then `--exit` | window title **FPM**; after `--exit` **0** FPM processes |
| Upgrade | temporary 1.0.1 build installed over the 1.0.0 install | exit **0**; version **1.0.0.0 → 1.0.1.0**; ARP 1.0.1 with exactly **one** entry; `SmartBoostThresholdPercent=66` survived; launch/exit clean. Source reverted to 1.0.0 afterwards; final setup rebuilt and reinstalled |
| Uninstall | `unins000.exe /VERYSILENT` | exit **0**; install folder and ARP key gone; user data kept. **Defect found and fixed:** the first run auto-answered the data prompt YES and deleted `%LOCALAPPDATA%\FPM`; `[Code]` now refuses to delete on `UninstallSilent`, and `[UninstallDelete]` removes the leftover choices files |
| No reference/test payload | `find publish/app -iname '*screenshot*' -o -iname '*reference*' -o -iname '*.pdb'` | empty; `publish/` and `installer-output/` are git-ignored (`git check-ignore` confirms) |
| Gates | build 0/0; `dotnet test -c Release`; `tools/lint-xaml.ps1`; `tools/contrast-check.ps1`; `dotnet run --project tools/IconGen -- --check` | **527 passed**; lint **360**/10 files; contrast **OK both themes**; **113 icons / 213 geometries** |
| Signing | `-Sign` path implemented and documented in the script header | **BLOCKED** — no certificate on this machine (AR-35); unsigned builds rely on SmartScreen "More info → Run anyway" |
| Recorded | `BUILD_STATUS.md`, `ACCEPTANCE_RUNS.md` AR-29/AR-30 PASS, AR-35…AR-38 added | all-users install, old-3.23.3.0 upgrade and coexistence remain owner-run |

## 2026-11-30 — V8-03a window size, breakpoints and rail (SH-01, SH-02)

| Step | Evidence | Result |
|---|---|---|
| Breakpoints | new `Core/Layout/ResponsiveLayout` + 16 tests | Compact <440 · Standard 440–640 · Mid 641–959 · Expanded ≥960; every boundary lands in exactly one mode |
| Default size | `MainWindow.xaml` 460×680; `AppSettings` defaults; window-bounds fallbacks and initial position (476/696 from the work-area edge) | new settings start at 460×680 (tested); persisted sizes are still honoured |
| Rail | `RailColumn` 64 DIP, label 11 px with `TextWrapping` and the existing tooltip; item padding 1 DIP and no rail margin so "Protection" fits on one line at 460 | no clipped labels at 360/460/640 |
| Compact | rail collapses, `RailColumn` 0; bottom bar Home · Protection · Storage · Apps · More (More = command palette); `NavigateToPageCommand` + `CompactPages` in the view model | bottom bar present in the 360 captures, both themes |
| Expanded | 220 DIP sidebar with icon + title + subtitle | 1280 captures show the sidebar at 220 |
| Captures | `tools/capture-matrix.ps1` | 8 PNGs 360/460/640/1280 × Light/Dark; 61,497 / 86,837 / 107,616–108,790 / 159,330–161,755 B |
| Gates | clean rebuild, `dotnet test -c Release`, lint, contrast, IconGen | build **0/0**; **543 passed**; lint **360**/10 files; contrast OK both themes; **113 icons / 213 geometries** |
| Not fixed in this card | Home content still clips horizontally below 440 (Process card cut in the 360 capture) | recorded for HM-03/04; no layout hack added |

## 2026-11-30 — V8-03b System live follow, DWM, tray swap, surface rhythm (SH-03, SH-04, §8.13)

| Step | Evidence | Result |
|---|---|---|
| Rule | new `Core/Theme/ThemeResolution` + 4 tests | System/Default follow Windows; explicit Light/Dark wins; `--dev` override wins and blocks follow |
| Live follow | `ThemeService.RefreshFromSystem` from `SystemEvents.UserPreferenceChanged` and from `WM_SETTINGCHANGE` forwarded by `FpmWindow` | a System choice re-applies only when the OS changes; explicit choices are untouched |
| Runtime proof | dev instance, registry `AppsUseLightTheme` flipped, `WM_SETTINGCHANGE("ImmersiveColorSet")` broadcast | window brightness **247.7 → 35.1 in 760 ms** (< 1 s), restored to **247.7** when the setting was put back; system value left at its original `1` |
| DWM title bar | `DwmGetWindowAttribute(…, 20)` before/after/after-restore | **0 → 1 → 0**; `FpmWindow` already applies the attribute and now receives the live event |
| Tray icon | `IconRasterizer` re-renders the logo with the active palette on `ThemeApplied` | log shows “Tray icon refreshed for the **dark** theme.” then “… **light** theme.” for the same flip |
| Surface rhythm | `ContentPanel` around `PageHost`: `Surface.2`, `Radius.Panel` (10,0,0,0), 1 px `App.Border`; cards keep `Radius.Card` 8 / `Card.Margin` 8 / `Card.Padding` 16 | light and dark 460 captures show the panel behind the cards; rail sits on the backdrop |
| Blue→gold | added `App.Link` to both themes and used it for the Home tip link; added the contrast pair | **5.02:1** light, **11.10:1** dark on `Surface.1` |
| Incidental repair | `SettingsView.xaml` two read-only `Run.Text` bindings (`Privacy.ModeText`, `Privacy.ModeReason`) were TwoWay by default | the Settings page threw an unhandled `InvalidOperationException` at startup; both now `Mode=OneWay`. Found while launching the dev instance for this card, fixed here and recorded |
| Gates | clean rebuild, tests, lint, contrast, IconGen, capture matrix | build **0/0**; **548 passed**; lint **360**; contrast OK both themes; **113 icons / 213 geometries**; 8 captures 360/460/640/1280 × Light/Dark regenerated |
| Not checked | tray pixels in the actual taskbar, native frame visuals (custom chrome draws none), Windows 10 follow, explicit Light pick under a real OS flip | left open rather than guessed |

## 2026-11-30 — V8-03c Title-bar arrow, search icon, titles, remember last page (SH-05…07)

| Step | Evidence | Result |
|---|---|---|
| SH-05 back arrow | `MainWindow.xaml`: arrow moved before the emblem, bound to `BackToHomeCommand`, `Visibility` on the new `IsSubPage` | hidden on Home, shown on every other page; with no history it selects Home instead of doing nothing |
| SH-06 search | the `Ctrl+K` text chip became an icon button (`Search`) that invokes the same `ToggleCommandPaletteCommand` | present on Home and sub-pages, tooltip still names the shortcut |
| Window titles | `FloatingToolbarWindow`, `OnboardingWindow`, `ExitDialog`, `IconGalleryWindow` retitled `FPM - {Feature}` | main window unchanged (`FPM` / `FPM DEV`) |
| SH-07 remember page | `AppSettings.RememberLastPage` (default on) + `LastPageKey`; `Core/Navigation/LastPage.Resolve` decides; Settings card added | selection persists, unknown or disabled keys fall back to Home |
| UIA proof | dev instance driven with UIAutomation: Home → `backPresent=False, searchPresent=True`; select Memory → `LastPageKey=memory`; relaunch → `backPresent=True, memorySelected=True`; invoke arrow → `homeSelected=True, LastPageKey=home, backPresent=False`; then `RememberLastPage=false` + key `memory` → Home selected | 5 runs, settings restored to on/home afterwards |
| Tests | `LastPageTests` — key/resolve rules, disabled setting, unknown or blank key, JSON round-trip, defaults | **553 passed** |
| Incidental repair | seven read-only `Run.Text` bindings in `SettingsView`, `GrowthWatchView`, `StorageMapView`, `StorageView` defaulted to TwoWay | opening Settings threw `XamlParseException: … 'SizeText' … read-only`; all now `Mode=OneWay`, Settings renders in both themes (captures) |
| Title bar capture | 460 Settings/Memory/Home, both themes | arrow, emblem, product name, DEV badge, forward, search and caption buttons read in that order; Settings' new card wraps its title at 460 |
| Gates | clean rebuild, tests, lint (baseline lowered to 359), contrast, IconGen, capture matrix | build **0/0**; **553 passed**; lint **359**; contrast OK; **113 icons / 213 geometries**; 8 captures plus Settings and Memory at 460 |
| Not checked | 640/1280 title-bar inspection, hover/focus ring on the arrow, the Settings toggle clicked by hand (driven through settings JSON), palette opened from the new icon | open rather than assumed |

## 2026-12-01 — V8-04 FeatureWindow, SubPage, registry, palette/tray routes (§7.6, §6.3)

| Step | Evidence | Result |
|---|---|---|
| Feature window | `Views/FeatureWindow` : `FpmWindow`, sizes from `FeatureSurface` (portrait 560×760, landscape 940×560, min 420×400), native caption titled `FPM - {Feature}`, 140 ms scale 0.96→1 + fade skipped under reduce motion, Esc closes when `CanCancelOnEscape`, `SetProgress` drives the taskbar | one class for every future window (§7.6) |
| Registry | `Core/Windows/FeatureWindowRegistry` — `Open(key, create)` returns the live instance, `Forget` on close | a second open never constructs a window or view model again |
| Placement | `Core/Windows/FeatureWindowPlacement` — centred preset on first open, saved placement per surface → per monitor/DPI, clamped into the work area | same rules as the main window (W1), but keyed per surface |
| Settings | `AppSettings.FeatureWindowBounds` (surface → monitor key → `WindowBounds`) | geometry survives restarts |
| SubPage | `Controls/SubPageHeader` (breadcrumb, icon · title · subtitle, primary, secondary, Pop-out) used by Health score and Growth watch; `IWindowBody` hides the header inside a window | header grammar shared by page and window, never doubled |
| Routes | palette: “Open Health score window”, “Open Growth watch window” (Window category); tray: “Health score”, “Growth watch” above Exit | both routes reach the same service |
| UIA proof (palette) | `palette-open: windows=1 bounds=80,60 575x850`; `second-open: windows=1 focused='FPM - Health score'`; `geometry: moved=320,180 620x700 reopened=320,180 620x700 openWindows=1`; `popout: growthWindows=1`; `back-before: present=True`; `back-after: homeSelected=True arrowPresent=False growthStillOpen=1` | single instance, restore, Pop-out, and the page back arrow all behave with a window open |
| UIA proof (tray, dev diagnostic) | `--dev --tray-smoke` hides the main window, performs the two tray menu items, logs `Tray smoke: main window hidden.`, `Feature window 'health-score' opened.`, `tray item 'Health score' clicked (found)` (same for growth); `alive: True`, `main-visible: 0`, `health-windows: 1`, `growth-windows: 1` | tray routes work with the shell hidden; the app survives |
| Tests | `FeatureWindowTests` — same instance + same VM on second open, separate keys, close → fresh instance, unique keys/title prefix/presets, centred default, saved geometry per surface with DPI fallback, off-screen clamp | **559 passed** |
| Repairs | (1) palette items had no UIA name (read “PCManager.Core.Models.CommandPaletteEntry”) → `AutomationProperties.Name={Binding Title}`; (2) `SectionTitle` had no foreground, unreadable in dark → `App.Text`; (3) ComboBoxes kept the system light template in dark → themed non-editable template + item style; (4) feature windows printed the page header twice → `IWindowBody.HideHeader`; (5) service interface moved to Core so the palette (ViewModels) can reach it without referencing the app | all visible in the captures below |
| Captures | `artifacts/captures/feature-health-{light,dark}-460.png`, `feature-growth-{light,dark}-460.png` (575×850 px = 460×680 DIP at 125 %), plus `home-light-460` and `storage-{light,dark}-460` | inspected: single header, readable section title, themed combo, Pop-out button present on the Storage page |
| Gates | clean rebuild, tests, lint, contrast, IconGen | build **0/0**; **559 passed**; lint **359**; contrast OK; **113 icons / 213 geometries** |
| Not checked | Esc-to-close, taskbar progress, 640/1280 window captures, reduced-motion entrance (code path only), DPI change while a window is open | open rather than assumed |

## 2026-12-03 — V8-08b Deep cleanup review sheet + Advanced tab (§7.3, M1)

| Step | Evidence | Result |
|---|---|---|
| Sheet | `ReviewRows` (grouped by category) replaces the plain `ReviewLines`: `#n · tier · method`, size and a checkbox per row, header counts, and a raised footer with the two toggles, the progress line and Back/Confirm | `v808b-{light,dark}-sheet.png` at 1280×800 and `v808a-{light,dark}-review.png` at 560×760 |
| One plan | unticking a sheet row clears the parser's own tick and re-parses `proceed`; zero ticks disable Confirm with “Nothing is selected on this sheet” | test `Unticking_a_sheet_row_rebuilds_the_plan_and_zero_rows_disable_confirm`; the command-path/button-path identity test still passes |
| Methods | `Quarantine (restorable)` / `Delete permanently` / `Empty Recycle Bin` per row; **Keep a restorable copy** passes the executor's real `quarantine` flag; **Create a System Restore point first** uses `IRestorePointService` and reports its result in the report line | tests `The_sheet_lists_each_row_with_its_category_tier_and_method`, `Confirm_quarantines_when_asked_and_reports_the_restore_point` |
| Persistence | `AppSettings.CleanupQuarantineByDefault` / `CleanupCreateRestorePoint` are saved on change and read at open | test `The_sheet_settings_round_trip_through_the_settings_service` |
| Protected items | the sheet does not paraphrase refusals: the executor's summary (e.g. skipped protected items) is shown and stored in history | test `A_refused_protected_item_is_reported_instead_of_claimed_as_cleaned` |
| Advanced tab | the Storage page's Cleanup Center was extracted into `Views/CleanupCenterView` (same `StorageViewModel`, motion moved with it) and now lives in the window's **Advanced** tab; Storage keeps an “Open Cleanup Center” card and the palette route opens that tab through `CleanupWindowSection` | `v808b-{light,dark}-advanced.png`; test `The_advanced_tab_swaps_the_cleanup_center_in_and_back` |
| V8-07 deviations | tray gained **Process page** (show shell + select `PageKeys.Process`); Home Process card now reads the live `In progress · {n} apps` on one line | code paths above; neither was exercised in a live shell this card |
| Repairs | sheet crashed on open (`Run.Text` two-way binding) → `Mode=OneWay`; rows ran under the footer → bordered raised footer and a new `Thickness.Top.2` token; lint baseline re-baselined because 41 pre-existing literals moved files (total unchanged) | visible in the final captures, lint 351 |
| Cancel path | `Cancelling_the_sheet_executes_nothing_and_keeps_the_ticks_it_showed`: open the sheet, untick a row (confirm narrows to 1 item), turn the restore point on, then Back — sheet closes, `ConfirmCommand` disabled, no executor plan, no quarantine flag, `IRestorePointService` never called, no result claimed, ticks stay at what the sheet showed, and approving again executes only row 2 | the destructive intent is discarded, not queued |
| Refusal proof | `The_sheet_stops_at_a_protected_root_and_the_real_executor_refuses_it` builds a real temp folder named `node_modules`, runs the **real** `CleanupExecutor` + `SafetyGuard` from Confirm, and asserts the file survives, `BytesDeleted`/`FilesDeleted` are 0, the item outcome is `SkippedProtected` and the sheet's result line says `1 item(s) skipped` | refusal comes from the executor, not from an assertion about a message |
| Executor fix | the real run exposed a reporting bug: a refused root left `eligible == 0`, so the item was reported `Deleted` (“Nothing matched the rule…”) instead of `SkippedProtected`; the branch now falls through to the skip outcomes | `CleanupExecutor` change; existing executor/parser tests still green |
| Keyboard | the sheet rows are checkboxes (Space toggles the same two-way `IsSelected` the tests drive) and the sheet now binds **Escape** to `BackCommand`; every row, toggle and button carries an automation name | traversal itself was not driven (synthetic input is not permitted on this machine) |
| AGENT_STATE.md | `git log --all -- AGENT_STATE.md` returns nothing and `git ls-files` reports it unknown, so it was **never tracked** (git-ignored by design in `AGENTS.md`); V8-07 `d10a609` and its predecessors also kept it local | V8-08b is consistent with that history: the file is updated locally, not force-added |
| Tests | 8 new DeepCleanup cases (rows/methods, untick + zero-tick guard, quarantine + restore point, protected refusal, settings round-trip, Advanced swap, cancel path, real-executor refusal); `ReviewLines` assertion replaced | **638 passed** |
| Gates | clean rebuild · tests · lint · contrast · IconGen | **0/0** · **638** · **351** · OK · **113/213** |
| Not checked | Confirm pressed in the live window; the tray item clicked in a running shell; the Home card wording in a capture; keyboard traversal driven; non-125 % DPI; 360 px | open rather than assumed |

## 2026-12-03 — V8-07 Process page with Apps · Background · Memory tabs (§7.4, M4, O10)

| Step | Evidence | Result |
|---|---|---|
| Page and routes | new `PageKeys.Process` + `ProcessViewModel`/`ProcessView`; the rail item, the Home Process card, the palette (“Navigate to Process”, “Open Process window”, Ctrl+2) and Pop out all reach it. `PageKeys.Memory` redirects to the Memory tab, and a session that ended on Memory reopens Process | no route was removed (L11) |
| Tabs | Apps · Background · Memory; the Memory tab hosts the existing `MemoryView`/`MemoryViewModel` rather than a copy | one Memory surface, reachable from the palette and the Home Memory card |
| Apps tab | heaviest eight under “End these apps if needed”, then “All apps”; row = name, `PID n · Memory usage: x`, CPU chip, outlined End; search and sort kept; summary `5 apps · 314.93 MB in use` | measured rows only; same-name processes are told apart by PID |
| Background tab | `ProcessList.Background`: non-system processes without a main window | the split is unit-tested, not guessed |
| End safety | `IProcessManager.RequestClose` closes the main window and waits 5 s without terminating; refusals (critical, session 0, protected, own process) return before it; a still-running app sets `NeedsEndTaskConfirm` and only the explicit **End task** calls `EndProcessAsync`; **Keep running** clears it | graceful → confirm → End task, with the protected list unchanged |
| Repairs | the maximized saved window ignored the shot's Width (reset `WindowState` before sizing); duplicate process names were indistinguishable (PID added to the row) | both visible in the captures |
| Captures | `v807-{light,dark}-{apps,background,memory}.png` at 1280×800 and `v807-{light,dark}-apps-640.png`; all inspected | dark/light and both widths read correctly |
| Tests | `ProcessPageTests` (8): split, suggested eight, search/sort, footprint, ignored close → confirm → End, graceful close, keep running, Memory route | **630 passed** |
| Gates | build · tests · lint · contrast · IconGen | **0/0** · **630** · **352** · OK · **113/213** |
| Not checked | a live End against a real app (the two-step path is unit-tested only); the Pop-out window rendered; 360 px; keyboard-only traversal; non-125 % DPI | open rather than assumed |
| Deviation | the tray does not open the page (needs a shell navigation hook); the Home card keeps its measured “{n} apps” wording instead of “In progress · {n} apps” | recorded in CHECKLIST/BUILD_STATUS |

## 2026-12-03 — V8-06c2 Health check Optimize now → consolidated review (§7.1, L15)

| Step | Evidence | Result |
|---|---|---|
| Card selection | `HealthResultCardViewModel` wraps each measured card; `HealthCleanupSelection.IsActionable` limits the checkbox to the Space card, which is the only one backed by cleanup rows. Cards start ticked; `SelectionWord` says Selected / Not selected in words | healthy, unavailable and not-yet-cleanable cards never show a checkbox, so none can claim an action it does not have |
| Primary button | `OptimizeText` = `Optimize now · {n} · {size}`, plain `Optimize now` and disabled at zero | captured in both themes at 940×560, and at 640×480 without clipping |
| Handoff | `FeatureWindows.Show(key, argument)` + `HealthCleanupRequest`; the window applies `HealthCleanupSelection` instead of a preset, shows `From Health check · 1 card ticked`, clears the active preset and reticks an already-open window | Space-ticked rows only: Safe + Caution, never Opt-in; the note above the list and the bar agree (`11 selected · 2.73 GB`) |
| Nothing deleted before Confirm | the handoff only sets `IsSelected`; `ReviewCommand`/`ConfirmCommand` are untouched, and the test asserts the executor received no plan until Confirm | L15 holds for this path |
| Deviation | usage-history cleaning has no executor in this build and the Apps/Startup cards have no destination yet, so only Space is actionable; recorded in CHECKLIST and BUILD_STATUS | no inert checkbox or button ships |
| Evidence harness | `--health-smoke --health-shot <dir>` re-runs the check and now opens the handoff; the re-run waits for the cancelled run to finish unwinding so the shot cannot keep the old partial result | `v806c2-{light,dark}-{result,handoff}.png` inspected; the earlier attempt exposed the harness race, not a product fault |
| Tests | `HealthOptimizeTests` (6): actionable card only, ticked default and word, Safe/Caution selection, button label, handoff request, window ticks and executes nothing before Confirm | **622 passed** |
| Gates | `dotnet build`, full test run, `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | build **0/0**; **622**; lint **357**; contrast OK; **113 / 213** |
| Not checked | pressing Confirm in the handoff window (unit-tested only), non-125 % DPI, keyboard-only traversal, the Apps/Startup destinations | open rather than assumed |

## 2026-12-02 — V8-08a Deep cleanup window shell (§7.3, M1)

| Step | Evidence | Result |
|---|---|---|
| Surface | `FeatureSurfaces.DeepCleanup` = portrait `FeatureWindow` 560×760, min 460×640, own chrome, title `FPM - Deep cleanup`; the window hosts `Views/Cleanup/DeepCleanupView` directly and starts its scan in `Loaded`, cancels it in `Unloaded` | the window remembers its own size like every other surface |
| Header | live drive chip (`Local Disk (C:) · 180.8 GB used of 197.86 GB`), five mode buttons mapped to the existing `CleanupProfileKind` presets, Scan/Cancel, and the Scan→Review→Confirm→Clean→Report step header with the current step in the accent colour | captures at 560×760 and 460×640, light and dark |
| Scan and groups | one read-only `ICleanupScanner` pass; `Core/Cleanup/CleanupGroups` groups it into AI & IDE · Developer · Browser & apps · Windows · Logs & crash in the §7.3 order, each with its size, row count and worst tier; 13 rows became 5 groups on the dev machine | the scan also applies One-Click explicitly, so the ticks never depend on what a scanner pre-ticked |
| Rows | stable `#`, title + tier badge + size, the first measured path plus `+n more`, one-line detail, Open / Copy path, and “Why is it safe?” expanding the safety note and rebuild impact | long paths no longer turn a row into a block; text actions use a new auto-sized `LinkButton` instead of the fixed 32 px `CaptionButton` |
| Selection | group checkbox ticks/clears its rows and `{n} of {m} ticked` reads the partial state; the bar shows `{n} selected · {size} potential recovery` and the primary label `Delete selected ({n} · {size})`, disabled at zero | 11 of 13 ticked after One-Click (both Opt-in rows stayed clear) |
| Approval | the primary and the `proceed` / `only 1, 3` / `keep 2` box both go through `ICleanupCommandParser`, so they produce the identical `CleanupPlan`; the review lists each item with its size and tier, and only Confirm calls `ICleanupExecutor` (then history, a fresh scan and the Report step) | test `The_command_path_and_the_button_path_produce_the_same_plan`; `Review_builds_the_plan_and_nothing_is_executed_before_confirm` |
| Entry points | Home Deep-cleanup tile, One-Click/clean-all and the tip link; the Storage Cleanup Center primary; tray `Deep cleanup`; the toolbar context menu; palette `Open Deep cleanup window` — all call `FeatureWindows.Show(FeatureSurfaces.DeepCleanup)`. The health-check Optimize handoff is V8-06c2 | `_cleanupSmoke` opened the window and UIA found it by title |
| UIA | `v808a-uia.txt`: modes, steps, group titles, `Select every row in AI & IDE`, each row's `#n Title`, Open folder, Copy path, Why-is-it-safe and the primary button all carry names | container items previously announced `PCManager.ViewModels.…` → `ItemContainerStyle` names |
| Captures | `artifacts/captures/v808a-{light,dark}-{results,review,min}.png` (560×760 and 460×640) and `v808a-uia.txt`; all inspected | light and dark reviewed side by side |
| Tests | grouping order/worst tier, mode→tick mapping, chooser contents, window scan and ticks, group and row selection, review plan, command/button plan identity, Back discards, unreadable command | **616 passed** |
| Gates | clean rebuild · tests · lint · contrast · IconGen | **0/0** · **616** · **357** · OK · **113/213** |
| Not checked | a live Confirm run in the window (the destructive path is unit-tested only), 360 px (window minimum 460), non-125 % DPI, keyboard-only traversal | recorded in `BUILD_STATUS.md` |

## 2026-12-02 — V8-06c1 Health check result, cards, report tab, Home card (§7.1)

| Step | Evidence | Result |
|---|---|---|
| Split ruling | §7.1's **Optimize now** opens the *one consolidated review* in the Deep cleanup window, but §19 orders that window (V8-08a) **after** this card. The card table and the session-sizing rule allow a split: c1 ships the result state now; c2 ships selection + Optimize → review after V8-08a | recorded in the checklist and plan; no inert button is shipped |
| Verdict | `HealthVerdict` follows the score bands (≥85 good shape, ≥70 a few things, ≥50 needs attention), and an incomplete report always wins; header now reads the FPM verdict instead of “Check complete” | UIA: `Your PC is in good shape | The score found no major issue…` with the score 92 |
| Result cards | seven cards from the measured stages: PC information (`2 drive(s) · 10% free on C:\ · 31.33 GB RAM, 46% in use`), Network (`Network is healthy`), Space (`2.64 GB can be freed`, 12 candidates), Apps (`75 app(s) installed`), Usage traces (`72 usage trace(s) found`), Defaults (Unavailable with its reason), Startup (`170 startup entr(ies) enabled`, 170 of 215) | UIA names every card by title; healthy cards carry the success border, problem numbers the warning colour; no checkbox yet |
| Report tab | score 92 `Good`, every deduction (`-8 point(s)` drive space, `No deduction` ×3, `Unavailable` boot/thermal), check date, previous check (`Incomplete` from the cancelled shot), “How FPM checks your PC”, redacted Markdown export (built in Core and tested; installed app names never exported) | light and dark captures; the report replaces the cards and the rail moves to Report |
| Home card | settings record `LastHealthCheckUtc/Title/Status` is written after a run; the Home tile now says `Checked today at 14:25 · Good shape` instead of `Check now` | light and dark Home captures after the same run |
| Captures | `artifacts/captures/v806c-{light,dark}-{result,result-min,report,home}.png` (940×560, 640×480, Home at the saved shell size) plus `v806c-uia.txt` | eight captures and the UIA dump inspected |
| Fixes | (1) `HasFinished` only raised itself, so the ring/checklist never collapsed and the result never appeared → it now raises `IsResultVisible`/`IsRunningVisible`; (2) the network card tested `Detail.StartsWith("Normal")` and painted a healthy connection red → it now looks for an explicit `no internet`; (3) card containers announced `HealthResultCard { … }` → `AutomationProperties.Name` is the card title; (4) a failed/limited run wrote nothing to the Home record | all four visible in the captures/UIA |
| Tests | `HealthCheckResultTests` (verdict bands ×6, incomplete, cards, Markdown, finished VM, cancelled VM) + `HealthCheckViewModelTests` updated for the score service and verdict title | build **0/0**, **606 passed** |
| Gates | clean rebuild, tests, lint, contrast, IconGen | **0/0**; **606**; lint **357**; contrast OK; **113 icons / 213 geometries** |
| Not checked | card selection and Optimize → review (V8-06c2); card detail tabs; OS edition/activation (no licensing read, omitted by the spec); non-125 % DPI; the Home tile with the shell visible while the check runs | open rather than assumed |

## 2026-12-02 — V8-06b Health check window, running state (§7.1)

| Step | Evidence | Result |
|---|---|---|
| Surface | `Core/Windows/FeatureSurface` gained `OwnChrome` and per-surface minimums; `FeatureSurfaces.HealthCheck` = landscape 940×560, min 640×480, title `FPM - Health check`; `FeatureWindow` hosts an own-chrome body directly instead of the shared header | the window has its own rail and header, so no title is printed twice |
| View model | `HealthCheckViewModel` starts the V8-06a runner on open, maps progress onto seven rows, shows the active stage in the subtitle, drives a determinate hairline, and cancels into `Check incomplete`; `CancelIfRunning` on unload | nothing in this view model changes the PC |
| Running UI | icon rail (eight items, selected pill/wash, label toggle), header with status icon + Cancel, 2 px gold hairline, Level-1 disc (`Icon3D.HealthCheck` 96 on a 124 `App.AccentSoft` circle) with seven fixed chips (connectors built as `StreamGeometry`, no path-string parse), seven-row checklist | matches the §4 running anatomy; chips show Waiting → Scanning… → Normal/Unavailable |
| Routes | Home health-check tile now opens this window (it opened Protection), tray `Health check`, palette `Open health check window` | §7.1 entry points reachable; hotkey deferred (no hotkey service) |
| UIA proof | `RAIL=Summary…Report` all present at 48 px pitch; `LABELS-BEFORE=1 LABELS-AFTER=2`; expanded `Report` button 55 → **156 px**; running: `PC information + Network Normal, Space Scanning…, rest Waiting, 2 of 7`; after Cancel: `Check incomplete | Check cancelled after 2 of 7 stages — incomplete. | PC information + Network Normal, Space Stopped, rest Not run` | rail, expansion, live answers and the incomplete report all observed in the running app |
| Captures | `artifacts/captures/v806b-{light,dark}-running.png`, `…-cancelled.png`, `…-min.png` (940×560 and 640×480 at 125 % DPI), plus `v806b-light-reduced-running.png`; rendered from the live visual tree because the locked desktop makes screen capture return an invalid display handle | all seven inspected: no clipping at default/min size, both themes legible, reduced motion has no pulse |
| Repairs | (1) checklist titles clipped to `PC…` (label in the 24 px glyph column) → `Grid.Column=1`; (2) rail had no selected/expanded triggers → DataTemplate triggers (pill, wash, gold icon, label); (3) completed stages stayed `Scanning…` until the run ended → runner now reports each answer and the view model ignores late progress after the final report; (4) `Unable to resolve service for type CleanupScanner` → `CleanupScanner`/`CleanupExecutor` registered with both interfaces at one instance (the health window is the first running code path that resolves `IHealthCheckService`, so V8-06a's gap surfaced here) | all four visible in the captures/transcript |
| Tests | `HealthCheckViewModelTests` (7): row order, completion, unavailable reason, cancel → incomplete, re-run reset, rail selection, reduced motion + cancel-before-run; runner progress test rewritten to expect start **and** answer reports | **595 passed** |
| Gates | clean rebuild, tests, lint, contrast, IconGen | build **0/0**; **595 passed**; lint **357**; contrast OK; **113 icons / 213 geometries** |
| Rulings | global hotkey `Ctrl+Alt+Shift+H` deferred to V8-21c (no hotkey service exists; tray + palette ship now); the Home *result* card stays with V8-06c (card table), only the existing tile was repointed; V8-06a's runner gained per-stage answer reports because the running state requires it | each recorded where it applies |
| Not checked | pulse smoothness (a still cannot record motion), non-125 % DPI, the Home tile clicked with the shell visible | open rather than assumed |

## 2026-12-01 — V8-06a Health check runner (§7.1)

| Step | Evidence | Result |
|---|---|---|
| Model | `Core/Health/HealthCheckModels`: `HealthStage` (7), `HealthCheckOutcome` (Pending/Running/Done/Unavailable/Cancelled/NotRun), `HealthCheckStageResult` with its outcome word, `HealthCheckReport` with `IsIncomplete` and a summary that says “incomplete” after a cancel | a cancelled check cannot be mistaken for a finished one |
| Runner | `HealthCheckRunner` sorts probes into canonical order, rejects duplicates, reports each stage before running it, wraps a throwing probe as `Unavailable` with the exception text, and on cancellation marks the running stage `Cancelled` and the rest `NotRun` | completed flag only when every stage answered; no deletion API in Core |
| Stages | `Services/Health/HealthCheckService`: PC information (drive free %, RAM, last boot, highest thermal reading), network diagnostics summary, unified read-only scan totals (safe/caution), installed apps count + largest, measured shell history (Recent items, jump lists, Run MRU), startup entries enabled/total; **default settings says Unavailable** because the drift check ships with Restore (V8-15) | every stage reads; the one missing source says why instead of inventing a result |
| Boundary | test `The_runner_lives_in_core_and_cannot_reach_a_cleanup_service` asserts the runner's assembly is `PCManager.Core`, has no `PCManager.Services` reference and no `Delete*` method | the runner can only report |
| Tests | order, Unavailable stage, cancellation partial, progress announcements, duplicate rejection, dependency boundary | **585 passed** (6 new) |
| Gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| Not checked | this card ships no UI; cold-cache stage timings are unmeasured |

## 2026-12-01 — V8-05 Rocket-in-button Boost + temp-file consent (§7.2, §4)

| Step | Evidence | Result |
|---|---|---|
| Boost control | `Controls/BoostButton` replaces `BoostAnimationHost` + the separate button on Home and in the floating toolbar; `Core/Boost/BoostVisualPolicy` maps phase/progress/motion/cancel to fill mode, rocket, tick, shake and label | the whole animation lives inside the button, so nothing morphs the layout |
| States | idle `Boost`; working `Optimizing…` (shimmer without a denominator, real fraction when one exists) + `Cancel`; completed `✓ Boosted` while the rocket leaves; failure `Couldn't boost — see details` + shake | reduced motion keeps fill/fade and drops rocket/shake; `None` reduces it to the label |
| Consent rule | `Core/Boost/TempConsentPolicy`: `Ask` (default) → `SafeOnly` when allowed and remembered, `Never` when declined and remembered; unremembered answers keep asking; reversible in Settings | nothing is deleted before an answer, and only Safe-tier files from the user's own temp folder ever are |
| Consent UI | inline panel on the PC boost card (“Release temp files”, “Skip this time”, “Not now”, “Don't ask again …”), Settings card “Boost temporary files” with the three plain-language choices | asked at the moment of the first Boost, not at startup |
| Coordinator | `RunAsync(trigger, allowTempCleanup)`, injectable settle delay, `WasCancelled`, Safe-tier cleaner only, §7.2 result wording | manual Boost without consent trims memory and releases nothing |
| UIA proof (ask/allow/persist) | `consent-asked: True`; `Optimizing.|disabledDuringBusy=True`; `after-allow: probeDeleted=True persisted=1`; `status-line: 2 KB of temporary files were released · memory 27% → 25%` | consent asked, honoured and saved |
| UIA proof (skip/decline) | `second-asked: False`; `decline-asked: True`; `decline-done: declinedFileStillThere=True persisted=0`; `decline-healthy: home=True` | declining deletes nothing and leaves the app correct |
| UIA proof (cancel/error) | `--dev --boost-slow` + `Cancel Boost` → `cancel-text: Boost cancelled.`; `--dev --boost-fail` → `error-shown: True`, log `[ERROR] Boost failed.` | both non-happy paths observed in the running app |
| Repairs | result window looked disabled (command CanExecute included `IsBusy`) → phase-based gating + `AllowConcurrentExecutions` with a re-entry guard; Cancel pill outlived the run → bound to the working phase; the tick was painted under the label → carried in the label text; cancelled run still said “Boost complete.” → explicit cancelled status | all visible in the captures |
| Captures | `home-{light,dark}-460`, `boost-consent-{460,dark}`, `boost-toolbar{,-dark}`, `boost-complete-reduced-light`, `boost-cancel-light`, `boost-error-light` | tick, gold result state, consent panel, toolbar scale and error/cancel text inspected |
| Width/theme matrix | fresh dev process per width; captures for idle, consent, busy, complete, cancel and error at **360/460/640/1280 × light/dark** (48 files) assembled into six contact sheets in `artifacts/captures/v805-sheet-*.png` | reviewed: no truncation, tick or fill defect in either theme |
| Compact layout | at narrow widths the label scales to 10.5 px and uses `CompactLabel` (`Boost failed`), and the busy rocket is dropped; wide buttons keep the full sentence and rocket | found in the 360 review, fixed in the control and policy (test `Compact_labels_fit_a_360_button`) |
| Busy/result fit | a 24 px-tall toolbar previously clipped `Optimizing…`; the label now scales inside the pill and the final captures read fully | captured in `toolbar-busy-light.png` |
| Toolbar UIA | undecided → Home panel (`panel=True files-before-answer=24`); decline → `files-kept=24`, “No temporary files were released”; allow → `408 B … released`; remembered → `asked=False files 24->0` (light and dark); press again while working → labels `Boost`, `completedSeen=False` | toolbar inherits and honours consent, and re-entry is gated as cancel |
| Mid-run samples | `--boost-slow`, samples every 380 ms: `Optimizing…` from 380 ms to 3040 ms then `Boosted`; three stills show the tide and label inside the button | consistent with `BoostVisualPolicy` |
| Settings round-trip | combo driven by UI Automation: Never → `stored=2`, next Boost `asked=False files-kept=24`; Ask → `stored=0`, next Boost `asked=True` | the stored choice governs the next Boost |
| Repairs | (1) the footer said “Boost complete.” after a failed run → failure now sets “Boost failed — nothing was trimmed.”; (2) the busy rocket sat on the label → moved to the trailing edge and dropped at compact width; (3) the error sentence clipped at 360 → compact label; (4) the toolbar busy pill clipped → scaled label; (5) the separate Cancel pill was replaced by pressing the button again (§7.2), with a tooltip and the same command on both surfaces; (6) a Boost pressed during the post-run temp refresh was silently ignored → the guard clears when the run ends | each fix visible in the final captures/transcript |
| Tests | `BoostVisualPolicyTests` (10), `TempConsentTests` (8), coordinator consent/settle/cancel/result cases + updated fakes | **579 passed** |
| Gates | clean rebuild, tests, lint, contrast, IconGen | build **0/0**; **579 passed**; lint **357**; contrast OK; **113 icons / 213 geometries** |
| Not checked | animation smoothness between the sampled frames (a capture cannot record motion), behaviour at non-125 % DPI | not automatable with the still-capture harness |

## 2026-12-04 — V8-08c cleanup report completed (measured proof)

| Step | Evidence | Result |
|---|---|---|
| Measured free space | `CleanupExecutor` now reads an injectable `IFreeSpaceProbe` before and after the run; `CleanupReport.DriveMeasurements` keeps each drive's before/after/delta and `MeasuredFreedBytes` sums only positive growth | `CleanupReportMeasurementTests` drives the **real** executor over temp files with a deterministic two-read probe: 12,000 B measured free-space growth while only 16 B of files were deleted; a second test proves a free-space drop reports 0 freed instead of the deleted-file total |
| Report rows and reasons | `CleanupReportRowViewModel` shows outcome plus the executor's per-item message; the report test asserts the protected row's reason | skipped reasons visible, no UI-invented figures |
| Quarantine Undo | `CleanupReport.QuarantineEntries` collects the entries the real quarantine batch wrote; `UndoReportCommand` calls `IQuarantineService.Restore` for each and reports restored/failed counts | success and refusal tests; a real `QuarantineService` round-trip moves a temp file out and Undo restores it, leaving the manifest empty |
| Row dissolve | the executor calls `onItemFinished` after each item; `DeepCleanupViewModel` marks that `CleanupReviewRowViewModel.IsDissolving`; the new `Motion.Dissolve` attached property fades the row through the shared motion policy | progress test proves the sheet row is marked as its item finishes; the visual fade itself was not captured |
| Export | the report commands write the same `CleanupReport` through `ICleanupReportExporter`; Markdown now separates measured freed space from file totals and uses structured drive measurements | `Exporting_the_report...` asserts the real `.md` file, measured line and reports folder |
| Build/tests/gates | solution build, full test project, XAML lint, contrast and IconGen | build **0 warnings / 0 errors** (offline audit warning NU1900 suppressed with `-p:NoWarn=NU1900`); **658 passed, 0 failed**; lint **321** literals / 11 files (baseline 351); contrast OK in both themes; **113 / 213** icons |
| Not checked | visual dissolve smoothness, a live destructive Confirm/report capture, 360/460/640/1280 and Light/Dark report captures | still-capture harness cannot record motion; no live destructive run was performed and this remains recorded open |

**V8-08c acceptance:** every behavior the §19 card names now exists, and the re-measurement evidence
is a real executor test rather than a fake string. `AGENT_STATE.md` stays git-ignored and untracked,
as it has for every card; the committed records state that. V8-10c was completed on 2026-12-04 as
code commit `270e741` (see its own section below).

## 2026-12-03 — V8-09 Startup page

| Step | Evidence | Result |
|---|---|---|
| Dedicated page | `StartupPageViewModel` + `StartupView.xaml` provide All/Enabled/Disabled/New filters, real startup rows, refresh, baseline, Windows settings link and undo | no fake startup, publisher or impact values |
| Baseline | `AppSettings.StartupBaselineIds` and `StartupBaselineInitialized` persist the first observed set and support Set New baseline | New filter excludes baseline IDs |
| Toggle/undo | `StartupAppViewModel` keeps the existing real process toggle path and reverts failed writes; the page records the inverse of a successful toggle | Undo routes through `IProcessService`; no registry shortcut is written outside the existing manager |
| Routing | `PageKeys.Startup`, MainViewModel, Home, Apps and command palette navigate to the page; `FeatureSurfaces.Startup` provides the Pop-out | old Apps startup card exposes an Open page button |
| Tests | `AppsViewModelTests` startup baseline/filter cases | 641 tests passed |
| Build/gates | solution build, tests, XAML lint, contrast, IconGen | 0 warnings / 0 errors; 641 passed; lint 351; contrast OK both themes; 113/213 icons |
| Not checked | live registry/task/Startup-folder toggles, live Undo, Windows settings launch, 360/460/640/1280 and Light/Dark captures | runtime destructive/toggle checks remain owner-machine work |

**V8-09 acceptance:** implemented and unit-tested; live startup mutations and visual captures remain open. not automatable with the still-capture harness |

## 2026-12-03 — V8-10a Storage page rows

| Step | Evidence | Result |
|---|---|---|
| Drive card | `StorageViewModel.ResolveSelectedDrive` and `AvailableDrives` prefer the system root, then fall back to the first measured fixed drive | drive dropdown uses real `DriveSpace` values; blank names are rejected |
| Reference layout | `StorageView.xaml` leads with Storage management and adds Disk analysis, Deep cleanup, Downloads, Large files, Duplicate files and Storage Sense rows | category breakdown explicitly says unavailable instead of inventing allocations |
| Existing routes | rows reuse Deep cleanup, Downloads scan, 100 MB large-file scan, duplicate scan, Storage Sense, Recycle Bin and Growth forecast commands | no new destructive paths; Storage Sense and duplicate actions remain the existing services |
| Tests | `StoragePageTests` system-root preference, fallback and blank-name rejection | 644 tests passed |
| Build/gates | solution build, full tests, XAML lint, contrast and IconGen | 0 warnings / 0 errors; 644 passed; lint 350 now, contrast OK; 113/213 icons |
| Not checked | live dropdown across multiple drives, Disk analysis window (V8-10b), 360/460/640/1280 and Light/Dark captures | not claimed; live Storage captures remain open |

**V8-10a acceptance:** implemented and unit-tested. Disk analysis remains scheduled for V8-10b; live
multi-drive and visual verification remain open. not automatable with the still-capture harness |

## 2026-12-03 — V8-10b Disk analysis window

| Step | Evidence | Result |
|---|---|---|
| Window | `DiskAnalysisViewModel` + `DiskAnalysisView` provide Map, Treemap, Growth and Drive health tabs in one feature window | tabs load their existing services when selected |
| Map redirect | `StorageViewModel.OpenDiskAnalysisCommand` opens `FeatureSurfaces.DiskAnalysis`; old embedded Storage Map/Growth cards were removed | Storage keeps one Disk analysis row |
| Treemap | uses `IStorageIntelligenceService.AnalyzeStorageMapAsync` and lists measured folders | unavailable/error states do not show fake bytes |
| Drive health | uses `IStorageIntelligenceService.GetDrivesHealthAsync` | no physical drive data is fabricated |
| Growth | reuses `GrowthWatchViewModel` and its stored snapshots/forecast | old Growth card redirect moves behavior, not implementation |
| Registration | FeatureSurface, DI and FeatureWindowService register and create the window; palette exposes it | no duplicate surface implementation |
| Tests | `FeatureWindowTests.Disk_analysis_is_a_landscape_feature_with_four_tabs_and_own_chrome` | 645 tests passed |
| Build/gates | solution build, tests, XAML lint, contrast, IconGen | 0 warnings / 0 errors; 645 passed; lint 350; contrast OK; 113/213 icons |
| Not checked | live Map/Treemap scan, physical drive health probe, Growth tab and 360/460/640/1280/Light/Dark captures | owner-runtime evidence remains open |

**V8-10b acceptance:** implemented and unit-tested. Live storage intelligence, physical-drive and visual
verification remain open. not automatable with the still-capture harness |

## 2026-12-04 — V8-10c Files page (Downloads · Large files · Duplicates)

| Step | Evidence | Result |
|---|---|---|
| Shared surface and routes | `FilesPageViewModel`/`FilesPage.xaml` already provided the Downloads, Large files and Duplicates tabs, one sticky selection bar and one Recycle Bin review; the Storage page rows now set `ScanPath` from the selected `DriveSpace`, navigate to `PageKeys.Files`, and start the active tab's read-only scan. The palette and Files pop-out routes remain. | all three views reachable from Storage and the existing palette/pop-out paths |
| Downloads | `ScanDownloadsAsync` reads each real `FileInfo` (`Name`, `Length`, `LastWriteTimeUtc`), keeps the newest first, shows size and `Modified yyyy-MM-dd HH:mm`, and applies the real age/installer/extracted-folder filters. | no sample rows; a temp-folder test proves two real files order newest first with their measured size and local date |
| Large files | `StorageAnalyzer.FindLargeFiles` still applies the real byte threshold and `FileInfo.LastWriteTime`; `ScanLargeFilesAsync` now passes that timestamp instead of `DateTime.UtcNow`, shows `folder · modified date`, and sorts through the testable `FilesPageOrdering` by size, name, date or location. `SelectableFileItem` exposes `ModifiedText`/`LocationText`. | temp files at 2,048 / 5,000 / 7,000 / 9,000 B prove the 4,096 B threshold excludes the small file, all four sort modes, and real location/date metadata |
| Duplicates | The existing `DuplicateFinderService` groups by exact size and then full SHA-256, orders each group oldest-first and sets `KeepPath` to the oldest; the VM shows `GroupTotalText` (`N copies · size each`) plus group waste, applies the oldest/newest/in-folder keep rule, and the review passes the chosen `KeepPath` to `IDuplicateRemovalService`. | a real temp tree with two identical files, a same-size different-content file and a different-size file yields one 2-copy group, keep=oldest, waste=one file; the existing removal suite proves extra copies are recycled and the kept copy remains |
| Recycle Bin safety | Individual moves call the existing `IFileRecycler` (`ShellFileRecycler`); duplicate moves call the existing `IDuplicateRemovalService`. `ConfirmRecycleAsync` measures moved bytes, logs the result and never calls `File.Delete` or the permanent-delete `CleanupExecutor`. The removal service re-hashes, checks the whitelist/protected roots, and refuses the last copy. | `A_group_with_one_copy_refuses_to_recycle_the_last_file` proves 0 moved, 0 recycled, the only file still exists; all previous duplicate-removal tests stay green |
| Tests | `FilesPageViewModelTests` (9) and `DuplicateRemovalServiceTests` (6); full project | focused **15 passed**; full suite **662 passed, 0 failed** |
| Gates | solution build, full tests, XAML lint, contrast, IconGen | build **0 warnings / 0 errors** with `-p:NoWarn=NU1900`; lint **321 literals / 11 files** (baseline 351); contrast **OK both themes**; **113 icons / 213 geometries** |
| Not checked | live UI route/scan/review/Confirm, captures, DPI | the Files page was not driven in a running app and no 360/460/640/1280 Light/Dark captures were taken; a live destructive Confirm and non-125 % DPI remain open. |

**V8-10c acceptance:** Downloads, Large files and Duplicates are implemented on the shared Files page and
backed by the real services/scans; threshold, sorting and grouping are exercised against actual temp files;
all moves are Recycle Bin only and the last duplicate is explicitly refused. `AGENT_STATE.md` remains
git-ignored/local, as in every card; the committed records carry the evidence. Code commit `270e741`.

## 2026-12-04 — V8-11 Apps v2 (hub · Deep uninstall · app details · App updates spike)

| Step | Evidence | Result |
|---|---|---|
| Hub | `AppsViewModel`/`AppsView.xaml` now route to Process management (`{n} running` from the real `IProcessService` list, system/protected filtered), Deep uninstall, Microsoft Store (`ms-windows-store:`), Startup apps, Debloat (Visibility bound to `IsDebloatEnabled`) and App updates | no old all-in-one sections remain on the hub; Startup, Process, Store and Debloat keep their existing destinations |
| Deep uninstall | `DeepUninstallViewModel` reads `IInstalledAppService.GetInstalledAppsAsync`, filters by name/publisher/path, sorts through `InstalledAppOrdering` by size/install date/last used, shows size and real install date, and keeps the existing `UninstallAsync` bounded wait followed by `IAppLeftoverScanner.ScanLeftoversAsync`; manual leftover scan, Recycle-Bin cleanup and registry backup commands are preserved | `InstalledAppService` now reads `InstallDate` (`yyyyMMdd`, parsed by a public tested helper) and `DisplayIcon`; no sample app rows exist |
| App details (AP-04) | Inline sheet binds `DetailsName`, publisher, `AppSignatureService.Inspect(DisplayIcon)`, install path, size, install date, matching `StartupApp` entries, last-used text, real `AppIconLoader` executable icon, and Open folder / Scan leftovers / Uninstall / Close actions | signature reader uses real Authenticode file data; icon reader extracts the real associated icon and returns null rather than a fake placeholder |
| App updates (AP-03) | `WingetAppUpdateService` runs `winget --version` then `winget upgrade --include-unknown --disable-interactivity` read-only; `WingetOutputParser` reads the real table columns and footer; `WingetArguments.Upgrade` builds `upgrade --id <id> --exact --disable-interactivity`; updates run one package at a time only after `IUserConfirmationService` approves the ticked list; no auto-update path exists | absent/failed/unparseable winget becomes `AppUpdateScanResult.Unavailable` with a reason; a real `winget` run on this PC returned 19 updates and the focused test accepts a real available list or an honest unavailable result |
| Routing/registration | `PageKeys.DeepUninstall`/`AppUpdates`, App.xaml templates, MainViewModel pages and palette routes, FeatureSurfaces, FeatureWindowService and DI all register the two pages; `MainWindow.GetPageView` also gained the previously missing Startup, Files and Disk analysis cases so prewarm cannot throw | page, palette, Pop-out and idle-prewarm paths share the same view models/views |
| Tests | new `AppUpdateTests` (5) and `DeepUninstallTests` (4), plus the existing 662 | **671 passed, 0 failed**; parser fixture is captured from the real `winget upgrade` output; registry sort test reads the actual Uninstall inventory; signature test reads a real embedded-signed executable and a real unsigned assembly; icon path test uses a real system executable; update orchestration test proves zero update calls before confirmation and exactly the ticked ID after |
| Gates | solution build, full test project, XAML lint, contrast, IconGen | build **0 warnings / 0 errors** with `-p:NoWarn=NU1900`; **671 passed**; lint **290 literals / 11 files** (baseline 351); contrast **OK both themes**; **113 icons / 213 geometries** (unchanged) |
| Not checked | live runtime and visuals | no local usage tracker exists yet (V8-21c), so last-used is unavailable and the Rarely-used filter is disabled rather than fabricated; no live uninstall, leftover clean or winget update was executed; no 360/460/640/1280 Light/Dark captures, keyboard traversal, motion smoothness or non-125 % DPI evidence |

**V8-11 acceptance:** AP-01…AP-04 are implemented on the real registry, Store, startup, signature,
icon and winget paths; the 9 new tests exercise the production parser/order/signature logic and the
confirmation gate, and every gate is green. `AGENT_STATE.md` remains git-ignored/local, as in every
card; the committed records carry the evidence. Code commits `758e4bd` and `1271df1` (registry icon-index normalization before signature inspection). The usage-tracker dependency
(last used / Rarely used) is explicitly open for V8-21c, not simulated.

## 2026-12-04 — V8-12 AI Tools v2, local tools and Circle to Act

| Step | Evidence | Result |
|---|---|---|
| O11 page | `ToolboxView` is now **AI Toolbox**: a **Tools settings** expander with a recorded `Ctrl+Alt+Shift+Y` shortcut box, clear ×, info tooltip, reserved `Ctrl+Shift+A` rejection, **Show the text selection toolbar** default off, **Show toolbar on the desktop**, **Edit toolbar ›** (opens the existing desktop-toolbar editor) and **Restore hidden tools** | the expander is bound to `ToolboxViewModel`; shortcut history is persisted in `AppSettings.CircleToActShortcut` |
| Grid and actions | Category chips **All · Capture · Text · Convert · System · Web**; the grid uses `AiToolFilter.Filter` and a real `UniformGrid` whose columns move 3 → 4 → 5 → 6 with content width; every tile is Icon3D + title + category and carries a right-click **Pin to toolbar / unpin** and **Hide** menu | pin/hide are persisted in `PinnedAiToolIds`/`HiddenAiToolIds`; pinned tools render in the floating toolbar and can open either the service-launched tool or the local tool window |
| Existing tools kept | Circle to Act, Translate, OCR text & table, Screenshot folder, Captions, Notepad, Quick links, Translator, Currency converter, Weather, Image search, Calendar and Calculator remain in the catalog; Screenshot, recorder, Task Manager, calculator and DNS flush remain real launches | browser tools show a browser fallback and state that no provider key is configured; no provider key is fabricated |
| File hash checker | `FileHashService` reads one real file stream and returns SHA-256, SHA-1 and MD5; pasted values are normalized for spaces, tabs and `0x` and compared case-insensitively | test `File_hash_reads_a_real_file_and_compares_case_insensitively` computes the known SHA-256 of `hello` |
| Image resize & convert | `ImageResizeService` reads a real image, scales only down to the requested max side, preserves aspect ratio, writes a new PNG/JPG/BMP and refuses an existing output or the source path | real 100×50 bitmap becomes 40×20, source survives, second run says the output already exists; WebP is reported unsupported rather than silently converted |
| Unit converter | Offline tables for length, mass, temperature, data size and speed; temperature uses explicit C/F/K formulas | tests cover 1.5 km = 1500 m, 2 GB = 2048 MB, 100 °C = 212 °F and 32 °F = 0 °C |
| Text cleaner and clipboard history | Text cleaner removes real line breaks/spaces and applies Keep/lower/UPPER/Title case; clipboard history opens `ms-settings:clipboard` and never monitors the clipboard | test covers a real multi-line string; no clipboard listener exists |
| Color picker | Reuses a full-screen region overlay; for color mode a click reads the source pixel and produces HEX, RGB and HSL with a swatch and copy action | `ColorFormats` is unit-tested; the overlay is a real WPF window over a GDI screen capture |
| Focus timer | One `FocusTimerService` is shared by the local-tool window and a **Focus** pill in the floating toolbar; it supports start/pause/reset, updates every second, and completion readout respects `IQuietModeService` | the quiet-mode branch is explicit; no sound/toast is invented |
| Circle to Act / OCR | The Home strip now opens **Circle to Act**; the shared region overlay captures a drag, the local window previews it and `OcrService` runs the installed `Windows.Media.Ocr` engine through a fixed PowerShell script with the image path as a typed argument | real generated-bitmap test passes and recognizes `FPM OCR TEST 123`; OCR unavailability is reported with the engine/script reason |
| Providers / unavailable capabilities | Translate, Translator, Currency, Weather and Image search open browser fallbacks and say no provider key is configured; no key/DPAPI UI exists in this build. QR/barcode is not shown because no decoder package was added; the card permits an unshown tool. | no sample data or fake provider response is produced |
| Routing/DI | `AiToolWindowViewModel` is transient; `IAiToolWindowService` keeps one local-tool window and focuses it when another tool is selected; `ToolboxViewModel`, `HomeViewModel` and `FloatingToolbarViewModel` use the same service | existing page key `Toolbox`, nav, palette and Home routes remain; no duplicate page/view model was added |
| Tests | `AiToolTests` (9): shortcut rules, unit factors/temperature, text cleanup, color formatting, real file hashing, real image resize/never-overwrite, real Windows OCR, catalog coverage/no QR, and real category/hidden filtering | **680 passed, 0 failed** (671 before + 9) |
| Gates | solution build, full test project, XAML lint, contrast, IconGen | build **0 warnings / 0 errors** with `-p:NoWarn=NU1900`; lint **290 literals / 11 files** (baseline 351); contrast **OK both themes**; **113 icons / 213 geometries** unchanged |
| Not checked | runtime and visuals | the page, tool window, region overlay and toolbar were not driven in a running app; no 360/460/640/1280 Light/Dark captures, keyboard traversal, motion smoothness or non-125 % DPI evidence. QR, provider-key DPAPI storage, the global hotkey (V8-21c) and a real text-selection toolbar surface remain open. |

**V8-12 acceptance:** the O11 AI Toolbox and every local tool named in §9 that can work offline are
implemented on real services; OCR is verified against a generated bitmap and the Circle to Act capture
path is wired end to end. Unavailable capabilities are not fabricated: QR is omitted, provider tools use
the honest browser fallback, and the global-hotkey/selection-toolbar surfaces remain for their later
cards. `AGENT_STATE.md` stays git-ignored/local as in every card. Code commit `a02da69`.

## 2026-12-04 — V8-13a Toolbar pill redesign

| Step | Evidence | Result |
|---|---|---|
| Pill layout | `FloatingToolbarWindow.xaml` now opens with a grip bar, 44 px memory ring, stacked upload/download metric lines, divider and ellipsis affordance | ring and compact controls replace the older separate RAM/Boost/sensor row |
| Ring | `ToolbarRing` draws the live `LoadPercent` arc and inherits `PrimaryBoostCommand`; `ToolbarRingGeometry` keeps the arc math in Core | 4 ring geometry tests cover 0/25/50/full/clamped/negative values |
| Tooltip | `FloatingToolbarViewModel.ToolbarTooltip` carries memory, free memory, upload/download and last-update text | hover/source data comes from the live sampler, not a placeholder |
| Meter order | toolbar rows show upload as the first line and download as the second, tabular; ellipsis opens the existing quick-tools drawer | the existing Screenshot/Notepad/Calculator/Task/Quick Links/Open/Focus/pinned-tool actions remain |
| AI Toolbox integration | `ToolboxView.xaml` was normalized with automation names/help text on tool cards | partial V8-13a UI accessibility repair remains in scope |
| Tests/gates | ring tests, full suite, build, XAML lint, contrast, IconGen | build **0 warnings / 0 errors** with `-p:NoWarn=NU1900`; **684 passed**; lint **287 literals / 11 files**; contrast OK both themes; 113/213 icons |
| Not checked | live toolbar capture, ring-to-Boost click in a toolbar-only process, Light/Dark 360/460/640/1280 matrix, motion and left/right vertical expanded shell | those owner-runtime checks remain open |

**V8-13a acceptance:** the redesigned pill structure and ring-to-Boost binding are implemented and
unit-tested. Runtime evidence was added on 2026-12-05 (see the dedicated section below); vertical
docking continues in V8-13b.

## 2026-12-04 — V8-13b Vertical edge dock

| Step | Evidence | Result |
|---|---|---|
| Orientation | `DockMath.IsVertical` distinguishes left/right from top/bottom/none | 1 focused test; 685 tests overall |
| Expanded shell | `FloatingToolbarWindow.xaml` adds a 66×178 vertical shell with grip, ring, upload/download lines, divider and ellipsis affordance | left/right expansions switch to the vertical shell |
| Horizontal edge | top/bottom expansions continue to use the horizontal `CompactShell` | no forced vertical layout on top/bottom |
| Collapse/undock/reset | `ShowDockTab`, `Undock` and reset collapse both shell variants and restore the horizontal shell | existing 32 px strip and hover/collapse timers remain |
| Gates | build, tests, lint, contrast, IconGen | 0 warnings / 0 errors with NU1900 suppressed; 685 passed; lint 289; contrast OK; 113/213 icons |
| Not checked | live left/right captures, 40% tuck visual, hover/slide timing and fullscreen hide | owner-runtime toolbar evidence remains open |

**V8-13b acceptance:** the left/right vertical shell and top/bottom horizontal rule are implemented.
Live dock/capture/fullscreen evidence remains open.

## 2026-12-04 — V8-13c Toolbar editor

| Step | Evidence | Result |
|---|---|---|
| Layout rules | `ToolbarLayoutRules` limits enabled non-RAM metric lines to 3 and builds the RAM-ring preview | 1 focused preview/limit test; 686 tests overall |
| Editor | `ToolboxViewModel` refreshes a live preview and exposes unavailable CPU/GPU/disk/network/sensor entries as disabled rows | no unsupported metric claims a live reading |
| Flyout | `FloatingToolbarViewModel.OpenToolbarEditorCommand` opens FPM at Toolbox and opens the editor expander; Hide uses the existing host and saves the setting | ellipsis now exposes Edit toolbar and Hide |
| Persistence | existing `ToolboxLayoutService` keeps versioned JSON, reorder, reset and export/import | existing migration/round-trip tests remain green |
| Gates | build, tests, lint, contrast, IconGen | 0 warnings / 0 errors with NU1900 suppressed; 686 passed; lint 289; contrast OK; 113/213 icons |
| Not checked | live reorder/restart, ellipsis-to-editor navigation, preview visual and toolbar-only layout refresh | owner-runtime toolbar evidence remains open |

**V8-13c acceptance:** editor rules, preview, unavailable states and flyout routes are implemented.
Live reorder/editor/runtime evidence remains open.

## 2026-12-04 — V8-13d Virtual-desktop runbook

| Step | Evidence | Result |
|---|---|---|
| Runbook | `docs/dev/VIRTUAL_DESKTOP_TEST.md` defines three desktops, two monitors, four settings phases, required surfaces and exact pass/failure fields | prepared; no PASS claimed |
| Feature windows | `FeatureWindow` now starts the existing `DesktopFollowLoop` with the same `MainWindowFollowDesktops` setting and disposes it on close | settings-off stays, settings-on follows, focused windows do not activate on move |
| Ledger | `docs/readiness/ACCEPTANCE_RUNS.md` AR-10 links the runbook and remains BLOCKED pending the owner run | unit tests and COM activation remain insufficient evidence |
| Gates | solution build, tests, lint, contrast, IconGen | rerun after the feature-window follower change |
| Not checked | three-desktop/two-monitor switching and feature-window movement | owner-machine runtime evidence remains open |

## 2026-12-04 — V8-14a Protection rows

| Step | Evidence | Result |
|---|---|---|
| Reference rows | `ProtectionView.xaml` uses full-width Virus & threat, Windows Update and protection-tool rows | existing popup, hosts, network and speed-test tools remain on the page |
| Status banner | `ProtectionViewModel` names "Your PC is protected" or "1 item needs attention" and names Defender or Windows Update in the detail | Fix button refreshes or opens the relevant Windows settings |
| Quick scan | `INetworkDiagnosticsService` and `NetworkDiagnosticsService` add Start and `Stop-MpScan` cancel operations | progress is real request state; cancellation calls Windows Defender, not a fake UI-only timer |
| Scan history | the VM keeps the last five start/cancel results | no scan result or progress is fabricated |
| Tests | banner attention and quick-scan start/cancel history tests | 688 tests passed |
| Gates | build, tests, lint, contrast, IconGen | 0 warnings / 0 errors with NU1900 suppressed; 688 passed; lint 289; contrast OK; 113/213 icons |
| Not checked | live Defender scan/cancel, Windows Security/Update launch, 360/460/640/1280 and Light/Dark captures | runtime owner evidence remains open |

**V8-14a acceptance:** the real status banner, row layout and quick-scan start/cancel/report paths
are implemented and unit-tested. Live protection actions and captures remain open.

## 2026-12-04 — V8-14b Typed troubleshooting helper commands

| Step | Evidence | Result |
|---|---|---|
| Protocol | `HelperCommand` adds `RunSfc`, `RunDism`, `RestartService` and `ChkdskScan`; `HelperRequest.Troubleshoot` carries only typed action/service/volume fields | no executable, path or free-form command field is accepted |
| Validator | `TroubleshootCommandValidator` allow-lists SFC VerifyOnly/ScanNow, DISM ScanHealth/RestoreHealth, audiosrv/bthserv/spooler/wuauserv/bits, and one-letter drive volumes | unknown SFC/DISM values, services and volumes are refused |
| Helper dispatch | `FPM.Helper.exe` dispatches fixed `sfc.exe`, `dism.exe`, ServiceController and `chkdsk.exe /scan` operations | helper never interpolates user text into a command line |
| Elevation client | `IElevationService.RunTroubleshootAsync` sends the typed request over the existing random named pipe | existing UAC declined/missing-helper behavior remains |
| Tests | allow-list acceptance/rejection tests plus existing elevated-helper cleanup tests | 690 tests passed |
| Gates | build, tests, lint, contrast, IconGen | 0 warnings / 0 errors with NU1900 suppressed; 690 passed; lint 289; contrast OK; 113/213 icons |
| Not checked | live UAC, SFC/DISM/CHKDSK execution, service restart and command output | owner elevated runtime remains open |

**V8-14b acceptance:** the closed helper command protocol and argument refusal tests are implemented.
Live elevated execution remains owner-runtime evidence.

## 2026-12-04 — V8-14c Troubleshoot page

| Step | Evidence | Result |
|---|---|---|
| Page | `TroubleshootViewModel`/`TroubleshootView` provide category pills, real fix cards, selected-fix preview and confirm/cancel | no free-form command or script entry |
| Runner | `TroubleshootService` uses existing network/repair/readiness services or `IElevationService.RunTroubleshootAsync` | every elevated fix carries a typed helper command/request |
| Safety | confirmation is required before execution; declined UAC maps to `SKIPPED_ELEVATION`; app logger records id/result | no silent retry or fake success |
| Routing | `PageKeys.Troubleshoot`, MainViewModel, palette, Protection card, App.xaml and `FeatureSurfaces.Troubleshoot` route/page/pop-out | all surfaces share one view model |
| Tests | catalog/no-free-form and confirmation/declined elevation tests | 693 tests passed |
| Gates | build, tests, lint, contrast, IconGen | 0 warnings / 0 errors; 693 passed; lint 289; contrast OK; 113/213 icons |
| Not checked | live UAC decline, elevated fixes, verify output and runtime captures | owner elevated evidence remains open |

**V8-14c acceptance:** the Troubleshoot page and typed runner flow are implemented and unit-tested.
Live elevated execution and verification remain open.

## 2026-12-05 — V8-13a runtime acceptance and V8-12 accessibility/runtime follow-up

| Step | Evidence | Result |
|---|---|---|
| Startup/build | clean HEAD `a370fe6` build `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900`; full `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **0 warnings / 0 errors**; **693 passed, 0 failed**. First dev launch exposed a real prewarm crash: `System.InvalidOperationException: No view is registered for TroubleshootViewModel.` `MainWindow.GetPageView` had no Troubleshoot case. Added `TroubleshootViewModel => new TroubleshootView()` in `b338771` and relaunched successfully. |
| Gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | lint **289 literals / 11 files** (baseline not raised); contrast **OK every documented pair in both themes**; **113 icons / 213 geometries up to date** |
| Pill | `FPM - Toolbar` UIA: `rect=100,375,223,83`, DPI 120; capture `artifacts/v8-13a/final-pill-light.png` and `final-pill-dark.png` | **223×83 px = 178×66 DIP**, grip visible, live ring 30–37 %, stacked ↑/↓ lines, divider and `…`. The Light and Dark images were inspected after the final build. |
| Drawer | Quick tools invoked; toolbar `rect=100,375,223,289`; captures `final-drawer-light.png`, `final-drawer-dark.png` | Drawer expands to **223×289 px**; Shot, Note, Calc, Task, Links, Open, Edit toolbar, Hide and Focus render. Existing actions remain; no tile was removed. |
| Home strip | Home selected, content pane scrolled to 55 %, main window placed at 900×760; captures `final-home-strip-light.png`, `final-home-strip-dark.png` | The **Circle to Act** strip is visible with icon, title, shortcut badge and **Capture**; the Health-score section starts below it. The strip was reached through the real Home scroll pane, not a static image. |
| Circle tool | Home **Capture** invoked; Circle window UIA shows **Capture region**, preview and **Copy text**; captures `final-circle-tool-light.png`, `final-circle-tool-dark.png` | The window opens from the Home strip. Its OCR tab, capture button and copy action are present; the Light and Dark captures were inspected. The first Dark capture showed a white default WPF tab body with unreadable selected tab; `AiToolWindow` now binds `TabControl` colours and supplies a themed `TabItem` header template (`b338771`), and the re-capture is readable in both themes. |
| Region overlay | **Capture region** invoked; UIA hint `Drag a region to read its text. Esc cancels.`; capture `final-region-overlay-light.png` | The real overlay opened over the frozen screen with its hint and was closed through the window pattern (no synthetic keyboard input). |
| Accessibility item | `ToolboxView` tool cards expose `AutomationProperties.Name`/`HelpText`; UIA on the running build returned Name + HelpText for every tool card, e.g. `Circle to Act / Capture a region, read its text and copy the result.` and `File hash checker / Verify SHA-256, SHA-1 and MD5 against a pasted value.` Full dump: `artifacts/v8-13a/toolbox-a11y.txt` | The V8-12 accessibility item is complete in the **built output**, not only the source; no automation-name fallback/`ToString()` was announced on the cards. |
| Toolbar-only Boost | final build copied to a temporary portable root; `FPM.exe --portable --toolbar-only --theme light`; UIA windows list had **only** `FPM - Toolbar`; ring invokes `Boost from memory ring`; portable log copied to `artifacts/v8-13a/portable-boost-log.txt` | **Main window absent.** Log: `Toolbar-only mode started (requested on the command line); pid 26884`; at 18:00:35 `Boost (Manual): 108 working sets trimmed, available 21775011840 -> 23112028160 bytes, 1658256 bytes of temp removed.` The ring Boost path is proven in toolbar-only mode. Capture `final-portable-pill-light.png`. |
| Cleanup | dev/portable processes exited with `--exit`; no `FPM.exe` remained; temporary portable copy/log kept only for evidence | no owner-started toolbar was closed; no process was killed without checking ownership |
| Not checked | visual/runtime matrix | no 360/460/640/1280 × Light/Dark matrix, keyboard-only traversal, reduced-motion run, non-125 % DPI, vertical dock tuck/slide-out, fullscreen hide or the 3-desktop/2-monitor owner run (V8-13d). No claim is made for those. |

**V8-13a acceptance:** the pill redesign is complete and runtime-verified, not just unit-tested; all
gates above were re-run on commit `a370fe6`. The
ring runs Boost with no main window present, the drawer and Home strip are captured from the final
build, and all gates are green at or below the recorded ceilings. Code commit `26cfde7`; runtime
fixes `b338771`.

**V8-12 follow-up acceptance:** the accessibility item requested for the tool cards is complete, and
the Circle tool/Home strip/region overlay were exercised in a running app in both themes. The card's
remaining open items (QR package, provider-key DPAPI, global hotkey, real selection toolbar) and the
full responsive/DPI matrix are unchanged and are not claimed.

## 2026-12-05 — V8-15 Restore v2 acceptance

| Step | Evidence | Result |
|---|---|---|
| Startup/build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900`; full test project | **0 warnings / 0 errors**; **700 passed, 0 failed**. The first live launch exposed the preserved checkpoint's missing `RestoreViewModel` view mapping; `MainWindow.GetPageView` now returns `new RestoreView()` and the relaunch stayed up. |
| Drift | Restore page selected from the rail at 1400×1050; UIA dump shows the heading, recommendation, `Manual reset`, seven measured rows and current/baseline values | The first read captured and saved a baseline; the next read said `No default-setting drift from the accepted baseline.` Browser/PDF/image/mail, proxy, 215 startup entries and hosts were measured from real values; Explorer/taskbar was disabled with its no-journal reason. |
| Timeline | `Undo and recovery` tab clicked; UIA dump | 19 real quarantine entries with sizes, dates and enabled **Restore**; both type and date ComboBoxes rendered. This profile had no Debloat/Android/startup-journal/hosts/restore-point entries; those are covered by new unit tests. |
| Restore points | Restore card read at runtime | Non-elevated WMI returned `Access denied`; the page states an administrator is required and keeps **Open System Protection** / **Open System Restore**. It does not claim zero points. |
| Gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | lint **289 / 11**; contrast **OK both themes**; **113 icons / 213 geometries**. |
| Not checked | live UAC/list | Creating a restore point was not pressed (UAC); the elevated restore-point list, live Android/startup/hosts/restore-point rows, Dark page render and keyboard traversal remain unverified. |

**V8-15 acceptance:** the default-settings drift, combined undo timeline, filters and restore-point
confirmation are implemented and the page was exercised in the built app. Code commit `68a2790`
continues checkpoint `2b6e691`; all gates are green at the recorded ceilings.

## 2026-12-05 — V8-16 Agents v2 acceptance

| Step | Evidence | Result |
|---|---|---|
| Startup/build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900`; full test project `--no-build` | **0 warnings / 0 errors**; **712 passed, 0 failed**. The app started on the final tree after the Sandbox service gained its elevation dependency. |
| Agent page | UIA named the page, title, `Preview` pill and each row; PrintWindow capture `artifacts/v8-16/agents-light-top.png` and `agents-dark-top.png` | The live page measured **3 installed · 2 running · 408.57–409.29 MB in supported caches** across the captures. Rows were Antigravity 2.33.0 (not running, 1.1 MB), Freebuff 0.0.208.0 (6 processes, 212.26–212.82 MB) and VS Code 1.149.0 (12 processes, 195.2–195.44 MB); no startup entry was reported. |
| Sandbox state | `SandboxPolicy` + UIA on the built app | This PC is **Windows 11 Home (`EditionID=Core`)**. The card says `Not available on Windows Home` and `FPM will not pretend to deploy one`; the create action is disabled and no `.wsb` was written. `Open Windows Features` and `Sandbox folder` remain available. |
| Helper enable | `HelperCommand.EnableSandboxFeature` fixed DISM arguments, confirmation in the view model and a new unit test | The typed, confirmed path is covered by **712 tests**. No UAC prompt was pressed, so elevated execution remains owner evidence. |
| Detected agents & IDEs | `IAiToolDiscoveryService` read-only pass over the fixed ten-app catalog | Only installed apps appear; each row has version, running state, supported cache, startup state, a gated **Run in sandbox** and **Clean cache**. No agent config, token or chat was read. |
| Footprint | UIA dump `artifacts/v8-16/agents-uia.txt`; captures `agents-light-footprint.png`, `agents-dark-top.png` | **0 startup items · 5 folders · 5 listening ports · 1.22 GB**. Folders were Antigravity data 835.93 MB, Freebuff cache 212.67 MB, VS Code cache 195.2 MB, Antigravity cache 1.1 MB and Freebuff data 592.87 KB; paths were redacted to `%USERPROFILE%`. Ports were TCP 55003 (Code PID 3060), 55034 (Code PID 15180) and 61804/62341/62342 (Freebuff PID 7344). |
| Accessibility | UIA dump `artifacts/v8-16/agents-uia.txt` | The agent DataItems were named `Antigravity`, `Freebuff`, `Visual Studio Code`, and each folder row announced its agent, kind, size and redacted path. No CLR type name was announced. |
| Cache handoff | **Clean cache** on Freebuff invoked; capture `artifacts/v8-16/deep-cleanup-agent-filter.png` | The existing Deep cleanup window opened with `Filtered to Freebuff: 1 measured cache row(s), 25.95 MB` and row `#9 Freebuff caches · Safe` (230 files, 5 subfolders). Nothing was deleted; the scan and confirmation remain in that window. |
| Gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | lint **289 literals / 11 files**; contrast **OK every documented pair in both themes**; **113 icons / 213 geometries up to date**. |
| Not checked | live non-Home sandbox launch, helper UAC, export dialog, 360/460/640/1280 × Light/Dark matrix, keyboard traversal, reduced motion, non-125 % DPI | The Home edition cannot run Windows Sandbox, so creation/launch is not claimed. The helper enable path was not exercised against UAC. |
| Final-tree recheck | Committed build started again, Agents selected, UIA dump `artifacts/v8-16/agents-uia-final.txt`, capture `agents-light-top.png` | The committed page still rendered **3 installed · 2 running · 409.29 MB** with the same three DataItems and `Not available on Windows Home`. The dev instance was stopped with `--exit`, no owner process was killed, and the tree stayed clean. |

**V8-16 acceptance:** Agents v2 is implemented to §12 and observed on the built app. Code commit
`0c74d1b`. All gates above are green at the recorded ceilings. The earlier probe with generic
`PCManager.Core.Agents.*` DataItem names was repaired with container `AutomationProperties.Name`
setters before the final captures.

## 2026-12-06 — V8-17 Debloat feature gate acceptance

| Step | Evidence | Result |
|---|---|---|
| Startup/build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900`; full test project `--no-build` | **0 warnings / 0 errors**; **715 passed, 0 failed** (3 new gate tests). |
| Default-off test | `DebloatFeatureGateTests` over `new AppSettings()` | Windows and Android flags, both explainer flags, `IsEnabled` and `IsAnyEnabled` are all false. |
| CLI refusal | `FPM.exe --debloat` from the built output after an off-state launch | stdout `FPM debloat engine`; stderr `Refused: Windows debloat is turned off in Settings → Features.`; **exit code 3** (`CLI_EXIT:3`). |
| Off-state UIA | dev app at 1400×820 logical / 125 % DPI; UIA dumps `artifacts/v8-17-off-uia.txt`, `v8-17-off-apps-uia.txt`, `v8-17-off-palette-uia.txt`, `v8-17-final-off-uia.txt` | No Debloat `ListItem` in the rail; Apps hub had **no Debloat row**; the open command palette had **no Debloat entry**. No owner process or setting was changed by the probe. |
| Features explainer | Settings → Features; UIA toggle on **Windows debloat** then dump `v8-17-explainer-uia.txt` | The checkbox reverted to Off and the inline **Before you turn on Windows debloat** panel appeared with the scope/risk/undo/restore-point text and **Turn on Windows debloat** / **Cancel Windows debloat**. Invoking **Turn on** persisted `WindowsDebloatEnabled=true`, `WindowsDebloatExplainerSeen=true`. |
| Windows-only state | UIA `v8-17-on-uia.txt`, `v8-17-debloat-tabs-uia.txt`, `v8-17-on-apps-uia.txt` | Rail gained **Debloat**; an Apps hub row and a palette entry appeared. On the Debloat page only **Windows tab** and **Apps tab** were present; **Android tab** was absent. Rail order read `... Storage, Apps, Debloat, Deep uninstall ...`. |
| Both on | Settings **Android debloat** → explainer → **Turn on**; UIA `v8-17-both-tabs-uia.txt` | **Windows tab**, **Apps tab** and **Android tab** were all present. |
| Android-only | Windows toggled Off while Android stayed On; UIA `v8-17-android-only-uia.txt` | Only **Android tab** remained; the page opened on Android content and showed the honest `ADB status: NoDevice - No Android device is connected.` state. |
| Off again | Android toggled Off; UIA `v8-17-off-again-uia.txt`, `v8-17-final-off-uia.txt` | Both status flags read Off; the Debloat rail item disappeared again; dev settings were restored to both off with explainer flags false, and the app was stopped with `--dev --exit` (no `FPM.exe` remained). |
| Gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | lint **289 literals / 11 files** (baseline not raised); contrast **OK every documented pair in both themes**; **113 icons / 213 geometries up to date**. |
| Not checked | live debloat apply/UAC, live Android device action, Light/Dark screenshot matrix, keyboard traversal, non-125 % DPI | The gate only reveals existing pages; no registry, service, app or device action was run. No screenshot claim is made for this card. |

**V8-17 acceptance:** both debloat modules are off and hidden by default, the one-time explainer
and explicit **Turn on** are live, the CLI and every off-state surface refuse/omit Debloat, and the
enabled rail/tabs follow the Windows/Android flags. Code commit `bba062e`; all gates above are green
at the recorded ceilings.

## 2026-12-06 — V8-18 Settings v2 + About acceptance

| Step | Evidence | Result |
|---|---|---|
| Startup/build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900`; full test project `--no-build` | **0 warnings / 0 errors**; **757 passed, 0 failed** (42 new V8-18 test cases covering the section catalog, search semantics and build identity). |
| Groups | Settings opened from the rail at 125 % DPI; UIA dump `artifacts/v8-18/` capture `settings-light-final2.png` / `settings-dark-final2.png` | Ten named sections rendered with the custom theme-aware chevron and **Reset this section** buttons. General opened with Start with Windows, Restore toolbar at sign-in, Remember last page, Language and Window and launch; Performance, Appearance, Features, Desktop toolbar, Cleanup, Notifications, Privacy & data, Help and About & data followed. |
| Search | UIA ValuePattern set on `Search settings`; live terms `quarantine`, `commit`, `quiet hours`, `restore toolbar at sign-in`, `build date` | `quarantine` showed only Cleanup (Quarantine + Protected paths); `commit` only About & data; `quiet hours` only Notifications; `restore toolbar at sign-in` only General; `build date` only About & data. Clearing the field restored the previous expansion state. The catalog tests cover every control keyword, multi-token matching and the no-match path. |
| Collapse/expand | UIA `ExpandCollapsePattern` on `General settings section` | General collapsed from **489 px to 60 px**, the child controls left the visible tree, and expanding returned the section to **489 px**. |
| Reset | UIA invoked **Reset Notifications settings**; status read back | `Notifications reset to its defaults.` and the quiet-mode status became `Off. FPM notifications are shown at any time.` Other section reset paths are code-covered but were not each exercised live. |
| About | UIA invoked **Open About page** then `PrintWindow` `about-light-final.png` / `about-dark-final.png` | The page showed **FPM DEV · Version 1.0.0**, short commit **4dc4df2**, full commit `4dc4df2f2febc056dfe617d554a1bc22147184ac`, runtime `.NET 8.0.34 · X64 · X64`, **GPL-3.0-or-later**, build date **2026-12-06 19:16**, channel **Debug**, project/notices/releases/report links and the local data paths. |
| Gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | lint **265 literals / 10 files**; baseline re-written down from **289/11**; contrast **OK every documented pair in both themes**; **113 icons / 213 geometries up to date**. |
| Not checked | external links, every reset path, responsive/DPI/keyboard matrix | No link button was pressed (it would launch the browser); only Notifications reset was exercised live; no 360/460/640/1280 matrix, keyboard-only traversal, reduced-motion run or non-125 % DPI check. No system setting was changed by the page inspection beyond the explicit Notifications reset. |

**V8-18 acceptance:** Settings is searchable and grouped with per-section reset, every existing
control has a section and keyword, and About reads the real assembly version/commit/build date.
Code commit `4d44c3e`; all gates above are green at the lowered ratchet.

## 2026-12-06 — V8-19 Guided tour + contextual help acceptance

| Step | Evidence | Result |
|---|---|---|
| Startup/build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900`; full test project `--no-build` | **0 warnings / 0 errors**; **769 passed, 0 failed** (12 new V8-19 cases: nine-step catalog, skip movement, tour state, all 16 page help topics, fallback, changelog parsing/limits and the welcome hand-off). |
| Welcome | First-run dev profile (`OnboardingCompleted=false`), Light and Dark; UIA `Show me around` invoked; captures `onboarding-light.png`, `onboarding-dark.png` | The existing theme/coexistence/toolbar/schedule/privacy page rendered. Its primary action is now **Show me around** with **Skip** beside it; invoking it applied the draft choices, saved once and handed off to the tour. |
| Tour steps | UIA `Next tour step` from the first-run tour; log records every resolved anchor; captures `tour-boost-light.png`, `tour-storage-light.png`, `tour-palette-light.png`, `tour-boost-dark.png` | All nine steps were traversed: Boost, Health check, Deep cleanup, Storage, Process, AI Tools, Restore, Settings → Features and `Ctrl+K`. Each step opened its page and resolved a live anchor (for example Boost `672×307` at `75,129` and the title-bar search `32×24`); the spotlight, ring, step dots and card tracked it. **Finish** closed the overlay and returned to the starting page (Home for this run). |
| Replay and help | Settings → Help expanded; UIA `Take the guided tour again`; UIA `Help for this page`; captures `help-light.png`, `help-dark.png` | Replay started step 1 again from the Settings page. The shell **?** opened the contextual **Settings** sheet with its three short points and Close action in both themes. The same card holds the replay action and the honest manual pin-to-taskbar instructions; no unsupported taskbar API is called. |
| Hidden anchors | Window resized to **450×760** physical (360 DIP compact) and replay invoked; capture `tour-compact-skip-dark.png` | At compact width the five rail anchors are not visible. After the 4th step the tour skipped Storage/Process/AI Tools/Restore/Features and landed on `Ctrl+K` (**step 9 of 9**), proving the missing-anchor path rather than pointing at an off-screen control. |
| What's New | `LastWhatsNewVersion` set to `0.9.0`, app relaunched; sheet opened once; capture `whatsnew-dark.png` | The sheet read the shipped `CHANGELOG.md` (copied into the build output), showed the current Unreleased **Added** entries with headings/details and saved `1.0.0` as seen. Later launches with `1.0.0` did not show it again. The parser is covered for the Unreleased-only block, multi-line bullets, the six-entry limit, 300-character summary limit, missing file and empty text. |
| Accessibility | UIA tree for the tour and sheets | The card exposes its title and description, every step has a distinct **Previous/Next/Skip** name, the dots are named progress, and help items expose their heading/text instead of a record type. Focus moves to the card on open; Tab cycles inside the overlay. No screen-reader session was run. |
| Gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | lint **265 literals / 10 files** (unchanged); contrast **OK every documented pair in both themes**; **113 icons / 213 geometries up to date**. |
| Not checked | keyboard events, screen reader, full matrix | Esc/arrow key delivery and Tab traversal were not sent through a real keyboard; the code paths are present but unverified. No NVDA/Narrator session, no 360/460/640/1280 matrix, no non-125 % DPI pass and no reduced-motion run were performed. Dev settings were restored from the pre-test backup afterwards. |

**V8-19 acceptance:** the welcome screen hands off to a nine-step, skippable and replayable
tour; anchors that are hidden are skipped; page help is available from the persistent shell
header; and What's New reads the shipped changelog once per build. Code commit `987bd3b`; all
recorded gates are green without moving the XAML ratchet.

## 2026-12-06 — V8-20 Tray, notifications, palette and Feedback acceptance

| Step | Evidence | Result |
|---|---|---|
| Startup/build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900`; full test project `--no-build` | **0 warnings / 0 errors**; **780 passed, 0 failed** (11 new V8-20 cases: catalog coverage, notification policy/reset, tray coverage of every page key and feature surface, diagnostic redaction/issue URL, bundle omission and screenshot copy, and the view-model wiring below). |
| Tray catalog | `TrayRoutes.Pages` / `TrayRoutes.Windows` in Core; the test reads every `PageKeys` constant and every `FeatureSurfaces.All` entry | 17 page routes and all 11 feature-window routes exist; Debloat is the only conditional route and remains out while its feature is off. |
| Tray smoke | `FPM.exe --dev --no-splash --theme light --tray-smoke`; log `artifacts/v8-20/tray-smoke.txt` | The shell hid, then every leaf was invoked through the menu's `PerformClick`. All **16 visible page routes** matched (`Memory (Process tab)` resolved to `process`; `Debloat` logged absent because it was off), and all **11 window routes** logged `open=True`, ending with `route audit complete`. No real pointer was used and the shell balloon was not captured. |
| Palette | Built-output UIA: **Search**, `Command palette search` set to `Feedback`, **Go** invoked; capture `artifacts/v8-20/palette-feedback-light.png` | The result was **Navigate to Feedback** and invoking it produced `Home > Feedback`. This is the same page route the palette command calls; only the Feedback entry was exercised live. |
| Feedback page | UIA set `Feedback summary` and `Feedback description`, then invoked **Create local feedback bundle**; captures `feedback-light.png`, `feedback-dark.png`, `feedback-bundle-light.png` | The page rendered the form, screenshot picker, diagnostic preview and send actions in both themes. The bundle `feedback-20261206-205740.md` was written under `%LOCALAPPDATA%\FPM-dev\feedback`, its **Redacted diagnostic summary** section was non-empty, and it matched the preview. The first live bundle was empty in that section because `FeedbackViewModel` kept only the preview and passed an empty field to Save/OpenIssue; `RefreshDiagnostics` now assigns both and a view-model test guards it. Nothing was uploaded and the issue button was not pressed. |
| Notifications UI | Settings → Notifications expanded, scrolled and captured Light (`notifications-light.png`) and Dark (`notifications-dark.png`) | **Notification types** showed **Boost results**, **Health check results** and **Cleanup results** with switches; **Quiet mode** showed Enable, From/To, Apply, the full-screen preference and Refresh status. The three types are the only real producers; no scan, drift, update or other fake group was added. |
| Notification policy | Real health checks run with `--health-smoke`; log `artifacts/v8-20/notification-log.txt` | Enabled and quiet-off: `Notification 'Health check results' shown.` Type off: `held: that notification type is turned off.` Type on with quiet hours 20:00–23:00: `held: quiet hours are active.` The policy is also unit-tested for full-screen suppression. |
| Gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | lint **265 literals / 10 files** (unchanged, no new hard-coded literals above baseline); contrast **OK every documented pair in both themes**; **113 icons / 213 geometries up to date**. The primary display was **120 DPI (125 %)**. |
| Not checked | tray/balloon, other producers, issue button, responsive matrix | Windows owns the balloon, so no shell-notification screenshot is claimed; the tray was driven through `PerformClick`, not a real mouse. Boost and cleanup producers call the same service but were not triggered live (cleanup would run a destructive flow). **Open GitHub issue** was not pressed, so no external browser was opened; its title/body/URL and redaction are unit-tested. No real keyboard events, screen-reader session, 360/460/640/1280 matrix, reduced-motion run or non-125 % DPI pass was performed. Dev settings were restored from the pre-test backup and no `FPM.exe` remained. |

**V8-20 acceptance:** every in-app page and every feature window has a tray route, and the
palette reaches the new Feedback page; notification groups map only to real producers, respect
per-type switches and quiet mode, and log every held reason; Feedback writes a local redacted
bundle and prepares a pre-filled issue without uploading. Code commit `427c2bd`; all recorded
gates are green without moving the XAML ratchet.

## 2026-12-07 — V8-21 Visual/accessibility QA matrix acceptance

| Step | Evidence | Result |
|---|---|---|
| Startup/build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900`; full test project `--no-build` | **0 warnings / 0 errors**; **780 passed, 0 failed**. The display remained **120 DPI (125 %)**; no system setting was changed. |
| Capture matrix | `artifacts/v8-21/qa-matrix.ps1`, run per theme; `PrintWindow` at 360/460/640/1280 DIP | **150 captures**: 16 pages × 4 widths × Light/Dark (128) and 11 feature windows × both themes (22), at 450×800, 575×850, 800×1000 and 1600×1000 physical. Contact sheets: `artifacts/v8-21/sheets/page-*.png`, `windows-light.png`, `windows-dark.png`. Debloat was enabled for the Debloat page and the dev settings were restored afterwards. |
| UIA | 86 dumps: pages at 1280 and 360, windows at native size | **27,781 elements**, 26,830 named, 4,725 keyboard-focusable, **441 focusable without a name** (174 List, 168 Button, 86 Pane, 8 Edit), **0 visible named empty bounds**. `artifacts/v8-21/accessibility.csv`. No screen-reader or keyboard-only session was run. |
| Visual defects fixed | 360 DIP review of every page and window; affected pages recaptured after `5a0441d` | Storage `Â·`/`â€º` mojibake corrected. Deep uninstall summary no longer overlaps and its 71-row list is visible (name above size/actions; wrapping buttons). Agents' sandbox card no longer collapses to its illustration. Storage/Apps/Toolbox/Debloat/Settings headers wrap in a constrained icon column; Settings General titles wrap; Toolbox uses 2 columns below 520 px content width; Files trims its summary and wraps its Recycle action; App-update and Deep-uninstall names trim instead of running under the version/size column; Debloat's preset title wraps. |
| Contrast | `tools/contrast-check.ps1` | Every documented pair passes in both themes. Light body **17.72:1**, Dark body **16.27:1**; lowest text **4.51:1** (`App.AccentLabel` on `App.AccentSoft`, Light); lowest non-text **4.29:1** (`App.AccentBar` on `App.Track`, Light, 3:1 target); all six chart series pass 3:1. |
| Gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | lint **265 literals / 10 files**, unchanged; contrast **OK both themes**; **113 icons / 213 geometries up to date**. |
| Not checked | DPI, accessibility session, motion | **DPI 100/150/200 % was not run**: the host is fixed at 120 DPI/125 % and global display scaling is a system-wide owner action. No Narrator/NVDA or keyboard-only traversal was performed; the 441 unnamed focusables are recorded for V8-21b. Live U8 reduced-motion/cleanup dissolve/toast timing and U9 nested-wheel/scroll-retention/back-to-top evidence remain open. No tray click or owner-started toolbar-only window was involved. |

**V8-21 acceptance:** the static visual matrix and UIA/contrast evidence are recorded, the real
360 DIP defects found by the pass are fixed and recaptured, and the remaining limitations are
written down rather than claimed. Code commit `5a0441d`; all gates are green without moving the
XAML ratchet. Full method and open items: `docs/dev/UI_QA_v8.md`.

## 2026-12-07 — V8-21a performance measurement acceptance

| Step | Evidence | Result |
|---|---|---|
| Build/runtime fix | Release build, clean output, `FPM.exe` launch; `c1c410a` | The helper-copy target had injected a stale self-contained `win-x64` helper publish (`hostfxr.dll`, `coreclr.dll`) beside `FPM.exe`; the apphost then ignored the installed .NET 8 and showed the install dialog. The target now copies only the helper's direct output. The rebuilt Release output has **no hostfxr/coreclr** and starts against the installed **.NET 8.0.34**. |
| Conditions | HP Laptop 15-ef2xxx, Ryzen 5 5500U (6C/12T), 32 GB, Radeon; Windows 11 Home; **1920×1080 at 40 Hz**, **120 DPI (125 %)**; Release; `--dev --no-splash`; Light | p50/p95 are reported with conditions. **Cold** means process-cold with a warm OS file cache; a reboot/storage-cold run was not performed. |
| Startup (6 runs) | UIA waits for a visible `FPM DEV`; app log `Shell shown after … from process start` | External **p50 1720.4 ms / p95 1782.2 ms** (cold p50 1768.5 / p95 1782.2; warm p50 1714.9 / p95 1720.4). App-log p50 **1556 ms** / p95 **1629 ms**. Below the **≤ 2.5 s** shell budget; splash was intentionally off. |
| Idle memory (3 runs each) | 15 s after shell, 10 s after toolbar-only | Full shell private **83.5–94.6 MB** (WS 35.9–169.9 MB; one trimmed sample), handles 891–927, threads 36–37. `--toolbar-only` private **54.9–67.8 MB**, WS 126.9–150.0 MB, handles 776–805, threads 30–32. The **< 50 MB tray target is missed** and is logged, not rounded down. |
| Deep cleanup scan (5 runs) | Real read-only scan; log now includes files, bytes and files/s | 129,780 files / 3,521,819,357 bytes every run. First data-cold pass **9,706 ms / 13,370 files/s**; warm four **p50 1,378 ms / p95 1,436 ms**, **90,320–94,366 files/s**. |
| Frame pacing (5 runs) | `PCMANAGER_FRAME_TRACE=1`; probe starts/stops with `IsScanning`; GDI `VREFRESH=40` | p50 **23.0–29.7 ms**, p95 **45.7–67.9 ms**, worst **76.5–127.7 ms**; **10.7–16.9 %** of frames exceeded 1.5 refreshes. The old 16 ms check is not evidenceable on this 40 Hz panel; no 60 fps claim. |
| One-hour soak | Hidden full shell behind `--cleanup-smoke`; initial Deep cleanup window closed at minute ~5; 60 one-minute samples | **Completed 60 min, no crash/restart.** Baseline → final: WS **249.0 → 241.9 MB**, private **162.2 → 140.2 MB**, handles **910 → 942** (range 898–958, transient), threads **30 → 24**. No unbounded growth; details in `artifacts/v8-21a/soak.csv`. The only recurring error is the known admin-gated Restore-point read every 15 min. |
| Gates | Debug/Release build, tests, lint, contrast, IconGen | **0 warnings / 0 errors** both configurations; **780 passed / 0 failed**; lint **265/10**; contrast **OK both**; **113 icons / 213 geometries**. |
| Not checked | 60 Hz/120 Hz, true cold storage, owner splash, real tray click, owner-started toolbar-only | These remain open; no destructive cleanup was run. |

**V8-21a acceptance:** p50/p95 startup, idle, scan and 40 Hz frame results are recorded with
conditions; the helper-runtime blocker found during the run is fixed; the budget misses
(idle tray RAM, scan slow frames) are logged; and the 60-minute soak completed with no crash or
unbounded growth. Code `d10af36`; full method and conditions in `docs/dev/PERFORMANCE_v8.md`.

## 2026-12-08 — V8-21b accessibility and neutral localization (partial)

| Step | Evidence | Result |
|---|---|---|
| Build/test conditions | Debug and Release `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900`; full test project `--no-build` | **0 warnings / 0 errors** in both configurations; **788 passed, 0 failed**. Display **120 DPI (125 %)**, Windows 11 Home. |
| Localization resources | `app/src/PCManager/Properties/Strings.resx`; `Strings.ur.resx` | **1,046** neutral entries; **1,038** referenced by XAML. The Urdu override has **8** navigation keys and leaves the rest on the neutral fallback. No machine translation was invented. |
| XAML localization gate | `tools/lint-i18n.ps1` | **77** XAML files; **1,038** keys resolve; **0** hard-coded user-facing literals. The gate now counts both `{loc:* Key}` markup and `Path=[Ui_*]` bindings. |
| Resource tests | `LocalizationCompletenessTests` | Every referenced key exists and is non-empty; every `Ui_*` key is referenced; duplicate resource names fail; every Urdu key has a non-empty neutral fallback. |
| Runtime switching | `LocalizationTests`; `AppLocalization`; `LocalizedText` | English stays LTR/`en-US`; Urdu selects RTL/`ur-PK`; the singleton indexer raises `PropertyChanged` for all localized bindings and registered automation names, so an open page does not need recreating. |
| Accessible names | `tools/a11y-smoke.ps1`; `AccessibilityNameBehavior` | Home: **152** elements / **38** focusable / **0 unnamed**. Settings: **199** / **69** / **0**. Deep cleanup: **275** / **80** / **0**. |
| Keyboard-only run | Same harness; foreground PID checked before and after every Tab; abort on escape | **100 Tab presses on each surface (300 total)**; **0** left the FPM window; no foreign control recorded. Distinct names reached: Home **25**, Settings **46**, Deep cleanup **37**. The earlier unguarded run that escaped into another app was discarded. |
| High contrast | `--dev --high-contrast`; `Styles/Themes/HighContrast.xaml`; real screen captures | Black/white/yellow/cyan palette inspected at Home 460 and 1280, Settings 460 and 1280, and the Deep cleanup window. Cards, rails, borders, toggles, text and the selection bar remain legible. The owner's Windows setting was not changed. |
| Runtime defects fixed | Reproduced through the built app and UIA | Settings' expander crashed at prewarm because `TemplateBinding` was used for `AutomationProperties.Name`. Localized automation names first used `DynamicResource`, then a custom `Binding`, both rejected by WPF's string property; the final `{loc:Name}` extension returns a string and refreshes registered names. Text values in templates moved to one-way `LocalizedText` bindings because `DynamicResource` was rejected there. Five virtualized cleanup lists, the Home health-factor list, the tip dismiss button and its list container received explicit names. |
| Gates | `tools/lint-xaml.ps1`, `tools/contrast-check.ps1`, `IconGen --check` | XAML lint **265 literals / 10 files**, unchanged; contrast **OK both themes**; **113 icons / 213 geometries** up to date. |
| Code commits | Local only; nothing pushed | Localization/accessibility `0f0a98f`, accessible-name migration `c91d3f3` and `2b953a6`, guarded keyboard harness `b527511`, binding migration `bd0b6ae`, resource-test repair `a9699d4`. |
| Not checked | Narrator speech, Urdu/RTL, other DPI, motion | No real Narrator/NVDA speech session: the evidence is UIA names/help text plus a guarded keyboard run. The owner asked to **skip the language part for now**, so no Urdu RTL mirroring/clipping pass is claimed; the infrastructure and 8-key fallback remain. DPI other than 125 % and live V8-21 motion/scroll evidence remain open. No production cleanup, uninstall or debloat action was run; `--cleanup-smoke` only scanned and displayed its review list. |

**V8-21b status: PARTIAL.** Accessibility metadata, high contrast, the guarded keyboard run, the
neutral resource migration and the localization gate are green. The card's Narrator smoke and
per-page Urdu RTL review are not complete, so the card is not marked DONE. Full method and
limitations: `docs/dev/UI_QA_v8.md`.

## 2026-12-08 — V8-21b code committed and green

| Step | Evidence | Result |
|---|---|---|
| Changed files | `git status --porcelain` | 9 modified: `App.xaml`, `App.xaml.cs`, `Converters.cs`, `AppLocalization.cs`, `Controls.xaml`, `MainWindow.xaml`, `MainWindow.xaml.cs`, `MainViewModel.cs`, `NavigationItem.cs` |
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900` | **Build succeeded; 0 errors; 6 warnings** (all pre-existing NU1900 package-vulnerability network checks, excluded by baseline) |
| Tests | `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **788 passed, 0 failed** |
| XAML lint | `tools/lint-xaml.ps1` | **265 literals / 10 files**; none above baseline; ratchet not raised |
| Contrast | `tools/contrast-check.ps1` | **OK both themes**; lowest text 4.51:1 / lowest non-text 4.29:1 |
| Icons | `dotnet run --project tools/IconGen -- --check` | **113 icons / 213 geometries, up to date** |
| Commit | `git add` + `git commit` (conventional) | V8-21b RTL/text-direction code committed; `AGENT_STATE.md` and `docs/readiness/PROGRESS_LOG.md` updated; not pushed (owner confirmation required per Q-05) |
| Not checked | Narrator/NVDA speech, Urdu RTL per-page review, DPI 100/150/200 %, live motion/scroll | Owner-deferred or environment-limited; recorded open, never claimed |

**V8-21b code: DONE.** The card remains PARTIAL overall only for the owner-deferred runtime items
(Narrator smoke, Urdu RTL per-page review). Next card: V8-21c–d (carried feature sweep +
security/supply chain/VM matrix); V8-21c1 is complete below.

## V8-21b deferred remainder — 2026-12-09

| Step | Evidence | Result |
|---|---|---|
| Urdu/RTL pages | `artifacts/v8-21b/rtl-final3/pages/*-light-{460,1280}.png` | **15 visible pages** at 460/1280; Debloat hidden and skipped. |
| Urdu/RTL windows | `artifacts/v8-21b/rtl-windows-clean/windows/*-light.png` | **11 feature windows**. |
| Urdu/RTL flyouts | `artifacts/v8-21b/rtl-flyouts/` | Palette, help, **tour** at 460/1280; raw toolbar. |
| RTL fixes | code + captures | Tour spotlight mirrored once; Protection subtitle wraps; compact Storage header wraps; duplicate Start label removed; rail **68 DIP / 9.5 px**; Storage Rescan/quarantine names. |
| DPI 100 % | `artifacts/v8-21b/dpi-100/` | **30 captures**, `GetDpiForWindow=96` via Windows DPI virtualization. |
| DPI 125 % | existing matrix + RTL captures | Host 120 DPI. |
| DPI 150/200 % | `artifacts/v8-21b/dpi-test.ps1` | **BLOCKED** — owner must change Windows display scale; `WM_DPICHANGED` left DPI at 120. |
| Reduced motion | `artifacts/v8-21b/motion/` + CSV | Real setting toggled On, Health check opened, Home returned; setting restored Off. |
| Scroll | `artifacts/v8-21b/scroll/scroll-smoke.csv` | 100 % → **Scroll back to top** → 0 %; **55 %** retained after round-trip. |
| A11y | `tools/a11y-smoke.ps1` | Home **154/39/0**, Settings **200/70/0**, Deep cleanup **275/78/0** unnamed; keyboard inside all three. |
| Keyboard fix | `MainWindow.xaml` | `KeyboardNavigation.TabNavigation="Cycle"`; the run had found a real Tab escape. |
| Gates | build/test/lint/contrast/IconGen | Debug+Release **0/0**, **788 tests**, lint **265/10**, i18n **77/1,038/0**, contrast OK, IconGen **113/213**. |
| Human-blocked | not claimed | Narrator/NVDA speech; DPI 150/200 %; subjective visual taste. |

**V8-21b: DONE for code and automation; PARTIAL overall only for the three human-blocked items.**

## 2026-12-09 — V8-21c1 notification centre + undo toasts

| Step | Evidence | Result |
|---|---|---|
| Notification history | `NotificationCenterModels.cs`, `NotificationCenterService.cs` | Newest-first, **50-entry** history persisted through `AppSettings.NotificationHistory`; unread count, mark-all-read and clear. `TrayNotificationService` records each allowed notification before the balloon call. |
| Centre UI | `MainWindow.xaml`, `NotificationCenterViewModel` | Title-bar bell with unread badge, 360 DIP flyout, named rows (`Kind: title. message`), time, empty state, **Mark all read**, **Clear notifications**, **Close notifications**. Opening marks entries read. |
| Undo toast | `UndoToastViewModel`, `StartupPageViewModel` | Bottom **6-second** toast with message, **Undo** and close; Startup toggle now shows it through the existing `RecordUndo`/`UndoCommand` path. One toast at a time; a new action replaces the previous one. |
| Localization | `Strings.resx` | Added **5** neutral keys: Mark all read, Clear notifications, No notifications yet, Close notifications, Notification history; reused Notifications/Undo/Close. |
| Tests | `NotificationCenterTests`, `UndoToastTests` | **6** new tests: newest-first/unread, mark-all-read, clear, read-on-open, undo callback/close, close-drops-callback. Total **794**. |
| Runtime: centre | `artifacts/v8-21c1/notification-smoke.ps1` | Real health check logged `Notification 'Health check results' shown.`; opened bell listed **1 named row** `Health check results: Health check complete. Check complete: Checked 7 of 7 stages.` Capture `notification-center-light.png`; CSV `notification-smoke.csv`. |
| Runtime: toast | `artifacts/v8-21c1/undo-smoke.ps1` + capture | A real OneDrive startup toggle showed `OneDrive will start with Windows.` in the bottom toast; capture `undo-toast-light.png`. The temporary toggle was restored to **Off** and the journal marked undone. The toast Undo was clicked live in the addendum below. |
| Gates | Debug/Release build, tests, lint, contrast, IconGen, a11y | Debug+Release **0 warnings / 0 errors**; **797 passed / 0 failed**; lint **263 literals / 10 files**; i18n **77 files / 1,043 keys / 0 literals**; contrast **OK both themes**; IconGen **113 / 213**. Guarded a11y Home **155/40/0**, Settings **201/71/0**, Deep cleanup **275/78/0**; keyboard inside all three. |
| Not checked | human/limited | Notification-centre Escape/outside close, Urdu/RTL of the new flyout/toast, screen-reader announcement of a new notification. |

**V8-21c1: DONE for code and automation.** The live addendum below clicks Undo, waits for 6 s auto-dismiss, and proves Escape/outside close plus restart persistence.

### V8-21c1 live undo and persistence proof — 2026-12-09

| Step | Evidence | Result |
|---|---|---|
| Persistence source | `NotificationCenterService`, `AppSettings.NotificationHistory` | History and read flags are stored in `%LOCALAPPDATA%\FPM-dev\settings.json`; `Add`, `MarkAllRead` and `Clear` save immediately. |
| Toast close source | `MainWindow.xaml.cs`, `UndoToastViewModel` | Escape and an outside click call `CloseCommand` without `Undo`; the view model logs show/dismiss timestamps in ms. |
| Live Undo | `artifacts/v8-21c1/live-undo-persistence.ps1` | OneDrive Off → On, then live toast **Undo**: UI and StartupApproved state returned to **Off**, toast closed, latest journal entry `Undone=True`. |
| Auto-dismiss | Same probe + app log | `Undo toast auto-dismissed ... (elapsed 6000 ms)`; observed visible **6,529 ms**; OneDrive stayed On, proving no undo. Restored with inline Undo. |
| Escape | Same probe | Real Esc closed the toast; OneDrive stayed On; restored with inline Undo. |
| Outside click | Same probe | Real title-bar click closed the toast; OneDrive stayed On; restored with inline Undo. |
| Restart: unread | Same probe | Health-check notification showed badge **1**; badge still visible after restart. |
| Restart: read | Same probe | Opening the centre marked it read; after restart **no badge** and `rowCount=1`. |
| Restart: clear | Same probe | **Clear notifications** emptied the flyout; after restart `rowCount=0` and no badge. |
| Final state | Registry + journal + settings | OneDrive **Off** (`StartupApproved=03`), Run value present, all OneDrive journal entries `Undone=True`, notification history empty, no `FPM.exe`. |
| Gates | Build/test/lint/contrast/IconGen/a11y | Debug+Release **0/0**, **797 tests**, lint **263/10**, i18n **77/1,043/0**, contrast OK, IconGen **113/213**, a11y **0 unnamed / 0 focus escape**. |
| Not checked | limited | Notification-centre Escape/outside close; new flyout/toast Urdu RTL and screen-reader announcement. |

**V8-21c1: fully proven on the live app.** All Startup probes were restored; no mutation remains.

## 2026-12-03 — V8-10c Files page (§M3, ST-04–06)

| Step | Evidence | Result |
|---|---|---|
| Core rules | `Core/Models/FilesPageModels.cs`: `FilesClassifier` (large-file category rules, installer/archive detection, extracted-sibling suggestion, duplicate keep-rule selection) | unit-tested |
| Shared page | `FilesPageViewModel(.Scans.cs)` + `Views/FilesPage.xaml(.cs)` (`PageKeys.Files`, `FeatureSurfaces.Files` Pop-out, `SubPageHeader`, zero XAML literals) | builds 0/0 |
| Downloads (ST-06) | Age (> 30/90/180 days), installers (`.exe/.msi`), and extracted-archive suggestion filters; multi-select + Open folder | `Downloads_FiltersByAgeInstallerAndExtractedSibling` |
| Large files (ST-04) | Thresholds (10 MB–1 GB), type chips (Video, Archive, Installer, Disk image, Other), Open file location, live multi-select sum | `LargeFiles_FiltersByCategory_SumsSelection_AndRecyclesNonWhitelistedOnly` |
| Duplicates (ST-05) | Keep oldest / newest / in-folder rules, opt-in 48 px `LocalThumbnailConverter` (`OnLoad`), `IDuplicateRemovalService` keeps chosen copy | `Duplicates_UsesSelectedKeepRule_AndPassesKeepPathToRemovalService` |
| Storage redirect | `StorageViewModel` routes `OpenDownloadsCommand` / `OpenLargeFilesCommand` / `OpenDuplicatesCommand` to `FilesPage` tabs; old embedded cards removed from `StorageView.xaml` | lint 350 → 321 |
| Build/gates | `dotnet build` 0 warnings / 0 errors; `dotnet test` 650 passed, 1 pre-existing HTTP 400 fail (`SpeedTestServiceTests`); `lint-xaml.ps1` 321; `contrast-check.ps1` OK; `IconGen --check` 113/213 | pass (with pre-existing SpeedTest fail noted) |
| Not checked | live UIA click-through, 360/460/640/1280 and Light/Dark captures, real Recycle Bin shell call | not claimed; unit tests use `IFileRecycler` / `IDuplicateRemovalService` fakes |

## 2026-12-09 — V8-21c2 Data-viz controls and StateView (§3.2 X6/X7)

| Step | Evidence | Result |
|---|---|---|
| Core math | `Core/Controls/DataVizMath.cs`: `AppStateKind` (`Content`/`Loading`/`Empty`/`Error`/`Unavailable`), `NormalizeSparkline`, `ComputeGaugeArc`, `ComputeSegmentWidths` | unit-tested (`DataVizAndStateViewTests`) |
| Controls | `PCManager/Controls/Sparkline.cs`, `RadialGauge.cs`, `SegmentedBar.cs`, `StateView.xaml(.cs)` | token-only, 0 XAML literals, 0 i18n literals |
| Build/gates | `dotnet build app/PCManager.sln -c Release -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900 -p:SuppressTfmSupportBuildWarnings=true` → 0 warnings / 0 errors; `lint-xaml.ps1` → 264 literals (none above baseline); `lint-i18n.ps1` → 78 XAML files / 1,043 keys / 0 literals; `contrast-check.ps1` → OK both themes; `IconGen --check` → 113 / 213 | pass |
| Tests | `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj -c Release --no-build -nodeReuse:false` → 799 / 802 passed (all 3 `DataVizAndStateViewTests` pass; 3 pre-existing fails: 2 `AiToolTests` `System.Drawing.Common` 11.0.0 `PlatformNotSupportedException` on net8.0 + 1 `SpeedTestServiceTests` HTTP 400) | 799 passed, 3 pre-existing fails |
| Not checked | Live visual rendering of `Sparkline`/`RadialGauge`/`SegmentedBar`/`StateView` inside a running window, Urdu RTL layout on `StateView` | not claimed; code + Core math + static gates verified |

## 2026-12-09 — V8-21c3 Density, drag-drop, and XAML lint reduction (§3.2 X8/X9)

| Step | Evidence | Result |
|---|---|---|
| Density | `Core/Models/ToolboxModels.cs` (`UiDensity`), `IThemeService.ApplyDensity`, `ThemeService.ApplyDensity` (live `Card.Padding`/`Row.Padding`/`Row.Margin`/`Row.MinHeight`/`Page.Margin` token swap), `SettingsViewModel.CompactDensity`, `MainViewModel` startup + `"Toggle compact density"` palette entry | unit-tested (`UiDensityAndLintTests`) |
| Drag-drop | `Views/StorageView.xaml.cs` (`AllowDrop = true`, `DragOver`/`Drop` sets `StorageViewModel.ScanPath` from dropped folder) | builds 0/0 |
| XAML lint | `AppsView.xaml` (3 → 0 literals) and `ToolboxView.xaml` (7 → 0 literals); `tools/xaml-lint-baseline.json` ratcheted 264/10 → **254/8** | `lint-xaml.ps1` pass |
| Build/gates | Release build **0 warnings / 0 errors** (`-p:NoWarn=NU1900 -p:SuppressTfmSupportBuildWarnings=true`); `lint-i18n.ps1` **78 files / 1,043 keys / 0 literals**; `contrast-check.ps1` **OK both themes**; `IconGen --check` **113/213** | pass |
| Tests | `dotnet test ... -c Release --no-build` → **801 / 804 passed** (2 new `UiDensityAndLintTests` pass; 3 pre-existing fails: 2 `AiToolTests` `PlatformNotSupportedException` + 1 `SpeedTestServiceTests` HTTP 400) | 801 passed, 3 pre-existing fails |
| Not checked | Live compact-density visual captures and mouse drag-drop gesture in a running window | not claimed |

## 2026-12-09 — V8-21c4 Jump List, notification balloon routing, CLI reports, and XAML lint reduction (§3.2 F12/X9)

| Step | Evidence | Result |
|---|---|---|
| Jump List & routing | `Core/Navigation/JumpListCatalog.cs`, `PCManager/Services/AppJumpList.cs`, `PCManager/App.Startup.cs`, `PCManager/App.xaml.cs`, `PCManager/Services/SingleInstanceChannel.cs` | 4 typed Jump List tasks (`--health-check`, `--deep-cleanup`, `--files`, `--toolbar-only`), allow-listed `SHOW:<surface>` pipe routing; unit-tested |
| Notification balloon route | `Core/Models/NotificationModels.cs` (`NotificationBalloonRoute`), `PCManager/Services/Notifications/TrayNotificationService.cs`, `PCManager/App.xaml.cs` | Maps `Boost` → `home`, `HealthCheck` → `HealthCheck`, `Cleanup` → `DeepCleanup`; unit-tested |
| CLI reports | `Core/Cleanup/CleanupCliFormatter.cs`, `PCManager/Cli/CleanupCli.cs` | `--report-json` and `--report-md` for both scan and execute reports; unit-tested |
| XAML lint | `Styles/Spacing.xaml`, `Views/FloatingToolbarWindow.xaml` (8 → 0 literals); `tools/xaml-lint-baseline.json` ratcheted 254/8 → **246/7** | `lint-xaml.ps1` pass |
| Build/gates | Debug & Release build **0 warnings / 0 errors** (`-p:NoWarn=NU1900 -p:SuppressTfmSupportBuildWarnings=true`); `lint-i18n.ps1` **78 files / 1,043 keys / 0 literals**; `contrast-check.ps1` **OK both themes**; `IconGen --no-restore -- --check` **113/213** | pass |
| Tests | `JumpListAndCliReportTests` **5 / 5 passed**; full Release suite in sandbox **804 / 809 passed** (3 pre-existing: 2 `AiToolTests` `PlatformNotSupportedException`, 1 `SpeedTestServiceTests` HTTP 400; plus 2 sandbox-restricted registry tests: `DeepUninstallTests.Real_registry_apps_sort_by_the_shared_size_and_name_order` `SecurityException`, `AppLeftoverScannerTests.ExportRegBackupAsync_WritesOneFilePerKeyInsteadOfOverwriting` `UnauthorizedAccessException`) | 5/5 new pass |
| Not checked | Live Windows taskbar Jump List click, live shell balloon click, live `--report-json`/`--report-md` CLI invocation | not claimed |

## 2026-12-09 — V8-21c5 Keyboard shortcuts overlay and XAML lint reduction (§3.2 X8/X9)

| Step | Evidence | Result |
|---|---|---|
| Shortcuts catalog & sheet | `Core/Navigation/KeyboardShortcutsCatalog.cs`, `ViewModels/HelpSheetViewModel.cs` (`OpenShortcuts`), `ViewModels/MainViewModel.cs` (`ShortcutsRequested` + `"Keyboard shortcuts"` palette entry), `PCManager/Views/MainWindow.Tour.cs`, `PCManager/Views/MainWindow.xaml.cs` (`Ctrl+/`) | unit-tested (`KeyboardShortcutsTests`) |
| XAML lint | `Styles/Spacing.xaml`, `Styles/Themes/Light.xaml`, `Dark.xaml`, `HighContrast.xaml` (`App.OverlayHitTest`, `App.OverlayScrim`), `Views/MainWindow.xaml` (21 → 0 literals), `Views/MemoryView.xaml` (25 → 0 literals); `tools/xaml-lint-baseline.json` ratcheted 246/7 → **200/5** | `lint-xaml.ps1` pass |
| Build/gates | Debug & Release build **0 warnings / 0 errors** (`-p:NoWarn=NU1900 -p:SuppressTfmSupportBuildWarnings=true`); `lint-i18n.ps1` **78 files / 1,043 keys / 0 literals**; `contrast-check.ps1` **OK both themes**; `IconGen --no-restore -- --check` **113/213** | pass |
| Tests | `KeyboardShortcutsTests` **2 / 2 passed**; full Release suite in sandbox **806 / 811 passed** (3 pre-existing: 2 `AiToolTests` `PlatformNotSupportedException`, 1 `SpeedTestServiceTests` HTTP 400; plus 2 sandbox-restricted registry tests) | 2/2 new pass |
| Not checked | Live `Ctrl+/` keypress and palette invocation in a running window | not claimed |

## 2026-12-09 — V8-21c6 Local app usage tracker and XAML lint reduction (§3.2 F8/X9)

| Step | Evidence | Result |
|---|---|---|
| Local usage tracker | `Core/Services/IAppUsageTracker.cs`, `Services/Toolbox/LocalAppUsageTracker.cs` (`app-usage.json`), `Services/DependencyInjection/ServiceCollectionExtensions.cs`, `ViewModels/DeepUninstallModels.cs`, `ViewModels/DeepUninstallViewModel.cs` | unit-tested (`AppUsageTrackerTests`) |
| XAML lint | `Styles/Themes/Light.xaml`, `Dark.xaml`, `HighContrast.xaml` (`App.GoldFill`), `Styles/Spacing.xaml`, `Styles/Controls.xaml` (24 → 0 literals), `Views/StorageView.xaml` (30 → 0 literals); `tools/xaml-lint-baseline.json` ratcheted 200/5 → **146/3** | `lint-xaml.ps1` pass |
| Build/gates | Debug & Release build **0 warnings / 0 errors** (`-p:NoWarn=NU1900 -p:SuppressTfmSupportBuildWarnings=true`); `lint-i18n.ps1` **78 files / 1,043 keys / 0 literals**; `contrast-check.ps1` **OK both themes**; `IconGen --no-restore -- --check` **113/213** | pass |
| Tests | `AppUsageTrackerTests` **2 / 2 passed**; full Release suite in sandbox **808 / 813 passed** (3 pre-existing: 2 `AiToolTests` `PlatformNotSupportedException`, 1 `SpeedTestServiceTests` HTTP 400; plus 2 sandbox-restricted registry tests) | 2/2 new pass |
| Not checked | Live Deep uninstall scan and UIA sort/chip click in a running window | not claimed |

## 2026-12-09 — V8-21c7 Deep uninstall context menus and XAML lint reduction (§3.2 X8/X9)

| Step | Evidence | Result |
|---|---|---|
| Context menus | `Views/DeepUninstallView.xaml` (`Border.ContextMenu` on Desktop rows: Details, Scan leftovers, Uninstall; Store/MSIX rows: Uninstall) | builds 0/0, 0 i18n literals |
| XAML lint | `Styles/Spacing.xaml`, `Views/CleanupCenterView.xaml` (41 → 0 literals), `Views/ProtectionView.xaml` (52 → 0 literals); `tools/xaml-lint-baseline.json` ratcheted 146/3 → **53/1** | `lint-xaml.ps1` pass |
| Build/gates | Debug & Release build **0 warnings / 0 errors** (`-p:NoWarn=NU1900 -p:SuppressTfmSupportBuildWarnings=true`); `lint-i18n.ps1` **78 files / 1,043 keys / 0 literals**; `contrast-check.ps1` **OK both themes**; `IconGen --no-restore -- --check` **113/213** | pass |
| Tests | Full Release suite in sandbox **808 / 813 passed** (3 pre-existing: 2 `AiToolTests` `PlatformNotSupportedException`, 1 `SpeedTestServiceTests` HTTP 400; plus 2 sandbox-restricted registry tests) | pass |
| Not checked | Live right-click context menu on Deep uninstall rows in a running window | not claimed |

## 2026-12-10 — V8-21c8 HomeView token pass and zero-literal XAML gate (§3.2 X9)

| Step | Evidence | Result |
|---|---|---|
| Home tokens | `Styles/Spacing.xaml` (`Thickness.None`, `Thickness.Bottom.2`, `Radius.HairlineHalf`, `Radius.Control`, `Home.*` group for the bento rhythm and the 2×2 action-card gaps), `Views/HomeView.xaml` (53 → 0 literals) | `lint-xaml.ps1` pass |
| Gate at zero | `tools/xaml-lint-baseline.json` emptied (`{}`); `.github/workflows/ci.yml` now runs `tools/lint-xaml.ps1 -Strict` | `-Strict` pass, 0 literals / 0 files |
| Build/gates | Debug & Release build **0 warnings / 0 errors** (`-p:NoWarn=NU1900 -p:SuppressTfmSupportBuildWarnings=true`); `lint-i18n.ps1` **78 files / 1,043 keys / 0 literals**; `contrast-check.ps1` **OK both themes**; `IconGen --no-restore -- --check` **113/213** | pass |
| Tests | Full suite **811 / 813 passed** (2 pre-existing `AiToolTests` `PlatformNotSupportedException`) | pass |
| Runtime | First attempt used `{StaticResource Space.1}` as a `RowDefinition.Height`; the app died on prewarm with `XamlParseException: '4' is not a valid value for property 'Height'` (WPF does not convert a `Double` token to `GridLength`). Replaced with thickness tokens, rebuilt, relaunched `--dev`: `FPM-dev` log has **0** XAML/parse errors, Home prewarmed, page selected and captured at 575×850 (`artifacts/v8-21c8/home-after-tokens-light.png`); the 2×2 quick-action grid keeps its 4 px gaps and every card/chip renders | observed |
| Not checked | Dark theme and 360/460/640/1280 captures for this pass re-use the V8-21 matrix; only Light at the default window size was recaptured. Remaining V8-21c carried items (catalog/identity, scheduler/portable/focus, debloat/Android upgrades, toolbar extras) are still open | not claimed |

## 2026-12-10 — V8-21c9a Global hotkey (§3.2 F11)

| Step | Evidence | Result |
|---|---|---|
| Chord model | `Core/Input/GlobalHotkey.cs` (`HotkeyChord` with Windows modifier order, honest `0xNN` key names, `GlobalHotkeys.HealthCheck` = Ctrl+Alt+Shift+H) | unit-tested |
| Registration | `Services/Abstractions/IGlobalHotkeyService.cs` (`HotkeyStatus`, `IGlobalHotkeyService`, `IHotkeyRegistration` seam), `Services/Windows/GlobalHotkeyService.cs` (`RegisterHotKey` on the shell HWND with `MOD_NOREPEAT`, one HOTKEY id, `WM_HOTKEY` hook, honest Unavailable when another app holds the chord) | builds 0/0 |
| Shell wiring | `App.xaml.cs` (singleton registration), `App.Startup.cs` (`AttachGlobalHotkey` after the shell is shown, `Invoked` → `FeatureWindows.Show(HealthCheck)` on the dispatcher, `Detach` on exit) | builds 0/0 |
| Settings | `AppSettings.GlobalHotkeyEnabled` (on by default) + `SettingsExportDocument` round-trip + section reset, `ViewModels/SettingsViewModel.Hotkey.cs` (live `SetEnabled`, honest `HotkeyStatusText`), `Views/SettingsToolbarView.xaml` card (Global shortcut / Use Ctrl+Alt+Shift+H / status line) | 0 i18n literals, strict XAML lint pass |
| Build/gates | Debug & Release build **0 warnings / 0 errors** (`-p:NoWarn=NU1900 -p:SuppressTfmSupportBuildWarnings=true`); `lint-xaml.ps1 -Strict` **0 literals / 0 files**; `lint-i18n.ps1` **78 files / 1,046 keys / 0 literals**; `contrast-check.ps1` **OK both themes**; `IconGen --check` **113/213** | pass |
| Tests | `GlobalHotkeyTests` **8 / 8 pass** (chord spelling, modifier order, honest key code, off-until-enabled, single registration, taken chord reported, toggle releases, detach drops the window); full suite **819 / 821** (2 pre-existing `AiToolTests` `PlatformNotSupportedException`) | pass |
| Runtime | `--dev --no-splash` instance logged `Global hotkey Ctrl+Alt+Shift+H registered for the Health check window`; an injected Ctrl+Alt+Shift+H (keybd_event) logged `Global hotkey Ctrl+Alt+Shift+H opened Health check` and the `FPM - Health check` window became visible | observed |
| Not checked | Turning the toggle off/on in the live Settings window, a real chord conflict with another app (only unit-tested via the seam), toolbar-only mode (no shell window, so nothing is registered), screenshot of the new Settings card | not claimed |

## 2026-12-10 — V8-21c9b Battery report tool (§3.2 F11)

| Step | Evidence | Result |
|---|---|---|
| Tool entry | `Services/Toolbox/ToolboxService.cs` — System-category **Battery report** entry (Icon3D `Battery`) | listed by `GetTools()` (test) |
| Real action | `GenerateBatteryReport()` runs Windows' own `powercfg.exe /batteryreport /output <data folder>\battery-report.html` with typed arguments and a 30 s timeout, opens the HTML, and reports the command's stderr when it fails; `IBatteryProbe` (already registered) turns a PC without a battery into **No battery detected** instead of an empty report | unit-tested; command run live |
| Build/gates | Debug & Release build **0 warnings / 0 errors**; `lint-xaml.ps1 -Strict` **0 / 0**; i18n unchanged (**78 files / 1,046 keys / 0 literals**); contrast **OK both themes**; IconGen **113/213** | pass |
| Tests | `BatteryReportToolTests` **2 / 2 pass** (System-category entry; no-battery desktop says so and opens nothing); full suite **821 / 823** (2 pre-existing `AiToolTests` `PlatformNotSupportedException`) | pass |
| Runtime | `powercfg /batteryreport /output …` on this PC exits **0** and writes a 58 KB HTML report (file deleted afterwards; no device data kept) | observed |
| Not checked | Launching the card from the live Toolbox window, and the report opening in the default browser from inside FPM; no screenshot of the new card | not claimed |

## 2026-12-10 — V8-21c9c Resource alerts (§3.2 F11)

| Step | Evidence | Result |
|---|---|---|
| Alert rules | `Core/Models/ResourceAlertModels.cs` — low battery at **≤ 20 %** while unplugged, memory at **≥ 90 %**, one of each per **30 min** cooldown, `None` for unknown readings | unit-tested |
| Monitor | `Services/Notifications/ResourceAlertMonitor.cs` — 60 s timer (first sample after 20 s), reads `ISensorService.Battery` and `IMemoryDiagnosticsService` (a failed memory read is a quiet sample), posts to the UI context, logs whether the tray showed or held the alert; started with the shell and stopped on exit in `App.Startup.cs`/`App.xaml.cs` | builds 0/0 |
| Notification type | `NotificationKind.ResourceAlerts` + `ResourceAlertsEnabled` (on by default, switch/reset/copy), catalog row **Resource alerts** in Settings → Notifications with the exact thresholds in its description; the tray's existing `NotificationPolicy` supplies the type switch and quiet mode | unit-tested |
| Build/gates | Debug & Release build **0 warnings / 0 errors**; `lint-xaml.ps1 -Strict` **0 / 0** | pass |
| Tests | `ResourceAlertTests` **9 / 9 pass**; full suite **830 / 832** (2 pre-existing `AiToolTests` `PlatformNotSupportedException`) | pass |
| Runtime | `--dev --no-splash`: log `Resource alerts monitor started (60 s cadence)`; no alert raised in 30 s because battery is above 20 % and memory below 90 % | observed |
| Not checked | A real balloon for either threshold (would need a drained battery or 90 % memory), the Settings row toggled in a live window, and quiet mode holding an alert at runtime | not claimed |

## 2026-12-10 — V8-21d Supply chain (partial)

| Step | Evidence | Result |
|---|---|---|
| Vulnerable packages | `dotnet list app/PCManager.sln package --vulnerable --include-transitive` against nuget.org | **no vulnerable packages** in all six projects |
| CodeQL | new `.github/workflows/codeql.yml` — csharp with `security-extended` queries, push/PR + weekly cron, explicit `security-events: write` only on the analyze job | file committed; no run until a push (AR-41) |
| Notices refresh | `THIRD_PARTY_NOTICES.md` NuGet table rebuilt from `dotnet list package --include-transitive` (declared + transitive, 23 rows) and the stale 2026-11-27 versions replaced; the scan result is recorded next to the table | updated |
| Still open | SBOM generator (AR-42), gitleaks history scan (AR-27), helper replay against a live elevated pipe (AR-43), VM matrix and installer matrix (owner), helper pipe security tests | not claimed |
| Gates | no product code changed; Debug/Release build and the full suite remain green from V8-21c9c (**830 / 832**) and strict XAML lint **0 / 0** | pass |

## 2026-12-10 — V8-22 README v2 and About text

| Step | Evidence | Result |
|---|---|---|
| Stale README statements | `README.md` — project structure said `installer/` (the script is `installer.iss` at the root since V8-02); the install section still called the installer "work in progress" and "being verified"; portable mode was described as undocumented behaviour | all three rewritten to match the shipped code and AR-30 (silent install, upgrade and uninstall verified) |
| Links | every relative target in `README.md` checked on disk: `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md`, `LICENSE`, all eight `docs/images/*` captures, the test project and `tools/build-release.ps1` | **0 missing** |
| Repo URL | `github.com/farmanullah1/FPM` in README badges/clone line, `SettingsViewModel.About.cs` (repo, licence, notices, releases, issues) and `FeedbackCatalog.Repository` | consistent everywhere |
| About text | `SettingsViewModel.About.cs` — real assembly version, commit, runtime, licence, portable/debug/release channel, data routes | accurate, unchanged |
| Images | README screenshots are the real captures already in `docs/images/` (Home, Storage, both Debloat tabs, Memory, toolbar, Home Dark); no mockups added | no mocked image |
| Description/topics | R6 command already prepared on 2026-11-28 and deliberately not applied (external metadata change needs the owner) | deferred, as before |
| Not checked | README rendered on GitHub (no push); screenshots for the v8.2-only windows (Health check, Deep cleanup) are still the artifact captures, not README images | not claimed |

## 2026-12-10 — V8-21d2 SBOM artefact (AR-42)

| Step | Evidence | Result |
|---|---|---|
| Generator | new `tools/generate-sbom.ps1` (first-party, PowerShell 5.1 compatible, no network, no downloaded tool) reads every `app/**/obj/project.assets.json` written by restore and emits CycloneDX 1.5 | pinned generator, AR-42's blocker removed |
| Output | `installer-output/sbom.cdx.json` — `bomFormat CycloneDX`, `specVersion 1.5`, `metadata.component` = FPM 1.0.0 GPL-3.0-or-later | 23 components from 6 restored projects, matching the 23 rows of `THIRD_PARTY_NOTICES.md` |
| Component detail | each component: `name`, `version`, `purl pkg:nuget/<name>@<version>`, `hashes[{alg: SHA-512, content}]` taken from the assets `sha512` (base64 → hex) | 23 / 23 components carry a hash; `all have hashes: True` |
| Reproducibility | generator run twice (default path and `/tmp/sbom2.json`) and compared with `diff` | identical — sorted components, serial number derived from the component list, no timestamp |
| Encoding | `Set-Content -Encoding utf8` added a BOM that `json.load` rejected; replaced with `UTF8Encoding($false)` | file parses as UTF-8 JSON with no BOM |
| CI | `.github/workflows/ci.yml` build job gained **Generate SBOM** (`.\tools\generate-sbom.ps1`) and **Upload SBOM** (`actions/upload-artifact@v4`, `if-no-files-found: error`); YAML parsed locally, step order `… Test, Generate SBOM, Upload SBOM` | wired; no run until a push (same as AR-41) |
| Docs | `README.md` release-artifact list now names `sbom.cdx.json` and its regeneration command; `ACCEPTANCE_RUNS.md` AR-42 → PASS | updated |
| Not checked | the CI upload step (needs a push), a CycloneDX schema-validator run (no network tool was fetched), and publishing the file on a Release page (V8-23, owner) | not claimed |
| Gates | no product code changed; this card touches only `tools/`, CI and docs, so the V8-21c9c build/test/lint state stands (**830 / 832**, Debug+Release 0/0, strict XAML lint 0/0) | passes unchanged |

## 2026-12-10 — V8-21c9d carried sweep remainder (audit, no code change)

v8.2 §3.2 names the "still valid" v8_02 rows as *catalog gaps + identity + assembly split*, *F8
remainder*, *F9 Windows-debloat upgrades (Appx journal, presets, timeline)*, *F10 Android upgrades*.
The plan carries no further spec text for them, so this card checked the code rather than inventing
features. Every named item is already present; nothing was built.

| Named item | Where it exists today | Result |
|---|---|---|
| Assembly split (F7) | `app/PCManager.sln` — `PCManager.Core`, `.Services`, `.ViewModels`, `PCManager` (shell), `PCManager.Helper`, `PCManager.Tests` | present |
| Identity flow (F7) | `Core/AppInfo.cs:31` AUMID `FPM.Desktop.8A4F2C1E` (dev: `FPM.Dev.Desktop.8A4F2C1E`), asserted by `FpmV6Tests` and `DevInstanceTests`, and written into `installer.iss` Start-menu and desktop shortcuts | present |
| Catalog gaps (F7) | every surface in v8.2 §6.3 exists as a page or `FeatureWindow`; V8-20's `--tray-smoke` matched all 16 visible page routes and 11 window routes, and V8-21 captured 16 pages × 4 widths × 2 themes plus all 11 windows | present |
| Windows-debloat upgrades (F9) | `Core/Debloat/DebloatJournal.cs` (`DebloatJournalEntry`, `DebloatJournalStore`), `DebloatPresets.cs` + `DebloatPresetFile.cs` + `DebloatCatalogValidator.cs`, `DebloatViewModel.Runs.cs` (run history/timeline) | present |
| Android upgrades (F10) | `Core/Android/` (11 files: `AdbCommandLine`, `AdbParsers`, `AndroidBackupModels`, `PackageDenylist`, `PackageDependencyWarnings`, `UadListCatalogLoader` …) plus `AndroidPackageViewModel.Backup.cs` | present |
| Jump List / toast actions / CLI report (F12) | `Core/Navigation/JumpListCatalog.cs`, `PCManager/Services/AppJumpList.cs`, `SingleInstanceChannel.cs` `SHOW:<surface>`, `Core/Models/NotificationModels.cs` balloon route, `Core/Cleanup/CleanupCliFormatter.cs` (`--report-json`, `--report-md`) | present (V8-21c4) |
| Not checked | A live debloat apply and any real Android device action (no UAC run / no phone attached), and CPU temperature, which still waits on D-043 | not claimed |
| Gates | no product code or XAML changed in this card (`git diff --stat` after the audit lists documentation only), so the V8-21c9c gate state stands: Debug/Release **0 / 0**, **830 / 832** tests, strict XAML lint **0 / 0** | unchanged |

### V8-21d2 addendum — SBOM in the local release folder

| Step | Evidence | Result |
|---|---|---|
| Installer build | `build-installer.ps1` step 6 is now **SBOM and checksums**: it runs `tools/generate-sbom.ps1 -OutputPath installer-output\sbom.cdx.json`, throws on a non-zero exit, then hashes `.exe`, `.zip` and `.json` into `SHA256SUMS.txt`; the header description updated | wired; `Parser::ParseFile` reports **parse OK** |
| Not checked | A full `build-installer.ps1` run (it re-publishes and recompiles the installer, minutes long) — the checksum ordering is therefore read, not executed; `installer-output\` still holds the V8-02/AR-30 artifacts | not claimed |

## 2026-12-10 — V8-23 release pipeline (owner-gated publish)

| Step | Evidence | Result |
|---|---|---|
| Workflow | new `.github/workflows/release.yml`: triggers on tag `v*.*.*` (plus `workflow_dispatch` with an existing tag), `permissions: contents: read` at the top and `contents: write` only on the release job, `concurrency` without cancel | created; YAML parsed locally, step order `Check out → .NET 8 → Inno Setup → tag check → build → artifact check → notes → gh release create` |
| Version gate | job runs `dotnet msbuild app/Directory.Build.props -getProperty:Version` (the same call `build-installer.ps1` uses) and throws unless the tag equals `v<Version>` | 1.0.0 ↔ `v1.0.0` |
| Build | `.\build-installer.ps1 -Portable` on `windows-latest` after `choco install innosetup`; `Find-Iscc` already probes `%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe`, which is where Chocolatey installs it | covered by the existing script |
| Artifact gate | the workflow fails unless `FPM-Setup-<v>.exe`, `FPM-portable-<v>.zip`, `SHA256SUMS.txt` and `sbom.cdx.json` all exist in `installer-output\`, printing each size | wired |
| Release notes | extracts the `## [<version>]` section of `CHANGELOG.md` and appends install steps, `Get-FileHash` verification, the unsigned-build SmartScreen note and the Windows 10/11 + bundled runtime requirement | `CHANGELOG.md` now has a `## [1.0.0] - 2026-12-10` section (the previous Unreleased block) and a fresh empty Unreleased heading |
| Publishing | `gh release create $TAG --title "FPM <v>" --notes-file release-notes.md --verify-tag` with the four artifacts, `GH_TOKEN` from `secrets.GITHUB_TOKEN`; no third-party actions beyond checkout/setup-dotnet | pinned to the same action majors as `ci.yml` |
| Not run | No tag, no push and no release: Q-05 keeps that with the owner. The workflow itself has never executed on a runner (it first runs on the owner's tag), so its steps are parsed and reasoned, not observed | not claimed |
| Still owner-gated | All-users install (`/ALLUSERS`), the 3.23.3.0 → 1.0.0 upgrade, coexistence with Microsoft PC Manager, signing (AR-35), and the download-from-Release-Page install check | open |

## 2026-12-10 — System.Drawing.Common pin, full suite green, 1.0.0 artifacts built

| Step | Evidence | Result |
|---|---|---|
| Symptom | `build-installer.ps1 -Portable` exited 1 at its test step: `Failed: 2, Passed: 830` — both `AiToolTests` (`Image_resize_writes_a_new_file_and_never_overwrites`, `Windows_ocr_reads_text_from_a_real_bitmap`) threw `System.PlatformNotSupportedException : System.Drawing.Common is not supported on this platform` at `new Bitmap(...)` | reproduced |
| Root cause | `~/.nuget/packages/system.drawing.common/11.0.0/lib` contains `MonoAndroid10 … net10.0 net11.0 net462 netstandard2.0 win` — **no `net8.0`**, so a `net8.0-windows` project falls back to the package's `netstandard2.0` stub, which throws. `8.0.7` ships `lib/net8.0`. The bump came in with the dependabot "Bump the microsoft group" commit | identified |
| Fix | `app/src/Services/PCManager.Services.csproj`: `System.Drawing.Common` 11.0.0 → **8.0.7** with a comment recording why the 9+ lines cannot be used on `net8.0-windows`; `Microsoft.Extensions.DependencyInjection*`, `System.Management`, `System.ServiceProcess.ServiceController`, `System.Diagnostics.EventLog` and `System.CodeDom` stay at 11.0.0 because their `netstandard2.0` assets work (no failure observed) | code change |
| Build | `dotnet restore` + `dotnet build app/PCManager.sln --no-restore` | **0 warnings / 0 errors** |
| Tests | `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build` | **832 / 832 passed, 0 failed** (first fully green run; AR-45) |
| Installer | `build-installer.ps1 -Portable` | **exit 0**, ISCC "Successful compile (56.922 sec)", step 6 now reads *SBOM and checksums*: `FPM-Setup-1.0.0.exe` 52,152,198 B, `FPM-portable-1.0.0.zip` 72,750,752 B, `sbom.cdx.json` **24 components**, `SHA256SUMS.txt` covering zip + setup + SBOM (`83afd283…`, `7bc5f5f0…`, `b3544c38…`). AR-46 |
| Notices | SBOM vs `THIRD_PARTY_NOTICES.md` compared by script: the only differences were `System.Drawing.Common` (noticed 11.0.0 → actual 8.0.7) and the restored transitive `Microsoft.Win32.SystemEvents` 8.0.0, which the table was missing | both corrected; the two lists now match 24 / 24 |
| Not run | The 3.23.3.0 → 1.0.0 upgrade, `/ALLUSERS`, coexistence with Microsoft PC Manager, signing, and a download-and-install from the Release page (all owner-gated; V8-23). No live launch of the freshly built 1.0.0 setup | not claimed |

## 2026-12-10 — 1.0.0 per-user install round-trip (AR-47)

| Step | Command / observation | Result |
|---|---|---|
| Preconditions | `%LOCALAPPDATA%\Programs\FPM` absent and no HKCU `{8A4F2C1E-74B2-4E8F-96E8-9F2B0F1C3A5D}_is1` key; the other `_is1` keys belong to VS Code, Audio Guardian, Antigravity IDE and Inno Setup | nothing to disturb |
| Install | `FPM-Setup-1.0.0.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /LOG=%TEMP%\fpm-setup-v823.log`, waited on the process | **exit 0** |
| Installed state | `FPM.exe` in `%LOCALAPPDATA%\Programs\FPM`; HKCU uninstall key read back | `FPM` / `1.0.0` / `FPM.exe` |
| Launch | started `FPM.exe --no-splash`, waited 12 s | 1 process, window title **FPM**, still running |
| Exit path | second launch with `--exit` (single-instance pipe) | exit **0**, 0 `FPM` processes afterwards |
| Uninstall | `unins000.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART`, waited 5 s | **exit 0**, install folder **gone**, uninstall key **gone**, no `FPM*` Start-menu shortcut left |
| Not run | `/ALLUSERS` (AR-36, needs elevation), the 3.23.3.0 → 1.0.0 upgrade (AR-37, old setup not present), coexistence (AR-38), signing (AR-35), download-and-install from the Release page | open, owner-gated |

## 2026-12-10 — upgrade from 3.23.3.0 to 1.0.0 per user (AR-37)

| Step | Evidence | Result |
|---|---|---|
| Old build | `publish/installer/FPM-Setup-3.23.3.0.exe` (379,895,612 B) existed in the repo; no FPM install or uninstall key was present beforehand | clean starting point |
| Install old | `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER` | exit **0**; HKCU `{8A4F2C1E-…}_is1` = `FPM` / `3.23.3.0`; `FPM.exe` file version **3.23.3.0** |
| Change one setting | `%LOCALAPPDATA%\FPM\settings.json` → `LargeFileThresholdBytes` 104857600 → **52428800** (original file copied aside first) | changed |
| Install 1.0.0 | same silent per-user switches over the old install | exit **0**; exactly **one** `{8A4F2C1E-*}` uninstall entry, now `FPM` / **1.0.0**; `FPM.exe` file version **1.0.0.0** |
| Setting survival | read back after the upgrade and again after a launch + `--exit` | `LargeFileThresholdBytes` **52428800** and `Theme` **3** both survived |
| Launch | `FPM.exe --no-splash`, 12 s, then `--exit` | window **FPM**, exit **0**, 0 processes left |
| Cleanup | `unins000.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART`, then the settings backup copied back | uninstall exit **0**, install folder and uninstall key **gone**, original `settings.json` restored (threshold back to 104857600) |
| Not checked | The UI itself was not clicked: the setting was changed in the app's real settings store rather than through a Settings control, and no screenshot of the upgraded install was taken | not claimed |

## 2026-12-10 — v8.2 compliance audit (§4, §18, §19.3, §20)

Read the plan's normative sections and checked each line against the code and the repo. Three real
deviations were found and fixed; the rest are verified or listed as open with the reason.

| Plan line | Check | Result |
|---|---|---|
| §4 main window | `MainWindow.xaml` `Width=460 Height=680 MinWidth=360 MinHeight=520`, Maximize kept | matches |
| §4 breakpoints | `ResponsiveLayout` 439/440/641/960, compact bottom bar | matches |
| §4 rail **64 DIP, 11 px label** | code had **68 DIP and a 9.5 px label** (`ResponsiveLayout.RailWidth`, `MainWindow.xaml` `RailColumn` + `NavLabel`) | **fixed** — 64 DIP, 11 px, `MaxWidth` 60, `LineHeight` 14; `ResponsiveLayoutTests` updated; 6 fresh captures at 360/460/640 × Light/Dark (`artifacts/v8-rail/`) show every rail label on one line with no clipping, and 360 still uses the bottom bar |
| §4 theme default | `SettingsExportDocument.Theme = ThemeOption.System` | matches |
| §4 debloat visibility | `DebloatFeatureGate`, palette entry and `--debloat` only when enabled (V8-17) | matches |
| §4 installer | `installer.iss` at root, AppId `{8A4F2C1E-…}` verbatim, `PrivilegesRequired=admin` + overrides, `OutputDir=installer-output`; `git grep "FPM.iss"` → **none** | matches |
| §4 version | `Directory.Build.props` 1.0.0; no `3.23.3` in any artifact name | matches |
| §6.3 surfaces | Health check 940×560 and Deep cleanup 560×760 via `FeatureSurface`; Process/Startup/Files/Deep uninstall/App updates/Troubleshoot are pages with Pop-out (7 views carry the button) | matches |
| §6.5 label policy | resx hits for "Microsoft"/"PC Manager" are the coexistence card, the disclaimer, the notices sentence and "Microsoft Store" (a real Windows feature the plan itself names) | matches |
| L14 every window derives from `FpmWindow` | `AiToolWindow` and `OnboardingWindow` still derived from `Window` | **fixed** — both now `FpmWindow` (XAML root + code-behind); splash, floating toolbar and region overlay stay borderless on purpose, as `FpmWindow`'s own comment documents |
| L11 palette routes | palette has Memory, Toolbox, every feature window, Restore (Undo & recovery) and Debloat only when enabled | matches |
| §18 README structure | README lacked the table of contents, grouped Features, Quick start, Roadmap, FAQ heading, Acknowledgements, Disclaimer, the downloads badge, the hero Light/Dark pair, the 3-column gallery, hash verification, the all-users/only-me choice, portable and uninstall steps | **fixed** — README rewritten to the §18 order; 22 relative links re-checked, 0 missing; captures that do not exist (Health check, Deep cleanup, Process, Disk analysis, floating toolbar, Settings, installer wizard) are listed as missing instead of mocked |
| §19.3 ignore rules | `git check-ignore` on publish, installer-output, artifacts, reference, the Microsoft installer, `REA_REFERENCE_AUDIT.md`, `AGENT_STATE.md`, `docs/freebuff`, `FPM_Master_Plan_*`, `Data/` → all ignored; `git ls-files` lists none of the forbidden paths | matches |
| §20 health check | `HealthStage` has exactly 7 stages, cancel → Incomplete (V8-06a) | matches |
| §20 tour | 9 tour steps, skippable and replayable (V8-19) | matches |
| §20 installer | `build-installer.ps1 -Portable` exit 0 with setup + portable + checksums + SBOM (AR-46); per-user install/upgrade/uninstall verified (AR-47, AR-37) | matches |
| §20 gitleaks | binary absent on this machine | **open** (AR-27) |
| §20 owner rows | `/ALLUSERS` (AR-36), coexistence (AR-38), signing (AR-35), Release-page download (V8-23) | open, owner-gated |
| Gates after the fixes | build **0 / 0**, tests **832 / 832**, strict XAML lint **0 / 0**, contrast **OK both themes** | pass |
| Not checked | The two re-based windows were not opened on screen after the change (build and tests only), and the rail captures cover Home at three widths, not every page | not claimed |

### Compliance pass, round 2 — installer shape, repo URL, package targets

The first round stopped at §4/§18/§19.3/§20. This round checked §17.4's required installer shape and
the plan's plain build command, and found three more deviations.

| Plan line | Check | Result |
|---|---|---|
| §17.4 `WizardImageFile` / `WizardSmallImageFile` | `installer.iss` had **neither**, and `installer\` held only `InfoBefore.txt` / `InfoAfter.txt` | **fixed** — generated FPM-original wizard art from `docs/images/logo.png` (gold gradient + emblem, no Microsoft asset): `installer\wizard-large.bmp` 164×314 and `installer\wizard-small.bmp` 55×55, wired into `[Setup]`; ISCC then reported **"Successful compile (63.125 sec)"** |
| §17.4 / §18 repo URL | `installer.iss` `AppUrl` pointed at `github.com/farmanullah1/Farmanullah-PC-Manager`, while `git remote` and every other surface use `github.com/farmanullah1/FPM` | **fixed** — `AppUrl` now matches the real remote, so `AppPublisherURL`, `AppSupportURL` and `AppUpdatesURL` are correct |
| §0.1 plain build command | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` emitted **9 warnings**: six "`<package>` 11.0.0 doesn't support net8.0-windows" TFM warnings plus transient NU1900 audit warnings | **fixed** — `System.Management`, `System.ServiceProcess.ServiceController`, `System.Diagnostics.EventLog`, `System.CodeDom`, `Microsoft.Extensions.DependencyInjection` and `.Abstractions` pinned to their **8.0.x** lines (the ones that target net8.0); after a forced restore the plain command reports **0 Warning(s) / 0 Error(s)** with no `NoWarn` or `SuppressTfmSupportBuildWarnings` flags |
| Notices ↔ SBOM | the pin changed the resolved graph to **22** packages and dropped `System.Memory` and `System.Security.Principal.Windows` | `THIRD_PARTY_NOTICES.md` updated; a scripted comparison now reports **22 / 22 match** |
| Tests after the pins | `dotnet test` on the rebuilt tree | **832 / 832 passed** |
| Not checked | The rebuilt setup was not installed again after the wizard-art and package changes; the wizard images were inspected as PNG previews, not inside a running setup wizard | not claimed |

### Compliance pass, round 3 — §7–§16 behaviour claims

| Plan line | Check | Result |
|---|---|---|
| §7.1 window title | `FeatureSurface.WindowTitle` = `FPM - {Title}`, Health check 940×560 | matches |
| §7.3 mode chooser | `CleanupModes` ships **Five** selectable modes: One-Click, AI & Developer, Browser & Apps, Windows, Custom, plus the non-selectable **From Health check** handoff | **documented deviation** — M1 lists Quick as a sixth mode, but the catalog's quick profile *is* the Safe set, so One-Click and Quick are the same preset; the code states this in a comment instead of showing two identical buttons |
| §7.5 Startup link | `StartupPageViewModel` opens `ms-settings:startupapps` | matches |
| §10 toolbar | `FloatingToolbarWindow` 178×66 pill, 66×178 vertical strip, `Topmost` bound to the saved setting with a menu toggle | matches |
| §13 debloat gate | `DebloatFeatureGate.DisabledExitCode = 3` and `DebloatCli` returns it while the feature is off | matches |
| §15 tour | 9 steps, skippable, replayable | matches |
| §16 troubleshoot | typed closed commands (V8-14b) | matches |
| Not re-run | §8 item-by-item catalog (each "Before → Now" line was built and evidenced in its own card), §9 AI tools, §11 Restore, §12 Agents, §14 Settings details — evidence stays in those cards rather than being re-measured here | not re-claimed |

### Rebuilt setup re-checked (wizard art, package pins)

| Step | Evidence | Result |
|---|---|---|
| Setup run | `FPM-Setup-1.0.0.exe /CURRENTUSER` from a capture attempt went through to an install | app landed in `%LOCALAPPDATA%\Programs\FPM` and launched |
| Cleanup | `FPM.exe --exit` then `unins000.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` | exit **0**, then uninstall **0**; folder, uninstall key and processes all gone |
| Wizard art | two capture attempts targeted `MainWindowHandle` of the setup process; both returned 0 and the fallback grabbed an unrelated window (a browser whose title contained "FPM") | **not visually verified** — ISCC's "Successful compile" only proves the BMP paths and format are valid, not how the page looks |
| Not claimed | anything about the wizard page's appearance, or a click-through of the wizard steps | not claimed |

## 2026-12-10 — HM-01 tips catalog, Tips window, persisted dismiss, Settings toggle

The §8 audit found HM-01 only partly true: Home had **3** hard-coded tips (not 12), the first tip's link
opened a **support.microsoft.com** page, dismiss was session-only, and there was no Tips window or
Settings switch.

| Step | Evidence | Result |
|---|---|---|
| Catalog | new `Core/Models/HomeTips.cs`: `HomeTip(Title, Body, LinkText, Action)` and **12** entries in FPM's own voice; `HomeTipAction` maps each link to an FPM surface (Tips window, Deep cleanup, Startup, Health check, Storage, Files, Settings for the toolbar, Settings → Help for shortcuts) | 12 tips, no external URL |
| Home | `HomeViewModel` now reads `HomeTips.All`, cycles all 12, and its link dispatches on `Action`; the old `support.microsoft.com` constant and the nested 3-tip record are gone | no Microsoft page is opened |
| Dismiss | the card's close button writes `ShowHomeTips = false` through `ISettingsService.Save()`, and the constructor honours the saved value | persists across restarts |
| Tips window | `FeatureSurfaces.Tips` (`FPM - Tips`, portrait 560×760, icon `Tips`) + `Views/TipsView.xaml` listing the catalog; routed from the tray's window catalog and a new palette entry **Open Tips window** | registered |
| Settings | Settings → General gains a **Show tips on Home** toggle with a caption; two new neutral keys (`Ui_f53a07ff67`, `Ui_7ba707c406`) plus `Ui_tips_scroll` for the list's automation name | reset-compatible with the General section |
| Tests | new `HomeTipsTests`: **6 / 6** pass (12 entries, every field filled, unique titles, no `http`/`microsoft.com` text, actions covered, `ShowHomeTips` defaults true); full suite **838 / 838** | pass |
| Gates | build **0 / 0**, strict XAML lint **0 / 0**, i18n **79 files / 1,049 keys / 0 literals** | pass |
| Runtime | `--dev --no-splash --tray-smoke`: every page and window route logged OK, including **`Tray smoke: window 'Tips' open=True.`** and `route audit complete`; the dev instance then exited on `--exit` | Tips window constructs and opens |
| Not checked | The Tips window and the new Settings toggle were not captured in Light/Dark or at 360/460/640, and the toggle was not clicked in a live window (the persisted flag is covered by the unit test and the constructor path) | not claimed |

### Tips window — Light/Dark captures and a CLI route

| Step | Evidence | Result |
|---|---|---|
| Route | `JumpListCatalog` gained a **Tips** task (`--tips --no-splash`), `ResolveStartupSurface(["--tips"])` and `ResolveCliFlag(FeatureSurfaces.Tips)`; `JumpListAndCliReportTests` updated to 5 tasks and the new flag | CLI/Jump-List route exists and is tested |
| Light capture | `--dev --no-splash --tips`, window `FPM - Tips` 560 DIP (700×950 px at 125 %), saved as `artifacts/tips-light.png` and inspected | header (bulb, **Tips**, "Twelve things worth knowing about this PC"), tip cards with icon, title and two-line body, scrollable; no clipping |
| Dark capture | `--dev --no-splash --theme Dark --tips`, same size, `artifacts/tips-dark.png` inspected | dark backdrop, dark cards, gold icons, body readable; same layout |
| Capture technique | the first attempt was 560 px wide and cut the right edge because PowerShell was DPI-virtualised; fixed by calling `SetProcessDpiAwareness(2)` before reading the rect | full 700×950 window captured |
| Cleanup | `FPM.exe --dev --exit` after each run | 0 FPM processes left |
| Not checked | The Settings → General **Show tips on Home** toggle was not captured or clicked live, and 360/460/640 widths of the Tips window were not captured separately (it is a 560 DIP window with a minimum size) | not claimed |

### Rail label clipping and the live Settings toggle

| Step | Evidence | Result |
|---|---|---|
| Found | the 64 DIP rail capture at a 640 DIP window showed `Protectio n`, `Troublesh oot` and a cut `Storage`, i.e. mid-word breaks | regression against v8.2 §4 "labels never clip" |
| Cause | `NavList` let a vertical scrollbar appear when the page list overflowed; an Auto bar takes ~17 DIP from the 64 DIP rail, so the label had ~47 DIP and WPF broke the word | style, not the label itself |
| Fix | `ScrollViewer.VerticalScrollBarVisibility="Hidden"` on `NavList`, `NavItemStyle` padding `1,5` → `0,5`, template margin `Rail.ItemMargin` → `Thickness.None`; label `MaxWidth` 60 → 64 | full 64 DIP available |
| Re-capture | `FPM DEV` at 640 × 800 DIP, `artifacts/rail-fixed2.png` inspected | `Protection`, `Storage`, `Startup`, `Restore`, `Settings`, `Feedback` on one line; `Troubleshoot` still breaks after `Troubleshoo` because a 12-letter word does not fit 64 DIP at 11 px — the item keeps its tooltip |
| Toggle, live | palette `Ctrl+K` → "settings", Settings page opened; `Show tips on Home` card found in General with the switch on and the "turning the card off" caption | card renders in General (Light) |
| Toggle, clicked | switch clicked with a real mouse event: `settings.json` `ShowHomeTips` **True → False → True** across two clicks; `artifacts/settings-tips-off.png` shows only that switch off | persistence and two-way binding verified live |
| Gates | suite **838 / 838**, build 0/0, strict XAML lint 0/0, i18n 79 files / 1,049 keys / 0 literals, contrast OK both themes | green |

Remaining limitation: the `Troubleshoot` rail label wraps mid-word at 64 DIP; shortening the label or widening the rail are the only cures, both visible deviations from v8.2 §4 so neither was taken unasked.

### HM-07 — Microsoft PC Manager coexistence notice

| Step | Evidence | Result |
|---|---|---|
| Detection | `Core/Processes/CoexistenceMatch` recognises the `MSPCManager` Uninstall key, an Uninstall `DisplayName` containing both "Microsoft" and "PC Manager", and the four shipped process names (`MSPCManager`, `MSPCManagerService`, `MSPCManagerCore`, `MPCMDRUN`) | identification only, no action |
| Probe | `ICoexistenceProbe` / `Services/Protection/CoexistenceProbe` read HKLM 64-bit, HKLM 32-bit and HKCU Uninstall roots, then the process list; a security, access or IO failure returns **false**, so the card never appears on a guess | read-only |
| Card | `HomeView` gained a row-1 notice (shield icon, title, one-line explanation, dismiss ✕) bound to `IsCoexistenceVisible`; `HomeViewModel.DismissCoexistence` hides it and persists `CoexistenceNoticeDismissed` | rows shifted 1→2…5→6, layout verified below |
| Text | three new resx keys (`Ui_0ce4f81747`, `Ui_339c22ee94`, `Ui_7442654455`), 1,052 keys total | i18n lint green |
| Tests | `CoexistenceMatchTests` 18 cases (display names, key names, process names incl. `.exe` and lower case, nulls); suite **838 → 856 / 856** | green |
| Live | `FPM DEV` Home at 460 DIP, `artifacts/hm07/home-light-460.png` inspected: tip, boost, 2×2 grid, one-click and capture rows all in place and the notice is **absent** because Microsoft PC Manager is not installed here (`DisplayName -like '*PC Manager*'` returns nothing) | hidden-when-absent proven; shown-when-present not provable on this PC |
| Gates | build 0/0, strict XAML lint 0/0, i18n 79 files / 1,052 keys / 0 literals, contrast OK both themes | green |

Not checked: the notice was never seen in a visible state, because Microsoft PC Manager is not installed on this machine and installing it is out of scope.

### HM-02 — "Set Smart boost" now opens Settings → Performance

| Step | Evidence | Result |
|---|---|---|
| Gap | the boost card had the inline Smart boost switch but no route to the threshold it implies; v8.2 §8.2 asks for "Set Smart boost" opening Settings → Performance anchored | link added |
| Code | `HomeViewModel.OpenSmartBoostSettingsCommand` sets `SettingsViewModel.IsPerformanceGroupExpanded = true` (the singleton Settings page) and navigates to Settings; new resx key `Ui_0d31dd1a2f` | one click, one page |
| Capture | `artifacts/hm02/home-light-460.png` at 460 DIP, inspected: gold "Set Smart boost" link sits under the boost status line, above the metric columns; nothing else moved | renders correctly |
| Gates | build 0/0, suite **856 / 856**, strict XAML lint 0/0, i18n 79 files / 1,053 keys / 0 literals | green |
| Not checked | the link was not clicked live, so the expanded Performance group is not evidenced in a capture | not claimed |

---

## Carried from `BUILD_STATUS.md` (file removed by V9 hygiene: evidence lives here)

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

## V8-15 runtime acceptance (measured 2026-12-05 on HEAD `68a2790`)

| Fact | Verified value |
|---|---|
| Code | V8-15 `68a2790`, continuing the preserved checkpoint `2b6e691` |
| Page | Restore opened from the rail at 1400×1050; title, breadcrumb, both tabs, heading, recommendation, `Manual reset`, rows and restore-point card rendered |
| Baseline | First live read captured and saved a baseline; subsequent reads showed `No default-setting drift from the accepted baseline.` |
| Rows | Browser `BraveHTML`, PDF `MSEdgePDF`, image/mail ProgIds, proxy `Direct connection`, 215 startup entries/0 new, hosts 0; Explorer/taskbar disabled with its no-journal reason |
| Timeline | 19 real quarantine rows with size, date and enabled **Restore**; type and date filters rendered. No Debloat/Android/startup-journal/hosts/restore-point rows existed in this dev profile |
| Restore points | Non-elevated WMI list returned `Access denied`; the page states an administrator is required and keeps **Open System Protection** / **Open System Restore**. No zero-point claim |
| Fixed this pass | `MainWindow.GetPageView` now maps `RestoreViewModel`, removing the prewarm `No view is registered` crash |
| Gates | build **0/0**; **700 passed**; lint **289 / 11**; contrast **OK both themes**; IconGen **113 / 213** |
| Not checked | creating a restore point (UAC not pressed), the elevated restore-point list, live Android/startup/hosts/restore-point timeline rows, Dark render of this page, keyboard traversal |

## V9 wave

### V9-00a — remote history check (read-only)

| Step | Evidence | Result |
|---|---|---|
| Blob in local history | `git rev-list --objects --all \| grep b2b6cc9` → `b2b6cc9757aa… Microsoft PC Manager Installer.exe`; `git cat-file -s` → **813,088 B** | present |
| Introducing commits | `git log --all --oneline -- "Microsoft PC Manager Installer.exe"` → `6d211f3`, `91c5f14`; `git branch -a --contains` shows `main`, `origin/main` | two commits |
| On the remote | `git rev-list origin/main --objects \| grep -c b2b6cc9` → `1`; all seven `refs/pull/*/head` also contain it | **public** |
| Divergence | `git ls-remote origin` → `origin/main` `0c8df5c`; local `main` 4 ahead, 0 behind at check time | nothing pushed |
| Objects | `git count-objects -vH` → 3 packs, 1.19 GiB, 5,956 packed, 754 loose (10.03 MiB) | recorded |
| Repo metadata | `gh repo view --json` → PUBLIC, GPL-3.0, default `main`, issues on, description still ".NET 8 & WPF MVVM", 18 topics; `gh release list` and the tags API return nothing | no releases, no tags |
| Written | `docs/readiness/V9_REMOTE_CHECK.md` | verdict + exact refs |
| Not checked | GitHub code-search for the file name (API scope), and whether any fork exists — both stated in the report | not claimed |
| Never | no push, no tag, no rewrite in this card | obeyed |

### V9-49 — retarget to .NET 10 LTS (2026-12-11, branch `net10`)

| Step | Command / evidence | Result |
|---|---|---|
| SDK | `dotnet --list-sdks` → `8.0.428`, `10.0.405` | pinned **10.0.405** in the root and `app/global.json` (`rollForward: latestFeature`) |
| Branch | `git branch --show-current` → `net10` | work stays off `main`; the `net8` rollback is the current `main` head `4f148aa` until v1.0.0 is tagged |
| Targets | 6 projects: Core `net10.0`; Services, ViewModels, PCManager, Helper, Tests `net10.0-windows` | all build |
| Redundant reference | `dotnet restore` → `NU1510` for `System.Text.Json` in Core and ViewModels | explicit references removed (shared framework on .NET 10); package left the graph |
| Packages | `dotnet list app/PCManager.sln package --outdated` (2026-12-11) | `Microsoft.Extensions.DependencyInjection(.Abstractions)`, `System.Management`, `System.ServiceProcess.ServiceController`, `System.Diagnostics.EventLog`, `System.Drawing.Common` → **11.0.1**; `Microsoft.NET.Test.Sdk` **18.13.0**; `xunit.runner.visualstudio` **4.0.2**. The former 8.0.x pins existed only because net8 had no net10 asset |
| Breaking change 1 | `PCManager.csproj` `CopyElevatedHelper` globbed `..\Helper\bin\$(Configuration)\net8.0-windows\*.*` | **would have shipped no `FPM.Helper.exe`**; now `$(TargetFramework)`; `FPM.Helper.exe`/`.dll`/`.deps.json` verified in `bin\Debug\net10.0-windows` |
| Breaking change 2 | `SYSLIB0057` on `X509Certificate.CreateFromSignedFile` in `AppSignatureService` and `AdbSignatureVerifier` | no replacement exists in `X509CertificateLoader` (it loads plain certificate files only), so the signer is now read through `CryptQueryObject`/`CryptMsgGetParam`/`CertFindCertificateInStore` in `Services/Interop/NativeMethods.cs` + `AuthenticodeSigner.cs`, and the certificate DER is loaded with `X509CertificateLoader.LoadCertificate`. **No suppression added.** A first attempt with `LoadCertificateFromFile` returned `Unsigned` for a really signed binary and `DeepUninstallTests` caught it — the test now passes against a real signed binary |
| Breaking change 3 | `CA2022` in `N1ServicesTests` (unchecked `ReadAsync`) | byte count captured and the zero-read case returns early |
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings, 0 errors** (Debug and Release) |
| Tests | `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build` | **856 / 856 passed**, 0 failed, 0 skipped |
| Gates | `lint-xaml.ps1 -Strict`; `contrast-check.ps1`; `lint-i18n.ps1`; `IconGen -- --check`; `repo-audit.py`; `ignore-check.py` | **0 literals / 0 files**; contrast **OK both themes**; **79 files / 1,053 keys / 0 literals**; **113 icons / 213 geometries**; **0 errors** (191 pre-existing wording warnings); **0 problems** |
| SBOM | `tools/generate-sbom.ps1` | **21 components** from 6 restored projects (one fewer than the 22 of the net8 graph: `System.Text.Json` left, everything else moved to 11.0.1/18.13.0) |
| Installer | `build-installer.ps1 -Portable` | exit **0**; `FPM-Setup-1.0.0.exe` **52.3 MB**, `FPM-portable-1.0.0.zip` **73.4 MB**, ISCC "Successful compile (71.485 sec)", `SHA256SUMS.txt` + `sbom.cdx.json` written |
| Docs/CI | `AGENTS.md`, `app/README.md`, `THIRD_PARTY_NOTICES.md`, `ci.yml`/`codeql.yml`/`release.yml` | .NET 10 + `dotnet-version: 10.0.x`, net10 output path, package table and SBOM note updated |
| Startup / memory | `artifacts/measure-startup.ps1`, self-contained ReadyToRun publish of both trees, 3 runs each, `MainWindowHandle` polled every 20 ms, memory read 5 s after the window appears | **.NET 8**: 1402 / 1474 / 3144 ms cold start, working set **167.9–183.9 MB**, private **84.6–98.6 MB**. **.NET 10**: 1824 / 1924 / 2014 ms, working set **166.1–186.4 MB**, private **84.8–102.2 MB**. Steady-state memory is unchanged; the first run of each tree is cold-file-cache noise, so the ranges overlap and no speedup or regression is claimed |
| Live | published `FPM.exe` opened its main window and `FPM.exe --exit` returned with **0** processes left | app starts on the .NET 10 runtime |
| Not checked | a clean-VM install/uninstall of the rebuilt setup (owner-gated, no VM here); any CI run (nothing pushed); the four gates' output inside GitHub Actions; a long interactive session for WPF behaviour changes beyond startup; non-125 % DPI and screen-reader runs on .NET 10; Inno's per-user install of **this** build |

### v8.2 §20 acceptance checklist — execution audit (2026-12-11)

The v8.2 card list was already closed except the owner-gated release (V8-23), so this pass executed §20
line by line against the tree instead of re-running cards. Each line below cites the evidence that
proves it; nothing is marked passed on inspection alone.

| §20 line | Status | Evidence |
|---|---|---|
| 460×680 default, System theme live, rail labels never clip | pass | `MainWindow.xaml:9` `Width="460" Height="680"`; V8-03a/03b captures and `ThemeResolutionTests`; rail label fix `b514edb` |
| Pages follow §6.2 in gold, no Microsoft art/sentences/icons | pass (as last captured) | V8-21 150 captures × Light/Dark; V8-22 README; `repo-audit.py` 0 errors today (the 191 warnings are wording reviews) |
| §6.3 surfaces: Health check / Deep cleanup windows, Process / Startup in-app with back arrow + Pop-out | pass | `FeatureWindowService` ctor wires `DeepCleanupViewModel` and `HealthCheckViewModel` through `FeatureWindow`; `MainViewModel.IsSubPage` drives the in-app back arrow |
| Boost rocket stays inside the button; reduced-motion variants | pass | V8-05 `BoostVisualPolicy`/state tests |
| Health check 7 stages, Cancel → Incomplete, Optimize → review → Confirm | pass | V8-06a/b/c runner tests (order, cancel, Unavailable) and the delete-free runner test |
| Every merge M1–M9 keeps a chooser and an old route | pass | V8-04/10b/10c + `--tray-smoke` audit (16 pages / 11 windows) |
| Toolbar pill + vertical dock + "…" flyout, edit live | pass | V8-13a/b/c (docked, layout migration, editor) |
| Troubleshoot typed, confirmed, logged, refusal-tested | pass | V8-14b/c `HelperCommandValidationTests` + page flow |
| Restore lists every FPM change with its undo path | pass | V8-15 (baseline, drift, startup journal, timeline filters) |
| Debloat invisible and CLI-refused until enabled | pass | `Core/Debloat/DebloatFeatureGate.IsEnabled` reads `WindowsDebloatEnabled` (default off); V8-17 `--debloat` exits 3 when off |
| Guided tour skippable and replayable; per-page help | pass | V8-19 (`987bd3b`) |
| Settings searchable with per-section reset; About real | pass | V8-18 (`4d44c3e`) |
| `build-installer.ps1`: setup + portable + checksums from a clean tree; version everywhere; `installer.iss` only | pass, re-run today | fresh `-Portable` run exit 0: setup **52.4 MB**, portable **73.4 MB**, SBOM 21 components; `sha256sum -c` **OK ×3**; version from `app/Directory.Build.props` (1.0.0); `git grep "FPM.iss"` matches only prose, no path |
| Per-user silent install/upgrade/uninstall | pass (2026-12-10) | V8-02 / AR-37 / AR-47 round-trips; **not repeated today** |
| All-users install | **open** | needs elevation; owner |
| README real screenshots, install steps, safety model, credits, disclaimer | pass | V8-22; 18 relative links re-checked today, **0 missing** |
| Repo description/topics and the published Release | **open** | external GitHub changes; owner confirmation only |
| Every §3.1 carried requirement verified | pass except listed open rows | open: D-043 CPU temperature, live debloat apply, Android device actions |
| `.gitignore` audit; `git ls-files` free of forbidden items; gitleaks clean | partly | today `git ls-files` matches **no** forbidden path and no tracked file exceeds 1 MB; **gitleaks is absent on this PC (AR-27)**, so "gitleaks clean" is not re-claimed — the last real scan (R4, 78 commits) was clean |
| Dev-instance isolation exists and captures used it | pass | V8-00b, used by V8-21's 150 captures |
| §3.2 "still valid" rows done or listed open | pass | `ACCEPTANCE_RUNS.md` ledger |

**Two real defects found and fixed by this pass**

1. `SHA256SUMS.txt` was written with `Set-Content`, i.e. CRLF, so `sha256sum -c` failed on WSL/Linux
   (`'FPM-Setup-1.0.0.exe\r': No such file`) while the hashes themselves were correct. The build now
   writes the file with LF through `[IO.File]::WriteAllText`, and the rebuilt output verifies:
   `FPM-portable-1.0.0.zip: OK`, `FPM-Setup-1.0.0.exe: OK`, `sbom.cdx.json: OK`.
2. `BoostCoordinatorTests.CompletedResultReturnsToIdleAfterSettlement` slept a fixed 400 ms for a 120 ms
   settle timer and failed once during `build-installer.ps1` (1 failed / 855 passed) while passing
   3/3 alone and twice in the full suite. It now waits for the phase to settle with a 5 s bound and
   asserts the same thing, so a real regression still fails while thread-pool load no longer does.

Gates after the fixes: build **0/0**, **856 / 856**, `build-installer.ps1 -Portable` exit 0,
`sha256sum -c` OK, `repo-audit.py` 0 errors, `ignore-check.py` 0 problems.

### V9-01 — hygiene (2026-12-11, branch `net10`)

| Step | Command / evidence | Result |
|---|---|---|
| Audit tools | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/tests/test_audit_tools.py` | **0 errors** (191 pre-existing wording warnings) · **0 problems** · 3/3 |
| Ignore rules | `git check-ignore -v` on `New Prompts/AGENTS.md`, `farmanullah-readme/README.md`, `rust/target/x`, `app/artifacts/dev/Debug/net8.0` | the two owner folders were listed as `.New Prompts/` and `.farmanullah-readme/`, so with the leading dot **neither rule matched**; corrected to the real paths, `/rust/target/` added for the coming workspace, `/app/artifacts/` added so 17 MB of generated dev-instance output stops appearing as untracked. `git status` after: clean |
| Provenance | `docs/legal/ASSET_PROVENANCE.md` | font row filled from `FontFamily` in `app/src` (only `Segoe UI Variable Text/Display`, `Segoe UI`, `Consolas`; no font file tracked) and a sounds row from `git ls-files` (no `*.wav`/`*.mp3`/`*.ogg`). The `author-logo.png` row claimed a file that **did not exist** on disk |
| Logo (owner choice) | resized the owner's `farmanullah-readme/assets/logo.png` (2688×1512, 4.6 MB) to **320×180 PNG, 35 KB**, no crop, and wrote both demanded paths | `app/src/PCManager/Assets/Brand/author-logo.png` and `docs/branding/author-logo.png`; the provenance row now records the source, the resize and the date |
| Fresh clone | `git clone --branch net10 . artifacts/clone-check` (HEAD `606e1f8`) → `dotnet restore` → documented build + test commands | build **0 warnings / 0 errors** and **856 / 856** tests from a clean checkout. The very first build of that clone reported 1 warning that did not reproduce on the rebuild and whose text was not captured — recorded as unproven rather than explained away |
| Not checked | no `gitleaks` run (absent, AR-27); the owner folders stay untracked (ignored, not added) | stated |

### V9-03 — licence gates (PARTIAL, 2026-12-11)

| Step | Command / evidence | Result |
|---|---|---|
| UAD licence text | `grep -n "later version" reference/universal-android-debloater/LICENSE` → **4 hits**; `Cargo.toml` → `license = "GPL-3.0"` | the previously committed check claimed **0 hits** — wrong. All four hits are the GPL's own §5 note and the "How to Apply" appendix (line 640), i.e. boilerplate, not a grant. Corrected with the real output; reading stays **GPL-3.0-only** |
| Data scope | `python` comparison of `reference/…/resources/assets/uad_lists.json` and the embedded copy | **2,400 entries, 0.81 MB, JSON-equal** — provenance of the shipped data is now exact (upstream `11f27c6`, `uad_gui` 0.5.1) |
| Owner decision | answered in this session (2026-12-11) | **ask upstream, keep the data gated meanwhile**: nothing removed; Android debloat stays off by default, hidden until enabled and experimental; no new UAD-derived datum while the question is open. Written into `docs/legal/UAD_LICENCE_CHECK.md` |
| Attribution | new `app/src/Core/Assets/android/UAD_NOTICE.txt`; `THIRD_PARTY_NOTICES.md` UAD block rewritten | names the upstream repo, commit, file, entry count, the GPL-3.0-only reading and the open question; the old text wrongly called the licences "compatible" and pointed at `universal-android-debloater-next-generation` |
| Open finding | `grep -rn uad_lists app/src` | `Services/Android/PackageListProvider.cs` fetches `uad_lists.json` from `raw.githubusercontent.com` — a network path **outside the L26 allow-list**. Recorded as an open defect; not changed in this card |
| Not checked | the upstream answer; any change to the Android module | stated |

### V9-02 — Microsoft-material and label audit (2026-12-11)

| Step | Command / evidence | Result |
|---|---|---|
| Search | `grep -ri "circle to act"`, `grep -rin "copilot\|bing\|edge quick\|windows 11 is"` over `app/src`, docs, README (build output and git-ignored plan/prompt files excluded) | **no "Copilot", no "Edge Quick Links", no "Windows 11 is"** anywhere in the product. "Bing" appears only as three tool **destinations** (`bing.com/translator`, a currency search, weather, images) and twice as the substring inside `probing` — no branded label |
| Rename | `Circle to Act` → **`Capture & Act`** in `ToolboxService` (tool title), `AiToolWindowViewModel` (window title), `HomeViewModel` (strip comment + status line), `MainViewModel` (palette entry), `ToolboxViewModel` (shortcut-cleared line), `Strings.resx` (`Ui_a190164008`, `Ui_a82a648e93` → `Capture &amp; Act`, `Capture &amp; Act shortcut`), the Settings search keywords, two Core doc comments, `README.md` and `docs/dev/POPUP_SPECS.md` | 16 replacements in 11 files; `grep -ri "circle to act"` over the product and docs now returns **nothing**. Internal identifiers (`CircleToAct` settings property, `LaunchKind.CircleToAct`, tool id `circle-to-act`, Icon3D key) are unchanged on purpose so existing `settings.json` files keep working |
| Brand list | Toolbox "Quick web links" description said "Open Bing, GitHub and Microsoft Learn." | now "Open your saved web destinations." — the URLs stay as data; no third-party brand is named in FPM's voice |
| i18n | `lint-i18n.ps1` | **79 XAML files; 1,053 keys resolve; 0 hard-coded literals**. The Urdu file carries no `Circle to Act` key, so nothing to translate; neutral fallback still applies |
| Gates | build; tests; strict XAML lint; contrast; IconGen; repo-audit; ignore-check | **0/0**, **856 / 856**, **0 literals**, OK both themes, 113/213, **0 errors** (193 warnings), 0 problems |
| Wording triage | `repo-audit.py` warning classes | of 193 warnings, **36 are `image-needs-provenance-row`** (pre-existing: the tool wants `tools/repo-audit.allow.json`, which does not exist, so every tracked image warns) and **157 are `microsoft-wording-review`**. Every one of those is a legitimate component name FPM must reference — `Microsoft Store`, `Microsoft Defender`, `Microsoft PC Manager` (coexistence detection), `Microsoft Learn` (a link), `Microsoft Extensions`-style package names (already allow-listed in part) — **plus zero marketing sentences**. No row was silenced by editing the audit tool |
| Not checked | no live window was captured with the new label (Home strip, AI Toolbox tile, palette row, Settings shortcut card); Narrator reading of "Capture & Act"; the rename is verified by build, tests, i18n and search only | stated |

### V9-04 — rule engine core (2026-12-11, branch `net10`)

| Step | Evidence | Result |
|---|---|---|
| Model | `app/src/Core/Rules/`: `FactValue` (typed number/text/flag), `RuleModels` (`RuleScope`, `RuleSeverity`, `RuleOperator`, `RuleSuggestedAction`, `RuleCondition`, `RuleExpression`, `Rule`, `RuleOutcome` + statuses) | rules are pure data; no producer lives in this layer |
| Facts | `RuleFactCatalog` — **8** fact names, each naming the real producer: `PcBoostService.GetMemorySnapshot` (`ram.used.pct`, `ram.available.gb`), `StorageService` + `DriveInfo` (`disk.system.free.pct`), `StartupManager` (`startup.enabled.count`), `ProcessService` (`proc.path.in_temp_or_appdata`), `AppSignatureService.Inspect` (`proc.signature.valid`), `WindowsBatteryProbe` (`battery.pct`, `battery.charging`) | a rule naming anything else is **rejected**, so a typo cannot silently disable it |
| Evaluators | `RuleConditionMatcher` (pure; `>`, `>=`, `<`, `<=`, `==`, `!=`; hysteresis only widens a latch, never a limit) and `RuleEngine` (per-condition latches, continuous-hold window `forSeconds`, `cooldownSeconds`, `Reset`) | no I/O in either type: the caller supplies one fact snapshot, so tests decide everything with synthetic facts and the same inputs always decide the same way |
| Loader | `RuleFileLoader` mirrors `rules.schema.json`: `schemaVersion` 1, closed property sets, id/fact patterns, scope/severity/operator/action enums, `explain` ≥ 10 chars, duplicate ids, ordering operators refused on non-numeric facts | every listed rejection is a `RuleFileException` with the reason |
| Overrides | `RuleOverrides.Apply` — enable/disable, `forSeconds`, `cooldownSeconds`, per-fact thresholds | a bad entry (unknown id, wrong type, unknown fact, broken JSON) is **ignored and named in a warning list**, never silently dropped |
| Starter file | `Assets/rules/starter.rules.json` kept unchanged; a test parses it, asserts **5** rules and that every fact it uses is in the catalog, then evaluates all five against a synthetic snapshot | all five reach `Fired`/`Holding` — none `Unavailable` or `NotMatched`, so the shipped file is honest about what FPM measures |
| Tests | `app/tests/PCManager.Tests/RuleEngineTests.cs` — **11** facts: starter parse+evaluate, unknown fact, text ordering, unknown property, hold window, cooldown, hysteresis band, `any` + missing fact, disabled rule, override threshold, bad override warnings | suite **867 / 867** (856 + 11) |
| Gates | build; `repo-audit.py`; `ignore-check.py`; `lint-i18n.ps1` | **0/0**, **0 errors** (193 warnings), **0 problems**, 79 files / 1,053 keys / 0 literals |
| L17 | `RuleOutcome` carries `Rule`, status, reason and evidence only; `SuggestedAction` is advice and `ActsAutomatically` defaults false | no rule can widen a SafetyGuard limit |
| Not checked | no runtime consumer: the Rules page (V9-05) is not built, `starter.rules.json` is still not loaded at startup, and no Home/Health/Process surface reads an outcome yet. No UI, so no Light/Dark or 360–1280 evidence exists for this card | stated |

### V9-73 — elevated helper threat model (2026-12-11)

| Topic | Verified finding | Proof |
|---|---|---|
| Pipe ACL | protected DACL `D:P(A;;FA;;;<userSID>)S:(ML;;NW;;;ME)`, one server instance, `PipeOptions.CurrentUserOnly` deliberately unused (documented why) | `Helper/PipeEndpoint.cs` read in full; no automated proof (needs a second account / live elevated run) |
| Caller identity | **not implemented** — the ACL is the only control, and FPM is unsigned in v1.x so a signature check could not separate it from a same-user program | code read |
| Replay (AR-43) | **no nonce, no sequence**; one-shot helper, so a recorded request needs a fresh UAC launch, but a same-user process can win the connection race and submit a typed command | **kept OPEN with this reason**; the fix needs client-image check plus nonce |
| Command set / allow-lists | closed `HelperCommand` switch with a refusing default; fixed cleanup roots, service/volume/mode allow-lists, fixed exe + args | `ElevatedHelperTests` (3 existing tests) |
| Domain input | moved `IsValidDomain` out of the helper into `Core/HostsDomainValidator` (same rules, now testable, plus `MaxDomainsPerRequest`) and wired `Helper/Program.cs` to it | **new `HelperThreatModelTests`**: 5 accepted, **19 refused** shapes (paths, `..`, wildcard, scheme, port, IP literal, spaces, tabs, backslash, long labels) + null/oversize + the 100 cap |
| Limits / lifetime / logging / failure | 8 192-byte request cap read byte-wise, 60 s connect timeout, 3–30 min command timeouts, one request per launch; log carries no secrets but uses the legacy `FarmanullahPCManager` folder; a crash can leave a partially applied cleanup without an undo entry | documented as open items |
| Document | `docs/dev/HELPER_THREAT_MODEL.md` filled for **every** heading, with open items listed | — |
| Gates | build; tests; repo-audit; ignore-check | **0/0**, **893 / 893** (26 new), 0 errors, 0 problems |
| Not checked | no live elevated launch: the pipe ACL and the 8 192-byte reader still have no automated proof; no new helper command was added (per the card) | stated |

### V9-74 — schema versioning and migrations (2026-12-11) — **DONE**

| Item | State | Proof |
|---|---|---|
| `Core/Persistence/SchemaMigrations` | **done**: `ReadVersion` (absent field = 0 = pre-versioning, unreadable JSON = −1), `TryUpgrade` (copies `<file>.v<from>.bak` first; on a throwing upgrade writes the original bytes back and returns false) | `SchemaMigrationTests` (7 version cases, success backup, failure restore) |
| `settings.json` | **done**: `AppSettings.SchemaVersion`, load path refuses a newer schema without touching the file, migrates 0 → 1 after a backup, exposes `LoadNotice` for the Settings page, corrupt file → defaults + notice | `A_legacy_settings_file_is_read_and_stamped_with_the_current_version`, `A_settings_file_from_a_newer_fpm_is_never_rewritten`, `A_corrupt_settings_file_falls_back_to_defaults_and_says_so` |
| Journals, quarantine index, rules overrides | **done**: `Core/Persistence/VersionedList` reads a 1.0 bare array as version 0 and writes `{schemaVersion, entries}`; cleanup history and the startup journal refuse to write when the existing file is unreadable or newer; the quarantine manifest throws instead of overwriting; debloat run records carry `schemaVersion` and newer ones are skipped and counted (`SkippedNewerRecords`); rule overrides from a newer FPM are ignored with a warning | `JournalSchemaTests` (10 tests: legacy array, envelope, newer, malformed, per-store read/write/refusal) |
| Whitelist, growth watch, toolbox layout, popup history, usage store | **out of the card's list** — these are preferences and caches, not user data; they keep their current shape | stated |
| Gates | build **0/0**, tests **918 / 918** (25 new across both halves), repo-audit 0 errors, ignore-check 0 problems | — |
| Not checked | no real 1.0 profile was upgraded on disk (every fixture is synthetic); the Settings page does not yet display `LoadNotice` (that is V9-05) | stated |

### V9-76 — governance and SPDX headers (2026-12-11)

| Item | State | Proof |
|---|---|---|
| Governance files | present and reviewed: `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `PRIVACY.md`, `THIRD_PARTY_NOTICES.md`, `.github/CODEOWNERS`, `dependabot.yml`, `pull_request_template.md`, `ISSUE_TEMPLATE/{config,bug_report,feature_request,cleaner_false_positive,debloat_tweak}.yml`, `docs/GITHUB_SETTINGS.md` (owner checklist, nothing applied by the agent) | `ls` + read |
| Duplicate forms | `bug.yml` and `feature.yml` were pre-v9 leftovers with the same names as the supplied forms; their extra fields (install method, confirmations, safety flow, alternatives) were **merged into** `bug_report.yml` / `feature_request.yml`, then the two stale files were removed | `git rm`; template folder now has exactly 5 files |
| SPDX headers | `// SPDX-License-Identifier: GPL-3.0-or-later` on **587** tracked `.cs` files (13 already had it); the one tracked generated file (`Icons3D.g.cs`) is skipped by design | script output `added 587 already 13 generated-skipped 1` |
| Header gate | `tools/repo-audit.py` now reports `spdx-header-missing` (aggregate warning, skips `.g.cs`/`.Designer.cs`); after the sweep the warning is gone | `files checked: 824 errors: 0 warnings: 194` |
| Gates | build **0/0**, tests **905 / 905** after the header sweep | — |
| Not checked | the header check is a **warning**, not an error, so a future file without a header will not fail the audit yet; no GitHub setting was changed (owner-only) | stated |

### V9-05 — Settings → Rules page (2026-12-11) — **DONE**

| Item | State | Proof |
|---|---|---|
| Overrides file | **done**: `Core/Rules/RuleOverridesFile` reads and writes `%LOCALAPPDATA%\FPM\rules\overrides.json` in the exact shape `RuleOverrides.Apply` consumes (`{schemaVersion, rules:[{id, enabled, forSeconds, cooldownSeconds, thresholds}]}`); a newer file is reported and not used | `RuleCatalogServiceTests.The_file_round_trips_without_losing_entries`, `A_newer_override_file_is_reported_and_not_used` |
| Catalog service | **done**: `Services/Rules/RuleCatalogService` loads the shipped file from the **embedded** resource (`PCManager.Core.Assets.rules.starter.rules.json`, linked from `app/src/PCManager/Assets/rules/`), applies the overrides, saves them and re-applies, and resets by deleting the file | `The_shipped_rules_load_from_the_embedded_file`, `An_override_round_trips_through_the_file_and_is_applied`, `A_threshold_override_changes_the_condition_and_survives_a_reload` |
| Fact snapshot | **done**: `RuleFactSnapshot` (pure aggregation, 8 tests) + `RuleFactSnapshotService` over the existing memory, system-drive, startup, battery and process measurements; the two process facts use a real `WinVerifyTrust` check (`AuthenticodeVerifier`), so "signed" is not guessed | `RuleFactSnapshotTests` (8) |
| Page | **done**: Settings → Rules section, ordered by scope with each row naming its scope and severity, an Enabled toggle, an editable threshold for single-number rules, `Test now` (one measurement pass, per-rule status + evidence, and the facts that were **not** measured), and `Reset to shipped values` | `RulesViewModelTests` (4: toggle persists, reset restores, invalid threshold refused, test reports measured/unmeasured); screenshot `docs/images/rules-light-1280.png` |
| Wiring | `SettingsSections` entry + search words, section expander, DI registrations, `RulesViewModel` on `SettingsViewModel` | build + the capture below |
| Gates | build **0/0**, tests **935 / 935** (12 new), lint-xaml 0 literals, lint-i18n 80 files / 1061 keys / 0 literals, contrast-check OK, repo-audit 0 errors, ignore-check 0 problems | — |
| Screenshot | `docs/images/rules-light-1280.png` — Light, 1280, dev instance, captured with `tools/capture-rules.ps1`; it shows the section header, the intro, both buttons and the first rule cards with their scope, condition, threshold box and toggle | opened and checked in this pass |
| Not checked | Dark and 360/460/640 widths were **not** captured for this section; `Test now` was not clicked in the live app (the view-model test covers the same path with a stub snapshot); the embedded rule resource was not verified inside the installer output | stated |

### V9-26 — release pipeline dry run (2026-12-11) — **pipeline hardened; dry run owner-gated**

| Item | State | Proof |
|---|---|---|
| Actions pinned by SHA | **done**: `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1` (v7.0.1), `actions/setup-dotnet@0f4a354dd5547a28c70b7853dbd95d5b67886e73` (v6.1.0), `actions/attest-build-provenance@977bb373ede98d70efdf65b84cb5f73e068dcc2a` (v3.0.0) — each SHA read from the action's own release/commit page today, not from memory | `release.yml`; `python -c "yaml.safe_load(...)"` parses it (1 job, 9 steps) |
| Permissions | **done**: job keeps `contents: write` and adds only `id-token: write` + `attestations: write` for the attestation; checkout now sets `persist-credentials: false` | same file |
| Provenance attestation | **added** for the setup exe and the portable zip (the card lists it as a release asset) | step `Attest the build provenance` |
| Draft dry run | **added** a `draft` workflow input (default false) so the dry run creates a **draft** release instead of publishing; the run itself needs the owner to tag `v0.0.0-test` | `docs/GITHUB_SETTINGS.md` § Release dry run |
| README | **done**: new **Unsigned installer** subsection — why there is no signature, the exact `Get-FileHash` / `sha256sum -c` steps, what to do when the hash does not match, and what SmartScreen shows | `README.md` |
| Gates | YAML parses; README link check **37 links, 0 missing** | — |
| Not checked | **the dry run was not executed** — it needs a tag and a draft release, both owner-only; `ci.yml` and `codeql.yml` still reference `@v7`/`@v6`/`@v4`/`@v3` tags (follow-up, not this card); no signing step exists, by design | stated |

### V9-27 — repo health and GitHub presentation (2026-12-11)

| Item | State | Proof |
|---|---|---|
| README | already the full rewrite from the v9 package (265 lines, real screenshots only); the stale `.NET 8` badge is now `.NET 10` | `README.md` head |
| Links | **37 links checked, 0 missing** (relative paths resolved on disk) | script output |
| Social preview | **done**: `docs/images/social-preview.png`, 1280×640, composed from FPM's own emblem and text by `tools/make-social-preview.ps1` (no stock or generated art) | opened and checked in this pass |
| `gh repo edit` command | already prepared in `docs/GITHUB_SETTINGS.md`; the owner runs it | — |
| Gates | repo-audit 0 errors; ignore-check 0 problems | — |
| Not checked | the README was not rendered on GitHub (no push); the social preview is not uploaded (owner action); no Dark-theme README image was added | stated |

### V9-80 — MDM licence and architecture audit (2026-12-11) — **DONE (nothing copied)**

| Item | Finding | Proof |
|---|---|---|
| Licence | **GPL-3.0-or-later**, compatible with FPM. `LICENSE` is the plain GPL-3 text; `Cargo.toml` `[workspace.package] license = "GPL-3.0-or-later"`; **all 20** `crates/*/Cargo.toml` use `license.workspace = true` | read crate by crate; recorded in `docs/legal/MDM_LICENCE_CHECK.md` |
| Toolchain | edition 2024, `rust-version = "1.98"`; this PC has cargo/rustc **1.100.0**, so the vendored crates will build here | `cargo --version`, `rustc --version` |
| Crates to vendor | `mdm-engine`, `mdm-torrent`, `mdm-tools`, `mdm-ipc` (adapted); `mdm-nmhost` later | table in the licence check |
| Not reused | the egui app and **all** its assets (Lucide/Tango/Silk/Fluent/Adwaita/Breeze icons, browser logos, flags, app icon), `craft-libs` git deps, `mdm-cli`, `mdm-mcp`, and the adblock/debrid/geo/extract/aria2/remote/cnl/crash/version/android/filedialog crates | same table, with the reason per row |
| ffmpeg | MDM's own recipe read: Windows build **LGPL 2.1+** (no `--enable-gpl`, Schannel TLS), Android **LGPL 3+** (OpenSSL 3). **FPM bundles nothing**: it uses the user's yt-dlp / ffmpeg / gallery-dl and reports a missing tool as "Unavailable" | `docs/legal/DOWNLOADS_TOOLS.md` |
| IPC contract | written: named pipe with the helper's protected DACL, `ipc.json` discovery + token, one JSON line per message, **1 MiB** cap, `hello`/`init`/`ready` handshake, closed command and error lists, 500 ms progress coalescing, 60 s idle exit, versioned `state.json` | `docs/dev/DOWNLOADS_IPC.md` |
| Gates | repo-audit 0 errors; ignore-check 0 problems; no code, no dependency and no binary added | — |
| Not checked | the crates were **not** built or `cargo tree`-ed (that is V9-81, and it needs the vendoring first); MDM's optional engine features and their dependencies were not audited; no MDM binary was run and nothing was downloaded | stated |

### V9-49b — Rust workspace, toolchain pin and CI stage (2026-12-13) — **DONE (deny/audit blocked)**

| Item | Evidence | Result |
|---|---|---|
| Inventory | `docs/freebuff/v9/cards/V9-49b.md` step 1 assumes existing Rust crates | There were **none** in the tree, so the workspace starts with the first FPM-owned crate instead of an empty one (`cargo test` on an empty workspace fails with "the workspace has no members") |
| Workspace | `rust/Cargo.toml` (resolver 3, edition 2024, `rust-version = "1.98"` from MDM's `Cargo.toml`, `license = "GPL-3.0-or-later"`, workspace lints), committed `rust/Cargo.lock` | Members `crates/framing`; `Cargo.lock` lists only `fpm-dl-framing` — **zero third-party dependencies** |
| First crate | `rust/crates/framing` (`fpm-dl-framing`): the line framer and token matcher for the V9-80 IPC contract (1 MiB cap, `\n` framing, `hello`/`init`/`ready` handshake, constant-shape token compare) | 9 unit tests |
| Toolchain | `rust/rust-toolchain.toml` → channel `1.100.0` (installed here; `rustc 1.100.0 (0ef1bc386 2026-11-09)`), components rustfmt + clippy | rustup read the file and used it for every command below |
| Supply-chain config | `rust/deny.toml`: advisories v2, licence allow-list (incl. GPL-3.0-or-later), `multiple-versions = "warn"`, unknown registry/git = `deny` | In place for the first real run |
| `cargo fmt --check` | `cd rust && cargo fmt --check` | **clean** (no diff) |
| `cargo clippy -D warnings` | `cargo clippy --offline --all-targets -- -D warnings` | **clean**, 0 warnings |
| `cargo test` | `cargo test --offline --workspace` | **9 passed, 0 failed** (+0 doc tests) |
| `cargo build --release` | `cargo build --offline --workspace --release` | finished, `target/release` built |
| `cargo deny check` / `cargo audit` | `cargo deny --version`, `cargo audit --version` | **NOT RUN — `error: no such command: deny` / `audit`.** Neither tool is installed on this PC and installing them needs a crates.io fetch the L26 allow-list does not cover; raised as **AR-48**. Nothing to inspect yet anyway (no third-party deps) |
| Installer stage | `build-installer.ps1` new `== 3b/6 Rust` block: looks up `cargo` and throws "install the toolchain pinned in rust\rust-toolchain.toml" when absent, then runs `cargo test --offline --workspace` and `cargo build --offline --workspace --release`, failing the build on a non-zero exit; `-SkipTests` does not skip it | Script re-parsed with the PowerShell parser → **parse OK**; the two cargo commands were executed verbatim (9/9, release build finished) but the **full installer run was not re-executed** in this pass |
| `.gitignore` | `/rust/target/` already listed (lines 23 and 100) | No change needed; `git status` shows no `target/` files |
| CI job | `.github/workflows/ci.yml` new `rust` job, `working-directory: rust`: `rustup show active-toolchain`, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`; `actions/checkout` pinned by SHA, `persist-credentials: false`. No third-party toolchain action is used — the preinstalled rustup honours `rust-toolchain.toml` | SHA looked up, not remembered: `git ls-remote https://github.com/actions/checkout "refs/tags/v7*"` → `3d3c42e5aac5ba805825da76410c181273ba90b1 refs/tags/v7.0.1` (matches the pin) |
| YAML validity | `python -c "yaml.safe_load(...)"` | jobs `['build-test', 'ui-gates', 'rust', 'secret-scan']`, 5 steps in `rust` |
| Not checked | no `cargo deny` / `cargo audit` (AR-48); the CI `rust` job has not run (nothing is pushed, AR-23); the full `build-installer.ps1` was not re-run end to end, only its Rust commands and its syntax; no MDM code was vendored (V9-81) and nothing was downloaded |

### V9-81 — download engine vendoring, scope check (2026-12-13) — **PARTIAL (blocked, nothing copied)**

| Item | Evidence | Result |
|---|---|---|
| Upstream pin | `git -C reference/misterdownloadmanager rev-parse HEAD` → `0c453708a472f5a30bda022ba1f72eac683e6f6d`, commit date 2026-12-11 | Written into `rust/UPSTREAM.md` as the commit every future row uses |
| Size of the chosen crates | `find crates/<c> -name '*.rs' \| xargs wc -l` → engine **47,874**, tools **46,083**, torrent **13,351**, labserver **12,151**, ipc **7,381** lines | Recorded; this is a multi-session port, not a copy of a small module |
| Dependency shape | `crates/engine/Cargo.toml`: ~45 direct deps (tokio, reqwest, rustls, rustls-platform-verifier, hickory-resolver, suppaftp, socket2, rquickjs, brotli-decompressor, zstd, sha1/sha2/md-5/crc32fast, windows-sys, …), many as `workspace = true` (version-less until the workspace table is flattened) | Written into `rust/UPSTREAM.md` |
| Blocker 1 — git dependency | `Cargo.toml:36` `craft-atomic = { git = "https://github.com/storytold/craft-libs", rev = "3eb5b528…" }`; `docs/legal/MDM_LICENCE_CHECK.md` excluded the `craft-libs` git deps, and `rust/deny.toml` sets `unknown-git = "deny"` | Engine cannot be vendored as-is: `craft-atomic` needs a local replacement or its own licence-checked vendoring. **Owner/plan decision** |
| Blocker 2 — first Rust fetch | A build of the graph needs a crates.io fetch (the Rust equivalent of `dotnet restore`; no runtime network is involved and the card's "tests pass without Internet access" still holds) | Not started; called out explicitly because it is the first Rust fetch in this tree and mirrors the UAD network question |
| Blocker 3 — C build step | `rquickjs` compiles QuickJS from C for the PAC parser; bindgen/libclang is only for 32-bit, win7 and Android targets, so `win64` avoids it | Recorded; needs a licence read of QuickJS before it is credited in `THIRD_PARTY_NOTICES.md` |
| Not done | Nothing was copied into `rust/crates/`, nothing was built, nothing was downloaded, no `fpm-dl.exe`, no supervisor, no labserver test, no Mark-of-the-Web code | Stated plainly: V9-81 is **not** complete |

### V9-81 — sidecar protocol layer (2026-12-13) — **PARTIAL (crate landed, engine still blocked)**

| Item | Evidence | Result |
|---|---|---|
| New crate | `rust/crates/ipc` → `fpm-dl-ipc`, workspace deps only `fpm-dl-framing` + `serde`/`serde_json` | Implements `docs/dev/DOWNLOADS_IPC.md`: `ClientMessage` (init/add/pause/resume/cancel/list/limits/shutdown), `ServerMessage` (hello/ready/added/items/state/limits/progress/completed/failed/error/bye), `DownloadKind`, `DownloadState`, the **13** error codes, `DownloadItem`, `parse_client`/`parse_server`, `to_line`, and `Discovery` for `ipc.json` |
| Contract details honoured | unknown properties ignored; unknown `type` → `ErrorCode::UnknownType` (not a closed pipe); `total` omitted when the server sent no length; `maxConnections`/`maxBytesPerSecond` camelCase; `protocol = 1` | Verified as **wire text** in `tests/protocol.rs`, not as Rust values |
| Discovery file | `Discovery::{new, speaks_our_protocol, accepts_token, write_to, read_from, remove}` — atomic write (sibling `.tmp`, then rename), token compared with `fpm_dl_framing::token_matches`, a newer protocol is **spotted, not retried** | Tests cover round-trip, second write replacing the first, no `.tmp` left behind, malformed file → `InvalidData`, token mismatch, remove of a missing file |
| Dependency fetch | `cargo test` fetched serde/serde_json from crates.io (`serde 1.0.230`, `serde_json 1.0.157` and 7 transitive crates) — the first Rust dependency fetch in this tree, the same class of build-time step as `dotnet restore` | Committed `rust/Cargo.lock` (112 lines); no runtime network, no MDM code |
| Gates | `cargo fmt --all` applied; `cargo test --workspace` → **29 passed** (9 framing + 20 ipc), 0 failed; `cargo clippy --all-targets -- -D warnings` → **clean** (workspace lints: `unsafe_code = forbid`, `missing_docs = warn`, clippy `all` + `pedantic`) | Every file < 400 lines (largest 346) |
| Licences | `cargo metadata --format-version 1` → 11 third-party crates, all MIT / Apache-2.0 / Unlicense / Unicode-3.0, each on `rust/deny.toml`'s allow-list | Added to `THIRD_PARTY_NOTICES.md` as the Rust dependency table, with the caveat that `cargo deny` has not run (AR-48) |
| Not done | No pipe, no `fpm-dl.exe`, no supervisor, no engine, no labserver test, no Mark-of-the-Web; `mdm-engine` still blocked on the `craft-atomic` git dependency and its ~45-dep graph (see the entry above) | V9-81 remains **incomplete** |

### V9-81 — Mark of the Web on finished downloads (2026-12-13) — **PARTIAL (crate landed)**

| Item | Evidence | Result |
|---|---|---|
| New crate | `rust/crates/motw` → `fpm-dl-motw`, **no dependencies** | `ZoneTransfer::internet`, `render`, `parse`, `mark`, `read_mark`; constants `ZONE_STREAM = ":Zone.Identifier"`, `ZONE_INTERNET = 3`, `MAX_HOST_URL = 2048` |
| What it writes | `mark()` writes `[ZoneTransfer]\r\nZoneId=3\r\nHostUrl=<url>\r\n` into the file's own NTFS stream via `std::fs` on `<path>:Zone.Identifier`; the downloaded bytes and their hash are never touched | `the_downloaded_bytes_are_untouched` compares the file after marking; `the_stream_is_what_explorer_expects` asserts the exact text |
| Guards | scheme allow-list `http`/`https`/`magnet` only; empty, over-long (> 2048) or **control-bearing** URLs refused (a `\r\n` would forge a second property); relative paths and any `..` component refused; a file that does not exist is refused | 14 tests, each refusal asserted by its error kind |
| Read back | `read_mark` returns `None` when no stream exists, and parses a stream Windows or another download manager wrote, ignoring properties like `ReferrerUrl`; a missing or non-numeric `ZoneId` is `InvalidData` | `parsing_tolerates_the_properties_other_tools_add`, `a_stream_without_a_numeric_zone_is_invalid_data` |
| Gates | `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings` clean (two `doc_markdown` hits fixed by wording, not by an allow); `cargo test --workspace` → **43 passed** (9 framing + 20 ipc + 14 motw), 0 failed | Files 191 + 209 lines |
| Not checked | **No download was marked for real**, because there is no engine yet: the mark is proven against a file the test writes, not against a completed transfer. Explorer's *Unblock* checkbox, Office `Protected View` and SmartScreen behaviour for a marked file were **not** observed on this PC. `cargo deny`/`cargo audit` still absent (AR-48) | Stated plainly |

### V9-81 — versioned queue file for the sidecar (2026-12-13) — **PARTIAL (crate landed)**

| Item | Evidence | Result |
|---|---|---|
| New crate | `rust/crates/store` → `fpm-dl-store` (deps: `fpm-dl-ipc`, serde, serde_json) | `Store::{open, items, notice, writable, replace_items, save}`, `StoreNotice::{MigratedFromVersionZero, NewerFile, Corrupt}`, `SCHEMA_VERSION = 1` |
| Rule 1 — versioning | The file is `{ "schemaVersion": 1, "items": [ … ] }`; a **bare array** (the pre-versioning shape) and an object with `schemaVersion: 0` are both read and reported as `MigratedFromVersionZero` | `a_bare_array_from_before_versioning_is_upgraded`, `an_object_with_version_zero_is_treated_the_same_way` |
| Rule 2 — newer FPM wins | A file with a higher `schemaVersion` is read for the items this build understands, reported as `NewerFile(n)`, and `save()` then fails with `PermissionDenied`; the test asserts the file's **bytes are unchanged** afterwards | `a_queue_from_a_newer_fpm_is_read_but_never_overwritten` |
| Rule 3 — no silent wipe | Unreadable or shape-invalid JSON is copied to `state.json.corrupt.bak` before the queue starts empty, and the store stays writable | `a_corrupt_file_is_kept_beside_the_new_one`, `an_object_without_items_is_corrupt_rather_than_empty` |
| Rule 4 — atomic | Sibling `.tmp`, then a rename over the target; the folder is created when missing | `saving_creates_the_folder_and_leaves_no_temporary_file` |
| Same shape as the protocol | Items are `fpm_dl_ipc::DownloadItem` — the exact struct `list` answers with — so the file cannot drift from the wire format | type used in the crate's public API |
| Gates | `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings` clean (two `assert_is_empty` hits fixed by asserting the length); `cargo test --workspace` → **53 passed** (9 framing + 20 ipc + 14 motw + 10 store), 0 failed | Files 194 + 233 lines |
| Not checked | Resume data (segment map) is **not** stored yet — the contract leaves its shape open until the engine is vendored, and nothing is invented here. No sidecar process writes this file yet. `cargo deny`/`cargo audit` still absent (AR-48) | Stated plainly |

### V9-81 — the sidecar's own re-checks on a command (2026-12-13) — **PARTIAL (validation landed)**

| Item | Evidence | Result |
|---|---|---|
| Why | The contract's security rule 3 says the client validates and the **sidecar re-checks** | A token proves who the client is, not that its input is sane, so the checks live in the sidecar's own crate |
| URL | `check_url`: `http://`, `https://`, `magnet:` only; `file:`, `ftp:`, `data:`, `javascript:`, protocol-relative, a bare Windows path, an empty value, control characters and > 8192 bytes are all `bad-url` | 11 tests; the control-character case is the header/log-injection one |
| Folder | `check_dir`: absolute, no `..` component, exists, is a folder, and a **write probe** (create + remove a uniquely named empty file) succeeds; anything else is `bad-path` | `the_write_probe_leaves_nothing_behind` asserts the folder is empty afterwards; a file passed as a folder is refused |
| Checksum | `check_checksum`: `sha256:`/`SHA256:` prefix or a bare value, exactly 64 hex digits, either case; `md5:`, `sha1:`, wrong length, non-hex and a padded value are `bad-checksum` | Covered in `both_checksum_spellings_of_a_sha256_pass` / `anything_that_is_not_a_sha256_is_a_bad_checksum` |
| Gates | `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo test --workspace` → **64 passed** (9 framing + 31 ipc + 14 motw + 10 store), 0 failed | No new dependency |
| Not checked | Scheme matching is case-sensitive (`HTTPS://…` is refused) — deliberate, and stated in the test, because a browser never sends an upper-case scheme and accepting both spellings widens the parsing surface. No engine calls these yet. `cargo deny`/`cargo audit` still absent (AR-48) | Stated plainly |

### V9-81 — `craft-atomic` replaced (2026-12-13) — **blocker 1 of 3 cleared**

| Item | Evidence | Result |
|---|---|---|
| Why it was blocked | `mdm-engine` calls `craft-atomic`, which comes from `git = "storytold/craft-libs"`; that git source is excluded by `MDM_LICENCE_CHECK.md` and denied by `rust/deny.toml` (`unknown-git = "deny"`) | The engine could not be vendored with that dependency in place |
| How small the surface is | `grep -rn "craft_atomic" crates/engine crates/ipc` → **7 call sites**: `download.rs` ×2, `state.rs` ×2, `repair.rs` ×1, `ipc/src/lib.rs` ×1 | Seven items total: `atomic_write`, `retry_rename`, `RenameRetry::platform()`, `WriteOptions::default()`, `with_new_file_permissions`, `NewFilePermissions::Private` |
| Replacement | New crate `rust/crates/atomic` → `fpm-dl-atomic`, **no dependencies**: `atomic_write(path, bytes)` (temp file beside the target, then rename, parent folder created) and `retry_rename(RenameRetry, closure)` (20 attempts, 25 ms doubling to 200 ms ≈ 2.4 s) | `RenameRetry` is a value: `platform()`, `with_attempts()`, `with_delays()`, `attempts()` |
| Why the retry exists | On Windows an antivirus scanner or the indexer holds a freshly written file for a few milliseconds and the rename fails with a sharing violation | `a_rename_that_meets_a_lock_succeeds_on_a_later_attempt` (fails twice, then succeeds) and `a_rename_that_never_succeeds_returns_its_last_error` (3 attempts, last error preserved) |
| What is deliberately **not** reproduced | Upstream's `WriteOptions::with_new_file_permissions(NewFilePermissions::Private)` sets a private DACL through a Windows security call; this workspace forbids `unsafe` | Documented in the crate's module docs and in `UPSTREAM.md`: FPM writes its data files inside folders it creates with a user-only ACL, so the folder is the protection |
| Other tests | new file leaves no temporary behind, replace over an existing file, 64 KiB binary content byte-identical, missing parent folder created, a zero budget is treated as one attempt, and 40 alternating 64 KiB writes never expose a mixed file | 9 tests |
| Gates | `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings` clean (one collapsible-`if` hit fixed by writing the filter, not by an allow); `cargo test --workspace` → **73 passed** (9 framing + 31 ipc + 14 motw + 10 store + 9 atomic), 0 failed | Files 151 + 168 lines |
| Still blocked | Blocker 2 (the ~45-crate graph needs a crates.io fetch) and blocker 3 (`rquickjs` builds QuickJS from C) remain, and nothing from `mdm-engine` has been copied | V9-81 still incomplete; `cargo deny`/`cargo audit` still absent (AR-48) |

### V9-81 — licence gate for the engine's dependencies (2026-12-13) — **blocker 3 cleared**

| Item | Evidence | Result |
|---|---|---|
| What was read | `crates/engine/Cargo.toml` in the pinned upstream tree (`0c453708…`): every `[dependencies]`, `[target.*.dependencies]` and dev-dependency section → **53** direct dependencies; versions from that tree's `Cargo.lock`; licences from `cargo info <crate>@<version>` (published metadata, not memory) | `docs/legal/DOWNLOADS_DEPENDENCIES.md` (93 lines) carries the 53-row table |
| Result | **53 / 53** resolved, **0** unknown; nothing proprietary; nothing that conflicts with GPL-3.0-or-later | Licence distribution: 33 × `MIT OR Apache-2.0`, 9 × `MIT`, 2 × `Apache-2.0 OR ISC OR MIT`, 2 × `CDLA-Permissive-2.0`, 2 × `Apache-2.0`, 1 × `BSD-3-Clause`, 1 × `BSD-3-Clause AND MIT`, 1 × `BSD-3-Clause/MIT`, 1 × `GPL-3.0-or-later` (the lab server), 1 × `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| Finding 1 | `webpki-root-certs` and `webpki-roots` are **CDLA-Permissive-2.0** (Mozilla's root certificates as data), which was **not** on `rust/deny.toml`'s allow-list and would have failed the licence check | Added to the allow-list with the reason in a comment. Not verified by a run (AR-48) |
| Finding 2 | `brotli-decompressor` declares `BSD-3-Clause/MIT` — a slash, which is not valid SPDX, so `cargo-deny` reports an ambiguity | Needs a `[[licenses.clarify]]` entry with the crate's licence-file hash; **not** invented here because the tool cannot run on this PC (AR-48) |
| Finding 3 — blocker 3 of the vendoring | `rquickjs`/`rquickjs-sys` compile QuickJS from C. QuickJS' licence read from `bellard/quickjs` `LICENSE` on 2026-12-13: MIT, "Copyright (c) 2017-2021 Fabrice Bellard, Copyright (c) 2017-2021 Charlie Gordon" | MIT is allowed, so the C build is not a licence problem; the two copyright lines are owed to `THIRD_PARTY_NOTICES.md` when the crate is vendored (nothing to credit yet) |
| Not checked | Transitive dependencies (hundreds) were not enumerated — that is `cargo deny`'s job (AR-48); per-crate copyright lines were not collected; the `deny.toml` edit was not validated by running the tool | Stated in the document itself |

### V9-81 — `mdm-engine` vendored and compiling in the workspace (2026-12-13) — **step 1 done**

| Item | Evidence | Result |
|---|---|---|
| Feasibility proven before copying | Built the crate in a throw-away tree under `rust/target/probe/` (git-ignored): flattened its 53 `workspace = true` versions from the upstream workspace table, pointed `craft-atomic` at `crates/atomic`, generated the six `[target.'cfg(…)'.dependencies]` sections | `cargo metadata` → **270 packages resolved**, 0 unresolvable; `cargo check` → finished. Two rounds of errors were **my manifest**, not the code: a Windows path written with backslashes, then the six `target` sections I had failed to emit (`windows-sys`, `windows-registry`, 5 errors) |
| Vendored | `rust/crates/engine`: **40 `.rs` files, 29,635 lines** of upstream `src/` (the 47,874 figure included its `tests/` and `examples/`, which are not copied yet) | `// SPDX-License-Identifier: GPL-3.0-or-later` added as line 1 of all 40 files (upstream had no SPDX and no copyright line); nothing else in a header touched |
| Local changes | `craft-atomic` → `fpm-dl-atomic` (one dependency line + its three calling files), flattened dependency versions, `browser-connection` off by default, own `[lints]` table (`unsafe_code = "allow"`, `missing_docs = "allow"`) instead of FPM's workspace lints, tests/examples not copied | All listed in `rust/UPSTREAM.md` under "Local changes to `mdm-engine`" |
| Build | `cargo check -p mdm-engine` in the workspace → **Finished, exit 0** (141 crates checked in that run; the full graph is 270 packages, `Cargo.lock` now 320 entries) | The engine type-checks against FPM's replacement crate, on this PC, with no Internet at runtime |
| Dependencies actually built | aws-lc-sys (BoringSSL), rustls, reqwest, tokio, hickory-resolver, suppaftp, socket2, zstd, brotli-decompressor, windows-sys 0.101, windows-registry; `rquickjs`'s C build is not reached because `browser-connection` is off | Heaviest C build in the tree now, and it succeeded here (cmake present) |
| Gates after the change | `cargo fmt --check` on the five FPM crates → clean; `cargo clippy --workspace --exclude mdm-engine --all-targets --locked -- -D warnings` → clean; `cargo test --locked --workspace --exclude mdm-engine` → **73 passed**; `build-installer.ps1` re-parsed (OK); `ci.yml` re-parsed (6 rust steps) | Gates stay green with the vendored crate in the tree |
| Policy changes this forced | CI and the installer now run `cargo check -p mdm-engine` and exclude it from `fmt`/`clippy`/`test`; the installer's Rust stage drops `--offline` and keeps `--locked` | Reason: vendored code is not FPM's code, and its unit tests need the lab server (step 3). Both files say so in a comment |
| **Not checked** | The engine's own `#[cfg(test)]` modules **do not compile yet** (78 errors): they need `rcgen`, `tempfile`, `proptest`, `cap`, `sysinfo`, `brotli` and `mdm-labserver`, which are dev-dependencies and the lab server is not vendored. Nothing exercises the engine at runtime: no `fpm-dl.exe`, no pipe, no download. `cargo deny`/`cargo audit` still absent (AR-48) | Stated plainly: this is step 1, not the card |

### V9-81 — lab server vendored, the engine's own suite runs offline (2026-12-13) — **step 3 under way**

| Item | Evidence | Result |
|---|---|---|
| Lab server vendored | `rust/crates/labserver`: 23 `.rs` files, 11,175 lines, plus its `assets/` test pages (`page.css`, `stream.js`, `feed.js` — `include_str!`ed by `pages.rs`, so the crate does not compile without them) | SPDX line added to every file; manifest flattened the same way as the engine's; no git dependency in its 26 dependencies, which were all checked before copying |
| Test fixtures | `crates/engine/tests/` (17 fixture files + the integration tests) and `fuzz/seeds/zip_directory/` → `rust/fuzz/seeds/` (the one seed `src/remotezip.rs` embeds) | Without them the test target failed with 12 `couldn't read …` errors; with them it builds |
| Engine dev-dependencies | Flattened from upstream's table: `cap`, `sysinfo`, `proptest`, `rcgen`, `serde_json`, `tempfile`, `brotli`, `tokio` (`test-util`), `mdm-labserver` (path) | `cargo test -p mdm-engine --no-run` → **EXIT 0**, 27 test binaries |
| **Full engine suite run** | `cargo test -p mdm-engine` → **629 passed, 0 failed**, 27 test targets, **EXIT 0**, ~9 minutes on this PC | Everything ran against the **vendored loopback lab server**; no Internet, no real video or torrent |
| Card's own list, evidenced by test names | resume: `planner::tests::save_resume_round_trip`, `a_download_resumed_after_its_address_expired_goes_on`, `spread_shares_a_resumed_download_among_more_connections`; redirects: `a_cookie_set_on_a_redirect_goes_back_to_its_host`, `a_name_only_the_redirected_answer_gives_is_the_files`, `pin_does_not_cross_hosts_or_redirects`; range errors: `content_range`, `a_cdn_ignoring_one_range_in_three_stays_segmented`, `a_cdn_ignoring_the_first_range_stays_segmented`; drops: `another_file_or_a_refusal_drops_a_mirror_at_once_a_hiccup_does_not`, `a_free_connection_takes_over_what_a_stalled_one_has_not_received`; limits: `limiter::tests::{limits_average_rate, counts_what_went_through, a_new_limit_applies_to_a_wait_already_started}` | The card's step-3 subjects are covered by upstream tests, run here |
| Real defect found and fixed | First full run: **338 passed, 1 failed** — `cookies::tests::a_given_cookie_in_utf8_goes_as_it_came` panicked at `cookies.rs:422`. Cause: `header_for` built the `Cookie` header with `HeaderValue::from_str` (visible ASCII only), so a UTF-8 value `give` had accepted was silently dropped — contradicting both the test and `give`'s own comment. Fixed with `from_bytes`; recorded as local change 7 in `rust/UPSTREAM.md` | Re-ran the single test (pass) and then the whole suite (629 / 629). Not skipped, not allowed, not weakened |
| Gates after the change | `cargo fmt --check` on the five FPM crates → clean; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` → clean; `ci.yml` parse → rust job runs `cargo test --workspace --locked`; `build-installer.ps1` parse → OK and its Rust stage is back to `cargo test --locked --workspace` | The exclusions that remain are for **lint posture** (vendored code) only; testing is no longer excluded |
| Not checked | `fpm-dl.exe`, the pipe, the supervisor and MOTW wiring still do not exist, so nothing end-to-end has run; no Windows job has executed this workflow (AR-23); `cargo deny`/`cargo audit` still absent (AR-48) | V9-81 is not finished: steps 1 and 3's test foundation are in, step 2 is not |

### V9-81 — FPM's side of the engine handshake (2026-12-13) — **step 2 started**

| Item | Evidence | Result |
|---|---|---|
| New: discovery reader | `app/src/Services/Downloads/DownloadsDiscovery.cs` — `DownloadsDiscovery(Pipe, Token, ProcessId, Protocol)`, `SpeaksSupportedProtocol` (protocol 1), `TryLoad(path, out …)`, `TryParse(text, out …)` | Prints the contract's four properties; a missing file means "the engine is not running" and is not an error |
| Defensive cases | Missing/blank/not-JSON/array/string text, each of the four properties missing, each of the wrong type, an empty pipe name or token, a file held open by another process | 21 tests; a **real bug found by them**: `JsonElement.TryGetInt32` **throws** on a non-number kind, so a `"pid":"1"` file crashed the reader instead of returning false — the kind is now checked first |
| New: restart policy | `app/src/Services/Downloads/SidecarRestartPolicy.cs` — `DelayFor(attempt)` 1/2/4/8/16 s then a 30 s ceiling, `CanRestart` after **5** attempts, `Reset()`, `IsHealthy(uptime)` at 60 s | Pure value logic, no clock and no process, so the schedule is tested exactly as it runs: 10 tests, including that the ceiling is never exceeded over 40 attempts and that the policy gives up rather than respawn-looping |
| Gates | `dotnet build app/PCManager.sln … --no-restore` → **0 warnings, 0 errors**; `dotnet test` → **966 / 966** (935 before this change, +31) | Two `using Xunit;` omissions and one `using var _` clash with an `out _` were the only build errors, fixed in the source rather than by disabling a rule |
| Not done | No process is started and no pipe is connected: the supervisor that uses these two pieces, `fpm-dl.exe` itself and its pipe are **not written**. Nothing is registered in DI or shown in the UI yet, because there is nothing real to show | The card stays open; this is the half that can be built and proven before the binary exists |

### V9-81 — the sidecar's pipe and three-line handshake (2026-12-13) — **step 2 transport in**

| Item | Evidence | Result |
|---|---|---|
| New: transport crate | `rust/crates/pipe` (`fpm-dl-pipe`, deps `fpm-dl-framing`, `fpm-dl-ipc`, `serde_json`, `tokio`): `PipeServer::bind`/`accept`, `PipeConnection::{next_line, send_line, send_message}`, `HandshakeError`, `greet`/`greet_with`, `INIT_TIMEOUT` 5 s, `EXIT_PROTOCOL_MISMATCH` 3 | Windows-gated (`#[cfg(windows)]`); the contract's transport, framing cap and handshake, nothing else |
| Name claim | `bind` creates the first instance with `first_pipe_instance(true)` and **keeps** it. `cargo test` caught the first version dropping the claiming instance to "reserve" the name — which released it, so a second process could bind the same pipe | Test `a_name_another_process_already_owns_is_refused` now proves a second `bind` fails with the Windows error kept |
| Real bug 1 — empty line | `a_wrong_token…` and `the_handshake_completes…` failed with `ERROR_PIPE_NOT_CONNECTED (232)`. `fpm_dl_ipc::to_line` **already ends with `\n`**, and `send_line` appended another, so every handshake message was followed by an empty line. The client read the empty line as the answer and closed; the engine's next write then failed | Added `send_message` (writes a `to_line` payload as-is) and used it in `greet`; `send_line` stays for raw text. Debugged by bisecting with two transport tests that reproduced and then isolated the shape, then instrumenting `greet` — the fix is in the source, no test was weakened |
| Real bug 2 — a refusal left the client waiting | The wrong-token test hung: `greet` returns `Unauthorized` but the test kept the connection, so the client blocked on a line that would never come. The contract says the connection **ends** on a refusal, so the test now drops it and reads EOF through a lenient helper | The engine must close the connection on every `HandshakeError`; `fpm-dl.exe`'s accept loop will do exactly that |
| Tests | **12 / 12** (`cargo test -p fpm-dl-pipe`): handshake completes with the right token, wrong token gets no `ready`, a command instead of `init` is refused, another protocol number is reported with exit code 3, `greet_with` can announce a chosen number, silence times out (100 ms in the test), a line over the 1 MiB cap is refused, CRLF is accepted and stripped, a closed client is `Ok(None)` rather than an error, the name claim, two writes in a row, and a write after a read | Every case runs against a real named pipe on this PC |
| Gates | `cargo fmt --all --check` → clean; `cargo clippy -p fpm-dl-pipe --all-targets -- -D warnings` → clean; suite run with `--test-threads=1` → 12 passed | A stale hung test executable held the output file (`LNK1104`) once; killed the leftover process, not the build settings |
| Security deviation | The pipe uses Tokio's safe API, so its DACL is the process default (user, `SYSTEM`, `Administrators`), not the user-only protected DACL the contract asks for — a custom one needs the `unsafe` Windows-sys calls this workspace forbids. The token from `ipc.json` (user-only ACL) is still required before any command, so an administrator or `SYSTEM` gains nothing they cannot already do | Recorded in `docs/dev/DOWNLOADS_IPC.md` under Transport, with the reason and the condition to revisit |
| **Not checked** | Nothing ran end to end: there is no `fpm-dl.exe`, so no process created this pipe, no `ipc.json` was written by it, no download started and MOTW was not applied to a real transfer. The client side is the test helper and the C# supervisor does not exist yet. Explorer/Office/SmartScreen behaviour unobserved; `cargo deny`/`cargo audit` still absent (AR-48) | V9-81 stays open: the binary and the supervisor are next |

### V9-81 — `fpm-downloads.exe`: the sidecar runs a real download (2026-12-13) — **step 2 done**

| Item | Evidence | Result |
|---|---|---|
| New: the binary | `rust/crates/sidecar` (`fpm-dl-sidecar`, bin `fpm-downloads`): `main.rs` (startup, single instance, `ipc.json`, accept loop, idle exit), `session.rs` (handshake, commands, event forwarding), `queue.rs` (queue, engine calls, completion work), `job.rs` (state mapping, progress coalescing, failure codes), `paths.rs`, `token.rs` | The contract's transport, commands and events, on top of `fpm-dl-pipe`, `fpm-dl-ipc`, `fpm-dl-store`, `fpm-dl-motw` and `mdm-engine` |
| Single instance, discovery | `PipeServer::bind` failing means another sidecar owns the pipe → the second one exits **0** immediately; otherwise it writes `ipc.json` (pipe, 64-hex token, pid, protocol) and deletes it on the way out | Both exercised: the token is 32 random bytes from `getrandom`, never a fallback |
| Commands wired | `add` (validates URL, folder, checksum, name and kind; refuses a duplicate URL+folder), `pause` (cancel + keep resume state, reported as **paused** although the engine says cancelled), `resume` (engine `resume` when a state file exists, else a fresh start), `cancel` (cancel + delete the resume state and the `.mdm.part`), `list`, `limits`, `shutdown` (`bye`, then exit 0) | A resumed download keeps its bytes; a cancelled one leaves nothing in the user's folder |
| Engine driving | `Download::start_or_resume_own` with `Destination::Dir`/`Free`, resume states kept in `<data>/resume` (`state::keep_states_in`), a shared `Limiter` for the engine-wide rate, per-download `checksum` parsed by the engine's own `Hash` | Torrent, video and gallery kinds answer `error/internal` with the reason: this build's engine handles http and https only, which is the truthful answer rather than a promise |
| Completion work | The ticker (250 ms) samples snapshots, emits one `state` per change plus `progress` at most every 500 ms (contract), on `done` hashes the finished file on the blocking pool and writes the Mark of the Web (`ZoneId=3` + `HostUrl`), then `completed` with the digest and the size off the disk | Failures map to the closed list (`disk-full`, `bad-path`, `cancelled`, `network`, `internal`) and the text has every `://`/`magnet:` word stripped, so no URL leaves in an error |
| End-to-end evidence | `tests/sidecar.rs`, **3 / 3**: a spawned `fpm-downloads` + the **lab server** on loopback → `add` → `completed`: **256 KiB**, bytes equal to `content::fill(2, …)`, `sha256` equal to the file's own, `Zone.Identifier` present with `ZoneId=3` and a `HostUrl`, `list` shows `done` with `received` = size, `shutdown` → `bye`, process exit **0**, `ipc.json` gone; a wrong token closes the connection and the engine still serves the next client; another protocol number → exit **3** | This is the first real transfer FPM's own pipeline has done: no Internet, no torrent, loopback only |
| Unit tests | 10 in the crate: the pipe name (shape, stability, case-insensitivity, two profiles), the file names, the 32-byte token, state mapping (nine engine states → the five of the contract, a user stop is `paused` not `cancelled`), failure codes, the error-text redaction, the item shape | 13 tests in the crate together with the end-to-end ones |
| Gates | `cargo fmt --all --check` clean; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` clean; `cargo test -p fpm-dl-sidecar` **13 / 13**; the rest of the Rust suite unchanged | 98 Rust tests across FPM's crates now (85 + 13) |
| Known limits | The pipe's DACL is the process default (recorded in V9-80's section and the contract). The sidecar is **not shipped yet**: `build-installer.ps1` does not copy `fpm-downloads.exe`, and nothing in the app starts it — that is the C# supervisor, next. The sidecar writes no log file; its notes go to stderr, which nobody captures in a GUI start. `cargo deny`/`cargo audit` still absent (AR-48) | V9-81 remains open for the supervisor and the packaging step |

### V9-81 — the C# supervisor: start, handshake, restart (2026-12-14) — **step 2 closed**

| Item | Evidence | Result |
|---|---|---|
| New: handshake | `app/src/Services/Downloads/SidecarHandshake.cs` — the client half of `hello` -> `init` -> `ready`, over a `TextReader`/`TextWriter` so the exact lines are testable without a pipe; a wrong protocol is refused **before** the token is sent; an `error` answer is read by code (`unauthorized`, `protocol`, anything else is `Unexpected`); a line over the contract's 1 MiB or an empty one is not buffered | Every refusal is a sentence with no secret in it — a test checks that no outcome carries the token |
| New: connector | `app/src/Services/Downloads/SidecarConnector.cs` — `ISidecarSession` (send/read one line, dispose), `NamedPipeSidecarConnector` connects with the contract's 5 s `INIT_TIMEOUT` and normalises `ipc.json`'s `\\.\pipe\name` to the name `NamedPipeClientStream` takes; `IOException`, `TimeoutException` and cancellation answer `NotRunning` rather than throwing | A pipe path outside the local namespace is refused with the name that was wrong |
| New: supervisor | `app/src/Services/Downloads/DownloadsSidecarSupervisor.cs` (397 lines) with `SidecarProcesses.cs` (status, outcome, process seam, `WindowsSidecarLauncher` using `UseShellExecute=false` + `CreateNoWindow`) and `SidecarStartup.cs` (discovery wait, pid liveness, file removal) | `EnsureRunningAsync` returns a running session, `StopAsync` sends the contract's `shutdown` and only kills after a 3 s grace, a crash waits `SidecarRestartPolicy`'s delay, a fifth death in a row ends in a sentence |
| Discovery rule | A file whose `pid` is not alive is ignored: a crash leaves `ipc.json` behind and its pipe name would point at nobody. The started process is watched while waiting, so a second instance that exits 0 does not hang the caller | `SidecarStartup.IsAlive` uses `Process.GetProcessById`; both branches are exercised through the supervisor tests |
| DI | `ServiceCollectionExtensions` registers `NamedPipeSidecarConnector`, `WindowsSidecarLauncher` and the supervisor as singletons | Ready for V9-82; nothing constructs it from the UI yet, so it still starts no process |
| Tests | **37 new**: `SidecarHandshakeTests` (13 cases: ready, mismatch before init, error codes, non-object JSON, hang-up, empty token, no token in any message), `SidecarConnectorTests` (9: the two pipe-name forms and five refusals, a real named pipe speaking the contract, a wrong token, an unusable name), `DownloadsSidecarSupervisorTests` (8: missing binary, start + handshake, protocol mismatch, refused handshake, no discovery in time, crash restart after 1 s, five crashes give up, stop sends `shutdown`) | Build **0 warnings, 0 errors**; full suite **1003 / 1003** (966 before) |
| Live check of the assumptions | Ran the built `rust/target/debug/fpm-downloads.exe` with `FPM_DOWNLOADS_DIR` set: it wrote `{"pipe":"\\\\.\\pipe\\fpm-downloads-eb69730cdc5cb08b","token":"<64 hex>","pid":8364,"protocol":1}` — the shape `DownloadsDiscovery.TryParse` demands, the pipe form `TryGetPipeName` strips — then deleted the file on idle exit (5 s in the test env) | Confirms the name (`fpm-downloads.exe`), the folder and the file the supervisor looks for are the ones the binary really uses |
| Gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` → **0 / 0**; `dotnet test` → **1003 / 1003**; `tools/lint-xaml.ps1` → **0 / 0**; `python tools/repo-audit.py` → **0 errors** (196 pre-existing wording warnings); `python tools/ignore-check.py` → **0 problems** | Contrast/IconGen not run: no XAML, theme or icon file changed |
| Real defect fixed (Rust) | `repo-audit.py` reported `secret-pattern[generic-assignment]` on `rust/crates/sidecar/tests/sidecar.rs` (a 13-character fake token inside quotes), and `cargo test -p fpm-dl-sidecar` failed **2 of 3** in parallel — both spawned sidecars derive their pipe name from `USERPROFILE`, so one lost the name and exited 0 without writing `ipc.json`. The test now sets `USERPROFILE` to its own temp folder; the fake token is shorter than the audit's 12-character floor | `cargo test -p fpm-dl-sidecar` **3 / 3 in parallel**; `cargo fmt --all --check` clean; `cargo clippy -p fpm-dl-sidecar --all-targets -D warnings` clean |
| **Not checked** | The supervisor has **not** driven the real binary: no test starts `fpm-downloads.exe` (that needs the Rust build present, so V9-82 does it when the page calls the supervisor). No UI shows a start, a refusal or a restart. Crash recovery is proven against the process seam, not against a killed real sidecar. `cargo deny`/`cargo audit` still absent (AR-48) | V9-81 stays open for the packaging step below |

### V9-81 — the engine ships with FPM (2026-12-14) — **packaging step**

| Item | Evidence | Result |
|---|---|---|
| Script change | `build-installer.ps1`: the Rust stage sets `$rustBuilt`, and after the publish checks the script copies `rust\target\release\fpm-downloads.exe` into `publish\app\`, throwing if the stage reported success but the file is absent | The installer's `[Files]` section already copies `publish` recursively, so no `installer.iss` change was needed |
| Release binary | `cargo build --release -p fpm-dl-sidecar --locked --offline` → **3 m 02 s**, `fpm-downloads.exe` **14,812,160 B** | The debug binary used in the earlier live check is a different build; this is the one that ships |
| End-to-end installer run | `powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Portable` → **exit 0**, ISCC “Successful compile (71.421 sec)”, setup **56.4 MB**, portable zip **79.5 MB**, SBOM **21** components, `SHA256SUMS.txt` over setup + zip + SBOM | Previous sizes were 52.3 / 73.4 MB; the difference is the sidecar plus compression |
| Proof the file really is in the artifacts | `ls publish/app/fpm-downloads.exe` → **15,413,248 B**; `unzip -l installer-output/FPM-portable-1.0.0.zip` → `15413248  2026-12-14 11:53   fpm-downloads.exe` | The setup is built from the same folder by `[Files]`, so it carries the same file; the setup itself was not unpacked |
| Notices | `THIRD_PARTY_NOTICES.md` states the sidecar is FPM's own GPL-3.0-or-later binary built from `rust/crates/sidecar`, not a third-party product | The Rust crate table beside it is unchanged and still unverified by `cargo deny` (AR-48) |
| **Not checked** | No install-and-run on this build: nothing in the UI calls the supervisor yet, so an installed FPM would start no engine and show nothing. The setup was **not** unpacked to confirm the entry by hand (only the publish folder and the portable zip were inspected). The SBOM still lists NuGet components only — the Rust binary and its crates are covered by the notices table, not by CycloneDX. A **development** run still has no binary beside `bin\Debug`: copy `rust\target\release\fpm-downloads.exe` there by hand until a build target does it | V9-81's remaining item is the live wiring in V9-82 |

### V9-82 — the page's data source: `list` over a session (2026-12-14) — **step 1 started**

| Item | Evidence | Result |
|---|---|---|
| New: models | `app/src/Core/Downloads/DownloadModels.cs`: `DownloadKind` (http/torrent/video/gallery/**Other**), `DownloadState` (the contract's six plus **Unknown**), `DownloadItem` with `DisplayName` (requested name, else the URL's last segment), `Fraction` (**null** when no length was sent) and `SizeText` ("Unavailable (N so far)" rather than 0 %) | Read from `rust/crates/ipc/src/message.rs`, not guessed: `fpm-dl-ipc` uses `rename_all = "camelCase"` on the item and `lowercase` on both enums |
| New: client | `app/src/Services/Downloads/DownloadsClient.cs`: `ListAsync` writes `{"type":"list"}`, waits the contract's **10 s** acknowledgement window, skips the `progress`/`state`/`completed`/`failed` events that can arrive before the answer, and returns `DownloadsListResult(Items, Error)` — a closed pipe, a timeout or an answer outside the protocol each becomes a sentence with an empty list | Only `list` is implemented: `add`, `pause`, `resume`, `cancel` and the detail fields come with the card that uses them, so nothing is written that nothing calls |
| Tolerant reading | An item missing `id`, `url` or `dir` is dropped rather than filled in; a missing `total` stays null; a missing `name` falls back to the URL; a `kind` or `state` this build does not know becomes `Other`/`Unknown` | No row is ever invented and no unknown value is silently mapped onto a real one |
| Tests | **10** in `DownloadsClientTests`: a full item, events before the answer, no length → "size unknown", an `error` answer, a closed pipe, a non-protocol line, a silent engine timing out at 100 ms, torrent + paused, an unknown kind/state, and an item without an id being dropped | Build **0 warnings, 0 errors**; suite **1013 / 1013** |
| Gates | `repo-audit` **0 errors**, `ignore-check` **0 problems**, all three files under 400 lines (123 / 253 / 170) | No XAML or theme file touched, so the lint/contrast gates are unchanged |
| **Not checked** | **No page exists**: no XAML, no navigation entry, no view-model, no capture, so there is nothing to look at and no 4 widths × 2 themes evidence. The client has not spoken to a real sidecar either — the supervisor test suite and this one both use seams. The detail sheet's segment map and speed graph, the mini window and the toolbar widget are all still open | V9-82 splits: page next, then detail sheet, then mini window + toolbar + the 10 000-row frame trace |

### V9-82 — the queue can be driven: add, pause, resume, cancel (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| New: commands | `DownloadsClient` gained `AddAsync`, `PauseAsync`, `ResumeAsync`, `CancelAsync`, all on one private `AskAsync` that writes a command and reads until its answer type, skipping events about other downloads | `list` was refactored onto the same path, so all five commands share one timeout and one refusal vocabulary |
| Wire shape | Checked against `rust/crates/ipc/src/message.rs`: `DefaultIgnoreCondition.WhenWritingNull` makes an `add` send exactly the fields supplied — the test asserts the whole line `{"type":"add","url":…,"dir":…,"kind":"http"}` rather than a substring | `kind` is sent lowercase (`http`/`torrent`/`video`/`gallery`), `id` for the three state commands |
| Client-side refusals | `DownloadsRequest.Check`: empty or non-absolute URL, a scheme outside http/https/magnet (`file:`, `ftp:` named in the sentence), a control character, a relative save folder; `PauseAsync`/`ResumeAsync`/`CancelAsync` refuse an empty id | A refused request is **never written to the pipe** — the tests assert `session.Sent` is empty, not just that an error came back |
| Answers | `added` → the id (a reply without one is an error, not a guessed value); `state` → the mapped `DownloadState`; `error` → the engine's own sentence | 4 new answer tests plus the skipped-progress case |
| Tests | **14** in `DownloadsCommandsTests` (an add's exact JSON, all fields, four refused addresses, a relative folder, an `error` answer, three state commands with their exact JSON, state mapping, an empty id, progress for another download) | Build **0 / 0**; suite **1027 / 1027** (1013 before) |
| Gates | `repo-audit` **0 errors**, `ignore-check` **0 problems**, files 337 / 56 / 172 lines | No XAML or theme file touched |
| **Not checked** | Still **no page and no capture**: nothing calls these commands yet, and none of them has run against a real sidecar — only against a scripted session. `limits`, the detail sheet's fields, the mini window and the toolbar widget remain open | The page is the next session, and it needs the i18n keys and the Pop-out surface registered |

### V9-82 — the Downloads page (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| New: page | `app/src/PCManager/Views/DownloadsView.xaml` + `.xaml.cs` — header (back arrow, breadcrumb, title, subtitle, Refresh, Pop out), empty-state card, `ListBox` with `VirtualizingPanel.IsVirtualizing=True`/`Recycling`, row template (name, state, folder, size, progress bar, Pause/Resume/Cancel), status bar. `HidePopOut()` for the window copy | Every text is `{loc:T}`/`{loc:Name}`; spacing and colour go through tokens |
| New: view model | `app/src/ViewModels/DownloadsViewModel.cs`: `RefreshAsync` → supervisor → `list`; `IsUnavailable`/`UnavailableMessage` for every refusal; `IsEmpty`/`HasItems` for a real empty queue; `DownloadRowViewModel` derives `Percent`/`HasTotal`/`StateText` and the three state-gated commands | 14 tests with a fake `IDownloadsQueue`: good read, empty queue, missing engine, refused list, protocol mismatch, button visibility per state (5 cases), missing length hides the bar, 25 % for a sent length, pause reaches the engine then re-reads, a refused command is shown and not re-read |
| New: facade | `app/src/Services/Downloads/DownloadsQueueService.cs` (`IDownloadsQueue`) puts the supervisor, handshake and protocol client behind five methods, so the page never knows whether the engine had to be started | Registered in DI; `Session` was added to the supervisor for it |
| Wiring | `PageKeys.Downloads`, `FeatureSurfaces.Downloads` (landscape, own chrome), rail entry after Files, `MainWindow.GetPageView`, `FeatureWindowService` (+ its ctor and the `App.xaml.cs` delegate), `collection.AddSingleton<DownloadsViewModel>()`, 10 resx keys | Two existing guard tests failed and were **satisfied, not bypassed**: every `PageKeys` literal needs a tray route (`TrayRoutes.Pages`) and a help topic (`HelpCatalog`) — both added |
| Live capture, real engine | Copied the release `fpm-downloads.exe` into the dev output, opened the page in the dev instance through `tools/capture-matrix.ps1 -ExePath …` at 360/460/640/1280 in Light and Dark (`artifacts/v9-82/downloads-{light,dark}-{360,460,640,1280}.png`). The header read **"Queue read at 12:12."** with the empty-state card: the supervisor started the real Rust engine and the C# client got a real `items` answer | This is the first time the whole chain ran: FPM → supervisor → pipe → handshake → `list` → page |
| Real defect the capture found | The first set of captures showed the empty `ListBox` painting a white slab over the empty-state card — glaring in Dark, and it hid the card entirely at 1280 Light. `HasItems` now hides the list until it has a row, and the list background is transparent | Re-captured all eight; both themes show only the card |
| Gates | Build **0 / 0**; suite **1041 / 1041**; `lint-xaml` **0 literals**; `lint-i18n` **81 files / 1,071 keys / 0 literals**; `contrast-check` OK both themes; `repo-audit` 0 errors; `ignore-check` 0 problems | No leftover `FPM.exe` or `fpm-downloads.exe` after the runs (the engine idles out) |
| **Not checked** | Only the **empty** queue was captured: nothing in the UI can add a download yet, so no row, no progress bar and no Pause/Resume/Cancel has been seen live. Those commands are unit-tested only. The add dialog, the detail sheet (segment map, speed graph), `limits`, the mini window, the toolbar widget and the 10 000-row frame trace are still open. Automation names were added but not probed with UIA for this page, and no Narrator read was made. `capture-matrix.ps1`'s default exe resolution picked a stale `FPM.exe` (its home page still said "Circle to Act", from before V9-02); passing `-ExePath app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe` fixed it — worth fixing in the script | V9-82 remains open for the rows' live path, the add dialog, the detail sheet and the second step's mini window/toolbar/perf |

### V9-82 — the add dialog, and two defects it exposed (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| New: add panel | `DownloadsView.xaml` gained a card in the page body, opened by the header's secondary button: link box, save folder box, a `Choose folder…` button that uses .NET's `OpenFolderDialog` from code-behind (the view model owns the path, so no view model depends on a window class), Add, and its own status line | 12 resx keys; every string `{loc:T}` / `{loc:Name}`; the panel is the same card style as the rest of the page |
| New: add flow | `DownloadsViewModel.AddAsync`: creates the save folder (`Downloads\FPM` by default, as the plan names), sends the link, shows the engine's own refusal in the panel and **leaves the queue alone** when it fails, closes the panel and re-reads the list when it succeeds | 3 tests: add → the link and folder reach the facade, then exactly one re-read; a refused add → the sentence, no re-read, the link is still in the box; an unusable folder → "That folder cannot be used" and nothing sent. Suite **1044 / 1044** |
| Real defect: every page header lost its actions | App updates showed only `Pop out` — its `Check` button was missing too. `SubPageHeader.Register` derives the dependency property's type from its *default value*, so `PrimaryCommand`/`SecondaryCommand` were registered as **`string`**; every command was rejected by the DP and the callback that makes the buttons visible always saw `null` | Fixed by registering both with `typeof(ICommand)` and the reason written beside them. This had hidden the primary and secondary action of **every** in-app page, not only Downloads |
| Real defect: template strings | The row's Pause/Resume buttons rendered the literal text `System.Windows.ResourceReferenceExpression`: `{loc:T}` returns a `DynamicResource` expression, which a `DataTemplate` does not resolve for `Button.Content`. The labels now bind the localization indexer, as FPM's other row templates do | Visible in the first captured row, fixed, then re-captured |
| Real defect: rows clipped | `ListBox` items did not stretch, so a row was as wide as its text and the size label was clipped away. `HorizontalContentAlignment="Stretch"` on the list and on the item container | Rows now fill the card at 640 and 1280 |
| Real defect: the engine named a download after the folder | `add` without `name` leaves the destination as the folder; `Job::item()` then reported `dest.file_name()`, so the row said **`FPM`** (the folder) and never showed the link's own name | `item()` reports `name: None` while the destination is still the folder. Rust unit test added; `cargo test -p fpm-dl-sidecar` **3 / 3**, `fmt` and `clippy -D warnings` clean; release rebuilt |
| Busy clicks | `RefreshCommand`/`AddCommand` are now `CanExecute: !IsBusy` and `IsBusy` notifies both, so a click during the engine's cold start is disabled rather than silently dropped (the first live attempt was lost exactly that way) | `OnBusyChanged` override |
| Live add, real engine | UIA probe (`artifacts/v9-82/add-probe.ps1`, throwaway): select the rail row → open the panel → `ValuePattern` the link `http://127.0.0.1:8090/gen/2M/sample.zip` → invoke Add → wait → Refresh → capture at 640/1280 in Light and Dark. The row that appeared is a real item from the Rust engine, and `%LOCALAPPDATA%\FPM\downloads\state.json` written by that engine reads `"state": "done", "received": 2097152, "total": 2097152` | The whole chain now runs from the UI: page → add → pipe → engine → file written and marked |
| The suspected divergence was **not** a defect | The row read `Queued / 0 B` while `state.json` read `done`. Cause: the probe clicked a button whose accessible name it had guessed (`Refresh the queue`); the real name is **`Refresh the download queue`**, so the list was never re-read after the add. With the right name the same run shows `Done` and `2.0 MB` in both themes at all four widths | An engine that cannot reach its server does stay `running` with `0` bytes instead of failing, which the page can only render as an unfinished row; recorded in `docs/dev/DOWNLOADS_IPC.md` |
| Gates | Build **0 / 0**; suite **1044 / 1044**; `lint-xaml` 0 literals; `lint-i18n` **81 files / 1,081 keys / 0 literals**; `contrast-check` OK both themes; `repo-audit` **0 errors** (197 warnings, all the pre-existing `microsoft-wording-review` class, which also fires on the `schemas.microsoft.com` XAML namespace); `ignore-check` **0 problems**. Rust: tests 3 / 3, `fmt --check` and `clippy -D warnings` clean, release binary rebuilt | No `FPM.exe` or `fpm-downloads.exe` left running afterwards |
| Captures | `artifacts/v9-82/downloads-added-{light,dark}-{360,460,640,1280}.png`: each shows one real row from the engine — `sample.zip`, its folder, **`Done`**, **`2.0 MB`** and a full progress bar — with `Add download`, `Refresh` and `Pop out` in the header | First time a completed download is seen in the page |
| **Not checked** | Pause/Resume/Cancel have never been clicked on a live row (unit-tested only). The folder picker was not driven: it is a modal shell dialog, and the default folder was used. No UIA/Narrator pass was made on the panel itself, and the panel's own open/closed visuals and its error line were not photographed | The next evidence gap |
| Found while capturing, **not fixed** | At 360 the shared `SubPageHeader` squeezes the title column until `Downloads` breaks mid-word (`Download` / `s`), because this page has two actions plus Pop-out in the Auto column. That is the shared header grammar rather than this page's mark-up, so it is left for its own card | Everything from 460 up is clean |

### V9-82 — pause, resume and cancel on a live row (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| Live actions | UIA probe (`artifacts/v9-82/row-actions.ps1`): added `http://127.0.0.1:8090/gen/2M/slow.bin?rate=64K` (the lab server's `rate=` fault slows the body so the transfer lasts long enough to act on), then clicked the row's own buttons: **Pause** → **Resume** → **Cancel**, refreshing and capturing after each step | Every click went through the page's command, the pipe and the engine: `state.json` read `running` → `paused` → `running` → (no items). Captures: `artifacts/v9-82/row-{running,paused,resumed,cancelled}-{light,dark}.png` |
| What the row shows | `Downloading` with a **half-filled bar** and `Pause`/`Cancel`; `Paused` with a full bar, `Resume`/`Cancel` and `2.0 MB`; after Cancel the empty-state card with `Nothing is queued.` | This is the first time the row's state-gated buttons ran against a real engine — until now they were unit-tested only |
| **Found: resume renames the download** | Resuming produced a second item, `slow (1).bin`, at 1,991,808 / 2,097,152 bytes, while the paused item's file was still on disk as `slow.bin`. The engine numbers a taken name, so the resumed job writes beside the partial file instead of continuing it | Not fixed here: it is the engine's naming, and the page faithfully shows what `list` says. Recorded in `docs/dev/DOWNLOADS_IPC.md` as the next engine item (resume should reuse the paused job's destination) |
| **Found: cancel removes the row** | After Cancel the engine's queue holds no item at all, so the page shows the empty-state card rather than a `Cancelled` row, although the contract has that state | Honest — the page shows what it is given — but a user loses any trace of what they cancelled; recorded with the resume finding |
| **Found: size reads as a total, not a progress** | While `Downloading` at about 75 %, the row read `2.0 MB` (the file's length) with no "received so far" figure and no speed, although the contract's `progress` event carries both | Not fixed: the list carries no speed and the page does not read events yet. Recorded as the row's next polish step |
| Gates | No app or Rust source changed in this step (probe only) — build/test state is the one recorded above | `git status` clean apart from this log |
| **Not checked** | Pause/Resume/Cancel at 360/460 (only 640), the toolbar widget and mini window, a cancelled row's persistence across a restart, and the engine's behaviour when the server drops mid-resume | — |

### V9-82 — resume continues the download it paused (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| Defect | Pausing `slow.bin` and resuming produced a **second** job, `slow (1).bin`, written beside the partial file. Cause: a job added without a name starts with its **folder** as the engine destination, so its resume state is filed under the folder key; `resume` recomputed the key from `job.dest`, which by then was the resolved file name, found no state and started a fresh transfer | Found by the live row-action run recorded above, not by a unit test |
| Fix | `Job` now carries `resume_state`, the exact path the engine was given at add time; `resume` uses it (falling back to the file key only for jobs restored from `state.json`), and refuses honestly — "the resume state was not kept, so this download cannot continue where it stopped" — when no state exists instead of silently starting over | `rust/crates/sidecar/src/job.rs` (+ field and the two test literals), `queue.rs` (`add`, restore in `open`, `resume`) |
| New test | `a_paused_download_resumes_into_the_file_it_started`: 2 MiB at `rate=64K`, wait for a progress with bytes, pause, assert one item named `r.bin`, resume, then assert the **same id, the same name and no `r (1).bin` on disk** | Rust suite **4 / 4** integration + **11 / 11** unit; `fmt --check` and `clippy -D warnings` clean; release binary rebuilt |
| Proven again through the page | Release binary back in the dev output, `?rate=8K` so the transfer cannot finish early: `running 237,568` → `paused 352,256` → **`running 622,080`**, one item named `slow.bin` throughout, in Light and Dark (`artifacts/v9-82/row-{running,paused,resumed,cancelled}-*.png`) | The resumed transfer continues from the paused bytes rather than restarting, and the row keeps its name |
| **Unresolved observation** | One run's first add reported `slow (1).bin` with a clean folder, which looked like a fresh add inheriting stale state from `resume/`. Clearing `resume` between runs made the next run consistent, but that is not proof: a finished download deletes its own state file, and a per-job (`id`-keyed) resume state — implemented and tested — **changed nothing**, because the test that adds a second link after a finished one passes with either key. It was reverted rather than kept on faith | No speculative fix is in the tree. The likelier cause, written in `docs/dev/DOWNLOADS_IPC.md`, is the engine numbering the name while the previous run's file was still on disk |
| **Not checked** | A resume after the app (not just the engine) restarts, and a resumed download that reaches `Done` with the mark of the web — the row-actions run cancels before completion | — |

### V9-82 — a downloading row shows what it has, not just what it needs (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| Change | `DownloadItem.SizeText` now reads **"received of total"** while a download is unfinished (`184.0 KB of 2.0 MB`), the file's size once it is `Done` or fully received, and keeps `Unavailable (N so far)` when the server sent no length | Previously every row with a length printed only the total, so a 17 % download looked like a finished 2.0 MB file — the defect recorded after the first live captures |
| Tests | `ARunningItemShowsWhatItHasAndWhatItNeeds` (1.0 MB of 2.0 MB, `Fraction` 0.5) and `AFinishedItemShowsOnlyItsSize` (2.0 MB) in `DownloadsClientTests` | Build **0 / 0**; suite **1046 / 1046** (1044 before) |
| Live | Same row-action run at `?rate=8K`: the row read `Downloading` + `184.0 KB of 2.0 MB` with the bar at about 9 %, and `Paused` + `329.0 KB of 2.0 MB` after Pause, in Light and Dark (`artifacts/v9-82/row-{running,paused}-{light,dark}.png`) | The number now matches the bar and the engine's `state.json` counters |
| **Not checked** | Speed is still absent: it only exists in the contract's `progress` events, which the page does not read. A row whose server sent no length still cannot show a percentage, by design | The detail sheet's segment map and speed graph wait on the same event stream |

### V9-86a — Install v9.5 / v3 support package & agent skill files (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| Package sync | Copied v3 additions from `New Prompts/` without clobbering post-v1 repo edits: `FPM_V9_00_START_HERE.md`, `FPM_V9_09_ARCHITECTURE_STANDARDS_GIT.md`, cards `V9-86a`…`V9-95`, and 4 new skill files into `docs/readiness/skills/` (`fpm-agent-operating-rules.md`, `fpm-coding-standards-dotnet.md`, `fpm-coding-standards-rust.md`, `fpm-scripts-and-registry-safety.md`) | `FPM_Master_Plan_v9.md` was already identical (`SHA256: 19AA4977…`) |
| `AGENTS.md` | Merged the v9.5 skill list (all 9 project skills, read on every card) while preserving the V9-49 `.NET 10 LTS` header | Updated |
| Law check | Reviewed all 4 new skill files against `FPM_V9_00_START_HERE.md` L1–L29 | No contradictions found |
| Gates | `python tools/repo-audit.py` → **0 errors** (197 warnings, 1018 files); `python tools/ignore-check.py` → **0 problems** (1026 files); `python tools/tests/test_audit_tools.py` → **3 / 3 OK** | All Python gates green |
| **Not checked** | `dotnet build`, `dotnet test`, `lint-xaml.ps1`, `contrast-check.ps1`, `IconGen`, and Rust gates were not run (docs/skills-only card; working tree holds unrelated uncommitted V9-82 edits in `DownloadsView*`) | No application code touched |

### V9-87 — Engineering baseline (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| Existing settings | Inspected `.editorconfig` (root, CRLF, UTF-8, indent 4/2), `app/Directory.Build.props`, and all 6 `.csproj` files | Preserved existing version properties (`1.0.0`) and `.editorconfig` |
| Strict compiler & CPM | `app/Directory.Build.props`: added `Nullable=enable`, `ImplicitUsings=enable`, `TreatWarningsAsErrors=true`, `AnalysisLevel=latest`, `Deterministic=true`, `ContinuousIntegrationBuild` on `CI=true`; added `app/Directory.Packages.props` (`ManagePackageVersionsCentrally=true` with all 10 `PackageVersion` entries) and removed per-project `Version` attributes from `PCManager.Helper.csproj`, `PCManager.csproj`, `PCManager.Services.csproj`, `PCManager.ViewModels.csproj`, `PCManager.Tests.csproj` | Build `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` (after offline restore `-p:NuGetAudit=false`) → **0 Warning(s), 0 Error(s)** |
| Tests | `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` with `NO_PROXY=127.0.0.1,localhost` | **1048 / 1048 passed**, 0 failed, 0 skipped (without `NO_PROXY`, `SpeedTestServiceTests.RunAsync_MeasuresBytesFromLocalEndpoint` failed with HTTP 400 from the environment proxy on `127.0.0.1`) |
| Gates | `lint-xaml.ps1` → **0 literal spacing/colour values**; `contrast-check.ps1` → **PASS** (Light + Dark); `IconGen --check` → **113 icons, 213 geometries, up to date**; `repo-audit.py` → **0 errors** (198 warnings, 1022 files); `ignore-check.py` → **0 problems** (1027 files) | All checked gates green |
| **Not checked** | Threading/blocking-call analyzers (`V9-87` step 3) were **not added**: `api.nuget.org` is unreachable in this offline/proxied environment (`NU1900`) and no threading analyzer is present in the local NuGet cache (`%USERPROFILE%\.nuget\packages`), so its licence and current version could not be verified. Rust gates and installer build were not run (no Rust or installer files touched) | Deferred until online package/licence verification is available |

### V9-88 — Contract tests C# ↔ Rust and Rust build notes (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| Golden contract files | Created `contracts/v1/` with 20 versioned JSON files: 8 client commands (`init`, `add`, `pause`, `resume`, `cancel`, `list`, `limits`, `shutdown`), 11 server messages (`hello`, `ready`, `added`, `items`, `state`, `limits`, `progress`, `completed`, `failed`, `error`, `bye`), and `discovery/ipc.json` | Protocol version `1`, placeholder non-secret tokens |
| Rust contract tests | `rust/crates/ipc/tests/contract_golden.rs`: strict `#[serde(deny_unknown_fields)]` mirror types + `parse_client`/`parse_server`/`Discovery` verification + negative mutation test | `cargo test -p fpm-dl-ipc --offline` → **35 / 35** (4 new + 31 existing); `cargo fmt --check` clean; `cargo clippy --workspace --all-targets --offline -- -D warnings` clean; `cargo test --workspace --offline` (with `NO_PROXY=127.0.0.1,localhost`) → **exit 0** |
| C# contract tests | `app/tests/PCManager.Tests/DownloadsContractGoldenTests.cs`: `JsonUnmappedMemberHandling.Disallow` + `[JsonRequired]` on all 20 golden files, `DownloadsClient.ListAsync`, `SidecarHandshake.RunAsync`, `DownloadsDiscovery.TryParse`, and negative mutation test | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` → **0 / 0**; `dotnet test` (with `NO_PROXY=127.0.0.1,localhost`) → **1052 / 1052** (4 new) |
| Rust build notes | `docs/dev/BUILD_RUST.md`: inspected all `rust/` `Cargo.toml` manifests (no custom `build.rs` in workspace crates) and verified `rustc 1.100.0` / `cargo 1.100.0` without `cmake`, `nasm`, or `clang` on `x86_64-pc-windows-msvc` | Documented exact prerequisites |
| Repo gates | `lint-xaml.ps1` → **0**; `contrast-check.ps1` → **PASS**; `IconGen --check` → **113 / 213**; `repo-audit.py` → **0 errors** (198 warnings, 1023 files); `ignore-check.py` → **0 problems** (1030 files) | All green |
| **Not checked** | `cargo deny` and `cargo audit` (tools absent on this PC); installer build not run (no installer files touched); loopback HTTP tests in both .NET and Rust require `NO_PROXY=127.0.0.1,localhost` in this proxied shell | — |

### V9-89 — Browser extensions and native host (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| Native host docs | `docs/dev/NATIVE_HOST.md`: documented per-user HKCU registry keys, `%LOCALAPPDATA%\FPM\nmhost\` manifest paths, `allowed_origins`/`allowed_extensions` locking, and official doc URLs for Chrome, Edge, Brave, Opera, Vivaldi, and Firefox | Verified against each browser's documented key path |
| Extensions | `extensions/shared/native-bridge.js`, `extensions/chromium/` (MV3 service worker + popup), `extensions/firefox/` (MV3 event page + `browser_specific_settings.gecko.id`), with `shared/native-bridge.js` synced into both extension roots; minimal permissions (`nativeMessaging`, `contextMenus`, `activeTab`), no remote code, user-action only | Both extension manifests valid JSON with minimal permissions |
| Native host crate | `rust/crates/nmhost` (`fpm-nmhost.exe`): 4-byte LE stdio framing, `ping` + `add` validation via `fpm-dl-ipc`, named-pipe forwarding to `fpm-downloads` | Fixed `ErrorCode` formatting and `LineFramer::push` calls; `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, and `cargo test --workspace --offline` (with `NO_PROXY=127.0.0.1,localhost`) → **exit 0** |
| Integration script | `tools/nmhost-integration.ps1`: `List` / `Install` / `Remove` under `%LOCALAPPDATA%\FPM\nmhost\` and HKCU keys, `-DryRun` support, clean removal | Tested `Install` → `List` → `Remove` across all 6 browsers; **0** HKCU keys and **0** manifest files left after `Remove` |
| E2E verification | `tools/test-nmhost-e2e.ps1` driving `mdm-labserver` + `fpm-downloads` + `fpm-nmhost` | `ping` ok, `add` queued `ce52cdf0312e2e7e`, `hello.bin` (**4096 bytes**) downloaded via loopback |
| Repo & .NET gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` → **0 / 0**; `dotnet test` → **1052 / 1052**; `lint-xaml.ps1` → **0**; `contrast-check.ps1` → **PASS**; `IconGen --check` → **113 / 213**; `repo-audit.py` → **0 errors** (198 warnings, 1046 files); `ignore-check.py` → **0 problems** (1036 files) | All checked gates green |
| **Not checked** | Live browser capture in Chrome, Edge, Brave, Opera, Vivaldi, and Firefox (Unavailable — not tested in browser UI; requires owner-run matrix on PC); `cargo deny` / `cargo audit` (absent on PC); installer build not run | — |

### V9-90 — Feature audit matrix (2026-12-14)

| Item | Evidence | Result |
|---|---|---|
| Accessibility smoke | `tools/a11y-smoke.ps1 -ExePath app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe -OutDir artifacts/v9-90-a11y` | `Home` (168 elements, 45 focusable, 0 unnamed, `keyboard-inside=True`), `Settings` (279 / 88 / 0, `keyboard-inside=True`), `Deep cleanup` (252 / 71 / 0, `keyboard-inside=True`) |
| UIA matrix probe | `tools/audit-features-uia.ps1` (`artifacts/v9-90-uia-audit.csv`): 16 default-visible nav rail pages × `Light`/`Dark` × `360/460/640/1280` | All 16 pages navigated (`True`) and stayed responsive across 4/4 widths in both themes. **0 unnamed focusables:** `Home`, `Downloads`, `Feedback`, `Settings` (`a11y-smoke` + Dark UIA). **>0 unnamed focusables (FAIL):** `Protection` (8), `Agents` (7), `Deep uninstall` (3), `Restore` (3), `Process` (2), `Troubleshoot` (2), `Startup` (2), `Files` (2), `App updates` (2), `Storage` (1), `Apps` (1), `Toolbox` (1) |
| Audit matrix & fix cards | Created `docs/readiness/FEATURE_AUDIT.md` with all §49 columns and created `docs/freebuff/v9/cards/V9-96.md` (12 pages' unnamed focusables) and `V9-97.md` (untested surfaces/workflows/motion/perf) | Every FAIL has a numbered fix card; no cell marked PASS without evidence |
| Repo gates | `python tools/repo-audit.py` → **0 errors** (199 warnings, 1063 files); `python tools/ignore-check.py` → **0 problems** (1040 files) | Green (no C# or XAML edited in V9-90) |
| **Not checked** | Live execution of individual `Toolbox` (25) tools, `Debloat` opt-in page, `Health check` window, `FloatingToolbarWindow`, `Command Palette` actions, `Onboarding`/`HelpSheet`/`About`, per-feature `reduced motion`, and per-feature `perf trace` (all recorded as `Not checked` in `FEATURE_AUDIT.md` and assigned to `V9-97`) | — |

### V9-91 — Stability framework (2026-12-15)

| Item | Evidence | Result |
|---|---|---|
| Crash handling | `app/src/Core/Diagnostics/CrashReportFormatter.cs` (redacts `C:\Users\<name>` / POSIX home paths, writes `crash-*.txt` under the app data `logs` folder), `app/src/PCManager/Views/CrashDialogWindow.xaml(.cs)` (local Restart / Close, no upload), `App.xaml.cs` `DispatcherUnhandledException` / `TaskScheduler.UnobservedTaskException` / `AppDomain.UnhandledException` handlers and a dev-only `--force-crash` trigger; diagnostics handler is attached once in `App.Startup.cs` | Forced crash verified with `tools/smoke.ps1 -VerifyCrashDialog`: dialog appeared, showed `V9-91 forced crash verification`, closed cleanly |
| UI-thread watchdog | `app/src/Services/Diagnostics/UiThreadWatchdog.cs` (500 ms heartbeat poll, logs `FPM was busy...` when stalled > 2 s); started once after the shell is shown or re-shown | 2 unit tests: stalled dispatcher logs and increments `StallCount`; healthy dispatcher does not warn |
| Blocking-call test | `app/tests/PCManager.Tests/StabilityFrameworkTests.cs` scans ViewModels/Views for `Thread.Sleep`, `.GetAwaiter().GetResult()`, `.Wait(`, `.Result`; fixed `AgentsViewModel.ExportFootprintAsync` to await instead of blocking | `dotnet test` → **1056 / 1056** (4 new), `dotnet build` → **0 / 0** |
| Smoke tool | `tools/smoke.ps1` visits all 16 nav pages, toggles the Command Palette and Shortcuts popups, cycles Light/Dark and 360/640/1280 three times, and optionally checks the forced crash dialog | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/smoke.ps1 -VerifyCrashDialog` → **Smoke test PASSED** (3 cycles + crash dialog) |
| Soak tool | `tools/soak.ps1` navigates pages and logs WorkingSet/Private/Handles to `artifacts/v9-91-soak.csv` | Short run `-DurationMinutes 1 -SampleIntervalSeconds 5` → **Soak test PASSED** (WorkingSet +41.96 MB, Handles +71; limits 150 MB / 400) |
| Repo gates | `lint-xaml.ps1 -Strict` → **0**; `contrast-check.ps1` → **PASS**; `lint-i18n.ps1` → **OK** (82 XAML, 1086 keys); `repo-audit.py` → **0 errors** (199 warnings, 1065 files); `ignore-check.py` → **0 problems** (1053 files); `python -m unittest discover tools/tests` → **4 / 4** | Green |
| **Not checked** | Full 30-minute soak was **not** run (1-minute run passed; 30-minute run is owner-run). Crash dialog was verified through UIA text and buttons, not visually inspected; the Restart button was not clicked. Watchdog was not forced to stall inside the live app (unit test only). | — |

### V9-96 — Unnamed focusable controls fixed across 12 pages (2026-12-15)

| Item | Evidence | Result |
|---|---|---|
| Names added | Explicit localized `AutomationProperties.Name` added to unnamed focusable controls in `ProtectionView`, `ProcessView`, `TroubleshootView`, `StorageView`, `AppsView`, `DeepUninstallView`, `StartupView`, `FilesPage`, `AppUpdatesView`, `RestoreView`, `AgentsView`, `ToolboxView`, `HomeView`, `MemoryView`, `SettingsView`, `FeedbackView` (page ScrollViewers, list controls, complex-content action buttons); 33 new `A11y_*` keys in `Strings.resx` | No control focusability removed; existing item names kept |
| UIA audit | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/audit-features-uia.ps1 -OutCsv artifacts/v9-96-uia-audit.csv` | **0 unnamed focusables on all 16 pages × Light/Dark × 4 widths** (re-run also 0) |
| Accessibility smoke | `tools/a11y-smoke.ps1` | `Home` 183/45/0, `Settings` 294/88/0, `Deep cleanup` 266/75/0, all `keyboard-inside=True`; passed |
| Gates | `dotnet build` → **0 / 0**; `dotnet test` → **1056 / 1056**; `lint-xaml.ps1 -Strict` → **0**; `contrast-check.ps1` → **PASS**; `lint-i18n.ps1` → **OK** (82 XAML, 1134 keys); `repo-audit.py` → **0 errors** (201 warnings, 1075 files); `ignore-check.py` → **0 problems** (1053 files) | Green |
| **Not checked** | Controls on pages outside the 16 default-visible pages (opt-in Debloat, secondary windows, popup states, Urdu RTL names) were not re-audited; `FEATURE_AUDIT.md` rows updated for automation names only. | — |

### V9-97 — Live workflow, reduced-motion and perf audit (partial, 2026-12-15)

| Item | Evidence | Result |
|---|---|---|
| Freeze found | Expanding Settings → Cleanup on the dev instance (6,000+ quarantine entries) left the window not responding (`Responding=False`, 100% CPU for 6 s+). Cause: `UndoCenterViewModel` put every quarantine entry into a non-virtualized `ItemsControl`. | Confirmed with a live UIA probe |
| Fix | `UndoCenterViewModel` now shows the 20 most recent quarantine entries in the Undo Center preview and keeps the total count in the summary (`QuarantinePreviewDepth = 20`); added `UndoCenterTests.Quarantine_preview_is_capped_so_a_large_manifest_cannot_freeze_the_card`. Added localized names to the Cleanup whitelist `ListBox` and the 3 `UndoCenterView` lists (`A11y_SettingsCleanup_Whitelist`, `A11y_UndoCenter_Quarantine`, `A11y_UndoCenter_ProtectedPaths`, `A11y_UndoCenter_RecentRuns`). | Live probe after fix: Cleanup expanded, `Responding=True`, 508 elements, 130 focusable, **0 unnamed** |
| Gates | Build **0 / 0**; tests **1057 / 1057**; `lint-xaml -Strict` **0**; `contrast-check` **PASS**; `lint-i18n` **OK** (82 XAML, 1138 keys); `repo-audit.py` **0 errors** (201 warnings, 1075 files); `ignore-check.py` **0 problems** | Green |
| **Not checked** | The rest of V9-97 is still open: Settings 11 sub-views in Light and Dark, Command Palette, Help sheet, About, ExitDialog, Health check window, Floating toolbar, Deep cleanup widths, Toolbox 25 tools, opt-in Debloat, per-feature reduced motion and perf trace. | Card remains PARTIAL |

### V9-97 slice — Settings sub-views, Command Palette, Help sheet, About (2026-12-15)

| Surface | Light (elements / focusable / unnamed) | Dark | Result |
|---|---|---|---|
| Settings: General | 150 / 57 / 0 | 150 / 57 / 0 | Expanded, `FocusInsideApp=yes`, responsive |
| Settings: Performance | 143 / 55 / 0 | 143 / 55 / 0 | Expanded, focus inside, responsive |
| Settings: Appearance | 148 / 53 / 0 | 148 / 53 / 0 | Expanded, focus inside, responsive |
| Settings: Features | 142 / 53 / 0 | 142 / 53 / 0 | Expanded, focus inside, responsive |
| Settings: Desktop toolbar | 144 / 55 / 0 | 144 / 55 / 0 | Expanded, focus inside, responsive |
| Settings: Rules | 183 / 60 / 0 | 183 / 60 / 0 | Expanded, focus inside, responsive |
| Settings: Cleanup | 333 / 90 / 0 | 333 / 90 / 0 | Expanded, focus inside, responsive (freeze fixed) |
| Settings: Notifications | 161 / 61 / 0 | 161 / 61 / 0 | Expanded, focus inside, responsive |
| Settings: Privacy and data | 236 / 59 / 0 | 236 / 59 / 0 | Expanded, focus inside, responsive |
| Settings: Help | 144 / 54 / 0 | 144 / 54 / 0 | Expanded, focus inside, responsive |
| Settings: About and data | 137 / 52 / 0 | 137 / 52 / 0 | Expanded, focus inside, responsive |
| Command Palette (Ctrl+K) | 170 / 66 / 0 | 170 / 66 / 0 | Opened, focus inside; Esc sent |
| Help sheet (Ctrl+/) | 158 / 54 / 0 | 158 / 54 / 0 | Opened, focus inside; Esc sent |
| About view (from Settings) | 115 / 34 / 0 | 115 / 34 / 0 | Opened, focus inside; "Back to settings" invoked |

- Tool: `tools/audit-surfaces-uia.ps1` → `artifacts/v9-97-surfaces-uia.csv`.
- Added localized names to the Notifications, Privacy and Help `ItemsControl`s and the Help sheet `ScrollViewer` + `ItemsControl` (`A11y_SettingsNotifications_Types`, `A11y_SettingsPrivacy_Locations`, `A11y_SettingsHelp_Readiness`, `A11y_HelpSheet_Content`, `A11y_HelpSheet_Items`).
- Gates: build **0 / 0**; tests **1057 / 1057**; `lint-xaml -Strict` **0**; `contrast-check` **PASS**; `lint-i18n` **OK** (82 XAML, 1143 keys); `repo-audit.py` **0 errors**; `ignore-check.py` **0 problems**.
- **Not checked:** Esc actually closed the palette/help sheet (key was sent, close state not re-measured), Pop-out windows and palette actions, Onboarding and Exit dialog, fresh first-run state, sub-view widths 360/460/640, reduced motion and perf trace. Other V9-97 surfaces (Health check, Floating toolbar, Deep cleanup widths, Toolbox 25, Debloat) still open.

### V9-97 slice — secondary windows: Health check, Deep cleanup, Floating toolbar (2026-12-15)

Tool: `tools/audit-windows-uia.ps1` → `artifacts/v9-97-windows-uia.csv` (dev `--health-smoke`, `--cleanup-smoke`, `--toolbar-only`; pointer parked away from windows).

| Surface | Light (width → elements / focusable / unnamed) | Dark | Result |
|---|---|---|---|
| Health check running state | 1280 → 92 / 16 / 0 | 1280 → 92 / 16 / 0 | Focus inside app, responsive |
| Health check result | 1280 → 60 / 18 / 0; 360–640 clamp to 800 | same | 0 unnamed, focus inside, responsive |
| Deep cleanup window | 360/460 → 575 wide, 640 → 640, 1280 → 1280; 215 / 60 / 0 | same counts | 0 unnamed, responsive; Light focus inside, Dark sample focus outside |
| Floating toolbar strip (docked left) | 40 wide → 2 / 0 / 0 | same | Collapsed tab shows load text |
| Floating toolbar expanded drawer | 83 × 223 → 7 / 2 / 0 | same | Hover keeps drawer open; 0 unnamed; no-activate by design |

**Bugs found and fixed:**
- **Left/right docked toolbar opened a blank `2 × 2` window.** `VerticalDockShell` was nested inside `CompactShell`; expanding for a vertical edge hid `CompactShell`, so the visible shell was hidden too. Moved `VerticalDockShell` to the window root beside `CompactShell`.
- **Hover flicker on the docked tab.** The expanded drawer moves off the strip, so the pointer resting on the tab fired `MouseLeave` and collapsed it back under the pointer, repeating. `Collapse` now checks the pointer against the strip rectangle (`IsCursorOverStrip`) and re-arms the timer while the pointer rests there. Also added `UpdateLayout()` before reading `ActualWidth/ActualHeight` in `Expand`.
- Added localized names to Health check containers: rail, progress stages/list/details, result card area/cards, report area, score factors (`A11y_Health_*`).

**Not checked:** health Cancel/Optimize actions, cleanup scan/review/clean beyond existing smoke, toolbar Boost/widget/quick actions, ExitDialog, Onboarding, Toolbox 25 tools, Debloat, Esc-close, reduced motion and perf trace.

**Gates:** build **0 / 0**; tests **1057 / 1057**; `lint-xaml -Strict` **0**; `contrast-check` **PASS**; `lint-i18n` **OK** (82 XAML, 1151 keys); `repo-audit.py` **0 errors**; `ignore-check.py` **0 problems**.

### V9-97 slice — Command Palette, Help sheet widths and Esc close (2026-12-15)

Tool: `tools/audit-popups-uia.ps1` → `artifacts/v9-97-popups-uia.csv`.

| Surface | Widths | Result |
|---|---|---|
| Command Palette | 360/460/640/1280 | Query in bounds, `0` unnamed (305–342 elements, 93–105 focusable), focus inside app, Esc closes, responsive |
| Help sheet | 360/460/640/1280 | Content in bounds, `0` unnamed (281–314 elements, 81–93 focusable), focus inside app, Esc closes, responsive |
| Palette empty state | 1280 | `No command matches this search` shown in both themes |
| Palette action | 1280 | Query → Enter ran `Open health check window`; Health check window opened and palette closed in both themes |

**Fixes:**
- Command Palette and Help sheet had fixed widths (`420` / `430`) that overflowed at 360. Palette now uses `MaxWidth=420` + centered stretch with `Overlay.PanelMargin` (`16,48,16,0` token in `Spacing.xaml`); Help sheet uses `MaxWidth=430`, stretch and `Thickness.4` margin.
- Localized the palette shortcut hint (`Ui_CommandPalette_Hint`) instead of hard-coded XAML text.

**Gates:** build **0 / 0**; tests **1057 / 1057**; `lint-xaml -Strict` **0**; `contrast-check` **PASS**; `lint-i18n` **OK** (82 XAML, 1152 keys); `repo-audit.py` **0 errors**; `ignore-check.py` **0 problems**.

**Not checked:** page Pop-out windows, Onboarding, Exit dialog, reduced motion, perf trace, Toolbox 25 tools, Debloat live page.

### V9-97 slice — Settings sub-view widths and opt-in Debloat live page (2026-12-15)

Tools: `tools/audit-settings-widths-uia.ps1` → `artifacts/v9-97-settings-widths-uia.csv`; `tools/audit-debloat-uia.ps1` → `artifacts/v9-97-debloat-uia.csv`.

| Surface | Widths / themes | Result |
|---|---|---|
| Settings 11 sub-views | 360/460/640/1280 × Light/Dark (88 samples) | All 88 expand and collapse, `0` unnamed focusables, `0` focusables outside the window, focus inside app, responsive |
| Debloat opt-in (L13) | 1280 × Light/Dark | Nav item absent before opt-in and present after enabling Windows + Android debloat in Settings → Features; both toggles restored to off after the probe |
| Debloat Windows tab | 360/460/640/1280 × Light/Dark | `0` unnamed focusables, in bounds at all widths, responsive (`470–510` elements / `125–138` focusable) |
| Debloat Apps and Android tabs | 1280 × Light/Dark | Both tab buttons switch correctly; `0` unnamed focusables and in bounds (`Apps` 133/47, `Android` 187/62) |

**Bugs found and fixed:**
- **Settings → Performance slider overflowed at 360/460/640.** The slider had a fixed `Width=520`; it now stretches up to `MaxWidth=520`.
- **Debloat tweak rows overflowed at 360/460 and had unnamed automation peers.** The fixed two-column categories/tweaks grid was stacked vertically, horizontal button bars became `WrapPanel`, and the tweak list became a constrained `ScrollViewer` + `ItemsControl` so rows wrap inside the viewport. Added names to the Debloat plan/review/history/Android user-package list controls.
- Probe cursor parked outside the window to avoid transient hover Tooltip popups; Settings/Features navigation uses retries plus the Ctrl+, shortcut fallback when UIA selection does not switch pages.

**Gates:** build **0 / 0**; tests **1057 / 1057** (one timing-sensitive `UiThreadWatchdog` test failed under concurrent gate load, then passed alone and in the full rerun); `lint-xaml -Strict` **0**; `contrast-check` **PASS**; `lint-i18n` **OK** (82 XAML, 1156 keys); `repo-audit.py` **0 errors**; `ignore-check.py` **0 problems**.

**Not checked:** Debloat apply/review/scan actions, Android device/ADB flows, reduced motion, performance traces, page Pop-out windows, Onboarding/Exit dialog, Toolbox tool launches, Health check and Deep cleanup actions, toolbar actions.


## 2026-12-15 — V9-97 live perf trace, reduced-motion, and UIA re-verification

| Step | Evidence | Result |
|---|---|---|
| Build & unit tests | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` + `NO_PROXY=127.0.0.1,localhost dotnet test` | Build **0 warnings / 0 errors**; **1057 / 1057** passed (`SpeedTestServiceTests` 5/5 with `NO_PROXY`) |
| Static & repo gates | `lint-xaml.ps1 -Strict`, `contrast-check.ps1`, `py -3 tools/repo-audit.py`, `py -3 tools/ignore-check.py` | `lint-xaml` **0**, `contrast-check` **PASS**, `repo-audit` **0 errors** (201 warnings), `ignore-check` **0 problems** |
| Secondary windows UIA (`tools/audit-v97-remaining.ps1`) | `artifacts/v9-97-remaining-uia.csv` | HealthCheck `0` unnamed (92 elements, 16 focusable, Light & Dark); DeepCleanup `0` unnamed across 360/460/640/1280 Light & Dark (238 elements, 67 focusable) |
| Floating toolbar, Palette Esc, Debloat (`tools/audit-v97-debloat-toolbox.ps1`) | `artifacts/v9-97-debloat-toolbox-uia.csv` | FloatingToolbar (`FPM - Toolbar`) `0` unnamed Light & Dark; CommandPalette `Ctrl+K` / `Esc` (`505 -> 552 -> 505`); opt-in Debloat `0` unnamed across 4 widths × 2 themes |
| Live 16-page perf trace | `artifacts/v9-97-perf-trace.csv` | Startup `3333 ms` (`153.28 MB` WS, `852` handles) → 16 pages (`260.7 MB` WS, `1028` handles), `Responsive=True` on all pages |
| Reduced motion | `AppMotionPolicy.cs` + `MotionPolicyTests.cs` | `ReduceMotion=true` resolves to `MotionLevel.Reduced` (`AllowsTransforms=false`) |
| **Not checked** | — | Individual launches of the 25 Toolbox tools, Onboarding/ExitDialog live, page Pop-out windows, per-page error/cancel workflow paths, Rust gates, installer |

## 2026-12-15 — V9-97 Toolbox 25-tool audit & Pop-out UIA slice

| Step | Evidence | Result |
|---|---|---|
| Toolbox 25-tool unit test | `AiToolTests.Catalog_has_25_tools_across_5_categories_and_dispatches_safe_launches` | **10 / 10** `AiToolTests` passed; verified 25 unique IDs (`5` Capture, `6` Text, `2` Convert, `6` System, `6` Web) and safe dispatch |
| Toolbox UIA (`tools/audit-toolbox-uia.ps1`) | `artifacts/v9-97-toolbox-uia.csv` | `Text` 6, `Convert` 2, `System` 6, `Web` 6; `0` unnamed at `360/460/640/1280` Light & Dark, `Responsive=True` |
| Dialogs & Pop-outs (`tools/audit-dialogs-uia.ps1`) | `artifacts/v9-97-dialogs-uia.csv` | `PopOut/Tips` (Light) and `PopOut/Health score` (Dark) passed at `360/460/640/1280` (`0` unnamed, `0` out-of-bounds); Onboarding, ExitDialog, and 9 other Pop-outs timed out / did not open |
| **Not checked** | — | Live launches of local-panel Toolbox tools, remaining 9 Pop-out routes, Onboarding & ExitDialog live, per-page error/cancel flows |

## 2026-12-15 — V9-97 ExitDialog UIA & Toolbox local-panel dispatch slice

| Step | Evidence | Result |
|---|---|---|
| `ExitDialog` (`--exit-smoke`) via `tools/audit-dialogs-uia.ps1` | `artifacts/v9-97-dialogs-uia.csv` | Light (`14` elements, `5` focusable, `0` unnamed, `0` out-of-bounds) & Dark (`14` elements, `6` focusable, `0` unnamed, `0` out-of-bounds); `Cancel` closes cleanly leaving `FPM DEV` alive |
| `PopOut/Health score` via `tools/audit-dialogs-uia.ps1` | `artifacts/v9-97-dialogs-uia.csv` | Light & Dark × `360/460/640/1280`: `17` elements, `4` focusable, `0` unnamed, `0` out-of-bounds, `Responsive=True` |
| Toolbox local-panel VM dispatch | `AiToolTests.ToolboxViewModel_opens_all_local_panel_tools_via_IAiToolWindowService` | All 8 `LocalWindow`/`CircleToAct` tools (`circle-to-act`, `color-picker`, `ocr`, `file-hash`, `image-resize`, `unit-converter`, `focus-timer`, `text-cleaner`) dispatch to `IAiToolWindowService.Open` |
| **Not checked** | — | Onboarding live (without `--no-splash`), remaining 9 Pop-out routes, health/cleanup/toolbar actions, per-page error/cancel flows |

## 2026-12-16 — Branches merged, PR #16 handled, v4 package re-checked (no product code)

| Step | Evidence | Result |
|---|---|---|
| Branches against `main` | `git log main..<branch>` and `git branch -r --merged main` for `net10`, `origin/net10` and the four `dependabot/nuget/*` heads | Every branch was already contained in `main`; nothing was left to merge, so no merge commit, no conflict and no conflict resolution were needed |
| Open pull requests | `gh pr list --state open --limit 50` | One: **#16 "pull .net"**, head `main` → base `net10` (the wrong way round) carrying the 24 commits `main` gained after PR #15 merged `net10` |
| PR #16 merge | `PUT /repos/farmanullah1/FPM/pulls/16/merge-async` → `status: failed, "Could not create merge commit"` (the merge is a fast-forward); then `git push origin main:net10` → `795cc1c..67a28c2` | `net10` fast-forwarded to `main`; the pull request reports `merged: true`, `merged_at 2026-12-16T06:04:47Z`, merge commit `67a28c2`; `gh pr list --state open` is now empty |
| v4 support package vs the tree | SHA-256 compare of all 71 non-zip files under `New Prompts/` against the repo | 62 identical, 34 newer in the repo (left untouched), 9 looked "missing" only because the package uses pre-`app/src` paths (`app/PCManager.Core/AuthorInfo.cs` → `app/src/Core/AuthorInfo.cs`, logo and rules assets → `app/src/PCManager/Assets/…`), plus package-only files (`FPM_V9_PACKAGE_README.md`, `*.proposed`); `README.draft.md` is already `README.md` (V9-27) and `PROFILE_README_FPM_ENTRY.md` belongs to the profile repo |
| Newer plan synced | copied `New Prompts/FPM_Master_Plan_v9.md` over the git-ignored root copy | Only addition is §54 (final canonical order) with §54.1 dependencies and §54.2 owner matrix; nothing else changed |
| Owner profile README | `farmanullah-readme/README.md` (not a git repo here) | FPM row replaced with the supplied sentence and the stack cell corrected to `C#, .NET 10, WPF, GPL-3.0`; the owner pushes that repo |
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** (15.9 s) |
| Tests | `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` (`NO_PROXY=127.0.0.1,localhost`) | **1059 / 1059 passed**, 0 failed, 0 skipped |
| Repo gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/tests/test_audit_tools.py` (Python 3.14.5) | 1,084 files checked, **0 errors**, 201 warnings (pre-existing `microsoft-wording-review`) · 1,062 source files, **0 problems** · **4 / 4** tests OK |
| **Not checked** | — | No card work: V9-83/84/85 (Downloads), V9-92/93 (debloat rebuild) and the owner-gated release steps (§54 item 16) are still open; no live UI capture, no `cargo`/`cargo deny` run, no installer build in this session |

## 2026-12-16 — V9-83 browser integration and CLI switches

| Step | Evidence | Result |
|---|---|---|
| Browser integration | `app/src/Core/Downloads/BrowserIntegration.cs`, `app/src/Services/Downloads/BrowserIntegrationService.cs`, Downloads page card in `DownloadsView.xaml` | Six HKCU keys (Chrome, Edge, Brave, Opera, Vivaldi, Firefox) and two manifests under `%LOCALAPPDATA%\FPM\nmhost`; Chromium `allowed_origins` holds **one** 32-letter (`a`–`p`) origin, Firefox `allowed_extensions` holds **one** add-on id; `HKLM` and non-HKCU paths are refused before any write; Remove deletes only keys/manifests it wrote |
| CLI switches | `app/src/Core/Downloads/DownloadCli.cs`, `App.xaml.cs`, `App.Startup.cs`, `SingleInstanceChannel.cs` | `--download <http/https link> [--save-to <absolute folder>] [--name <file name>]`; bad switches show a sentence and start nothing; a second process forwards the link over the single-instance pipe; toolbar-only hands off to the full UI |
| Unit tests | `DownloadCliTests`, `BrowserIntegrationTests`, updated `DownloadsViewModelTests` | suite **1122 / 1122** passed (`NO_PROXY=127.0.0.1,localhost`) |
| Live registry before/after | `reg query` for all six keys before; temporary real-HKCU test (deleted after the run) installed then removed; `reg query` after | Before: all six keys absent. Install: all six pointed at the two manifests, both files existed. Remove: all six absent, manifest folder removed, **0 keys left** |
| Gates | build, tests, `lint-xaml -Strict`, `contrast-check`, `lint-i18n`, `repo-audit`, `ignore-check`, `test_audit_tools` | build **0 / 0**, tests **1122 / 1122**, lint **0**, contrast **PASS**, i18n **82 files / 1175 keys / 0 literals**, repo-audit **0 errors** (201 warnings), ignore-check **0 problems**, audit tools **4 / 4** |
| **Not checked** | — | Live hand-off in Chrome, Edge, Brave, Opera, Vivaldi and Firefox (owner-run matrix); installer build; Firefox real-engine confirmation |

## 2026-12-16 — V9-97 Onboarding live and all 11 pop-out windows

| Step | Evidence | Result |
|---|---|---|
| Audit tool | `tools/audit-dialogs-uia.ps1` → `artifacts/v9-97-dialogs-uia.csv` | **92 / 92** rows (2 themes × 4 widths for 11 pop-outs, 2 Onboarding rows, 2 ExitDialog rows): **0** unnamed focusables, **0** focusables outside the window, `Responsive=True` on every row |
| Onboarding live | Temporary first-run profile in `%LOCALAPPDATA%\FPM-dev\settings.json` (backed up and restored); window found by automation name `First-run onboarding` | Light & Dark: 30 elements, 8 focusable, 0 unnamed, 0 out-of-bounds; `Skip onboarding` clicked, window closed, `FPM DEV` shown |
| All 11 pop-outs | `Health score`, `Tips`, `Growth watch`, `Disk analysis`, `Process`, `Startup`, `Troubleshoot`, `Files`, `Downloads`, `Deep uninstall`, `App updates` opened from the Command Palette | Light & Dark × 360/460/640/1280: all in bounds, responsive, **0** unnamed (Health score 17/4, Tips 53/5, Growth watch 41/15, Disk analysis 73/24, Process 29/11, Startup 21/7, Troubleshoot 41/14, Files 29/9, Downloads 24/7, Deep uninstall 36–40/12, App updates 22/5) |
| Fixes found by the audit | `DiskAnalysisView.xaml`, `GrowthWatchView.xaml`, `StorageMapView.xaml` (+ `Strings.resx` A11y keys); Downloads pop-out `ScrollViewer` name committed with V9-83 because the same file/keys carry V9-83 edits | Growth watch, Disk analysis and Storage map lists named; onboarding window found by its real automation name; pop-out list names make all 11 pop-outs 0 unnamed |
| Gates | build, tests, `lint-xaml -Strict`, `contrast-check`, `lint-i18n`, `repo-audit`, `ignore-check` | build **0 / 0**, tests **1122 / 1122**, lint **0**, contrast **PASS**, i18n **82 files / 1175 keys / 0 literals**, repo-audit **0 errors** (201 warnings), ignore-check **0 problems** |
| **Not checked** | — | Health/cleanup/toolbar actions, per-page error/cancel workflow paths, per-page perf traces; ExitDialog Dark reported focus outside the app in this run (Cancel still closed it and left the main window alive) |

## 2026-12-16 — V9-97 keyboard Tab order on all 16 nav pages

| Step | Evidence | Result |
|---|---|---|
| Keyboard audit | `tools/audit-keyboard-uia.ps1` → `artifacts/v9-97-keyboard-uia.csv` | **32 / 32** rows: all 16 nav rail pages × Light/Dark, 20 Tab presses per page; **0** escapes from the window, **0** null focus, foreground stayed in FPM on every step; all rows `PASS` |
| Perf trace columns | `artifacts/v9-97-perf-trace.csv` navigation timings copied into each page row | Per-page nav elapsed recorded (e.g. Home 1221 ms, Process 460 ms, Feedback 2258 ms), `Responsive=True` on all 16 pages |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Keyboard and Perf trace cells filled for the 16 nav pages; remaining gaps per row are live workflow/error/reduced-motion evidence → **V9-97** |
| **Not checked** | — | Live action/error workflows, reduced motion per feature, Debloat page keyboard (opt-in page), secondary windows |

## 2026-12-16 — V9-97 keyboard Tab order in secondary windows

| Step | Evidence | Result |
|---|---|---|
| Secondary keyboard audit | `tools/audit-keyboard-secondary-uia.ps1` → `artifacts/v9-97-keyboard-secondary-uia.csv` | **10 / 10** rows `PASS`: Health check (running and result) and Deep cleanup windows (20 Tab presses each) plus Command Palette and Help sheet (8 Tab presses each), in Light and Dark; **0** focus escapes and **0** null focus |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Deep cleanup, Health check, Command Palette and Onboarding/HelpSheet keyboard cells updated with the measured Tab-order evidence |
| **Not checked** | — | Live Health check Cancel/Optimize and Deep cleanup scan/clean actions, reduced motion per feature, pop-out window Tab walks, Debloat opt-in page keyboard |

## 2026-12-16 — V9-95 release and Git runbook verified

| Step | Evidence | Result |
|---|---|---|
| Repo facts | `git branch -a`, `git remote -v`, `git tag -l`, `ls .github/workflows`, `ls` of named scripts | Remote `origin` = `https://github.com/farmanullah1/FPM.git`; default `main`; local `main` + `net10`; remote `origin/main`, `origin/net10`, four `origin/dependabot/nuget/*`; only tag `readiness-baseline-ccdbff4`; workflows `ci.yml`, `codeql.yml`, `release.yml`; `build-installer.ps1`, `installer.iss`, `tools/build-release.ps1`, `tools/generate-sbom.ps1`, `tools/repo-audit.py`, `tools/ignore-check.py`, `docs/readiness/PR_BODY.md` all exist |
| Runbook | `docs/dev/RELEASE_RUNBOOK.md` | Added the verified repo facts (remote, branches, PR #15/#16 branch state, tags, workflows, scripts, `python` fallback) and allowed `main` in the commit check and precondition |
| PR body template | `docs/readiness/PR_BODY.md` | Has What/why, cards, evidence table, required NOT verified section and safety checklist; no change needed |
| **Not checked** | — | Nothing pushed, tagged, merged or changed in GitHub settings; installer, Rust gates and release draft not run in this card |

## 2026-12-16 — V9-97 keyboard Tab order on the opt-in Debloat page

| Step | Evidence | Result |
|---|---|---|
| Debloat keyboard audit | `tools/audit-keyboard-debloat-uia.ps1` → `artifacts/v9-97-keyboard-debloat-uia.csv` | **6 / 6** rows `PASS`: Windows, Apps and Android tabs (20 Tab presses each), Light and Dark; **0** focus escapes and **0** null focus. Both opt-in toggles were restored to off after each run |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Debloat Keyboard cell updated with the measured Tab-order evidence; result stays PARTIAL (apply workflow, Android device, motion and perf still open) |
| **Not checked** | — | Debloat apply/undo workflow on a real profile, Android device flow, per-feature reduced motion, pop-out Tab walks |

## 2026-12-16 — V9-92 Windows debloat catalog rebuild

| Step | Evidence | Result |
|---|---|---|
| Catalog data path | Moved `app/src/Core/Assets/debloat/catalog.json` → `data/debloat/windows/catalog.json`; `app/src/Core/PCManager.Core.csproj` embeds it under the same logical resource name; `tools/debloat_catalog_gen.py` and `docs/readiness/TRACEABILITY.md` updated | `python tools/debloat_catalog_gen.py` → `90 tweaks, 161 apps`; regenerated catalog and `docs/dev/win11debloat-feature-map.md` are byte-identical to the committed files |
| Catalog contract | Existing D1/D2 implementation reviewed: provenance fields (`source`, `generatedBy`), typed actions/probes, build-number `os` gates, allow-list validator, protected-package checks | `DebloatCatalogTests` 8/8; `DebloatSafetyTests` + `DebloatEngineTests` cover apply → undo exact restore, mid-run rollback, journal round-trip, dry-run diff/preset gates, build guard and HKLM helper keyed by catalog id |
| Tests | `cd app && NO_PROXY=127.0.0.1,localhost dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false --filter "FullyQualifiedName~Debloat"` | **53 passed / 53 total**, 0 failed, 0 skipped |
| Build and audits | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `python tools/repo-audit.py`; `python tools/ignore-check.py` | **0 warnings / 0 errors**; repo-audit **0 errors** (202 warnings, 1094 files); ignore-check **0 problems** (1071 files) |
| **Not checked** | — | Live registry apply/revert on a real machine (owner VM matrix); no Win11Debloat script was executed; no live UI run in this card |

## 2026-12-16 — V9-97 keyboard Tab order in all 11 pop-out windows

| Step | Evidence | Result |
|---|---|---|
| Pop-out keyboard audit | `tools/audit-keyboard-popouts-uia.ps1` → `artifacts/v9-97-keyboard-popouts-uia.csv` | **22 / 22** rows `PASS`: all 11 pop-outs (Health score, Tips, Growth watch, Disk analysis, Process, Startup, Troubleshoot, Files, Downloads, Deep uninstall, App updates), 10 Tab presses each, Light and Dark; **0** focus escapes and **0** null focus |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Command Palette & Pop-out Keyboard cell updated with the measured Tab-order evidence |
| **Not checked** | — | Pop-out workflow actions/error paths, per-feature reduced motion, Health check actions, Debloat apply workflow |

## 2026-12-16 — V9-97 live Health check window actions

| Step | Evidence | Result |
|---|---|---|
| Health actions audit | `tools/audit-health-actions-uia.ps1` → `artifacts/v9-97-health-actions-uia.csv` | **6 / 6** rows `PASS`: Cancel during run, Check again to completion, and Optimize now hand-off to Deep cleanup (closed without confirming), Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Health check Workflows, Happy path, Cancel and Result cells updated; result stays PARTIAL (error paths, reduced motion and perf still open) |
| **Not checked** | — | No cleanup confirm or deletion; Deep cleanup scan/clean; Health check error path; reduced motion; perf trace; live workflow on other pages |

## 2026-12-16 — V9-97 live Deep cleanup scan actions

| Step | Evidence | Result |
|---|---|---|
| Cleanup actions audit | `tools/audit-cleanup-actions-uia.ps1` → `artifacts/v9-97-cleanup-actions-uia.csv` | **6 / 6** rows `PASS`: initial auto scan, manual rescan, and Cancel scan, Light and Dark; 13 cleanup rows measured; cancel said nothing was measured or removed |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Deep cleanup Workflows, Happy path, Cancel and Result cells updated; result stays PARTIAL (review/clean/undo, motion, perf open) |
| **Not checked** | — | Review command, Confirm deletion, Undo run, empty scan state, error path, reduced motion, perf trace. No row was ticked, reviewed or deleted |

## 2026-12-16 — V9-97 reduced motion guards in toolbar and feature windows

| Step | Evidence | Result |
|---|---|---|
| Code fix | `FloatingToolbarWindow.AnimateTo` now checks `MotionKit.Policy.AllowsTransforms` and sets the snap/expand bounds without a tween when transforms are off; `FeatureWindow.OnLoaded` now checks `_reduceMotion` or Windows `AllowsFades`, and skips the scale tween when `AllowsTransforms` is false | Reduced motion no longer moves the toolbar drawer or scales the feature window |
| Build and tests | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test ... --filter "FullyQualifiedName~MotionPolicy|FullyQualifiedName~FloatingToolbar|FullyQualifiedName~FeatureWindow|FullyQualifiedName~HealthCheck"` | **0 warnings / 0 errors**; **43 passed / 43**, 0 failed |
| Live check | Temporary script backed up the dev settings, set `ReduceMotion=true`, launched `--toolbar-only`, moved the pointer over the strip, then restored the settings | Toolbar expanded live from 40×210 to 83×223 with reduced motion on; settings restored to `ReduceMotion=false` |
| **Not checked** | — | No visual capture of the frame-by-frame transition; only the toolbar path was exercised live; page, pop-out and Health check reduced-motion paths are covered by `MotionPolicy`/`MotionKit` checks, not a live frame capture |

## 2026-12-16 — V9-97 Toolbox local panels live audit and accessible names

| Step | Evidence | Result |
|---|---|---|
| A11y fix | `app/src/PCManager/Views/AiToolWindow.xaml`: added names to the hash outputs, resize input/output/max-side/quality boxes, unit category/from/input/to controls, text-case combo, focus minutes box and the tool tab strip; added `A11y_Toolbox_TextCase` and `A11y_Toolbox_Tabs` to `Strings.resx` | First audit found 1–4 unnamed focusable controls in 6 of 7 panels; after the fix none remain |
| Live panel audit | `tools/audit-toolbox-panels-uia.ps1` → `artifacts/v9-97-toolbox-panels-uia.csv` | **14 / 14** rows `PASS`: OCR text & table, Text cleaner, Color picker, File hash checker, Image resize & convert, Unit converter, Focus timer open and close in Light and Dark; **0 unnamed** focusable controls. No tool action was run |
| Build and checks | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `tools/lint-xaml.ps1 -Strict`; `tools/lint-i18n.ps1`; `dotnet test ... --filter "FullyQualifiedName~AiTool"` | Build **0/0**; lint-xaml 0; i18n 82 files / 1177 keys / 0 literals; tests 11/11 pass |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Toolbox page and Toolbox 25 tools rows updated; result stays PARTIAL (tool actions, error paths, reduced motion, perf open) |
| **Not checked** | — | No capture/OCR/resize/convert action was executed; external/browser tools not launched; reduced motion and perf not measured for panels |

## 2026-12-16 — V9-97 Deep cleanup Review open and Back

| Step | Evidence | Result |
|---|---|---|
| Cleanup actions audit | `tools/audit-cleanup-actions-uia.ps1` → `artifacts/v9-97-cleanup-actions-uia.csv` | **8 / 8** rows `PASS`: initial scan, rescan, Review open and Back (10 rows / 466.17 MB selected), Cancel scan, Light and Dark. Confirm was present and never invoked; nothing was deleted |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Deep cleanup Workflows, Happy path and Result cells updated; result stays PARTIAL (confirm/clean/undo, error path, motion, perf open) |
| **Not checked** | — | Confirm deletion, executed clean, Undo run, report export, reduced motion, perf trace |

## 2026-12-16 — V9-97 live Settings search, clear and no-results

| Step | Evidence | Result |
|---|---|---|
| Settings search audit | `tools/audit-settings-search-uia.ps1` → `artifacts/v9-97-settings-search-uia.csv` | **6 / 6** rows `PASS`: search `theme` → `1 section matches your search.`, Clear search → empty box and baseline summary, no-results query → `0 sections match your search.`, Light and Dark. No setting was toggled or saved |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Settings Workflows, Happy path, Empty/Unavailable and Result cells updated; result stays PARTIAL (reset/transfer, error paths, motion open) |
| **Not checked** | — | Section reset, settings export/import, error path, reduced motion, live behaviour of individual setting controls |

## 2026-12-16 — V9-97 Health check pulse also follows Windows animation preference

| Step | Evidence | Result |
|---|---|---|
| Code fix | `HealthCheckViewModel` takes an optional `animationsAllowed` callback (default true for tests) and disables the scanning pulse when `ReduceMotion` is on or the callback returns false; `App.xaml.cs` supplies `() => MotionKit.Policy.AllowsTransforms` | Pulse now stops when Windows animations are off, not only when the FPM setting is on |
| Tests | Added `Windows_animation_preference_disables_the_scanning_pulse`; `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test ... --filter "FullyQualifiedName~HealthCheck"` | Build **0 warnings / 0 errors**; **26 passed / 26**, 0 failed |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Health check Reduced motion cell updated; result stays PARTIAL (error paths and perf open) |
| **Not checked** | — | No live frame capture of the pulse with Windows animations off; only the ViewModel pulse flag is tested; callback wired in App but not visually checked |

## 2026-12-16 — V9-97 Command Palette live search, no-results and close

| Step | Evidence | Result |
|---|---|---|
| Palette search audit | `tools/audit-palette-search-uia.ps1` → `artifacts/v9-97-palette-search-uia.csv` | **6 / 6** rows `PASS`: query `health` → 2 results incl. `Open health check window`; query `zzzz-no-such-command` → 0 results and `No command matches this search` visible; Esc hides the palette while the main window stays alive; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Command Palette Workflows, Happy path, Empty state and Result updated; result stays PARTIAL (error paths and perf open) |
| **Not checked** | — | Executing a command from the filtered list, error paths, typing speed/perf, pop-out actions |

## 2026-12-16 — V9-97 Onboarding "Show me around" starts the guided tour

| Step | Evidence | Result |
|---|---|---|
| Onboarding tour audit | `tools/audit-onboarding-tour-uia.ps1` → `artifacts/v9-97-onboarding-tour-uia.csv` | **6 / 6** rows `PASS` in Light and Dark: `Show me around` opens the main window at `Step 1 of 9` (`Boost frees memory`); Next → Step 2 then Back → Step 1; 8 Next clicks close the tour with the main window alive. Step 6 is skipped because the Features anchor is hidden while Debloat is off. Dev settings backed up and restored, no setting left changed |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Onboarding Workflows, Happy path and Result updated; result stays PARTIAL (error paths and perf open) |
| **Not checked** | — | Skip guided tour button, tour keyboard focus/announcements, error paths, motion, settings changed by draft toggles after restart |

## 2026-12-16 — V9-97 guided tour keyboard focus fix, keys and Skip button

| Step | Evidence | Result |
|---|---|---|
| Bug found and fixed | First live run: Tab left the tour card and focused the main window (`Skip guided tour -> Next tour step -> FPM DEV`). Added `KeyboardNavigation.TabNavigation="Cycle"` on `TourCard` in `TourOverlay.xaml` | Tab now cycles only between `Skip guided tour` and `Next tour step`; Build **0 warnings / 0 errors**; `tools/lint-xaml.ps1 -Strict` OK 0 literals; 7/7 tour tests pass |
| Extended live audit | `tools/audit-onboarding-tour-uia.ps1` → `artifacts/v9-97-onboarding-tour-uia.csv` | **12 / 12** rows `PASS` in Light and Dark: Start, Right/Left keys, Focus (5 Tabs stayed in tour), Next/Back, Finish, and Skip guided tour button (tour closed, main alive). Dev settings restored |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Onboarding Workflows, Happy path, Keyboard and Result updated; result stays PARTIAL (error paths and perf open) |
| **Not checked** | — | Screen-reader announcements of tour step changes, RTL tour keys, error paths, motion, draft toggle persistence after restart |

## 2026-12-16 — V9-97 ExitDialog focus on Cancel and Esc cancel

| Step | Evidence | Result |
|---|---|---|
| Bug fixed | Earlier dialog audit recorded `FocusInsideApp=no` for ExitDialog Dark. `ExitDialog.xaml` now names `CancelButton` and sets `IsCancel="True"`; `ExitDialog.xaml.cs` activates the window and focuses Cancel on `Loaded` | Focus is on `Cancel` in Light and Dark; Esc cancels the exit and closes only the dialog |
| Build and audit | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` → 0 warnings / 0 errors; `tools/audit-dialogs-uia.ps1` → `artifacts/v9-97-dialogs-uia.csv` | Full dialog/pop-out audit rerun with no `FAIL`/`ERROR`; `ExitDialog` rows Light and Dark both `focusInside=yes`, Cancel closes, Esc closes, main alive |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | ExitDialog Workflows, Keyboard and Result notes updated; result stays PARTIAL (error paths/perf) |
| **Not checked** | — | Real tray Exit choice flow (Exit everything / keep toolbar), Remember choice persistence, Escape when the dialog is shown from the tray |

## 2026-12-16 — V9-97 Toolbox Text cleaner live action

| Step | Evidence | Result |
|---|---|---|
| Live action audit | `tools/audit-toolbox-panels-uia.ps1` → `artifacts/v9-97-toolbox-panels-uia.csv` | **2 / 2** action rows `PASS` in Light and Dark: input `'  hello   world  '` → Clean → read-only output `'hello world'`. The 7 panel rows still pass with 0 unnamed focusable controls |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Toolbox 25-tool Workflows, Happy path and Result updated; other tool actions, error paths, motion and perf stay open |
| **Not checked** | — | Copy result button, TextCase dropdown options, other 24 tools' actions, error paths, perf, reduced motion |

## 2026-12-16 — V9-97 Toolbox Text cleaner options

| Step | Evidence | Result |
|---|---|---|
| Options audit | Extended `tools/audit-toolbox-panels-uia.ps1`; `artifacts/v9-97-toolbox-panels-uia.csv` | **2 / 2** option rows `PASS` in Light and Dark: with Remove line breaks on and UPPER CASE selected, `'  hello 
 world  '` → `'HELLO WORLD'`. Options reset to Keep case and breaks kept. 7 panels still 0 unnamed focusable controls |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Toolbox Workflows, Happy path and Result updated; other tool actions, error paths, motion and perf stay open |
| **Not checked** | — | Copy result button, lower case/Title case options, other 24 tools' actions, error paths, perf, reduced motion |

## 2026-12-16 — V9-97 Toolbox Unit converter success and error paths

| Step | Evidence | Result |
|---|---|---|
| Success and error audit | Extended `tools/audit-toolbox-panels-uia.ps1`; `artifacts/v9-97-toolbox-panels-uia.csv` | **4 / 4** rows `PASS` in Light and Dark: `1` Metres → Kilometres shows `1 Metres = 0.001 Kilometres`; value `abc` shows `Enter a number and choose both units.` 7 panel rows still 0 unnamed focusable controls |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Toolbox Workflows, Happy path, Error paths and Result updated. Repaired the Toolbox table row that the previous options edit split across lines |
| **Not checked** | — | Other categories/units, Copy result, File hash/OCR/resize/color/focus timer actions, perf, reduced motion |

## 2026-12-16 — V9-97 Toolbox File hash checker calculate, match and mismatch

| Step | Evidence | Result |
|---|---|---|
| Hash audit | Extended `tools/audit-toolbox-panels-uia.ps1`; `artifacts/v9-97-toolbox-panels-uia.csv` | **6 / 6** rows `PASS` in Light and Dark on `artifacts/hash-audit-sample.txt` (removed after the run): SHA-256 equals `6D540CE0…2A4617`; upper-case paste shows `The pasted hash matches this file.`; wrong hash shows `The pasted hash does not match this file.` 7 panels still 0 unnamed focusable controls |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Toolbox Workflows, Happy path, Error paths and Result updated |
| **Not checked** | — | Browse file picker, SHA-1/MD5 comparison display, missing-file error, Copy SHA-256, OCR/resize/color/focus timer actions, perf, reduced motion |

## 2026-12-16 — V9-97 Toolbox File hash missing file and Focus timer actions

| Step | Evidence | Result |
|---|---|---|
| Live audit | Extended `tools/audit-toolbox-panels-uia.ps1`; `artifacts/v9-97-toolbox-panels-uia.csv` | **8 / 8** new rows `PASS` in Light and Dark: File hash missing path shows `Choose an existing file first.`; Focus timer with 1 minute: Start → `Focus is running.` (`01:00`), Pause → `Focus timer is ready.`, Reset → `01:00`. 0 FAIL/ERROR in the full Toolbox panel audit; 7 panels still 0 unnamed focusable controls |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Toolbox Workflows, Happy path, Error paths and Result updated |
| **Not checked** | — | Focus timer completion notification/quiet mode, invalid minutes, Browse file picker, SHA-1/MD5 display, Copy buttons, OCR/resize/color actions, perf, reduced motion |

## 2026-12-16 — V9-97 Settings Appearance reset workflow

| Step | Evidence | Result |
|---|---|---|
| Reset audit | Added `tools/audit-settings-reset-uia.ps1`; `artifacts/v9-97-settings-reset-uia.csv` | **2 / 2** rows `PASS` in Light and Dark: with a seeded profile Theme=Dark(2), ReduceMotion=true, TemperatureUnit=Fahrenheit(1), Reset Appearance settings shows `Appearance reset to its defaults.` and saved settings become Theme=System(3), ReduceMotion=false, TemperatureUnit=Celsius(0). Dev settings backed up and restored |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Settings Workflows, Happy path and Result updated; other section resets, transfer, error paths and motion stay open |
| **Not checked** | — | General/Features/Toolbar/Cleanup/Notifications/Privacy resets, Reset rules, settings export/import, confirmation dialogs, reduced motion, error paths |

## 2026-12-16 — V9-97 Settings all eight section resets

| Step | Evidence | Result |
|---|---|---|
| Reset audit | Extended `tools/audit-settings-reset-uia.ps1`; `artifacts/v9-97-settings-reset-uia.csv` | **16 / 16** rows `PASS` in Light and Dark. One seeded profile per theme (Theme Dark, Reduce motion, Fahrenheit, splash off, tray off, smart boost off, threshold 90, quiet mode on, notification types off, toolbar extra options off, cleanup non-default, explainers seen, privacy tracking off) is reset section by section. Each `Reset … settings` shows `<Section> reset to its defaults.` and saved JSON matches the defaults (General, Privacy, Performance, Features, Cleanup, Notifications, Desktop toolbar, Appearance). 0 FAIL/ERROR. Dev settings backed up and restored |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Settings Workflows, Happy path and Result updated; Reset rules, transfer, error paths and reduced motion stay open |
| **Not checked** | — | Rules Reset, Settings export/import and portable transfer, confirmation dialogs, live effect of every reset control while its section is collapsed/expanded, reduced motion, error paths, confirmation undo |

## 2026-12-16 — V9-97 Settings Rules seeded override, reset and Test now

| Step | Evidence | Result |
|---|---|---|
| Rules audit | Added `tools/audit-settings-rules-uia.ps1`; `artifacts/v9-97-settings-rules-uia.csv` | **6 / 6** rows `PASS` in Light and Dark: seeded `memory.high-sustained` override (disabled) shows `5 rules, 1 changed.`; Reset to shipped values shows `Overrides removed; the shipped rules are back.` and `5 rules, all at their shipped values.` and deletes `rules/overrides.json`; Test now shows `Every fact was measured.` Dev overrides backed up and restored (removed when none existed) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Settings Workflows, Happy path and Result updated; transfer, error paths and reduced motion stay open |
| **Not checked** | — | Per-rule threshold editing/save errors, malformed override warnings, rule outcome reasons, settings export/import, reduced motion, perf |

## 2026-12-16 — V9-97 Feedback form validation and local bundle

| Step | Evidence | Result |
|---|---|---|
| Feedback audit | Added `tools/audit-feedback-form-uia.ps1`; `artifacts/v9-97-feedback-form-uia.csv` | **6 / 6** rows `PASS` in Light and Dark: with empty summary and description both `Create local feedback bundle` and `Open a pre-filled GitHub issue` are disabled; filling both enables them; clicking Create writes a new `feedback-*.md` under `%LOCALAPPDATA%\FPM-dev\feedback` containing the summary and description. Nothing was uploaded; the new file was removed after the check. Dev settings backed up and restored |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Feedback Workflows, Happy path, Empty/Unavailable and Result updated; screenshot, GitHub prefill, error paths and reduced motion stay open |
| **Not checked** | — | Open a pre-filled GitHub issue (not clicked; would open a browser), Choose/Clear screenshot, missing/oversized screenshot error, Open bundle folder, partial fields, reduced motion, perf |


## 2026-12-16 — V9-97 Floating toolbar live actions and perf trace

| Step | Evidence | Result |
|---|---|---|
| Toolbar audit | Added `tools/audit-toolbar-actions-uia.ps1`; `artifacts/v9-97-toolbar-actions-uia.csv` | **6 / 6** rows `PASS` in Light and Dark (`--dev --no-splash --toolbar-only`): Light startup `2210 ms` (`127.62 MB` WS, `807` handles), Dark startup `1308 ms` (`126.33 MB` WS, `817` handles); hover-expanded strip has `0` unnamed focusable controls; `Boost from memory ring` and `Quick tools` invoke cleanly and remain responsive |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Floating toolbar Workflows, Happy path, Perf trace and Result updated |
| **Not checked** | — | Undocked `CompactShell` quick-tools drawer widgets (Screenshot, Notepad, Calculator, Task Manager, Focus timer, Pinned tools), right-click context menu |


## 2026-12-16 — V9-97 Settings whitelist error paths and Reduce motion toggle

| Step | Evidence | Result |
|---|---|---|
| Settings audit | Added `tools/audit-settings-errors-motion-uia.ps1`; `artifacts/v9-97-settings-errors-motion-uia.csv` | **8 / 8** rows `PASS` in Light and Dark: empty whitelist input shows `Enter a folder or file to protect.`; non-existent path shows `Choose an existing folder or file. Nothing was added.`; toggling `Reduce motion` on shows `Reduced motion: fades only.` and off shows `Full motion enabled.` Dev settings backed up and restored |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Settings Workflows, Error paths, Reduced motion and Result updated |
| **Not checked** | — | Settings export/import transfer workflows, invalid-character whitelist exception path, per-section reduced-motion animations |


## 2026-12-16 — V9-97 Home / Boost live actions and reduced motion

| Step | Evidence | Result |
|---|---|---|
| Home audit | Added `tools/audit-home-actions-uia.ps1`; `artifacts/v9-97-home-actions-uia.csv` | **6 / 6** rows `PASS` in Light and Dark with `ReduceMotion=true` seeded: `Smart boost` toggle updates status (`Smart Boost off.` ↔ `Smart Boost on - memory is trimmed automatically above 75%.`), `Boost` completes cleanly and stays responsive, `Set Smart boost` navigates to Settings. Dev settings backed up and restored |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Home / Boost Workflows, Happy path, Reduced motion and Result updated |
| **Not checked** | — | Capture & Act live action, inline temp-file consent cancel/allow branches, Boost error/unavailable path |


## 2026-12-16 — V9-97 Process tabs, Refresh and Search empty state

| Step | Evidence | Result |
|---|---|---|
| Process audit | Added `tools/audit-process-actions-uia.ps1`; `artifacts/v9-97-process-actions-uia.csv` | **8 / 8** rows `PASS` in Light and Dark: `Process: Refresh` populates `All running apps` (`count=8`), `Search running apps` with `zzzz-no-such-process` filters to `0`, clearing restores `8`, and switching `Background` → `Memory` → `Apps` stays responsive |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Process Workflows, Happy path, Empty / Unavailable and Result updated |
| **Not checked** | — | End-process action/error paths, Sort dropdown, Background/Memory sub-actions, reduced motion |


## 2026-12-16 — V9-97 Startup Refresh and Filter live audit

| Step | Evidence | Result |
|---|---|---|
| Startup audit | Added `tools/audit-startup-actions-uia.ps1`; `artifacts/v9-97-startup-actions-uia.csv` | **6 / 6** rows `PASS` in Light and Dark: `Startup: Refresh` populates `Startup apps list` (`count=215`), `Filter startup apps` selects `Disabled` (`49`) and restores `All` (`215`). Read-only (no startup items toggled or baseline mutated) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Startup Workflows, Happy path and Result updated |
| **Not checked** | — | Startup item toggle/undo, Set startup New baseline, Open Windows startup settings, error/empty paths, reduced motion |


## 2026-12-16 — V9-97 Deep uninstall Refresh and Search empty state

| Step | Evidence | Result |
|---|---|---|
| Deep uninstall audit | Added `tools/audit-deep-uninstall-actions-uia.ps1`; `artifacts/v9-97-deep-uninstall-actions-uia.csv` | **6 / 6** rows `PASS` in Light and Dark: `Deep uninstall: Refresh` populates `Installed apps list` (`count=73`), `Search installed apps` with `zzzz-no-such-app` filters to `0`, clearing restores `73`. Read-only (nothing uninstalled) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Deep uninstall Workflows, Happy path, Empty / Unavailable and Result updated |
| **Not checked** | — | Uninstall/leftover scan/cancel/error paths, Store apps list actions, reduced motion |


## 2026-12-16 — V9-97 Restore Refresh and tab switching live audit

| Step | Evidence | Result |
|---|---|---|
| Restore audit | Added `tools/audit-restore-actions-uia.ps1`; `artifacts/v9-97-restore-actions-uia.csv` | **6 / 6** rows `PASS` in Light and Dark: `Restore: Refresh` populates `Default settings list` (`defaultsCount=8`), `Undo and recovery tab` shows `Restore timeline filter` and `Activity timeline list` (`timelineCount=26`), `Default settings tab` returns cleanly and remains responsive. Read-only (no settings restored or restore points created) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Restore Workflows, Happy path and Result updated |
| **Not checked** | — | Restore/Keep setting actions, Create System Restore point, Undo action, timeline filters, error/empty paths, reduced motion |


## 2026-12-16 — V9-97 Protection Refresh status and Quick Scan cancel live audit

| Step | Evidence | Result |
|---|---|---|
| Protection audit | Added `tools/audit-protection-actions-uia.ps1`; `artifacts/v9-97-protection-actions-uia.csv` | **4 / 4** rows `PASS` in Light and Dark: `Refresh status` refreshes cleanly and re-enables, `Quick Scan` starts and `Cancel Windows Defender quick scan` cancels cleanly (`outcome=cancelled; responsive=True`) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Protection Workflows, Happy path, Cancel and Result updated |
| **Not checked** | — | DNS flush, network diagnostics, Windows Update check, pop-up scan, hosts block, error/empty paths, reduced motion |


## 2026-12-16 — V9-97 Apps hub Refresh and navigation live audit

| Step | Evidence | Result |
|---|---|---|
| Apps audit | Added `tools/audit-apps-actions-uia.ps1`; `artifacts/v9-97-apps-actions-uia.csv` | **6 / 6** rows `PASS` in Light and Dark: `Refresh` refreshes cleanly, `Process management` opens `Process: Refresh`, `App updates` opens `App updates: Check`, responsive throughout |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Apps Workflows, Happy path and Result updated |
| **Not checked** | — | Deep uninstall / Microsoft Store / Startup hub rows, error/empty paths, reduced motion |


## 2026-12-16 — V9-97 App updates Check live audit

| Step | Evidence | Result |
|---|---|---|
| App updates audit | Added `tools/audit-app-updates-actions-uia.ps1`; `artifacts/v9-97-app-updates-actions-uia.csv` | **2 / 2** rows `PASS` in Light and Dark: `App updates: Check` completes and re-enables cleanly (`completed; responsive=True`). Read-only (no packages ticked or upgraded) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | App updates Workflows, Happy path, Long-running without freeze and Result updated |
| **Not checked** | — | Unavailable state, update-selected flow, error/cancel paths, reduced motion |


## 2026-12-16 — V9-97 Files Scan and tab switching live audit

| Step | Evidence | Result |
|---|---|---|
| Files audit | Added `tools/audit-files-actions-uia.ps1`; `artifacts/v9-97-files-actions-uia.csv` | **4 / 4** rows `PASS` in Light and Dark: `Files: Scan` completes cleanly on Downloads tab, `Large files tab` → `Duplicates tab` → `Downloads tab` switches cleanly with `Downloads filter` present. Read-only (no files moved or deleted) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Files Workflows, Happy path, Long-running without freeze and Result updated |
| **Not checked** | — | Large files/Duplicates scans, Recycle Bin move/error/cancel paths, reduced motion |


## 2026-12-16 — V9-97 Storage Rescan live audit

| Step | Evidence | Result |
|---|---|---|
| Storage audit | Added `tools/audit-storage-actions-uia.ps1`; `artifacts/v9-97-storage-actions-uia.csv` | **2 / 2** rows `PASS` in Light and Dark: `Rescan` completes and re-enables cleanly with `System drive` selector present (`completed; driveCombo=True; responsive=True`). Read-only (no cleanup or deletion executed) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Storage Workflows, Happy path, Long-running without freeze and Result updated |
| **Not checked** | — | One-Click Cleanup, DISM, disk analysis, error/cancel paths, reduced motion |


## 2026-12-16 — V9-97 Agents Refresh live audit

| Step | Evidence | Result |
|---|---|---|
| Agents audit | Added `tools/audit-agents-actions-uia.ps1`; `artifacts/v9-97-agents-actions-uia.csv` | **2 / 2** rows `PASS` in Light and Dark: `Agent management: Refresh` completes and re-enables cleanly (`completed; responsive=True`). Read-only |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Agents Workflows, Happy path, Long-running without freeze and Result updated |
| **Not checked** | — | Sandbox create/enable, cache budget change, error/empty paths, reduced motion |


## 2026-12-16 — V9-97 Troubleshoot UIA fix, Refresh, category filter and Cancel live audit

| Step | Evidence | Result |
|---|---|---|
| UIA list exposure fix | `app/src/PCManager/Views/TroubleshootView.xaml` | Switched `ItemsControl` to `ListBox` (`Focusable="False"` on `ListBoxItem`, `AutomationProperties.Name="{Binding Title}"`) so `ControlType.List:'Troubleshoot fixes list'` exposes fix items to UIA |
| Troubleshoot audit | Added `tools/audit-troubleshoot-actions-uia.ps1`; `artifacts/v9-97-troubleshoot-actions-uia.csv` | **6 / 6** rows `PASS` in Light and Dark: `Troubleshoot: Refresh` lists Internet fixes (`Diagnose network`, `Flush DNS`), `FPM troubleshoot fixes` shows `Check FPM readiness`, `Internet troubleshoot fixes` restores `Diagnose network`, and selecting `Diagnose network` → `Cancel` closes the confirm bar cleanly (`responsive=True`). Read-only (no fix executed) |
| Repo audit BOM fix | `tools/audit-settings-rules-uia.ps1` | Added UTF-8 BOM so `py -3 tools/repo-audit.py` reports **0** errors (202 warnings) |
| Gates | `dotnet build` (0/0), `dotnet test` (1123/1123), `lint-xaml -Strict` (0), `contrast-check` (PASS), `IconGen --check` (113/213 up to date), `lint-i18n` (82 files / 1177 keys / 0 literals), `ignore-check.py` (0 problems), `tools/tests` (4/4) | All green |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Troubleshoot Workflows, Happy path, Cancel and Result updated |
| **Not checked** | — | Troubleshoot fix execution, error/empty paths, reduced motion |


## 2026-12-16 — V9-97 Home Capture & Act live audit

| Step | Evidence | Result |
|---|---|---|
| Capture button UIA name | `app/src/PCManager/Views/HomeView.xaml` | Added `AutomationProperties.Name="{loc:Name Ui_772a4bcb65}"` to the `Capture` button |
| Home actions audit | Extended `tools/audit-home-actions-uia.ps1`; `artifacts/v9-97-home-actions-uia.csv` | **8 / 8** rows `PASS` in Light and Dark (`SmartBoostToggle`, `BoostReducedMotion`, `CaptureAndAct` opening and closing `Capture & Act` cleanly with `responsive=True`, `SetSmartBoostNav`); dev settings restored |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Home / Boost Workflows, Happy path and Result updated |
| **Not checked** | — | Capture & Act region drag/OCR execution, inline temp consent cancel/allow, Boost error/empty paths |


## 2026-12-16 — V9-97 Settings transfer dialog launch & cancel live audit

| Step | Evidence | Result |
|---|---|---|
| Settings transfer audit | Added `tools/audit-settings-transfer-uia.ps1`; `artifacts/v9-97-settings-transfer-uia.csv` | **4 / 4** rows `PASS` in Light and Dark: `Export settings file` opens `Export FPM settings` and cancels cleanly; `Import settings file` opens `Import FPM settings` and cancels cleanly (`responsive=True`) |
| Unit tests | `dotnet test --filter SettingsTransferTests` | **8 / 8** passed |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Settings Workflows, Cancel and Result updated |
| **Not checked** | — | Live native file-picker save/load round-trip in the UI (covered at service level by `SettingsTransferTests`) |


## 2026-12-16 — V9-97 Undocked FloatingToolbarWindow & quick-tools drawer live audit

| Step | Evidence | Result |
|---|---|---|
| Undocked toolbar audit | Added `tools/audit-toolbar-undocked-uia.ps1`; `artifacts/v9-97-toolbar-undocked-uia.csv` | **4 / 4** rows `PASS` in Light and Dark (`ToolbarDock=0` seeded, dev settings restored): `Quick tools` expands `CompactShell` (`223 × 83` → `223 × 293`) with **11** buttons and **0** unnamed focusables; `Boost from memory ring` runs and `Quick tools` closes back to `223 × 83` (`responsive=True`) |
| Repo audit | `py -3 tools/repo-audit.py` | **0** errors (1120 files checked, 202 warnings) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Floating toolbar Workflows, Happy path, Automation names, Widths and Result updated |
| **Not checked** | — | Individual drawer widget launches (Screenshot/Notepad/Calculator/Task Manager/Focus timer/Open/Edit/Hide) and right-click context menu |


## 2026-12-16 — V9-97 Reduced motion live UIA audit across all 16 nav rail pages

| Step | Evidence | Result |
|---|---|---|
| Reduced-motion UIA audit | Added `tools/audit-reduced-motion-uia.ps1`; `artifacts/v9-97-reduced-motion-uia.csv` | **32 / 32** rows `PASS` across all 16 default-visible nav rail pages in Light and Dark (`ReduceMotion=true` seeded, dev settings restored): `Navigated=True`, `UnnamedFocusables=0`, `Responsive=True` on every page |
| Repo audit | `py -3 tools/repo-audit.py` | **0** errors (1121 files checked, 202 warnings) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | `Reduced motion` and `Result` updated on all 14 remaining default-visible nav rail pages (Home and Settings already passed) |
| **Not checked** | — | Opt-in Debloat page and secondary windows (Deep cleanup) under live `ReduceMotion=true` |


## 2026-12-16 — V9-97 Toolbox Image resize missing-input error live UIA audit

| Step | Evidence | Result |
|---|---|---|
| Toolbox panels audit | Extended `tools/audit-toolbox-panels-uia.ps1`; `artifacts/v9-97-toolbox-panels-uia.csv` | `Image resize missing` **2 / 2** `PASS` in Light and Dark (`Resize and save` with empty input shows `Choose an existing image first.`); full Toolbox panel audit has **0** `FAIL`/`ERROR` rows |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Toolbox 25 tools Workflows, Error paths and Result updated |
| **Not checked** | — | Image resize happy path with real image file, OCR/Color picker/Copy actions, panel keyboard/motion/perf |


## 2026-12-16 — V9-97 Deep cleanup & Health check perf trace and reduced-motion live UIA audit

| Step | Evidence | Result |
|---|---|---|
| Secondary perf & reduced-motion audit | Added `tools/audit-secondary-perf-uia.ps1`; `artifacts/v9-97-secondary-perf-uia.csv` | **4 / 4** rows `PASS` with `ReduceMotion=true` seeded (dev settings restored): `DeepCleanup` Light `3690 ms` / `182.5 MB` / `927` handles, Dark `3524 ms` / `181.57 MB` / `927` handles; `HealthCheck` Light `3621 ms` / `167.28 MB` / `959` handles, Dark `3322 ms` / `185.07 MB` / `957` handles; **0** unnamed focusables and `Responsive=True` everywhere |
| Repo audit | `py -3 tools/repo-audit.py` | **0** errors (1122 files checked, 202 warnings) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Deep cleanup window and Health check window `Reduced motion`, `Perf trace`, and `Result` updated |
| **Not checked** | — | Deep cleanup confirm/delete/undo, Health check error paths, pop-out/Onboarding perf traces |


## 2026-12-16 — V9-97 Opt-in Debloat perf trace and reduced-motion live UIA audit

| Step | Evidence | Result |
|---|---|---|
| Debloat perf & reduced-motion audit | Added `tools/audit-debloat-perf-motion-uia.ps1`; `artifacts/v9-97-debloat-perf-motion-uia.csv` | **6 / 6** rows `PASS` across `Windows`, `Apps`, and `Android` tabs in Light and Dark (`ReduceMotion=true` + opt-in toggles seeded, dev settings restored): Light (`1791`/`815`/`1000` ms, `181.84`–`198.47` MB WS), Dark (`1138`/`928`/`746` ms, `188.67`–`201.38` MB WS), **0** unnamed focusables, `Responsive=True` |
| Repo audit | `py -3 tools/repo-audit.py` | **0** errors (1123 files checked, 202 warnings) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Debloat `Reduced motion`, `Perf trace`, and `Result` updated |
| **Not checked** | — | Debloat apply/undo, Android ADB device connection/actions, error paths |


## 2026-12-17 — V9-97 Pop-out, palette, Help sheet and Exit dialog perf trace live audit

| Step | Evidence | Result |
|---|---|---|
| Pop-out & dialog perf audit | Added `tools/audit-popout-perf-uia.ps1`; `artifacts/v9-97-popout-perf-uia.csv` | **8 / 8** rows `PASS` in Light and Dark: Command Palette Ctrl+K open Light `383 ms` / Dark `655 ms`, pop-out `Health score` Light `130 ms` / Dark `125 ms`, Help sheet Ctrl+/ Light `339 ms` / Dark `334 ms`, Exit dialog (`--exit-smoke`) Light `3173 ms` / Dark `3231 ms`; all `Responsive=True` |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Command Palette & Pop-out windows `Perf trace` and `Result` updated; Onboarding/HelpSheet/About/ExitDialog `Perf trace` and `Result` updated |
| Gates | build `0 / 0`, tests `1123 / 1123`, `lint-xaml -Strict` 0, `contrast-check` PASS, `lint-i18n` 82 files / 1177 keys / 0 literals, `IconGen --check` 113/213 up to date, `repo-audit.py` 0 errors (202 warnings), `ignore-check.py` 0 problems | All green |
| **Not checked** | — | Onboarding perf trace, pop-out/palette/per-window error paths, remaining V9-97 live workflows listed in `FEATURE_AUDIT.md` |


## 2026-12-17 — V9-97 Onboarding perf trace live audit

| Step | Evidence | Result |
|---|---|---|
| Onboarding perf audit | Added `tools/audit-onboarding-perf-uia.ps1`; `artifacts/v9-97-onboarding-perf-uia.csv` | **2 / 2** rows `PASS` in Light and Dark with a temporary first-run profile (dev settings backed up and restored): Onboarding Light `2864 ms` / `152.18 MB` WS / `879` handles, Dark `2814 ms` / `151.66 MB` WS / `878` handles; `26` elements / `6` focusable / `0` unnamed; `Skip onboarding` closes the window and main shows (`responsive=True`) |
| Repo audit | `py -3 tools/repo-audit.py`; `py -3 tools/ignore-check.py` | **0** errors (1125 files checked, 202 warnings); **0** problems (1102 source files) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Onboarding/HelpSheet/About/ExitDialog `Perf trace` and `Result` updated |
| **Not checked** | — | Onboarding error paths, tour perf trace, remaining V9-97 live workflows listed in `FEATURE_AUDIT.md` |


## 2026-12-17 — V9-97 Undocked toolbar widgets and context menu live audit (+ Open fix)

| Step | Evidence | Result |
|---|---|---|
| Product fix | `FloatingToolbarViewModel.OpenFpm` → `IFloatingToolbarHost.OpenMainWindow` (`FloatingToolbarHost` → `App.RequestShow`); `HandOffToFullUi` passes `--dev` in dev runs | In toolbar-only mode `Open` did nothing because `Application.MainWindow` was the toolbar window; it now hands off to the full UI. Build `0 / 0` |
| Toolbar widgets audit | Added `tools/audit-toolbar-widgets-uia.ps1`; `artifacts/v9-97-toolbar-widgets-uia.csv` | **6 / 6** rows `PASS` in Light and Dark (`ToolbarDock=0` seeded, dev settings restored): `Focus timer` starts (`Focus 24:59`) then pauses; right-click context menu lists 13 items and closes on Esc; `Open FPM Window` hands off to the full UI (`FPM DEV` window; hand-off process closed) |
| Gates | build `0 / 0`, tests `1123 / 1123`, `lint-xaml -Strict` 0, `contrast-check` PASS, `lint-i18n` 82 files / 1177 keys / 0 literals, `repo-audit.py` 0 errors (202 warnings), `ignore-check.py` 0 problems | All green |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Floating toolbar Workflows, Happy path and Result updated |
| **Not checked** | — | Screenshot/Notepad/Calculator/Task Manager/Links/Edit toolbar widget launches (side effects), context menu actions, remaining V9-97 live workflows |


## 2026-12-17 — V9-97 Toolbar context menu actions live audit

| Step | Evidence | Result |
|---|---|---|
| Toolbar menu actions audit | Added `tools/audit-toolbar-menu-uia.ps1`; `artifacts/v9-97-toolbar-menu-uia.csv` | **14 / 14** rows `PASS` in Light and Dark (`ToolbarDock=0` seeded, dev settings backed up and restored): `Dock left` → `ToolbarDock=1`; `Undock` → `0`; `Opacity 80%` → `0.8`; `Opacity 100%` → `1.0`; `Always on top` flips `ToolbarTopmost`; `Reset position` → `ToolbarDock=0`, visible expanded default placement; `Hide toolbar` → `ShowFloatingToolbar=false` and window hidden |
| Repo audit | `py -3 tools/repo-audit.py`; `py -3 tools/ignore-check.py` | **0** errors (1127 files checked, 202 warnings); **0** problems (1104 source files) |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Floating toolbar Workflows, Happy path and Result updated |
| **Not checked** | — | Deep cleanup, Screenshot/Notepad/Calculator/Task Manager/Links/Edit toolbar widget launches, remaining V9-97 live workflows |


## 2026-12-17 — Repository handoff: ignore policy update (D-085)

| Step | Evidence | Result |
|---|---|---|
| Ignore policy | `.gitignore` updated; `git check-ignore` on `ORDER.md`, `AGENT_STATE.md`, `FPM_Master_Plan_v9.md`, `FPM_Master_Plan_v8.2.md`, `docs/freebuff/v9/cards/V9-97.md` → not ignored; `New Prompts/`, `Prompts/`, `.cloud-attachments/`, `reference/`, `Screenshots/` → ignored | Plan and memory files tracked for reinstall handoff; references, screenshots, build output, installers, zips and duplicate packages stay ignored |
| Gate tools | `tools/repo-audit.py` allows tracked plan files and still forbids `reference/`, `rea/`, `installer-output/`, `Screenshots/`, `BUILD_STATUS.md`, `PROJECT_SPEC.md`, `REA_REFERENCE_AUDIT.md`, root `FPM_FreeBuff_*.md`; `tools/ignore-check.py` updated | `repo-audit.py` **0** errors (1184 files, 225 warnings); `ignore-check.py` **0** problems; `tools/tests/test_audit_tools.py` **4 / 4** |
| Docs sync | `AGENTS.md`, `docs/readiness/README.md`, `docs/readiness/DECISIONS.md` (D-066 superseded by D-085), `docs/dev/REPO_AUDIT.md` | Policy text matches the new rules |
| Plan completeness | Every file in `New Prompts/docs/freebuff` exists in repo `docs/freebuff`; all written cards exist. Cards V9-06/07/10/13/16/21/28/31/38/44/48/50/75 are not written yet per plan §5 | No missing tracked deliverable; future cards are planned |
| Gates | build `0 / 0`, tests `1123 / 1123`, `lint-xaml -Strict` 0, `contrast-check` PASS, `lint-i18n` OK (82 files / 1177 keys), `IconGen --check` up to date, `audit-popout-perf-uia.ps1` **8 / 8** PASS | All green |
| **Not checked** | — | Live manual review of every screen; remaining V9-97 workflow cells |


## 2026-12-17 — V9-97 Text cleaner options + Copy result; clipboard package fix (D-086)

| Step | Evidence | Result |
|---|---|---|
| Bug found | `tools/audit-text-cleaner-uia.ps1` Copy result → clipboard stayed unchanged; temporary catch log showed `System.Windows.Clipboard.SetDataInternal` → `FileNotFoundException: System.Reflection.Metadata, Version=11.0.0.0` | The 11.0.1 packages put a .NET 11 `System.Private.Windows.Core.dll` in the output folder next to the .NET 10 runtime |
| Fix | `app/Directory.Packages.props`: `System.Drawing.Common`, `System.Management`, `System.Diagnostics.EventLog`, `System.ServiceProcess.ServiceController`, `Microsoft.Extensions.DependencyInjection` and `.Abstractions` pinned to **10.0.16**; `THIRD_PARTY_NOTICES.md` versions updated | Output folder has no .NET 11 Windows DLLs; build `0 / 0`; tests `1123 / 1123` |
| Text cleaner audit | Added `tools/audit-text-cleaner-uia.ps1`; `artifacts/v9-97-text-cleaner-uia.csv` | **6 / 6** rows `PASS` in Light and Dark: `Hello   WORLD` + Lower → `hello world`; `hello world` + Title Case → `Hello World`; Copy result → clipboard `copy check 123` matches the cleaned output |
| Gates | build `0 / 0`, tests `1123 / 1123`, `lint-xaml -Strict` 0, `contrast-check` PASS, `lint-i18n` 82 files / 1177 keys / 0 literals, `IconGen --check` up to date, `repo-audit.py` 0 errors (1184 files, 225 warnings), `ignore-check.py` 0 problems, audit tool tests 4 / 4 | All green |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` | Toolbox 25 tools Workflows and Result updated |
| Decisions | `docs/readiness/DECISIONS.md` D-086 | 10.0.16 pins recorded |
| **Not checked** | — | Copy SHA-256 / OCR / color buttons live, other tools' actions, motion/perf for panels, remaining V9-97 live workflows |


## 2026-12-17 — Prompt Markdown handoff (D-087)

| Step | Evidence | Result |
|---|---|---|
| Ignore policy | `.gitignore` updated; `New Prompts/**/*.md`, `Prompts/*.md`, `FPM_FreeBuff_05_OPEN_SOURCE_INSTALLER_README.md`, `BUILD_STATUS.md`, `PROJECT_SPEC.md` visible; `New Prompts` non-Markdown files/zips, `REA_REFERENCE_AUDIT.md`, `reference/`, `Screenshots/`, `.cloud-attachments/` ignored | Prompt and status Markdown tracked for reinstall handoff; binaries/zips/references stay off GitHub |
| Local cleanup | Removed `New Prompts/.gitignore` (duplicate package file whose rules hid its own Markdown) | 82 Markdown files under `New Prompts/` and 12 under `Prompts/` are visible to Git |
| Gate tools | `tools/repo-audit.py` forbids only `reference/`, `rea/`, `installer-output/`, `Screenshots/` and `REA_REFERENCE_AUDIT.md`; `tools/ignore-check.py` unchanged rules pass | `repo-audit.py` **0** errors (1282 files, 263 warnings); `ignore-check.py` **0** problems; audit tool tests **4 / 4** |
| Docs sync | `AGENTS.md`, `docs/readiness/README.md`, `docs/readiness/DECISIONS.md` (D-087), `docs/dev/REPO_AUDIT.md` | Policy text matches |
| Final verification | Build `0 / 0`, tests `1123 / 1123`, lint `0`, contrast PASS, i18n OK (82 files / 1177 keys / 0 literals), IconGen up to date, `repo-audit.py` 0 errors (1282 files, 263 warnings), `ignore-check.py` 0 problems, audit tool tests 4 / 4; live `audit-text-cleaner-uia.ps1` 6 / 6 PASS and `audit-popout-perf-uia.ps1` 8 / 8 PASS | All green; app copy result and popout/dialog perf re-confirmed live |
| **Not checked** | — | Manual visual review of every screen; remaining V9-97 workflow cells (empty/error/cancel/long-running/reduced-motion/perf for several pages, listed in `docs/readiness/FEATURE_AUDIT.md`) |


## 2026-12-17 — V9-97 Toolbox 25 tools idle state + keyboard traversal

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-toolbox-keyboard-empty-uia.ps1`; `artifacts/v9-97-toolbox-keyboard-empty-uia.csv` | **32 / 32** rows `PASS` in Light and Dark |
| Idle / empty | 7 local panels open with their idle prompt (`Capture a region to read its text.`, `Paste text, choose a cleanup and copy the result.`, `Pick a pixel to read its color.`, `Choose a file to calculate its hashes.`, `Choose an image and a new output path.`, `Choose units and enter a value.`, `Focus timer is ready.`); Text cleaner `Cleaned text` is empty on open; Focus timer shows default `25:00` | No fake data in empty state; prompts match `AiToolWindowViewModel` |
| Keyboard | 10 Tab presses in each of the 7 panels (`OCR text & table`, `Text cleaner`, `Color picker`, `File hash checker`, `Image resize & convert`, `Unit converter`, `Focus timer`), Light and Dark | 0 focus outside the panel, 0 null focus, 0 unnamed controls; 3–9 distinct named controls per panel in order |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Toolbox 25 tools row | Empty/Unavailable and Keyboard cells updated to `PASS`; Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Other Toolbox tool actions (OCR/Capture, color pick, resize convert, web tools), motion/perf for tools, remaining V9-97 workflow cells |


## 2026-12-17 — V9-97 Toolbox page unavailable metrics state

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-toolbox-unavailable-uia.ps1`; `artifacts/v9-97-toolbox-unavailable-uia.csv` | **16 / 16** rows `PASS` in Light and Dark |
| State driven | Open Toolbox → expand `Tools settings` → click `Edit toolbar ›` → Desktop toolbar editor opens; Unavailable metrics list shows 7 titles and 7 `Unavailable — ...` reasons (`CPU`, `GPU`, `Disk`, `Network`, `Battery time`, `CPU temperature`, `GPU temperature`) | 7 unavailable statuses; 14 labels (7 titles + 7 reasons); no fake numeric values |
| Script detail | Windows PowerShell 5.1 reads the file with UTF-8 BOM so the `Edit toolbar ›` and `—` characters match UIA names | Script runs clean both themes |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Toolbox row | Empty/Unavailable cell updated to `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Toolbox error paths (invalid layout import, failed tool run), other Toolbox tool actions, motion/perf, remaining V9-97 cells |


## 2026-12-17 — V9-97 Agents unavailable state and no-Cancel check

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-agents-unavailable-uia.ps1`; `artifacts/v9-97-agents-unavailable-uia.csv` | **8 / 8** rows `PASS` in Light and Dark |
| Unavailable state | Agents page after Refresh on this Windows Home PC: `Windows Sandbox unavailable`, `Not available on Windows Home`, `Windows edition: Core`, reason `Windows Sandbox is not available on Windows Home. FPM will not pretend to deploy one.`; `Create sandbox and deploy` button present and disabled | No fake sandbox launch offered; reason is shown |
| Empty state note | This PC has 3 agents installed (Antigravity, Freebuff, Visual Studio Code), so live empty-agent state cannot be reached safely; covered by `AgentTests.The_page_reports_an_empty_measurement_without_inventing_an_agent` (asserts `IsEmpty`, `EmptyText`, `StatusMessage`) | Cell records both evidence types; no fake state forced |
| No Cancel | Read-only page has no Cancel control (`cancelButtons=0`) and Refresh finishes on its own (`refreshFinished=True`) | Cancel column `N/A` with live evidence |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Agents row | Empty/Unavailable `PASS`, Cancel `N/A`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Agents error path (discovery failure), sandbox create/enable live (not available on Home), cache budget live, remaining V9-97 cells |


## 2026-12-17 — V9-97 Restore empty timeline filters and cancel create point

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-restore-empty-cancel-uia.ps1`; `artifacts/v9-97-restore-empty-cancel-uia.csv` | **6 / 6** rows `PASS` in Light and Dark |
| Empty / Unavailable | `No restore point created through FPM.` notice; timeline filter children counts `All=26, Cleanup=21, Debloat=0, Android=0, Startup=5, Hosts=0, Restore point=0`; zero filters (`Debloat`, `Android`, `Hosts`, `Restore point`) show an empty list cleanly; back to `All=26` | Empty filtered state verified without changing data |
| Cancel | Click `Create a System Restore point` → confirmation dialog appears (native MessageBox; found via Win32 window enumeration) → choose `No` → `Cancelled before requesting a restore point.` | No elevation prompt, no restore point created; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Restore row | Empty/Unavailable `PASS`, Cancel `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Restore error path, live restore of default settings, Undo action, Create restore point allow path (requires administrator), remaining V9-97 cells |


## 2026-12-17 — V9-97 Files initial state and cancel Recycle Bin review

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-files-review-empty-uia.ps1`; `artifacts/v9-97-files-review-empty-uia.csv` | **6 / 6** rows `PASS` in Light and Dark |
| Empty / Unavailable | Before scan: `Not scanned yet.`, `Nothing selected`, `Move to Recycle Bin` disabled; after scan 8 Downloads rows appear and no fake rows on open | Empty initial state verified; Light and Dark |
| Review and Cancel | Toggle one Downloads checkbox (`Codes.zip`) → review button enabled; open review sheet with headline `Move 1 item(s) (… MB) to the Recycle Bin`, 1 preview line, confirm + cancel buttons; click `Cancel recycle review` | Sheet closes; `previewAfterCancel=False`; 8 rows remain before and after; selection kept; nothing moved to the Recycle Bin; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Files row | Empty/Unavailable `PASS`, Cancel `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Files error paths, Large files/Duplicates scans, live Confirm recycle move, remaining V9-97 cells |


## 2026-12-17 — V9-97 App updates unselected state and cancel update dialog

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-app-updates-cancel-empty-uia.ps1`; `artifacts/v9-97-app-updates-cancel-empty-uia.csv` | **6 / 6** rows `PASS` in Light and Dark |
| Unselected / unavailable | After Check: 18 updatable packages listed by winget; `Nothing selected` shown; `Update selected apps` disabled; no unavailable text because winget works on this PC. Winget unavailable path covered by `AppUpdateTests.Service_reports_real_winget_updates_or_an_honest_unavailable_reason` | Live unselected state verified; zero-update screen not reachable live; test covers unavailable reason |
| Selection and Cancel | Tick one update → `1 app(s) selected`, button enabled; click `Update selected apps` → native confirmation dialog (`Update selected apps`) → choose `No` | Dialog closes; 18 rows before and after; selection kept; responsive; nothing updated; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` App updates row | Empty/Unavailable `PASS`, Cancel `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | App updates error paths, live Update selected (Yes) flow, zero-update live screen, remaining V9-97 cells |


## 2026-12-17 — V9-97 Debloat Android no-device unavailable state

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-debloat-android-empty-uia.ps1`; `artifacts/v9-97-debloat-android-empty-uia.csv` | **2 / 2** rows `PASS` in Light and Dark |
| State driven | Settings → Features toggles on (`Windows debloat`, `Android debloat`), open Debloat → `Android tab` with no phone connected; wait for ADB status | `ADB status: NoDevice — No Android device is connected.`; `No device listed`; no-device onboarding reason; `Android devices` combo and `Android device info` present; no fake device rows |
| Cleanup | Dev settings file backed up before the run and restored in `finally`; checked after run: `WindowsDebloatEnabled=false`, `AndroidDebloatEnabled=false` | Opt-in stays off by default |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Debloat row | Empty/Unavailable `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Debloat error paths, Windows apply/scan, Android device/connect/apply flows, remaining V9-97 cells |


## 2026-12-17 — V9-97 Deep uninstall cancel uninstall confirmation

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-deep-uninstall-cancel-uia.ps1`; `artifacts/v9-97-deep-uninstall-cancel-uia.csv` | **2 / 2** rows `PASS` in Light and Dark |
| Cancel flow | Refresh lists 73 installed apps; click `Uninstall app` on the first row → native `Uninstall application` confirmation dialog → choose `No` | Dialog closes; 73 apps before and after; responsive; nothing uninstalled; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Deep uninstall row | Cancel `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Deep uninstall error paths, live uninstall allow path, leftover scan/clean flows, Store app uninstall, remaining V9-97 cells |


## 2026-12-17 — V9-97 Troubleshoot initial empty result state

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-troubleshoot-empty-uia.ps1`; `artifacts/v9-97-troubleshoot-empty-uia.csv` | **4 / 4** rows `PASS` in Light and Dark |
| Empty state | On open/Refresh: `No troubleshoot action has been run.` visible and the confirm bar (`Cancel`) hidden; select `Diagnose network` → preview `Run read-only network diagnostics. No network settings are changed.`; click `Cancel` → `Fix cancelled. Nothing was run.` and the confirm bar hidden again | Initial empty-result state verified; no fix executed; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Troubleshoot row | Empty/Unavailable `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Troubleshoot error paths, live fix execution (requires elevation), remaining V9-97 cells |


## 2026-12-17 — V9-97 Protection initial empty states

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-protection-empty-uia.ps1`; `artifacts/v9-97-protection-empty-uia.csv` | **2 / 2** rows `PASS` in Light and Dark |
| Empty state | After `Refresh status`, before any scan or test: `No quick scan has been requested.`, `Scan to list apps that currently own visible windows.`, `Check your active adapter, DNS response, and latency.`, `Not run yet. The test downloads from the endpoint above.`; no quick scan running | Not-run prompts verified; no test or scan started; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Protection row | Empty/Unavailable `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Protection error paths, DNS/network/Windows Update/pop-up/hosts actions, remaining V9-97 cells |


## 2026-12-17 — Windows reinstall handoff verification (V9-97 / D-087)

| Step | Evidence | Result |
|---|---|---|
| New Prompts review | 82 / 82 Markdown files under `New Prompts/` tracked; 52 / 52 files under `docs/freebuff/` tracked; support-package files present at repo paths; 0 untracked non-ignored files | Recorded in `docs/readiness/HANDOFF_VERIFICATION.md` |
| Ignore/attribute update | `.gitignore` header documents tracked handoff set and local-only ignores; added `*.7z`; `.gitattributes` labels v9 rules as final | `ignore-check.py` **0 problems**; `repo-audit.py` **0 errors** |
| Build/tests/gates | `dotnet build` **0 / 0**; `dotnet test` **1123 / 1123**; XAML lint 0; contrast **OK**; i18n **82 files / 1177 keys / 0 literals**; IconGen **113 icons / 213 geometries up to date**; audit tool tests **4 / 4** | All green |
| Live UI | `smoke.ps1` **3 / 3**; `a11y-smoke.ps1` pass; `audit-features-uia.ps1` **32 / 32**; `audit-reduced-motion-uia.ps1` **32 / 32**; `audit-dialogs-uia.ps1` **92 / 92**; `audit-popups-uia.ps1` **18 / 18** | 0 failures, 0 unnamed focusable, responsive; waits raised to 800 ms after page selection in the feature and reduced-motion audits |
| Handoff | Commit and push to `origin/main` | Pushed for Windows reinstall resume |
| **Not checked** | — | Owner-only hardware/GitHub/release/history steps, destructive/network/elevated actions, remaining V9-97 cells, Rust gates, installer rebuild, human visual review |


## 2026-12-17 — V9-97 Storage plan cancel and Cleanup Center button names

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-storage-cancel-plan-uia.ps1`; `artifacts/v9-97-storage-cancel-plan-uia.csv` | **4 / 4** rows `PASS` in Light and Dark |
| Cancel flow | Deep cleanup `Advanced` tab: `Quick Scan` measures 12 rows; `proceed` → `Review command` shows `You are about to delete 9 item(s), 427.44 MB. Confirm below to run the plan.` and `Confirm and clean`; `Cancel` → `Plan cancelled. Nothing was deleted.`, `Confirm and clean` hidden, cleanup history hash unchanged | Nothing deleted; `Confirm and clean` never clicked; Light and Dark |
| Accessibility fix | `CleanupCenterView.xaml` `Deep cleanup` and `Quick Scan` buttons now have localized automation names (`Ui_a28fd8321b`, `Ui_cd25158781`) | Fixes two unnamed buttons on the Cleanup Center Advanced tab |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Storage row | Cancel `PASS`; Workflows and Result updated |
| Gates | build, tests, lint, contrast, i18n, IconGen, repo-audit, ignore-check, audit tool tests | See `AGENT_STATE.md` fresh output |
| **Not checked** | — | Storage cleanup execution/DISM/disk analysis/error/empty paths; remaining V9-97 cells |


## 2026-12-17 — V9-97 Storage duplicate not-scanned empty state

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-storage-empty-uia.ps1`; `artifacts/v9-97-storage-empty-uia.csv` | **2 / 2** rows `PASS` in Light and Dark |
| Empty state | Storage Duplicate files card before any scan: `Scan for identical files to see what can be removed.` plus `Scan duplicate files`, no fake rows | Read-only; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Storage row | Empty/Unavailable `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Empty-quarantine message (4,368 entries on this PC), storage cleanup execution/DISM/disk analysis/error paths, remaining V9-97 cells |


## 2026-12-17 — V9-97 Startup empty New filter

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-startup-empty-uia.ps1`; `artifacts/v9-97-startup-empty-uia.csv` | **2 / 2** rows `PASS` in Light and Dark |
| Empty state | `Set startup New baseline`, then filter `New`: Startup apps list shows `0` rows with no fake entries | Dev settings restored (baseline 215 after restore); no startup item toggled; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Startup row | Empty/Unavailable `PASS`; Workflows and Result updated |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | Startup toggle/baseline reset/error paths, remaining V9-97 cells |

## 2026-12-17 — V9-97 Home Boost inline temp-file consent

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-home-consent-uia.ps1`; `artifacts/v9-97-home-consent-uia.csv` | **12 / 12** rows `PASS` (6 checks × Light and Dark) |
| Initial state | Home before any Boost | No consent question visible, `BoostTempConsent=0` (Ask); dev settings seeded and restored (back to 1) |
| Consent panel | Click `Boost` | Question `Release 301.37 MB of safe temporary files from your own temp folder?`; `Release safe temp files`, `Skip temp files this time`, `Cancel Boost consent` buttons and `Don't ask again for safe temp files` checkbox present (Light & Dark) |
| Cancel | `Cancel Boost consent` | Panel closes; 0 manual Boost runs logged; setting stays Ask |
| Skip | `Skip temp files this time` (remember off) | `Boost complete.`; 1 manual Boost run; `BoostTempConsent` stays 0; log shows `0 bytes of temp removed` |
| Remember Skip | Toggle remember, then `Skip temp files this time` | `Boost complete.`; 1 manual Boost run; `BoostTempConsent` saved as 2 (Never); log `Boost temp-file consent remembered: Never release temp files.` |
| Persisted no-ask | Fresh launch with `BoostTempConsent=2`, click Boost | No consent question seen for 1.5 s; `Boost complete.`; 1 manual Boost run; setting stays 2; `0 bytes of temp removed` |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Home row | Workflows and Result updated (consent initial hidden, panel, Cancel, Skip, remember Skip, persisted no-ask PASS); consent allow/temp release still open |
| Gates | `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 errors, 0 problems, 4 / 4 tools tests pass |
| **Not checked** | — | `Release safe temp files` allow path (would delete safe temp files), Home empty/error paths, remaining V9-97 cells |

## 2026-12-17 — V9-97 Toolbox shortcut recorder error paths

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-toolbox-shortcut-errors-uia.ps1`; `artifacts/v9-97-toolbox-shortcut-errors-uia.csv` | **6 / 6** rows `PASS` (3 checks × Light and Dark) |
| Reserved chord | Seed `GlobalHotkeyEnabled=false` so the FPM-reserved `Ctrl+Alt+Shift+H` chord reaches the focused `Capture & Act shortcut` box (another process owns `Ctrl+Shift+A` on this PC); send the chord | Status `Ctrl+Alt+Shift+H is reserved by Windows or FPM. Choose another shortcut.`; box and `CircleToActShortcut` stay `Ctrl+Alt+Shift+Y`; Light and Dark |
| No modifier | Focus the recorder box and send plain `b` | Status `The shortcut needs a modifier (Ctrl, Alt, Shift or Win) and a key.`; box and setting stay unchanged; Light and Dark |
| Alt chord fix | `ToolboxView.xaml.cs` now maps `Key.System` to `SystemKey` before calling `RecordShortcut` | Alt chords reach `AiShortcut.TryValidate` instead of being reported as a non-modifier key |
| Dev settings | Backed up and restored | `GlobalHotkeyEnabled` back to `true`, `CircleToActShortcut` back to `Ctrl+Alt+Shift+Y`; no FPM process left |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Toolbox row | Error paths `PASS`; Workflows and Result updated |
| Gates | build, tests, `lint-xaml -Strict`, `contrast-check`, `IconGen --check`, `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 warnings / 0 errors, **1123 / 1123** tests, lint 0, contrast OK, IconGen 113 / 213 up to date, repo-audit 0 errors, ignore-check 0 problems, audit tools 4 / 4 |
| **Not checked** | — | Other Toolbox live workflows/actions (OCR/resize/color/SHA-1/MD5/Copy), remaining V9-97 cells |

## 2026-12-17 — V9-97 Cleanup Center invalid approval commands

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-cleanup-invalid-command-uia.ps1`; `artifacts/v9-97-cleanup-invalid-command-uia.csv` | **4 / 4** rows `PASS` (2 checks × Light and Dark) |
| Unknown command | Deep cleanup window (`--cleanup-smoke`) → Advanced tab → approval box `bogus` → `Review command` | `"bogus" is not one of the three approval commands. Use "proceed", "only 1, 2" or "keep 1, 2". Ranges such as "only 3-7" also work.`; `Confirm and clean` hidden; cleanup history hash unchanged; responsive; Light and Dark |
| Duplicate item number | Approval box `only 1,1` → `Review command` | `Number 1 appears twice. Use "proceed", "only 1, 2" or "keep 1, 2". Ranges such as "only 3-7" also work.`; `Confirm and clean` hidden; cleanup history hash unchanged; responsive; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Storage and Deep cleanup window rows | Error paths `PASS`; Workflows and Results updated |
| Gates | build, tests, `lint-xaml -Strict`, `contrast-check`, `IconGen --check`, `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 warnings / 0 errors, **1123 / 1123** tests, lint 0, contrast OK, IconGen 113 / 213 up to date, repo-audit 0 errors, ignore-check 0 problems, audit tools 4 / 4 |
| **Not checked** | — | Confirm deletion, clean/undo workflows, DISM, disk analysis, empty-quarantine state, Health check window errors/empty, remaining V9-97 cells |

## 2026-12-17 — V9-97 Protection input-validation errors

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-protection-errors-uia.ps1`; `artifacts/v9-97-protection-errors-uia.csv` | **8 / 8** rows `PASS` (4 checks × Light and Dark) |
| Hosts invalid domain | Hosts box `not a domain` → `Block domains` | `'not' is not a valid domain name.`; input retained; hosts file hash unchanged; Light and Dark |
| Hosts empty | Hosts box empty → `Block domains` | `Enter at least one domain to block.`; hosts file hash unchanged; Light and Dark |
| Speed-test endpoint | Endpoint `ftp://example.invalid` → `Speed test`; empty → `Speed test` | `The speed-test endpoint must be an absolute http(s) URL.` then `Enter a speed-test endpoint URL.`; no download attempted; Light and Dark |
| Dev settings | Backed up and restored | `SpeedTestEndpoint` back to `https://speed.cloudflare.com/__down?bytes=10000000`; no FPM process left |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Protection row | Error paths `PASS`; Workflows and Result updated |
| Gates | build, tests, `lint-xaml -Strict`, `contrast-check`, `IconGen --check`, `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 warnings / 0 errors, **1123 / 1123** tests, lint 0, contrast OK, IconGen 113 / 213 up to date, repo-audit 0 errors, ignore-check 0 problems, audit tools 4 / 4 |
| **Not checked** | — | DNS flush, network diagnostics, Windows Update, pop-up scan/allow/history, hosts apply/remove UAC path, remaining V9-97 cells |

## 2026-12-17 — V9-97 Feedback screenshot error and attach flow

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-feedback-screenshot-uia.ps1`; `artifacts/v9-97-feedback-screenshot-uia.csv` | **10 / 10** rows `PASS` (5 checks × Light and Dark) |
| Initial/no screenshot | Feedback page before any picker use | `Remove the feedback screenshot` disabled; Light and Dark |
| Invalid file (error path) | Image picker → temp `v9-97-feedback-invalid.txt` | Dialog closes; `Remove the feedback screenshot` stays disabled; feedback folder file list unchanged; Light and Dark |
| Valid PNG attach | Image picker → temp `v9-97-feedback-valid.png` | `Remove the feedback screenshot` enabled; Light and Dark |
| Local bundle copy | Summary + description filled → `Create local feedback bundle` | new `.md` contains both fields; new `*-screenshot.png` matches source SHA-256; both new files removed afterwards; nothing uploaded; Light and Dark |
| Clear screenshot | `Remove the feedback screenshot` | Attachment cleared and command disabled again; Light and Dark |
| Temp files / settings | Temp `.txt`/`.png` removed; dev settings backed up and restored | No FPM process left; existing feedback files untouched |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Feedback row | Error paths `PASS`; Happy path, Workflows and Result updated |
| Gates | build, tests, `lint-xaml -Strict`, `contrast-check`, `IconGen --check`, `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 warnings / 0 errors, **1123 / 1123** tests, lint 0, contrast OK, IconGen 113 / 213 up to date, repo-audit 0 errors, ignore-check 0 problems, audit tools 4 / 4 |
| **Not checked** | — | The invalid-file status message text is not exposed as UIA Name (the status TextBlock has fixed `AutomationProperties.Name` `Feedback status`), so only the effect was checked; Open pre-filled GitHub issue, live bundle write failure, remaining V9-97 cells |

## 2026-12-17 — V9-97 Apps hub remaining rows

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-apps-hub-rows-uia.ps1`; `artifacts/v9-97-apps-hub-rows-uia.csv` | **6 / 6** rows `PASS` (3 checks × Light and Dark) |
| Deep uninstall row | Apps → `Deep uninstall` | Row enabled; page opens with `Search installed apps` box; responsive; Light and Dark |
| Startup row | Apps → `Startup apps` | Page opens with `Startup apps list` and `Filter startup apps`; responsive; Light and Dark |
| Store row | Apps → `Microsoft Store` (inspected only) | Row present and enabled; deliberately not invoked so no external Store launch or network; Light and Dark |
| Dev settings | Backed up and restored | No FPM process left |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Apps row | Workflows and Happy path updated; Error paths remain not checked |
| Gates | build, tests, `lint-xaml -Strict`, `contrast-check`, `IconGen --check`, `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 warnings / 0 errors, **1123 / 1123** tests, lint 0, contrast OK, IconGen 113 / 213 up to date, repo-audit 0 errors, ignore-check 0 problems, audit tools 4 / 4 |
| **Not checked** | — | Store launch/error path, process-enumeration refresh error (not inducible safely), remaining V9-97 cells |

## 2026-12-17 — V9-97 Agents cache budget selection and alert

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-agents-cache-budget-uia.ps1`; `artifacts/v9-97-agents-cache-budget-uia.csv` | **6 / 6** rows `PASS` (3 checks × Light and Dark) |
| Budget 2 GB | Agents → `Agent cache budget in gigabytes` → 2 | Display `Cache budget: 1.02 GB measured of 2 GB`; saved `AgentCacheBudgetBytes=2147483648`; no alert; Light and Dark |
| Budget 1 GB (over budget) | Select 1 | Display `of 1 GB`; saved `1073741824`; alert `Recommendation only: ... above the budget ... nothing is removed from here` shown; Light and Dark |
| Budget 10 GB | Select 10 | Display `of 10 GB`; saved `10737418240`; alert cleared; Light and Dark |
| Safety / settings | No cache deleted, no sandbox created; dev settings backed up and restored | `AgentCacheBudgetBytes` back to 2147483648; no FPM process left |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Agents row | Workflows and Result updated; Error paths remain not checked |
| Gates | build, tests, `lint-xaml -Strict`, `contrast-check`, `IconGen --check`, `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 warnings / 0 errors, **1123 / 1123** tests, lint 0, contrast OK, IconGen 113 / 213 up to date, repo-audit 0 errors, ignore-check 0 problems, audit tools 4 / 4 |
| **Not checked** | — | Sandbox create/enable error paths, remaining V9-97 cells |

## 2026-12-17 — V9-97 Toolbox layout import validation and export

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-toolbox-layout-import-errors-uia.ps1`; `artifacts/v9-97-toolbox-layout-import-errors-uia.csv` | **8 / 8** rows `PASS` (4 checks × Light and Dark) |
| Malformed JSON | `Import layout` with invalid export JSON | Status `Layout import failed: ...`; saved `toolbox.layout.json` and settings hashes unchanged; Light and Dark |
| Unsupported version | `Import layout` with `{"Version":2,"Entries":[]}` | Status `Layout import unavailable: choose a valid exported layout.`; saved layout hash unchanged; Light and Dark |
| Missing export file | Delete export file → `Import layout` | Same unavailable message; export file not recreated; layout hash unchanged; Light and Dark |
| Valid export | `Export layout` | Export JSON written with `Version=1`, 9 entries; saved layout and settings unchanged; Light and Dark |
| Safety / settings | Only export file written; no layout imported; dev settings/layout/export backed up and restored | No FPM process left; layout/export files removed again |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Toolbox row | Workflows and Result updated |
| Gates | build, tests, `lint-xaml -Strict`, `contrast-check`, `IconGen --check`, `repo-audit.py`, `ignore-check.py`, `tools/tests/test_audit_tools.py` | 0 warnings / 0 errors, **1123 / 1123** tests, lint 0, contrast OK, IconGen 113 / 213 up to date, repo-audit 0 errors, ignore-check 0 problems, audit tools 4 / 4 |
| **Not checked** | — | Remaining Toolbox live workflows/actions, remaining V9-97 cells |

## 2026-12-17 — V9-97 Toolbar Deep cleanup context menu & full suite re-check (slice 81)

| Step | Evidence | Result |
|---|---|---|
| Toolbar menu update | `tools/audit-toolbar-menu-uia.ps1` (`Deep cleanup` item); `artifacts/v9-97-toolbar-menu-uia.csv` | **16 / 16** rows `PASS` (Light and Dark: Dock left, Undock, Opacity 80%/100%, Always on top, Reset position, `Deep cleanup` opens `FPM - Deep cleanup`, Hide toolbar); dev settings backed up and restored |
| Re-verified build, .NET, Rust & gates | `dotnet build`, `dotnet test`, `cargo fmt/clippy/test`, `lint-xaml -Strict`, `contrast-check`, `lint-i18n`, `IconGen --check`, `ignore-check.py`, `repo-audit.py`, `test_audit_tools.py` | Build **0 / 0**, .NET tests **1123 / 1123**, Rust fmt/clippy/test **exit 0**, XAML lint 0, contrast PASS, i18n 82/1177/0, IconGen 113/213, ignore-check 0 problems, repo-audit 0 errors, audit tools 4 / 4 |
| Re-verified live UI & motion | `smoke.ps1`, `a11y-smoke.ps1`, `audit-reduced-motion-uia.ps1`, `audit-popups-uia.ps1`, `audit-dialogs-uia.ps1`, `audit-toolbar-actions-uia.ps1`, `audit-toolbar-widgets-uia.ps1`, `audit-onboarding-tour-uia.ps1` | Smoke 3/3, a11y PASS, reduced-motion 32/32, popups 18/18, dialogs 92/92, toolbar actions/widgets PASS, onboarding tour 12/12; `Settings` & `Feedback` 1500 ms re-check 0 unnamed |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Floating toolbar row | Workflows and Happy path updated with `Deep cleanup` menu launch |
| **Not checked** | — | Remaining toolbar widget launches (screenshot/notepad/calculator/task manager/links/editor), remaining V9-97 cells, owner-only steps |

## 2026-12-17 — V9-97 Image resize & convert happy path (slice 82)

| Step | Evidence | Result |
|---|---|---|
| Extended audit | `tools/audit-toolbox-panels-uia.ps1`; `artifacts/v9-97-toolbox-panels-uia.csv` | **40 / 40** rows `PASS` (0 FAIL/ERROR; Light and Dark) |
| Image resize happy | Temp `40×20` PNG picked via `Browse` → `Choose an image` dialog; `Max side` set to `20`; `Resize and save` | Output `v9-97-resize-input-resized.png` created with `20×10` dimensions and `Saved 20 x 10 px ...` status; temp files removed; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Toolbox 25 tools row | Workflows updated with Image resize happy path |
| **Not checked** | — | Remaining Toolbox tool actions (OCR/color live capture), remaining V9-97 cells |

## 2026-12-17 — V9-97 Toolbar Edit toolbar layout widget (slice 83)

| Step | Evidence | Result |
|---|---|---|
| Extended audit | `tools/audit-toolbar-widgets-uia.ps1`; `artifacts/v9-97-toolbar-widgets-uia.csv` | **8 / 8** rows `PASS` (4 checks × Light and Dark) |
| Edit toolbar widget | Full UI (`ShowFloatingToolbar=true`, `ToolbarDock=0`) → `Quick tools` → `Edit toolbar layout` | Navigates `FPM DEV` to `Toolbox` and opens the Desktop toolbar editor (`Unavailable metrics` visible); Light and Dark |
| Safety / settings | Dev settings backed up and restored | No FPM process left |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Floating toolbar row | Workflows updated with `Edit toolbar layout` widget launch |
| **Not checked** | — | Remaining external toolbar widget launches (screenshot, notepad, calculator, task manager, quick links), remaining V9-97 cells |

## 2026-12-17 — V9-97 Settings Export/Import live round-trip (slice 84)

| Step | Evidence | Result |
|---|---|---|
| Extended audit | `tools/audit-settings-transfer-uia.ps1`; `artifacts/v9-97-settings-transfer-uia.csv` | **8 / 8** rows `PASS` (4 checks × Light and Dark) |
| Live Export & Import | `Export settings file` → `Export FPM settings` saves temp JSON; `Import settings file` → `Import FPM settings` imports it | Valid JSON exported; status `Settings imported. Theme, Smart Boost, quarantine, motion and desktop-follow preferences were applied.`; temp file removed, dev settings backed up and restored; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Settings row | Workflows, Happy path, and Result updated (**PASS**) |
| **Not checked** | — | Remaining `V9-97` cells on other pages |

## 2026-12-17 — V9-97 Process End-task cancel (slice 85)

| Step | Evidence | Result |
|---|---|---|
| Extended audit | `tools/audit-process-actions-uia.ps1`; `artifacts/v9-97-process-actions-uia.csv` | **10 / 10** rows `PASS` (5 checks × Light and Dark) |
| EndTaskCancel | Harmless hidden `powershell` background process; Background tab → End → `Keep the app running` | Confirm bar opens and closes on `Keep the app running`, dummy process stays alive and listed, temp process stopped in `finally`; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Process row | Workflows, Cancel (`PASS`), and Result updated |
| **Not checked** | — | Process End-task execution, error paths, Sort dropdown, remaining `V9-97` cells |

## 2026-12-17 — V9-97 Troubleshoot Check FPM readiness execution (slice 86)

| Step | Evidence | Result |
|---|---|---|
| Extended audit | `tools/audit-troubleshoot-actions-uia.ps1`; `artifacts/v9-97-troubleshoot-actions-uia.csv` | **8 / 8** rows `PASS` (4 checks × Light and Dark) |
| RunFpmReadiness | `FPM troubleshoot fixes` → `Check FPM readiness` → `Confirm and run` | Confirm bar closes and status shows `Verified · All 5 readiness checks passed. FPM subsystems are operating normally.`; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Troubleshoot row | Workflows, Happy path, and Result updated |
| **Not checked** | — | Troubleshoot error paths, elevated fixes, remaining `V9-97` cells |

## 2026-12-17 — V9-97 Files Large files & Duplicates scans (slice 87)

| Step | Evidence | Result |
|---|---|---|
| Extended audit | `tools/audit-files-actions-uia.ps1`; `artifacts/v9-97-files-actions-uia.csv` | **8 / 8** rows `PASS` (4 checks × Light and Dark) |
| Large files & Duplicates scans | `Large files tab` → `Files: Scan`; `Duplicates tab` → `Files: Scan` | `LargeFilesSummary` = `88 files · 27.6 GB`; `DuplicatesSummary` = `100 duplicate sets · 2.87 GB wasted`; both complete without freeze in Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Files row | Workflows, Happy path, Long-running, and Result updated |
| **Not checked** | — | Files Recycle Bin move, error paths, remaining `V9-97` cells |

## 2026-12-17 — V9-97 Deep uninstall leftover scan & empty-target error (slice 88)

| Step | Evidence | Result |
|---|---|---|
| Extended audit | `tools/audit-deep-uninstall-actions-uia.ps1`; `artifacts/v9-97-deep-uninstall-actions-uia.csv` | **10 / 10** rows `PASS` (5 checks × Light and Dark) |
| EmptyLeftoverTarget | `Scan for leftovers` clicked with empty `LeftoverTargetApp` | `Enter an application name to scan for leftovers.` shown; Light and Dark |
| ScanAppLeftovers | `Scan app leftovers` on first installed app | `No orphaned remnants or leftovers detected for 'Microsoft Edge'.` shown; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Deep uninstall row | Workflows, Happy path, Error paths (`PASS`), and Result updated |
| **Not checked** | — | Deep uninstall live uninstall execution, Store tab actions, remaining `V9-97` cells |

## 2026-12-17 — V9-97 Debloat Review/Cancel & invalid preset import error (slice 89)

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-debloat-errors-cancel-uia.ps1`; `artifacts/v9-97-debloat-errors-cancel-uia.csv` | **4 / 4** rows `PASS` (2 checks × Light and Dark); dev settings backed up and restored with opt-in toggles off |
| ReviewCancel | `Review debloat changes` → `Cancel` | Review panel opens and closes cleanly without applying changes; Light and Dark |
| InvalidPresetImport | `Import debloat preset` with malformed `.json` | `Import refused: The preset file is not valid JSON: ...`; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Debloat row | Workflows, Error paths (`PASS`), Cancel (`PASS`), and Result updated |
| **Not checked** | — | Debloat apply/undo, Android connected-device actions, remaining `V9-97` cells |

## 2026-12-18 — V9-97 Downloads live validation errors and template crash fix (slice 90)

| Step | Evidence | Result |
|---|---|---|
| Real defect fixed | `DownloadsView.xaml` browser-integration `DataTemplate`: `Downloads_IntegrationRegistered` / `Downloads_IntegrationMissing` used `{loc:T}` on `TextBlock.Text` | Opening Downloads on restored `LastPageKey=downloads` threw `XamlParseException: 'System.Windows.ResourceReferenceExpression' is not a valid value for property 'Text'`; labels now bind `LocalizedText.Current` indexer |
| New audit | `tools/audit-downloads-errors-uia.ps1`; `artifacts/v9-97-downloads-errors-uia.csv` | **4 / 4** rows `PASS` (2 checks × Light and Dark) |
| InvalidUrlRefused | Add download with `ftp://example.invalid` | Add panel stays open, URL kept; no network request or queue change; Light and Dark |
| InvalidFolderRefused | Add download with `https://example.invalid/test.zip` and `C:\invalid<>folder` | Add panel stays open, URL kept; no network request or queue change; Light and Dark |
| Build and tests | `dotnet build` / `dotnet test` | Build 0 warnings / 0 errors; tests 1123 / 1123 |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Downloads row | Workflows, Error paths (`PASS`), and Result (`PASS`) updated |
| **Not checked** | — | Remaining V9-97 cells |

## 2026-12-18 — V9-97 Growth watch pop-out validation errors (slice 91)

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-growth-watch-error-uia.ps1`; `artifacts/v9-97-growth-watch-error-uia.csv` | **6 / 6** rows `PASS` (3 checks × Light and Dark) |
| NonNumericMinimumRefused | Storage loaded, Growth watch pop-out opened from Command Palette, minimum `abc`, budget `5`, Apply volume limits | `Enter the minimum free GB and budget as positive numbers.` shown; inputs kept; no crash; Light and Dark |
| NegativeBudgetRefused | Minimum `5`, budget `-1`, Apply volume limits | Same validation message shown; inputs kept; no crash; Light and Dark |
| SavedLimitsUnchanged | `%LOCALAPPDATA%\FPM-dev\storage\growth.json` `Settings.Limits` before and after | `{}` unchanged in both themes |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Command Palette & Pop-out windows row | Workflows, Error paths (`PASS`), and Result (`PASS`) updated |
| **Not checked** | — | Remaining V9-97 cells |

## 2026-12-18 — V9-97 Home temperature unavailable state (slice 92)

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-home-unavailable-uia.ps1`; `artifacts/v9-97-home-unavailable-uia.csv` | **2 / 2** rows `PASS` (Light and Dark) |
| Unavailable state | Home page after navigation | Temperature tile shows `Unavailable`, `System thermal zone`, and `Windows blocks thermal zone access; hardware sensors need administrator rights`, on screen, with no fake value; responsive |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Home / Boost row | Empty / Unavailable (`PASS`) and Result updated |
| **Not checked** | — | Home consent allow/temp release, Home error paths, remaining V9-97 cells |

## 2026-12-18 — V9-97 Health check partial unchecked cards (slice 93)

| Step | Evidence | Result |
|---|---|---|
| Extended audit | `tools/audit-health-actions-uia.ps1`; `artifacts/v9-97-health-actions-uia.csv` | **8 / 8** rows `PASS` (4 checks × Light and Dark) |
| CancelUncheckedCards | Cancel while running, then read result cards | `Not checked — the run ended before this stage.` shown for unfinished stages; no fake values; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Health check window row | Workflows, Empty / Unavailable (`PASS`), and Result updated |
| **Not checked** | — | Health check error paths, remaining V9-97 cells |

## 2026-12-18 — V9-97 Process refusal error path (slice 94)

| Step | Evidence | Result |
|---|---|---|
| Accessibility fix | `ProcessView.xaml` status TextBlock | `AutomationProperties.HelpText="{Binding StatusMessage}"` exposes the status message value to UI Automation; visual layout unchanged |
| Extended audit | `tools/audit-process-actions-uia.ps1`; `artifacts/v9-97-process-actions-uia.csv` | **12 / 12** rows `PASS` (6 checks × Light and Dark) |
| EndTaskRefusalMessage | End on harmless hidden windowless `powershell` process | Status `powershell has no window to close.`; confirm bar opens; `Keep the app running` closes it; process alive and listed; Light and Dark |
| Build and tests | `dotnet build` / `dotnet test` | Build 0 warnings / 0 errors; tests 1123 / 1123; `lint-xaml`, `lint-i18n`, `contrast-check` pass |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Process row | Workflows, Error paths (`PASS`), and Result updated |
| **Not checked** | — | Process End-process execution, remaining V9-97 cells |

## 2026-12-18 — V9-97 App updates missing-winget error path (slice 95)

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-app-updates-unavailable-uia.ps1`; `artifacts/v9-97-app-updates-unavailable-uia.csv` | **4 / 4** rows `PASS` (2 checks × Light and Dark) |
| MissingWingetUnavailable | FPM started with WindowsApps removed from child `PATH`; App updates initial scan | `wingetBefore=True; hidden=True`; `Unavailable — winget not found.` shown; 0 rows; Check enabled; responsive |
| RecheckStillUnavailable | Click `App updates: Check` again | Same honest message, 0 rows, Check re-enabled; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` App updates row | Workflows, Empty / Unavailable (`PASS`), Error paths (`PASS`), and Result updated |
| **Not checked** | — | Update-selected execution, remaining V9-97 cells |

## 2026-12-18 — V9-97 Health check error paths closed (slice 96)

| Step | Evidence | Result |
|---|---|---|
| Live probes | `tools/audit-health-actions-uia.ps1`; `artifacts/v9-97-health-actions-uia.csv` | All 7 live stages succeed on this PC; cancelled run leaves unfinished cards `Not checked — the run ended before this stage.`; no live probe failure can be injected safely |
| Error handling unit tests | `HealthCheckRunnerTests.A_throwing_stage_becomes_unavailable_and_the_run_finishes`; `HealthCheckViewModelTests.An_unavailable_stage_keeps_its_reason_and_is_not_a_failure` | A throwing probe becomes `Unavailable` with its reason and remaining stages finish; view model keeps the unavailable reason and does not treat it as failure |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Health check window row | Error paths cell `PASS`; Result **PASS** (states error evidence is unit-test only) |
| **Not checked** | — | Remaining V9-97 cells |

## 2026-12-18 — V9-97 Troubleshoot failed readiness result path (slice 97)

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-troubleshoot-error-uia.ps1`; `artifacts/v9-97-troubleshoot-error-uia.csv` | **4 / 4** rows `PASS` (2 checks × Light and Dark) |
| Missing helper copy | Built app copied to `artifacts/troubleshoot-missing-helper`, `FPM.Helper.exe` removed from copy | `helperHidden=True`; temporary copy removed after the run |
| RunFpmReadinessFailed | Read-only `Check FPM readiness` | `Failed · 1 readiness check(s) flagged issues.`; confirm bar closes; no elevated fix |
| RecheckStillFailed | Second `Check FPM readiness` | Same failed message; app responsive; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Troubleshoot row | Workflows, Error paths (`PASS`), and Result updated |
| **Not checked** | — | Elevated fix execution, remaining V9-97 cells |

## 2026-12-18 — V9-97 Restore failed restore-point request path (slice 98)

| Step | Evidence | Result |
|---|---|---|
| New audit | `tools/audit-restore-error-uia.ps1`; `artifacts/v9-97-restore-error-uia.csv` | **4 / 4** rows `PASS` (2 checks × Light and Dark) |
| Missing helper copy | Built app copied to `artifacts/restore-missing-helper`, `FPM.Helper.exe` removed from copy | `helperHidden=True`; no UAC prompt; temporary copy removed after the run |
| RestorePointRequestFailed | `Create a System Restore point` → confirmation `Yes` | `Restore point request failed: The elevated helper is missing from the application folder. Rebuild or reinstall the app.`; Create re-enables; app responsive |
| NoRestorePointRecorded | Notice and restore-point list before and after | `No restore point created through FPM.` kept; restore-point list `0` before and `0` after; Light and Dark |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Restore row | Workflows, Error paths (`PASS`), and Result updated |
| **Not checked** | — | Restore/undo/create-point success, remaining V9-97 cells |

## 2026-12-18 — V9-97 Onboarding, HelpSheet, About, ExitDialog cells closed (slice 99)

| Step | Evidence | Result |
|---|---|---|
| Empty / Unavailable | `HelpSheetTests.Whats_new_limits_the_sheet_and_handles_missing_files`; `HelpSheetTests.Unknown_page_gets_an_honest_fallback`; `HelpSheetTests.Every_page_key_has_a_non_empty_help_topic`; live nearest `artifacts/v9-97-popups-uia.csv`, `artifacts/v9-97-dialogs-uia.csv` | `PASS` — missing `CHANGELOG.md` gives an empty What's New list with no fake sheet; unknown page falls back to `FPM help`; Onboarding/About/ExitDialog are fixed static dialogs |
| Error paths | Same static/read-only dialog code; live dialogs/perf audits | `N/A` — no error-producing action exists; HelpSheet handles missing input with honest fallbacks |
| Feature matrix | `docs/readiness/FEATURE_AUDIT.md` Onboarding, HelpSheet, About, ExitDialog row | Workflows, Empty / Unavailable (`PASS`), Error (`N/A`), Result **PASS** |
| **Not checked** | — | Remaining V9-97 cells |

## 2026-12-18 — V9-97 final cells, popup-host audit fix and handoff verification (slice 100)

| Step | Evidence | Result |
|---|---|---|
| Home Error/consent policy | `BoostCoordinatorTests.FailureEndsInTheFailedPhaseWithTheReason`; `TempConsentTests.Only_safe_only_permits_file_cleanup`; `TempConsentTests.Remembering_allow_switches_to_safe_only_and_declining_to_never`; live nearest states in `artifacts/v9-97-home-actions-uia.csv`, `artifacts/v9-97-home-consent-uia.csv`, `artifacts/v9-97-home-unavailable-uia.csv` | Home Error `PASS` with test evidence; no live failure/consent-allow was induced because it needs an OS fault or would delete real temp files |
| Apps, Startup, Files, Agents Error | Live nearest states from prior audits; code and `AgentTests` for sandbox/home and helper command; `StartupAppViewModel.ApplyAsync` code path | `N/A` — hub has fixed rows and Store launch/process-fault cannot be induced safely; startup toggles write real startup entries; Files recycle moves real Downloads files; Windows Sandbox is disabled on Windows Home |
| Deep cleanup Empty | `DeepCleanupTests.The_agent_cache_handoff_says_when_no_row_matches_instead_of_inventing_one`; live C: has 13 measured rows | Empty state `PASS` with test evidence |
| Matrix check | `docs/readiness/FEATURE_AUDIT.md` all table rows | **0 status cells** marked `Not checked`; remaining `PARTIAL` results are future or unsafe live flows, not unchecked cells |
| Settings UIA false positive | Temporary diagnostic dump of unnamed focusable element; `tools/audit-features-uia.ps1` | The Settings Light/Dark count of 1 was a transient WPF `Popup` window host under the pointer (not an app control); tool now moves the pointer to (0,0) and skips only framework `Popup` window hosts in the unnamed count |
| Features UIA re-run | `tools/audit-features-uia.ps1 -ExePath app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe`; `artifacts/final-uia-audit-1.csv`, `artifacts/final-uia-audit-2.csv` | **32 / 32** rows in each of 2 consecutive runs: 32 navigated, 0 unnamed focusable, 4/4 widths, Light and Dark |
| Release build | `dotnet build app/PCManager.sln -c Release --no-restore -nodeReuse:false -m:1 -warnaserror` | **0 warnings / 0 errors** |
| Debug build and tests | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `NO_PROXY=127.0.0.1,localhost dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **0 / 0**; **1123 / 1123** passed |
| Lint, assets, audits | `lint-xaml.ps1 -Strict`; `lint-i18n.ps1`; `contrast-check.ps1`; `IconGen --check`; `repo-audit.py`; `ignore-check.py`; `python -m unittest tools/tests/test_audit_tools.py` | 0 literal spacing/colour; 82 XAML / 1177 keys / 0 literals; contrast OK; 113 icons / 213 geometries up to date; 0 errors; 0 problems; 4/4 tests OK |
| UI smoke and a11y | `tools/smoke.ps1`; `tools/a11y-smoke.ps1 -ExePath app/src/PCManager/bin/Debug/net10.0-windows/FPM.exe -OutDir artifacts/final-a11y` | 3/3 smoke cycles PASS; a11y smoke PASS (0 unnamed focusable on sampled surfaces) |
| Rust gates | `cargo fmt --check`; `cargo test --workspace`; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` (in `rust/`) | All pass; exit 0 |
| Handoff files | `git ls-files 'New Prompts/*.md'` = 82/82; `.gitignore` updated with `/Task notes/`; `git ls-files '*.md'` = 215 tracked; ignored `.md` are reference/build/owner-note copies | All 82 prompt Markdown tracked; other-agent `Task notes/` left out of git |
| **Not checked** | — | `cargo deny` and `cargo audit` not installed; Inno Setup `ISCC.exe` not installed so installer rebuild not run; V9-01b history rewrite owner-gated; `docs/legal/DOC_LIBS.md` and `docs/readiness/HISTORY_REWRITE.md` still templates; destructive/network/elevated/hardware matrix flows and human visual review not run |

## 2026-12-18 — Handoff memory refresh and UI audit recheck

| Step | Evidence | Result |
|---|---|---|
| Package instruction check | All 82 `New Prompts/**/*.md` tracked; package file map paths checked; `.gitignore` / `.gitattributes` reviewed; ignored reference/build/zip files confirmed excluded; support fixes and root docs kept where newer | No missing instruction files or lost root updates; all essential Markdown tracked and binaries/references ignored |
| Memory refresh | `AGENTS.md`, `ORDER.md`, `BUILD_STATUS.md`, `PROJECT_SPEC.md`, `docs/freebuff/v9/FPM_V9_00_START_HERE.md`, `docs/readiness/PHASE2_PLAN.md`, `docs/readiness/README.md` | Current state recorded: V9-97 DONE, 0 `Not checked` cells, .NET 10, version 1.0.0, 1123 tests, next cards V9-84 → V9-85 → V9-93; stale "nothing started" / .NET 8 / 523 tests text removed or marked historical |
| Dialog audit fix | `tools/audit-dialogs-uia.ps1` ExitDialog block now calls `SetForegroundWindow` and waits 250 ms before `Measure-Window` (matching Onboarding) | ExitDialog Light `FocusInsideApp=no` was a foreground race in the audit, not an app control issue; both themes now `yes` |
| Reduced-motion audit | `tools/audit-reduced-motion-uia.ps1`; `artifacts/final-reduced-motion.csv` | **32 / 32 PASS** (16 pages × Light/Dark; 0 unnamed; responsive) |
| Keyboard audit | `tools/audit-keyboard-uia.ps1`; `artifacts/final-keyboard.csv` | **32 / 32 PASS** (20 Tab presses per page/theme stayed inside; 0 null focus) |
| Dialog audit | `tools/audit-dialogs-uia.ps1`; `artifacts/final-dialogs.csv` | **92 / 92 rows** — 0 unnamed, 0 out-of-bounds, 0 focus-outside, all responsive (Onboarding, ExitDialog, 11 pop-outs × 4 widths × Light/Dark) |
| Popup audit | `tools/audit-popups-uia.ps1`; `artifacts/final-popups.csv` | **18 / 18 rows** — 0 unnamed, in bounds, Esc closes, palette empty state passes; 2 workflow summary rows use note fields by design |
| **Not checked** | — | Same open items as slice 100: `cargo deny`/`cargo audit`, Inno Setup installer, owner-gated history rewrite/templates, live browser/device/hardware/destructive/network/elevated flows, human visual review |
### 2026-12-18 — V9-93 Android debloat rebuild — DONE

| Step | Evidence | Result |
|---|---|---|
| Memory refresh | AGENT_STATE, ORDER, PHASE2_PLAN read; active card set to V9-93 | Current state recorded |
| Licence gate | UAD LICENSE read; GPL-3.0-only, no "or later" | No UAD-derived data ported |
| First-party model | FpmPackageModels.cs: FpmPackageEntry, FpmPackageCatalog, FpmPackageListSource, FpmRemovalTier | 4 types |
| Parser | FpmPackageParser.cs: JSON parse with duplicate Id/missing Id/bad enum validation | 96+ test cases by design |
| Embedded list | fpm_packages.json: ~103 entries from Android public docs | 103 packages, no network |
| Catalog loader | FpmPackageCatalogLoader.cs: embedded/file/device loaders | 3 loaders |
| Provider | IPackageListProvider + FpmPackageListProvider in Services | async built-in/file, device discovery |
| PackageModels | AndroidPackage now uses FpmPackageEntry + NeededBy | migrated |
| Engine/Backup | PackageEngine, AndroidBackupService use FpmPackageCatalog | migrated |
| ViewModels | PackageListViewModel, AndroidPackageViewModel/.Backup use FPM enums + TierText | migrated |
| DI | Removed IUadListSource/HttpUadListSource/UadListProvider; added FpmPackageListProvider | cleaned |
| Deleted UAD source | UadListCatalogLoader.cs, UadListModels.cs, UadListParser.cs | removed |
| Deleted UAD tests | UadListParserTests.cs, UadListProviderTests.cs | removed |
| Added tests | FpmPackageListProviderTests.cs: embedded load, invalid path, invalid JSON, valid import, device dedupe | 5 tests |
| Build | dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore | 0 warnings, 0 errors |
| Tests | dotnet test app/tests/PCManager.Tests/... --no-build -nodeReuse:false | 1128/1128 pass |
| lint-xaml | tools/lint-xaml.ps1 | PASS |
| contrast | tools/contrast-check.ps1 | PASS |
| repo-audit | tools/repo-audit.py | 0 errors (264 pre-existing warnings) |
| ignore-check | tools/ignore-check.py | 0 problems |
| Commit | 4bc8780 | committed to main |

Not checked: live adb device flows (no device on this PC), real device list accuracy vs public docs, owner-imported list UX review.

## 2026-12-18 — V9-10 Audio Guard core (split; DONE)

**Card split (2026-12-18):** the monolithic V9-10 card was split per `FPM_Master_Plan_v9.md` §card table and recorded in `docs/freebuff/v9/cards/`: **V9-10** (this card) core; **V9-11** battery + power + rules; **V9-12** UI, tray, `--background`, auto-start and installer cleanup. The earlier draft `bebda7d` rule-engine audio actions/facts and `IPowerWatcher` were removed from the core so V9-11 owns them. Decision: raw Core Audio COM interop behind `IEndpointController`/`ISessionController`/`IDeviceWatcher` (no NAudio or new package; seen in `THIRD_PARTY_NOTICES.md` with the MIT Audio Guardian notice).

| Step | Evidence | Result |
|---|---|---|
| Licence check | Read `reference/Audio Guardian Python/LICENSE` (MIT, Copyright 2026 Farmanullah Ansari); no script executed | MIT attribution added to `THIRD_PARTY_NOTICES.md`; no sound assets added (`docs/legal/ASSET_PROVENANCE.md` re-confirmed) |
| Core models | `app/src/Core/Audio/AudioGuardModels.cs` (59 lines): `AudioGuardState`, `AudioEndpoint`, `AudioSession` (`HasActiveCapture`), `AudioGuardJournalEntry` (`IsSession`), `AudioGuardPaths.JournalFilePath`; `AppSettings.AudioGuardEnabled` default `false` | Off by default |
| Journal | `AudioGuardJournal.cs` (172 lines): `VersionedList` schema envelope, atomic temp→move, legacy bare-array read, malformed/newer untouched + blocked writes | `AudioGuardJournalTests` 9 cases green |
| Endpoint/session COM | `ComAudioInterfaces.cs` 319, `ComAudioHelpers.cs` 196, `ComAudioEndpointController.cs` 167, `ComAudioSessionController.cs` 275 lines; per-call COM release; per-app meeting guard uses capture-process set and `AudioSession.HasActiveCapture` | Behind interfaces + fakes; tests need no hardware |
| Debounce/watcher | `AudioConnectionDebouncer.cs` 151, `TimerDebounceScheduler.cs` 54, `AudioDeviceWatcher.cs` 361 lines; 3 s debounce; stop/dispose cancels; no COM/timer until `Start` | `AudioGuardDebounceTests` 4 tests green |
| Controller | `AudioGuardController.cs` 342 + `.Mute.cs` 349 + `.Device.cs` 86 lines: lifecycle, journal-before-mute, rollback, ownership check, endpoint-unavailable retry, crash recovery while Off, coexistence warn-once without touching Audio Guardian | `AudioGuardCoreTests` 14 + `AudioGuardSessionTests` 14 cases green |
| App wiring | `ServiceCollectionExtensions.cs` registrations; `App.Startup.cs` calls `StartFromSettings` in `StartShellAsync` and `StartToolbarOnly`; `App.xaml.cs` `OnExit` disposes/restores controller | Off path makes zero backend calls (`Audio_guard_is_off_by_default_and_starting_disabled_touches_no_backend`) |
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings, 0 errors** |
| Tests | `cd app && NO_PROXY=127.0.0.1,localhost dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **1169 passed, 0 failed, 0 skipped** (net10.0-windows) |
| Gates | `tools/lint-xaml.ps1 -Strict` (0 literals above baseline); `tools/contrast-check.ps1` (all pairs PASS); `tools/lint-i18n.ps1` (82 XAML, 1204 keys, 0 literals); `IconGen --check` (113 icons, 213 geometries); `python tools/repo-audit.py` (0 errors, 264 pre-existing warnings); `python tools/ignore-check.py` (1166 source files, 0 problems) | All green |
| **Not checked** | — | Live Core Audio COM behavior and real earphone/Bluetooth hardware; owner's wireless-earphones matrix (V9-12 acceptance); live coexistence with Audio Guardian; live tray/startup UI (not built until V9-12); IL-level no-network test is card **V9-17a** (not yet present; Audio Guard adds no network API by source inspection); `cargo deny`/`cargo audit` and Inno Setup are not installed on this PC; push/merge/tag/signing are owner-gated |

## 2026-12-20 — V9-11 Audio Guard battery + power + rules (DONE)

| Step | Evidence | Result |
|---|---|---|
| Rule engine audio support | `RuleModels.cs` (`RuleAudioAction`: MuteSpeaker/UnmuteSpeaker/Notify/CapSpeaker, optional `AudioAction`), `RuleFactCatalog.cs` (10 `audio.*` facts), `RuleFactSnapshot.AddAudio` with explicit unavailable reasons, `RuleFileLoader.cs` (`mute-speaker`/`unmute-speaker`/`notify`/`cap-speaker`), `rules.schema.json`, `starter.rules.json` (+8 audio rules, 14 total) | Engine supports audio actions/facts; unavailable facts never become fake zeroes |
| Audio facts model | `Core/Audio/IAudioFactSource.cs`: `AudioRuleFacts`, `AudioFacts`, `AudioBatteryReading`, `IAudioFactSource`, `AudioGuardMode`, `AudioQuietHours` (overnight ranges anchored to the starting day, half-open end) | 113 lines, pure |
| Battery | `Services/Audio/BatteryReader.cs` + `Interop/NativeMethods.Config.cs`: read-only `cfgmgr32` enumeration of `BTHENUM`/`BTHLE`/`BTH` nodes, `PKEY_Device_BatteryLifePercent`/`BatteryStatus`, left/right/case token split, overall/charging; missing or out-of-range values return explicit `Unavailable` reasons (`NoDeviceReason`, `NotReportedReason`) | No fake percentage; hardware never needed in tests |
| Power/session watcher | `Services/Audio/IPowerWatcher.cs`, `PowerWatcher.cs` + `Interop/NativeMethods.Power.cs`: `GetSystemPowerStatus`, hidden-window `RegisterPowerSettingNotification` for battery saver and lid, `WTSRegisterSessionNotification` for lock/unlock; all handles released on Stop/Dispose, nothing created before Start | Behind `IPowerWatcher`; fake in tests |
| Runtime coordination | `Services/Audio/AudioRuleCoordinator.cs`: evaluates audio rules via central `RuleEngine`, applies only opt-in `actsAutomatically` rules, whole-system vs per-app mode, safe-volume cap (`AudioGuardController.Cap.cs`, journaled target + ownership-checked restore), per-device volume memory, opt-in pause-media key (`MediaKeySender.cs`), meeting guard respected, Test now evaluates without acting/consuming cooldown | Off/disabled/paused → no backend calls |
| App wiring | `App.AudioGuard.cs`, `App.Startup.cs`, `App.xaml.cs`: controller starts from `AudioGuardEnabled`; power watcher/coordinator start only when enabled; all disposed on exit. DI registrations for battery/power/media-key/coordinator in `ServiceCollectionExtensions.cs`. New settings defaults off in `ToolboxModels.cs` | Feature stays off by default |
| Tests | `BatteryReaderTests.cs` (6), `AudioGuardPowerTests.cs` (4: overnight schedule, daytime schedule, unavailable reasons, +5 % hysteresis), `AudioGuardRuleTests.cs` (8: power mute/restore, off no-op, disabled rule + Test now, cap journal/restore, user-change respect, per-app mode, pause media opt-in, per-device volume memory, low-battery notify cooldown), `RuleEngineTests` updated for 14 rules | All fakes, no hardware |
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings, 0 errors** |
| Tests | `cd app && NO_PROXY=127.0.0.1,localhost dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **1188 passed, 0 failed, 0 skipped** |
| Gates | `lint-xaml.ps1 -Strict` (0 literals above baseline); `contrast-check.ps1` (all pairs PASS); `lint-i18n.ps1` (82 XAML, 1204 keys, 0 literals); `IconGen --check` (113 icons, 213 geometries); `python tools/repo-audit.py` (0 errors, 264 pre-existing warnings); `python tools/ignore-check.py` (1182 source files, 0 problems); `python -m unittest tools/tests` (4 tests OK) | All green |
| **Not checked** | — | Real Bluetooth/`cfgmgr32` battery readings on hardware; live power/lid/session notification events; live Audio Guardian coexistence; live UI (V9-12 not implemented); owner wireless-earphones hardware matrix; `cargo deny`/`cargo audit` and Inno Setup not installed on this PC |

## 2026-12-20 — V9-12 Audio Guard UI/tray/auto-start (IN PROGRESS; backend snapshot only)

The V9-11 card was followed by a partial V9-12 start. It is **not** a completed card: only backend building blocks exist and nothing is wired into the UI, tray, settings page, routes or installer yet.

| Step | Evidence | Result |
|---|---|---|
| Hotkey parsing | `app/src/Core/Input/AudioGuardHotkey.cs`: parse `Ctrl+Alt+M` style chords, require a modifier and key, conflict check against Health check and Capture & Act | Builds; no unit tests yet |
| Auto-start store | `app/src/Services/Audio/AudioGuardAutoStart.cs`: `IRunValueStore`/`RegistryRunValueStore`, opt-in `HKCU\...\Run\FPM-AudioGuard` behind the interface | Builds; no tests yet |
| Runtime shell | `app/src/Services/Audio/AudioGuardRuntime.cs`: `IAudioGuardRuntime` (start/stop from settings, live option apply, timed pause, mute/unmute now), `AudioGuardSettingsMapper` | Builds; not registered in DI or used by any view yet |
| Settings/models | `ToolboxModels.cs` (+7 off-by-default Audio Guard settings), `NotificationModels.cs` (`NotificationKind.AudioGuard`), `AudioGuardFactSource.QuietHours` and `AudioRuleCoordinator.Options` live setters | Builds |
| Verification on this snapshot | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` **0 warnings / 0 errors**; tests **1188 / 1188** (no new tests for the new files); `lint-xaml -Strict`, `lint-i18n` (82 XAML / 1204 keys / 0 literals), `contrast-check`, `IconGen --check` (113 icons / 213 geometries), `repo-audit.py` (0 errors / 264 warnings), `ignore-check.py` (1185 files, 0 problems), audit-tool tests 4/4; live `smoke.ps1` 3/3, `audit-features-uia` 32/32, `audit-popups-uia` 18/18 rows, `audit-dialogs-uia` 92/92 rows (0 unnamed, 0 out-of-bounds), `audit-reduced-motion-uia` 32/32 rows | Green |
| **Not done / not checked** | — | Audio Guard page UI + view model, tray icon and menu, `--background` entry, hotkey registration, Settings → Features toggle/explainer and palette/Toolbox routes, localization keys, installer cleanup entries, unit tests for the new files, UIA/live verification of Audio Guard, real Bluetooth/power/session hardware and owner wireless-earphones matrix. `cargo fmt/clippy/test` not re-run (rustup tried to sync toolchain 1.100.0); `cargo deny`/`cargo audit` and Inno Setup are not installed. |

## 2026-12-20 — V9-12 Audio Guard UI, tray, `--background`, auto-start, installer cleanup — DONE

Completes V9-12 (supersedes the partial backend snapshot entry above). Audio Guard is now a user-facing feature, still off by default and hidden until enabled in Settings -> Features.

| Step | Evidence | Result |
|---|---|---|
| Page and view model | `Views/AudioGuardView.xaml` (320 lines) + `.xaml.cs`; `ViewModels/AudioGuard/AudioGuardViewModel*.cs` and `AudioGuardRowModels.cs` (all < 400 lines); state chip, device/connection/last event, coexistence line, battery card with honest `Unavailable - ...` reason, rules with per-rule toggle and `Test now`, mode/per-app sessions, restore options (reconnect restore default on, delay 0-60 s), pause/mute actions, history filter + Undo, settings (auto-start, notifications, hotkey, safe-volume cap) | Builds; 21 new V9-12 tests pass |
| Routes and settings | `PageKeys.AudioGuard`, `FeatureSurfaces.AudioGuard`, tray/palette/help routes; `SettingsFeaturesView.xaml` Audio Guard toggle + explainer; nav item hidden until `AudioGuardEnabled`; settings defaults off; `--background` entry and `--dev --exit` hand-off; `AudioGuardHotkeyService` reroutes `Ctrl+Alt+M` with conflict checks; hotkey `Ctrl+Alt+M` registered in the live log | Live check and unit tests |
| Tray | `Services/Audio/AudioGuardTray.cs` (state-colored 16 px icon, tooltip <= 63 chars, menu Open/Pause 15 min/Pause 1 h/Pause until restart/Resume/Mute now/Unmute now/Quit) | Builds; menu items are unit-checked through the runtime/tray model tests; tray menu clicks were not automated live |
| Auto-start and installer | HKCU Run `FPM-AudioGuard` (`FPM.exe --background`) written only when the option is on and removed when off; `installer.iss` `[Run]` launch flag `unchecked` and `[UninstallRun]` removes `FPM-AudioGuard` via `reg.exe` | Live: value absent when off; `AudioGuardInstallerScriptTests` asserts the script contents; Inno rebuild not run (`ISCC.exe` absent) |
| COM / power fixes found by live run | `ComAudioInterfaces.cs`: corrected `IMMDevice` IID to `D666063F-1587-4E43-81F1-B948E807363F` and `IPropertyStore` IID to `886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99`; `NativeMethods.Power.cs`: `RegisterPowerSettingNotification`/`UnregisterPowerSettingNotification` moved from `powrprof.dll` to `user32.dll` | Live run starts Audio Guard without errors (`Audio Guard hotkey Ctrl+Alt+M registered.`) |
| Localization and layout | 55 `AudioGuard_*` keys in `Strings.resx` (fallback handles `Strings.ur.resx`); `lint-i18n` 83 XAML / 1255 keys / 0 literals; `lint-xaml -Strict`, `contrast-check`, `IconGen --check` (113 icons / 213 geometries), `repo-audit.py` (0 errors, 265 pre-existing warnings), `ignore-check.py` (0 problems) | PASS |
| Build and tests | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` **0 warnings / 0 errors**; `dotnet test ... --no-build` **1209 / 1209** (21 new `AudioGuardV912Tests` + installer script tests) | PASS |
| Live UI check (dev instance) | `artifacts/live-audio-check.ps1` + `artifacts/live-audio-matrix.ps1`: Audio Guard page opens on `LastPageKey=audio-guard`; state chip `Watching` and `Muted by FPM` observed; default device `Speaker (Realtek(R) Audio)`; battery `Unavailable - No Bluetooth earphone is connected.`; `Test now` button shows text (not a binding literal); 0 unnamed focusables; 8/8 combos Light+Dark x 360/460/640/1280 with page title and 0 unnamed focusables; 1280 Light capture `artifacts/v9-12-audio-guard-light.png`; `--background` with Audio Guard on stays alive with no visible window and exits on `--dev --exit`; HKCU Run value absent with auto-start off; journal restored on exit (no mute left behind) | PASS |
| App-wide audits | `tools/smoke.ps1` **3 / 3**; `tools/audit-features-uia.ps1` **32 rows, 0 bad** (all navigated, 0 unnamed focusables); `tools/audit-reduced-motion-uia.ps1` **32 / 32 PASS** on re-run (first run had 2 transient hover-focus rows on Settings/Feedback Dark; clean rerun passed all rows) | PASS |
| **Not checked** | — | Real Bluetooth earphone battery via `cfgmgr32` (no earphones on this PC); real power/lid/session notification events; owner wireless-earphones matrix (owner-run only); live Audio Guardian coexistence; live tray-icon menu clicks and notification toasts; hotkey toggle/rebind conflict live (covered by unit tests); installer rebuild (`ISCC.exe` absent); `cargo deny` / `cargo audit`; human Dark screenshot review; other widths/themes screenshots were UIA-checked only, not visually reviewed |

### V9-12 post-card UI re-check (2026-12-20)

After the V9-12 commit, the remaining live UI audits were re-run on the same build: `audit-keyboard-uia.ps1` **32 / 32 PASS** (`artifacts/v9-97-keyboard-uia.csv`), `audit-dialogs-uia.ps1` **92 / 92 PASS** (`artifacts/v9-97-dialogs-uia.csv`, 0 unnamed, 0 out-of-bounds, focus inside app on all rows), and `audit-popups-uia.ps1` **18 / 18 PASS** on re-run (`artifacts/v9-97-popups-uia.csv`; the first run had one transient CommandPalette Light/360 row before the popup finished opening). No source changes were needed. Additional live audits on the same build: `audit-palette-search-uia.ps1` **6 / 6 PASS**, `audit-settings-widths-uia.ps1` **88 / 88 PASS** (11 Settings sections x Light/Dark x 360/460/640/1280; first run had a transient "sections not found at 360" startup race, clean rerun passed), `audit-surfaces-uia.ps1` **28 / 28 PASS**, and `audit-keyboard-popouts-uia.ps1` **22 / 22 PASS**. **Not checked:** same hardware/owner-gated list as the V9-12 entry above.

### V9-12 follow-up: no audio change on startup or unrelated events (2026-12-20)

A live check showed that enabling Audio Guard on a PC with no Bluetooth earphones muted the speakers at once. Cause: the state-based shipped rule `audio.earphones-disconnected` (`audio.earphones.connected == false`) fired during an early evaluation right after enable, and `StartIfEnabled`/`SetEnabled` also evaluated rules directly.

- `AudioRuleCoordinator.cs`: applies `audio.earphones-disconnected` only on a real connected -> disconnected transition; tracks the last observed earphone state from `Attach()`. Unrelated power events while earphones are not connected no longer mute sound, and enabling with no earphones stays `Watching`.
- `AudioGuardRuntime.cs`: removed `EvaluateNow()` from `StartIfEnabled` and `SetEnabled`; rules still run on device/power events, `Test now`, and explicit actions.
- `AudioGuardController.Device.cs`: removed a duplicated `RestoreAfterReconnectLocked` call in the reconnect path.
- Tests: added `Startup_and_enable_do_not_apply_rules_before_an_event`, `Unrelated_power_event_does_not_mute_without_a_disconnect_transition`, and `Disconnect_rule_acts_only_after_earphones_were_connected`; **1212 / 1212 pass**; build **0 warnings / 0 errors**.
- Rule toggle fix: when the rule coordinator is attached it now owns the disconnect action (`AudioGuardController.AutoMuteOnDisconnect = false` while attached, restored on detach; core-only tests keep the default true). Turning the `audio.earphones-disconnected` rule off now stops the mute on a real disconnect; turning it on still mutes on an enabled connected -> disconnected event. Added `Disabled_disconnect_rule_does_not_mute_on_a_real_disconnect` and `Enabled_disconnect_rule_mutes_on_a_real_disconnect_event`; **1215 / 1215 pass**.
- Mute/restore event text now uses the friendly device name (for example `Muted Speakers (Test Audio): Earphones disconnected`) instead of the raw endpoint ID; added `Mute_event_uses_the_friendly_device_name_not_the_raw_id`; **1213 / 1213 tests pass**.
- Live re-check (`artifacts/live-audio-check.ps1`): Audio Guard page stays `Watching` with 0 unnamed focusables; journal has 0 entries after enable and exit; `--background` alive/exit still pass. `tools/smoke.ps1` was not rerun after this logic-only follow-up; UI audits were run on the same UI build before it.

**Not checked:** real Bluetooth earphone disconnect/reconnect transition with hardware; same hardware/owner-gated list as the V9-12 entry.

## 2026-12-20 — Merge all remote branches (Dependabot action and package bumps)

- Merged every local and remote branch into `main` (`git branch -r --no-merged main` is empty): `net10`, the two GitHub Actions branches (attest-build-provenance v4.2.2 with pinned SHA, CodeQL init/analyze v4) and all NuGet branches (`Microsoft.Extensions.DependencyInjection`, `.Abstractions`, `System.Drawing.Common`, `System.Management`, `System.ServiceProcess.ServiceController` -> 11.0.1). Conflicts in `app/Directory.Packages.props` were resolved to keep every bump.
- Added the matching `System.Diagnostics.EventLog` 11.0.1 package pin (required by `System.ServiceProcess.ServiceController` 11.0.1; restore first failed with NU1605). Workflow files were renormalized to LF per `.gitattributes`.
- Verification after the merge: `dotnet restore` OK; Debug build **0 / 0**; Release build `-warnaserror` **0 / 0**; tests **1215 / 1215**; `tools/smoke.ps1` 3/3; `audit-features-uia.ps1` 32 rows, 0 bad; Audio Guard live check stays `Watching`, 0 unnamed controls, background alive/exit, no auto-start value; `lint-xaml`, `contrast-check`, `lint-i18n` (83 XAML / 1255 keys), `repo-audit.py` (0 errors / 265 warnings), `ignore-check.py` (0 problems) pass; `git pull --ff-only origin main` up to date.
- **Not checked:** GitHub Actions runs for the bumped actions (no workflow run was triggered from this PC); real hardware/owner-gated Audio Guard items as listed above.

## 2026-12-21 — Post-merge UI audit rerun and popup audit startup fix

- Re-ran the interactive UI audits on the merged 11.0.1 package build: reduced-motion **32 / 32 PASS**, keyboard **32 / 32 PASS** on clean rerun (first run had 1 transient `Apps` Light focus race; no app change), dialogs **92 / 92** (0 bad), popups **18 / 18** (all containers in bounds, Esc closes, focus inside, empty state and action pass).
- `tools/audit-popups-uia.ps1` failed its first `CommandPalette` Light/360 row twice because focus stayed outside the newly started window (`FocusInsideApp=no`, palette not opened). A separate focused check (`artifacts/check-palette-focus.ps1`, not committed) passed 3/3 and confirmed the app opens the palette and focuses `PaletteQuery`. The audit script now calls `Activate-Window` (waits until the app window is foreground), polls up to 1.5 s for the palette/help sheet, and retries the key press once after re-activating; the next run passed 18/18.
- Also reran palette search **6 / 6**, Settings widths **88 / 88**, surfaces **28 / 28**, and pop-out keyboard **22 / 22** on the merged 11.0.1 build.
- `tools/audit-settings-widths-uia.ps1` failed at 360 in both themes when the saved last page was not Settings (the rail is collapsed in compact mode, so `Settings` could not be selected). It now navigates to Settings at 1280 where the rail is visible, then resizes to 360/460/640/1280; verified **88 / 88** after starting the app on the About page.
- Fresh GitHub clone check of pushed `main` (`354ec34`, shallow clone, removed after): clean work tree, 1373 tracked files, 82 `New Prompts/**/*.md`, 12 `Prompts/*.md`, key files present; restore OK, Debug build **0 / 0**, tests **1215 / 1215**, `tools/smoke.ps1` **3 / 3 PASS**.
- Post-merge `tools/a11y-smoke.ps1` passed on the merged 11.0.1 build (Dev and Deep cleanup windows: 0 unnamed focusable, keyboard stays inside). Rust gates reverified with installed `stable` (rustc 1.100.1): `cargo fmt --check` clean, `cargo test --workspace --locked` all pass (1 ignored), clippy `-D warnings` clean. The pinned `1.100.0` toolchain has a missing manifest and rustup could not download it (network error), so 1.100.1 was used.
- **New v10.1 prompt package tracked (2026-12-21):** `New Prompts/FPM_Master_Plan_v10.md` and 11 new `New Prompts/docs/readiness/*.md` files appeared in the prompt drop. Added `/FPM_Master_Plan_v10.md` to the tracked plan files (`.gitignore` exception), copied the 10 new Rust skills + skills README to `docs/readiness/skills/`, and added the v10.1 pointer to `AGENTS.md`. No V10 card was executed in this session; next card per the plan is **V10-R0-01** (`rust-anything` / `RUST_PORT_NOTES.md`). `ignore-check.py` 0 problems; `repo-audit.py` 0 errors.
- **Not checked:** v10 cards V10-00 and later (not started); hardware/owner-gated items unchanged; audits were not repeated on a clean machine; pinned 1.100.0 Rust toolchain could not be repaired offline.

### V10-01 — GitHub remote state check (2026-12-21) — DONE

- Wrote `docs/readiness/V10_REMOTE_CHECK.md` and `docs/freebuff/v10/cards/V10-01.md`. Read-only; nothing on GitHub changed. `gh` is not installed; used public unauthenticated GitHub REST API + `git ls-remote` (snapshot 2026-12-21 08:42 UTC).
- Answers: repo `farmanullah1/FPM` public, GPL-3.0, default `main` at `19b274c`, 0 stars/forks/open issues, description still `.NET 8` + 18 topics; 10 remote branches (`main`, `net10` `7b767ba` older merged, 8 Dependabot NuGet branches; no `rust-port`); remote tags **none** (local-only `readiness-baseline-ccdbff4`), releases **none**, open PRs **0** (23 historical pull refs); workflows CI/CodeQL/Release/Dependabot active.
- All 386 workflow runs fetched: `CI` on `main` 182 runs = 78 failure / 71 cancelled / 32 success / 1 in progress; last `CI` success on `main` **2026-12-08** (`b527511c66`); latest failed `CI` run `50757042232` at `94b7be8` (2026-12-21 08:07 UTC) had Rust, Build/test and UI gates **success**, and **`Secret scan (full history)` failure at step `Scan every commit with gitleaks`**. Latest 3 runs were cancelled by newer pushes; run for `19b274c` was in progress at snapshot.
- `GET /branches/main/protection` and `GET /vulnerability-alerts` returned **401** unauthenticated, so branch protection, Dependabot/secret scanning alerts and settings are **not checked**. Exact gitleaks leak report and Dependabot cargo failure log need auth; gitleaks is not installed locally (V10-02).

### V10-00 — doc truth fixes and Documents placeholder removal (2026-12-21) — DONE

- Fixed §1.2 truth issues: `AGENTS.md` (v10.1 entry point, .NET 10 `main` branch/tag facts, new skills), `ORDER.md` (v10.1 precedence/order/laws L30–L36, branch/tag row, package timeline, test count, live position pointer, not-built table), `AGENT_STATE.md` (current plan v10.1, written-vs-unwritten v9 cards, not-built table), `docs/readiness/PHASE2_PLAN.md` (v10.1 handoff update + not-built table), `docs/freebuff/v9/FPM_V9_00_START_HERE.md` (superseded notice).
- `docs/readiness/FEATURE_AUDIT.md`: added scope note and §4 **Planned, not built** table from v10 §1.1 (11 rows).
- `rust/UPSTREAM.md`: replaced “Nothing is vendored yet” and “None of this is done yet” with the measured vendored status (`mdm-engine` + `mdm-labserver`).
- Removed the unused Documents placeholder per v10 §1.2 item 10: deleted `app/src/Services/Abstractions/IDocumentsService.cs` and `app/src/Services/Documents/DocumentsService.cs`, removed its DI registration/using and `DocumentsService_returns_false_for_nonexistent_file` test. No caller existed (grep showed only interface/DI/test).
- Verified: `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` **0 warnings / 0 errors**; `dotnet test ... --no-build` **1214 / 1214 passed** (was 1215; one placeholder test removed); `repo-audit.py` 0 errors; `ignore-check.py` 0 problems.
- **Not checked:** V10-01 remote state, V10-02 supply-chain gates, V10-03 installer, no UI change (UI audits not rerun for this doc/service-removal card).

### V10-R0-01 — rust-anything inventory and Rust port notes (2026-12-21) — DONE

- Wrote `docs/freebuff/v10/cards/V10-R0-01.md` and `docs/dev/RUST_PORT_NOTES.md` using `docs/readiness/skills/fpm-rust-anything.md`; the external `rust-anything` skill was not present in this session.
- Measured (excluding `bin`/`obj`/`target`): production C# 567 files/75,069 lines; XAML 83/12,599; tests 140 files/23,039 lines, 136 test files with 941 test methods (874 `[Fact]` + 67 `[Theory]`) and 1215 runtime cases; Rust workspace 117 files/64,434 lines (FPM-own 27/5,480; vendored `engine` 67/47,756 and `labserver` 23/11,198); native boundary 67 `[DllImport]` + 12 `[ComImport]` across 24 files; 20 contracts; 2 rules JSON; Windows catalog 304,284 B; Android `fpm_packages.json` 23,592 B and tracked `uad_lists.json` 845,509 B.
- Notes contain the six template sections: component table, dependency graph, crate plan (public API sketch per crate), vector plan with 86 named existing test files (all verified present), risks R1–R16 and owner questions.
- Inventory findings: `uad_lists.json` is tracked with a README claim of embedded fallback, but no C# reference and `PCManager.Core.csproj` embeds only `fpm_packages.json` + `starter.rules.json` (R7, needs verification); Documents placeholder (59 lines) and Organizer models-only remain pre-v2 cleanup items.
- Commands: Python walk counts, `ls`/`grep` test-name check, `python tools/repo-audit.py`, `python tools/ignore-check.py`. No code, tests or build changed; last verified build/tests remain 0/0 and 1215/1215.
- **Not checked:** no Rust port code or golden vectors created; no V10-R0-02+ cards started; no UI, hardware, network or remote checks in this card; pinned Rust 1.100.0 toolchain still incomplete locally (previous check used stable 1.100.1).

### V10-02 — supply-chain gates and vendored clippy ratchet (2026-12-21) — DONE

- Installed gitleaks **8.30.1** with `tools/secret-scan.ps1` (checksum verified; `%LOCALAPPDATA%\FPM\tools\gitleaks\gitleaks.exe`). First full-history run: **11 leaks, all false positives**, rule `generic-api-key`, all `Thickness` spacing values in `app/src/PCManager/Styles/Spacing.xaml` across 9 commits/lines (redacted output). Added one narrow path allowlist `^app/src/PCManager/Styles/Spacing\.xaml$` to `.gitleaks.toml`; rerun: **497 commits scanned, 0 leaks, exit 0**. This is the likely cause of the V10-01 CI `Secret scan (full history)` failure (not confirmed from authenticated CI logs).
- Installed **cargo-audit 0.23.0** and **cargo-deny 0.22.3** with `cargo install --locked` (`%USERPROFILE%\.cargo\bin`). Local runs set `RUSTUP_TOOLCHAIN=stable` (rustc 1.100.1) because the pinned 1.100.0 toolchain manifest is missing locally.
- `cargo audit` in `rust/`: loaded **1667** advisories; scanned **386** crate dependencies; **0 vulnerabilities**; 1 unmaintained warning `chrono 0.4.46` (`RUSTSEC-2026-0543`, no fixed upgrade); exit 0.
- `cargo deny check` in `rust/`: **advisories ok, bans ok, licenses ok, sources ok**, exit 0; **10 warnings**: 1 unmatched licence allowance (`Unlicense`) and 9 duplicate-version warnings (`shlex`, `syn`, `thiserror`, `thiserror-impl`, `windows-link`, `windows-registry`, `windows-result`, `windows-strings`, `windows-sys`). Warnings are recorded, not fixed.
- Vendored clippy baseline: `cargo clippy -p mdm-engine -p mdm-labserver --all-targets --locked -- -D warnings` → **0 warnings**, exit 0. Added the same command as CI step `Clippy vendored crates (warnings are errors)` in `.github/workflows/ci.yml`; recorded baseline 0 / must not rise in `rust/UPSTREAM.md`. Updated stale `rust/Cargo.toml` header comment and `docs/readiness/TOOLS.md` tool rows.
- Other gates: `cargo fmt --check` exit 0; `repo-audit.py` **0 errors / 272 warnings**; `ignore-check.py` 1210 source files / **0 problems**. `actionlint` is not installed here, so the workflow YAML edit was reviewed by diff only.
- **Not checked:** CI rerun on GitHub after this push (so the gitleaks CI job fix and new vendored clippy step are unconfirmed remotely); authenticated GitHub settings/logs and the exact CI gitleaks report; no C# source change, so build/tests were not rerun (last verified **0 / 0** and **1214 / 1214**); `cargo-deny` warnings and the chrono advisory remain open.

### V10-R0-02 — golden-vector exporter and format (2026-12-21) — DONE

- Added `app/tests/PCManager.Tests/GoldenVectorExporterTests.cs`: calls the C# oracle (`HostsFileContent`) with the inputs of `HostsFileContentTests`, builds the JSON array, compares it byte-exact with `contracts/golden/fpm-core/hosts-file-content.json` in normal test runs, and rewrites it only when `FPM_EXPORT_GOLDEN=1` (UTF-8 no BOM, LF). Added the doc comments and `contracts/golden/README.md` format (array of `{schema,name,input,expected,source}`, one file per behaviour group, <400 lines, synthetic fixtures only).
- Exported first component: `contracts/golden/fpm-core/hosts-file-content.json` — **7 vectors, 101 lines**, sources are the six `HostsFileContentTests` methods (`hasBlock` has two cases). Exporter run and normal comparison both passed (1 test each).
- Added test-only crate `fpm-golden` (`rust/crates/golden`): `load_golden_dir` / `load_golden_file`, strict JSON (`deny_unknown_fields`), required `schema = 1`, object `input`/`expected`, non-empty unique kebab-case names, non-empty `source`, LF only, no BOM, exactly one trailing newline, maximum 399 lines. Tests: `exported_hosts_file_content_vectors_load` and `unknown_fields_schema_errors_and_long_files_are_refused` (2 passed). `rust/Cargo.lock` gained only the `fpm-golden` workspace package entry.
- CI: added `-p fpm-golden` to the Rust format step; updated `docs/dev/RUST_PORT_NOTES.md` §5 with the exported component and format pointer.
- Verification: `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` **0 warnings / 0 errors**; C# tests **1215 / 1215 passed** (1214 + 1 exporter test); Rust `fmt --check` pass; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` pass; `cargo test --workspace --locked` pass (**773 passed, 1 ignored** across 57 test binaries, including the 2 new golden tests); `repo-audit.py` 0 errors; `ignore-check.py` 0 problems. Local Rust runs used `RUSTUP_TOOLCHAIN=stable` (rustc 1.100.1) because the pinned 1.100.0 manifest is missing.
- **Not checked:** differential replay of vectors against a Rust implementation (no `fpm-core` crate yet; two-job differential CI is card V10-R0-07), `actionlint` (not installed; workflow diff reviewed only), live UI/hardware (no UI change), and the pinned 1.100.0 toolchain locally.

### V10-R0-03 — fpm-win, user-only pipe DACL, fake RegKey, geiger baseline (2026-12-21) — DONE

- Added `rust/crates/win` (`fpm-win`), the only crate allowed `unsafe` (law L30): local `[lints.rust] unsafe_code = "allow"`, `#![deny(unsafe_op_in_unsafe_fn)]`, `// SAFETY:` on every `unsafe` block, clippy pedantic + missing docs; workspace `unsafe_code = "forbid"` stays for every other FPM-owned crate. Uses the generated `windows 0.62.2` crate (no hand-typed GUID/IID/vtable); lock gained only the `fpm-win` workspace package (existing `windows` package).
- `UserOnlyPipe` (`src/pipe.rs`, 297 lines): current user SID from the process token, SDDL `D:P(A;;FA;;;<user SID>)`, `CreateNamedPipeW` with `PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE` and `PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS`, one instance; safe `accept`/`read`/`write`; RAII guards close tokens and free LocalAlloc descriptors/strings.
- `tests/pipe_acl.rs` (3 real-Windows tests): same-user connect + ping/pong bytes pass; a restricted impersonation token with the current user SID disabled is refused with `ERROR_ACCESS_DENIED` (the other-identity ACL proof, no admin/second account); invalid pipe names return `InvalidPipeName`. `src/reg.rs`: read-only `RegKey` trait (`key_exists`, `string`, `u32`) + `RegHive`, `RegData`, `FakeRegKey`; 2 fake-only tests (typed reads/missing entries; wrong-type errors/removal); no real registry code or tests.
- Installed `cargo-geiger 0.14.0` with `cargo install --locked`. `cargo geiger -p fpm-win` from the virtual workspace root fails with 0.14.0 (`virtual manifest ... requires an actual package`), so the documented command becomes `(cd rust/crates/win && cargo geiger)`; `--output-format Json` exit 0 gave `fpm-win`: unsafe functions 0 (4 safe), methods 0 (25 safe), impls 0 (14 safe), traits 0 (1 safe), expressions **64 used / 99 total** (35 unused); only direct dependency `windows 0.62.2` (1447/62026 unsafe functions in geiger's text report). The text report also emits 11 warnings for unscanned dependency files (natvis/README/parse errors outside fpm-win) and exits 1; JSON output is clean.
- Docs: added `docs/legal/RUST_DEPENDENCIES.md` (`windows 0.62.2`, MIT OR Apache-2.0, purpose/alternatives/result) and `docs/dev/CRATES.md`; updated `docs/dev/DOWNLOADS_IPC.md` with the V10-R0-03 update (the existing `fpm-dl-pipe` sidecar still uses Tokio's default DACL — wiring `UserOnlyPipe` remains open). Added `-p fpm-win` to the CI format command.
- Verification: `cargo fmt --check` for own crates pass; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` pass; `cargo test --workspace --locked` **778 passed, 1 ignored** across 60 test binaries (was 773; +5 `fpm-win` tests); C# tests **1215 / 1215** (no C# source change; Debug build not rerun, last 0 / 0); `cargo deny check` **advisories/bans/licenses/sources ok**, exit 0; `cargo audit` **388 dependencies, 0 vulnerabilities**, 1 unmaintained warning (`chrono 0.4.46`); `repo-audit.py` 0 errors / 274 warnings; `ignore-check.py` 1225 source files / 0 problems. Local Rust runs used `RUSTUP_TOOLCHAIN=stable` (rustc 1.100.1) because the pinned 1.100.0 manifest is missing.
- **Not checked:** `fpm-dl-pipe` (existing sidecar) not yet switched to `UserOnlyPipe`; no real elevated-helper pipe test; medium-integrity helper label (`S:(ML;;NW;;;ME)`) not implemented; `actionlint` absent (workflow diff reviewed only); `cargo geiger` text-report warnings (dependency files only); CI rerun on GitHub; no live UI/hardware change.

### V10-R0-04 — C# performance baseline and Rust benchmark harness (2026-12-21) — DONE

- Added `tools/perf-baseline.ps1` (363 lines; startup/idle/toolbar/scan/frame; `net10.0-windows`; only stops FPM processes whose command line has `--dev`; backs up/restores `%LOCALAPPDATA%\FPM-dev\settings.json`) and `tools/perf-scroll.ps1` (214 lines; synthetic WPF virtualized `ListBox` with 10,000 rows, Recycling, pixel scroll 360 px/frame, full top-to-bottom pass). Environment: HP Laptop 15-ef2xxx, Ryzen 5 5500U, 32 GB RAM, Windows 10 Home 22H2 build 19045, .NET 10.0.405, display **1920×1080 at 60 Hz / 120 DPI** (V8 was 40 Hz). Release build `dotnet build app/PCManager.sln -c Release --no-restore -nodeReuse:false -m:1 -warnaserror` → **0 warnings / 0 errors**.
- Startup (6 runs; dev, `--no-splash`, Light): external UIA / app log = r1 **3043.6 / 2925 ms** (first launch after rebuild), r2 1682.0 / 1576, r3 1717.0 / 1631, r4 1686.3 / 1599, r5 1721.3 / 1614, r6 1696.4 / 1592. Runs 2–6: external **p50 1696.4 ms / p95 1721.3 ms**, log p50 1599 / p95 1631, below the ≤ 2.5 s shell budget; run 1 is a real miss kept in the baseline.
- Idle: full shell private **85.8–88.8 MB** (WS 149.8–152.6 MB, handles 916–925, threads 36–37); `--toolbar-only` private **57.3–65.4 MB** (WS 128.2–139.3 MB, handles 806–807, threads 31) — the **< 50 MB idle tray target is still missed**, recorded as a miss.
- Cleanup scan (5 runs, real read-only Deep cleanup, same 12,280 files / 3,332,078,253 B / 12 rows): r1 **205 ms / 59,664 files/s** (first after launch), then 95 ms / 128,939, 96 ms / 126,986, 99 ms / 123,998, 101 ms / 121,296 files/s. Warm (r2–5): **p50 96 ms / p95 101 ms**, 121,296–128,939 files/s.
- Scan frame trace (5 runs, 60 Hz): 6/6/7/6/7 frames; p50 12.3/10.2/6.4/22.6/11.4 ms; p95 = worst 33.2/42.7/42.2/58.9/29.9 ms; slow >25 ms 1/2/2/2/2 (20.0/40.0/33.3/40.0/33.3 %). Scans are ~0.1 s now, so the sample is short; no 60 fps claim.
- 10,000-row scroll (3 runs, synthetic WPF virtualized ListBox): 1297 frames per full pass in 4177.7 / 4186.6 / 4183.3 ms; p50 3.03 / 3.03 / 3.09 ms; p95 4.12 / 4.15 / 4.18 ms; worst 25.03 / 32.99 / 18.84 ms; **0 frames > 33 ms** in all runs (render callback ~310 Hz, not vsync-capped). The real Downloads page with 10,000 rows was **not checked**.
- Rust harness: new crate `fpm-bench` (`rust/crates/bench`; Criterion 0.5.1; `sha2 0.11.3`, dev `tempfile 3.27.0`) with `walk_tree`, `scan_tree`, `sha256_file`, `scroll_model` and 4 unit tests (walk/scan fixture counts, SHA-256 of `abc`, scroll-model coverage, zero-step panic). Fixture: 5,000 × 256 B `.tmp` files in 50 dirs + 1 MiB payload in a temp dir. Criterion (`--sample-size 30 --measurement-time 3`): walk **3.6377 ms** [3.5985–3.6855] / 1.3748 Melem/s; scan **6.1465 ms** [6.1225–6.1819] / 813.64 Kelem/s; SHA-256 1 MiB **620.01 µs** [617.96–622.73] / 1.5751 GiB/s; scroll model **4.0531 µs** [4.0258–4.0910] per pass. Fixture scan is not directly comparable to the C# cache-root scan.
- Docs/deps: `docs/dev/PERF_BASELINE.md`; `docs/dev/CRATES.md` and `docs/legal/RUST_DEPENDENCIES.md` (criterion 0.5.1 Apache-2.0 OR MIT; sha2/tempfile already in lock as direct benchmark-only deps; criterion adds 22 benchmark-only registry packages); CI format step adds `-p fpm-bench`.
- Verification: `cargo fmt --check` for own crates + `fpm-bench` exit 0; workspace clippy (excl. vendored) `--all-targets --locked -- -D warnings` exit 0; `cargo test --workspace --locked` **782 passed, 1 ignored** across 62 suites (was 778 / 60; +4 fpm-bench); C# tests **1215 / 1215**; `cargo deny check` advisories/bans/licenses/sources ok, exit 0, 10 warnings (1 unused licence allowance + 9 duplicate-version notes); `cargo audit` 411 dependencies, 0 vulnerabilities, 1 unmaintained (`chrono 0.4.46`, `RUSTSEC-2026-0543`); `repo-audit.py` **0 errors / 275 warnings**; `ignore-check.py` 1232 source files / **0 problems**; `git diff --check` clean.
- **Not checked:** true storage-cold/reboot startup or scan; the owner's normal splash path; a real Downloads page (or any real page) with 10,000 rows; Rust startup, idle RAM, real scan against the C# cache roots, scan frame pacing or a real 10,000-row UI scroll (Rust UI does not exist yet); 40 Hz display behaviour (panel now 60 Hz); a new 60-minute soak; identical-input C#/Rust scan comparison; `actionlint` (not installed); CI run on GitHub after this push; owner acceptance for the idle tray miss and the 40 Hz → 60 Hz display fact.


### 2026-12-22 — Branch merge, folder consolidation, and v10.3 package import (admin + V10-R0-10 part) — DONE

- **Branches:** fetched all remotes; every local/remote branch (`main`, `net10`, `wip/v10-r0-07`, `origin/main`, `origin/net10`, remaining `origin/dependabot/*`) was already an ancestor of `rust-port` (`9be06b4`). No merge commit was needed; 3 stale merged Dependabot action branches were pruned on fetch.
- **Pull:** `git pull` on `rust-port` reported no tracking information (`origin/rust-port` did not exist yet). `git pull --no-rebase origin main` → `Already up to date.` A concurrent session/owner commit `d119748` then imported the v10.3 package (147 files) and pushed `origin/rust-port`; `rust-port` now tracks `origin/rust-port`. No push or force-push was done by this session; V9-01b history rewrite is still open.
- **Folder merge (V10-R0-10 part, owner instruction):** merged `../fpm-v10-r0-07` (worktree `wip/v10-r0-07` at `6369b51`) into the repo folder `microsoft-pc-manager-3-23-3-0`. Sibling work had uncommitted staged V10-R0-07 files; extracted them from its git index and copied/merged the technical files and handoff docs (`.gitattributes`, `.github/workflows/ci.yml`, `contracts/golden/README.md`, `docs/dev/BUILD_RUST.md`, `tools/generate-rust-sbom.py`, `tools/tests/test_rust_sbom.py`, V10-R0-07 entries in `AGENT_STATE.md`/`CHANGELOG.md`/`PROGRESS_LOG.md`). Kept the newer v10.3 short `V10-R0-07.md` card. Did not copy `golden-oracle/`, `.workflow-step-*.ps1`, ignored build output, or an EOL-only `Strings.resx` diff. No Microsoft PC Manager file was present in the sibling folder or copied. Details: `docs/FOLDER_MERGE.md`.
- **Folder deletion:** `git worktree remove --force ../fpm-v10-r0-07` → folder removed, `git worktree list` shows only the destination folder; branch `wip/v10-r0-07` kept (merged ancestor).
- **Verification:** `python -m unittest tools.tests.test_rust_sbom` → **4 passed**; `python tools/generate-rust-sbom.py` → **411 components**, 122,262 bytes, SHA-256 `ee733e029cc371eba99e93eaae7b8383b69c631693e971c558373c7aa4eac7d4` (matches sibling evidence); `git diff --check` clean.
- **Not checked:** live GitHub Actions run/green for the merged CI workflow (needs `rust-port` push in V10-R0-08); no push was done.


### V10-RF-01 — refresh the reference folder (2026-12-22) — DONE

- Step 1: `git check-ignore -v reference` → `.gitignore:99:/reference/`; every `reference/<name>` path is ignored.
- Step 2: `git status --porcelain` in the three existing clones was empty (no local changes; no stop needed). `git -C <dir> pull --ff-only`: Win11Debloat `4e198921…` → `ec862c44…` (2026-12-21, "Require checksum-verified release for launcher download (#947)"); UAD already up to date at `11f27c67…`; MDM `214b135…` → `384084eb…` (2026-12-22, "Browser add-on: Firefox's very large forms are never sent again empty (#3634)"). `reference/win-debloat-tools` was missing; `git clone --depth 1 https://github.com/LeDragoX/Win-Debloat-Tools reference/win-debloat-tools` → `9de201e0…` (2026-10-29).
- Step 3: updated `docs/legal/REFERENCE_SNAPSHOTS.md` table and added the refresh record. Licences: Win11Debloat MIT (`LICENSE` unchanged), UAD GPL-3.0 with no "or later", Win-Debloat-Tools MIT, MDM `GPL-3.0-or-later` (Cargo.toml line unchanged; table wording corrected from `GPL-3.0`). Upstream states via GitHub API: Win11Debloat active, UAD not archived but dormant (last commit 2023-04-10), Win-Debloat-Tools archived, MDM active. **No licence change.**
- Verification: all four reference worktrees clean; repo `git status --short` clean; `git check-ignore -v` passes for all four paths; `git diff --check` clean; `repo-audit.py` 0 errors / 288 warnings (1,583 files); `ignore-check.py` 0 problems (1,381 files). No tracked code, tests, XAML or Rust changed, so no build/test rerun was needed.
- **Not checked:** nothing under `reference/` was built, run or imported (card Do not); no debloat catalog regeneration; no MDM vendored-code sync (FPM pin stays `0c453708…`, plan §9); GitHub Actions not run for this docs-only commit.

### V10-LIC-01 — remove the embedded UAD package list (2026-12-22) — DONE

- Confirmed tracked files: `app/src/Core/Assets/android/uad_lists.json` (845,509 B, 2,400 entries) and `app/src/Core/Assets/android/UAD_NOTICE.txt`; no C# loader or test referenced them (`PCManager.Core.csproj` embeds only `fpm_packages.json`; the old `UadList*` types/tests were already removed in V9-93). The standing owner decision (2026-12-21: rebuild UAD features first-party) and the current session's instruction to continue the plan confirmed removal; no release or tag was made.
- Removed both files with `git rm`: `git ls-files | grep -i uad_lists` → empty; `git ls-files | grep -i UAD_NOTICE` → empty.
- First-party list: existing `app/src/Core/Assets/android/fpm_packages.json` (103 entries, first-party, V9-93) stays; `FpmPackageParser` now shows `No description yet` for blank descriptions.
- User import: `FpmPackageParser.TryParseAny`/`TryParseUadList` accepts a user-picked FPM catalog object or UAD-format JSON array (requires string `id` and `removal`; maps Recommended/Safe→Safe, Advanced→Advanced, Expert→Expert, Unsafe/Critical→Critical, Unlisted→Unlisted; rejects unknown tiers/malformed rows; duplicates last-wins; records SHA-256). `FpmPackageListProvider` (`ImportedListPath`) stores a validated copy only in `%LOCALAPPDATA%\FPM\android\lists\imported-uad-list.json`; no network code was added.
- UI: Debloat → Android package-list card button now binds `PickImportListCommand` (OpenFileDialog; `Import a UAD list file`), replacing the stale non-existent `CheckForUpdatesCommand` binding; label is `Android package list`; `Strings.resx` values updated; `python tools/resx-to-json.py --repo . --out data/i18n` → `en 1270/1270`, `ur 26/1270`.
- Docs: both removed paths added to the V9-01b list in `docs/readiness/HISTORY_REWRITE.md`; updated `README.md`, `THIRD_PARTY_NOTICES.md`, `docs/legal/UAD_LICENCE_CHECK.md`, `app/src/Core/Assets/android/README.md`, `docs/dev/uad-feature-map.md` (historical banner), `docs/dev/RUST_PORT_NOTES.md` (R7 resolved).
- Tests: updated the valid FPM import test to assert the stored copy; added 3 UAD import tests (mapping/dedupe/storage, invalid tier, missing removal). Verification: `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` → **0 warnings / 0 errors**; C# tests **1218 / 1218 passed** (was 1215; +3); `lint-i18n` OK (83 XAML, 1255 keys, 0 literals); `lint-xaml -Strict` OK; `contrast-check` OK; `python -m unittest discover -s tools/tests` **32 passed**; `registry-check.py --root . --repo .` **OK 64 features, 5 core**; `repo-audit.py` **0 errors / 288 warnings** (1,583 files); `ignore-check.py` **0 problems** (1,381 files); `git diff --check` clean.
- **Not checked:** live UI click-through/file-picker run and UIA audit of the Debloat page; no release or tag; V9-01b history rewrite not run (owner-gated; old blobs stay in history until it runs); GitHub Actions run not observed for the new commit (no push from this session).

### V10-R0-08 — Create `rust-port` branch, preconditions, and first push (2026-12-21) — PARTIAL (push held for owner)

- Preconditions (§15.1):
  - `python tools/repo-audit.py`: **0 errors** (checked on V10-R0-07, 1,455 files, 280 warnings; re-checked after card file below).
  - `python tools/ignore-check.py`: **0 problems** (1,266 files).
  - `.\tools\secret-scan.ps1` (`gitleaks 8.30.1`): **505 commits scanned (~31.81 MB), 0 leaks found** (EXIT=0).
  - `git diff --stat origin/main...HEAD` (from `main`): 8 files (+295 / -3; commits `bacb83d`, `d97d714`); **0 forbidden paths** (`reference/`, `rea/`, `.exe`, `.msi`, `.zip`, screenshots).
  - **V9-01b history rewrite status:** still open / owner-gated; the Microsoft installer blob remains in history (Q-V10-07 recommends rewriting before pushing `rust-port`).
- Created local branch **`rust-port`** from `main` (`d97d714`). Note: local worktree branch `wip/v10-r0-07` was left untouched.
- **Not checked / held:** first push to `origin/rust-port` and live GitHub Actions run on `rust-port` are **held** pending explicit owner confirmation (push now vs finish V9-01b first, Q-V10-07). Nothing pushed to `main` or `origin/rust-port`.

### V10-R0-07 — CI for `rust-port` (2026-12-21) — PARTIAL (local work merged; GitHub green run pending V10-R0-08 push)

- **CI workflow (`.github/workflows/ci.yml`)**: triggers `push` on `[main, rust-port]`, `pull_request`, `workflow_dispatch`; installer packaging stays only in `release.yml` (tags). All actions pinned to verified commit SHAs: checkout v7.0.1 (`3d3c42e5...`), setup-dotnet v6.1.0 (`0f4a354d...`), upload-artifact v7.0.2 (`cf430e03...`), download-artifact v8.0.2 (`9000827c...`), taiki-e/install-action v2.91.5 (`8ec25d6c...`). Added `repo-gates` job (`lint-i18n.ps1`, `repo-audit.py`, `ignore-check.py`, `python -m unittest discover -s tools/tests`), `golden-diff` job (needs `build-test`), and Rust deny/audit/SBOM/upload steps. Existing job display names were kept.
- **Golden differential (L36)**: `build-test` runs `FPM_EXPORT_GOLDEN=1 dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj -c Release --no-build -nodeReuse:false --filter FullyQualifiedName~GoldenVectorExporterTests`, fails if `git diff --exit-code -- contracts/golden` reports a difference, and uploads `contracts/golden` as artifact `golden-vectors`. `golden-diff` downloads it, compares with `git diff --no-index --exit-code -- $oracle contracts/golden` (fails on any difference), copies the oracle files over `contracts/golden`, and runs `cargo test -p fpm-golden --locked` in `rust/`.
- **Line-ending fix (`.gitattributes`)**: a fresh Windows worktree checked `contracts/golden/fpm-core/hosts-file-content.json` out as CRLF and `fpm-golden` failed with `file must use LF newlines, not CRLF`. Added `contracts/golden/** text eol=lf` (after the global CRLF rules); after re-checkout both golden files show `i/lf w/lf attr/text eol=lf`, and `cargo test -p fpm-golden --locked` passes (2 passed). Documented in `contracts/golden/README.md`.
- **Rust SBOM**: added `tools/generate-rust-sbom.py` (stdlib only, `tomllib`; reads `rust/Cargo.lock` + workspace version; CycloneDX 1.5, sorted components, purl `pkg:cargo/<name>@<version>`, SHA-256 checksum where present, derived `urn:uuid` serial, no timestamp; default `installer-output/rust-sbom.cdx.json`; UTF-8 no BOM, LF). Output: **411 components**, 122,262 bytes, sha256 `ee733e029cc371eba99e93eaae7b8383b69c631693e971c558373c7aa4eac7d4`; two runs identical. Added `tools/tests/test_rust_sbom.py` (4 tests) and updated `docs/dev/BUILD_RUST.md`. `python -m unittest discover -s tools/tests`: **8 passed** (4 existing audit-tool tests + 4 SBOM).
- **Local gates**: `actionlint 1.7.12` (SHA-256-verified download; `%LOCALAPPDATA%\FPM\tools\actionlint\actionlint.exe`) on all workflows: exit 0. `dotnet restore app/PCManager.sln` OK; `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`: **0 warnings / 0 errors**; C# tests **1215 / 1215**; exporter step with `FPM_EXPORT_GOLDEN=1` passed 1 test and `git diff --exit-code -- contracts/golden` exit 0; local simulation of `golden-diff` compare: identical copy exit 0, edited copy non-zero. Rust gates: fmt 0, L35 0, workspace clippy 0, vendored clippy 0, `cargo test --workspace --locked` **782 passed, 0 failed, 1 ignored**, `cargo deny check` **advisories/bans/licenses/sources ok** (10 warnings), `cargo audit` **411 dependencies, 0 vulnerabilities**, 1 allowed unmaintained warning (`chrono 0.4.46`, RUSTSEC-2026-0543), SBOM step exit 0 (411 components). Repo gates: `repo-audit.py` **1456 files, 0 errors, 279 warnings**; `ignore-check.py` **1264 source files, 0 problems**; `lint-i18n.ps1` **OK: 83 XAML files; 1255 resource keys resolve; 0 hard-coded literals**; `lint-xaml.ps1 -Strict` OK; `contrast-check.ps1` OK; IconGen **113 icons, 213 geometries, up to date**; `git diff --check` clean.
- **Files changed (10)**: `.github/workflows/ci.yml`, `.gitattributes`, `tools/generate-rust-sbom.py`, `tools/tests/test_rust_sbom.py`, `contracts/golden/README.md`, `docs/dev/BUILD_RUST.md`, `docs/freebuff/v10/cards/V10-R0-07.md`, `docs/readiness/PROGRESS_LOG.md`, `CHANGELOG.md`, `AGENT_STATE.md`. Pre-existing `app/src/PCManager/Properties/Strings.resx` working-tree EOL diff (`i/mixed w/crlf`) was left unstaged and unmodified.
- **Not checked:** actual GitHub Actions run and a green run (the card's "Done when"): it needs `rust-port` creation and first push in V10-R0-08 (owner-gated; the branch does not exist yet), then observing the run; the local `golden-diff` simulation is not a GitHub execution; `release.yml` tag run/installer build (no `ISCC.exe`, tags owner-gated); `codeql.yml` untouched (still unpinned) and outside this workflow; authenticated GitHub settings/branch protection; `tools/secret-scan.ps1` not rerun locally (only workflow/Python/docs changed); C# local build/tests ran in Debug, not Release (CI uses Release); no Rust source changed, though the full Rust gates were rerun.

### V10-R0-06 — UI framework spike (2026-12-21) — DONE

- Verified candidate versions, licences, and URLs from the local Cargo registry (and crates.io search for `tauri`) and inspected `reference/misterdownloadmanager/crates/app/Cargo.toml` (`mdm-app` uses `eframe`/`egui`/`egui_extras` + `unicode-bidi` + `DirectWrite`).
- Built and ran all four one-page prototypes under git-ignored `artifacts/ui-spike/` (Rust 1.100.1, Windows 10 19045, 60 Hz, 125 % DPI, WebView2 159.0.4402.72):
  - `egui 0.38.1` / `eframe 0.38.1` (`MIT OR Apache-2.0`): **6.88 MB**, 1.91 s incremental (1 deprecation warning), startup 2,420.6 ms, idle 108.6 MB private / 65.7 MB WS, 31 UIA elements, `InvokePattern("Start scan")` PASS, scan n=176 p50 16.70 / p95 17.77 / worst 18.28 ms (0>33 ms), scroll n=235 p50 16.63 / p95 17.78 / worst 18.91 ms (0>33 ms), Urdu joined only with `arial.ttf` and **BiDi reversed `123` → `321`**.
  - `slint 1.19.1` (`GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`): **15.11 MB**, 9.02 s incremental (1 unused warning), startup **1,020.9 ms**, idle **103.5 MB** private / 69.0 MB WS, 27 UIA elements (`LineEdit`/`List` empty default `Name`), `InvokePattern("Start scan")` PASS, **clean Urdu + `123` order**.
  - `iced 0.14.0` (`MIT`): **10.49 MB**, 260.5 s clean (0 warnings), startup 1,914.4 ms, idle 133.0 MB private / 117.8 MB WS, **0 UIA elements** (`InvokePattern` FAIL), **clean Urdu + `123` order** via `cosmic-text` `advanced-shaping`.
  - `tauri 2.13.1` (`Apache-2.0 OR MIT`, `tauri-build 2.8.1`): **7.98 MB** (+ OS WebView2), 211.2 s clean (0 warnings), host startup 308.4 ms, **143.8 MB total private** (host 4.8 MB + 6 `msedgewebview2.exe` 139.0 MB) / 292.8 MB WS, **43 UIA elements**, `InvokePattern("Start scan")` PASS, **clean Urdu + `123` order** (`dir="auto"`).
- Scored all nine §6 criteria (max 150) in `docs/dev/UI_FRAMEWORK_SPIKE.md`: **Tauri 2: 115** (not fully Rust UI, highest memory, attack surface), **egui: 101** (recommended pure-Rust option; MDM UI reuse + 0>33 ms pacing; needs BiDi/DirectWrite layer), **Slint: 99** (strong alternative; fastest startup, lowest private, out-of-the-box Urdu BiDi), **iced: 69** (0 UIA elements). Decision left to owner (**Q-V10-01**).
- Screenshots inspected: `artifacts/ui-spike/shots/{egui-light,egui-dark,slint-light,iced-light,tauri-light}.png`.
- **Not checked:** 40 Hz display (panel is 60 Hz), Snap Layouts/flyout `WM_NCHITTEST` subclassing, DWM rounded corners, per-monitor DPI transitions, full RTL layouts, IME composition, high-contrast theme, Narrator/NVDA, CSV scroll/scan pacing for Slint/iced/Tauri, clean cold build times for egui/slint, compiling MDM widget code under FPM tokens, legal review of Slint Royalty-free 2.0, Tauri CSP/IPC hardening.

### V10-R0-05 — Rust no-network dependency test (L35) (2026-12-21) — DONE

- Added `tools/rust-no-network-test.py` (stdlib only, 196 lines): reads workspace members with `cargo metadata --format-version 1 --no-deps --locked`; for every crate not on the allow-list it runs `cargo tree -p <name> --locked --edges normal,build,dev --prefix none --format "{p}|{f}"` in `rust/` and fails (exit 1) when the resolved host-target graph has package `reqwest`, `hyper`, `ureq` or `socket2`, `tokio` feature `net`, or `windows`/`windows-sys` features starting `Win32_Networking`/`Win32_NetworkManagement`. It also fails if any workspace member lists `mdm-labserver` as a normal or build dependency.
- Allow-list mapping (documented in the script header and `docs/legal/NETWORK_ALLOWLIST.md`): `fpm-update`, `fpm-ai-local`, `mdm-engine` (plan name `engine`), `fpm-dl` plus existing `fpm-dl-*` sidecar crates, and `mdm-labserver` (vendored loopback lab server, dev-dependency only). `mdm-labserver` is an explicit interpretation as a test-only allow-list entry: the plan's L35 sentence names `engine` but the current workspace's lab server also has network server deps and is named "labserver for tests" in the owner decisions; the script enforces dev-only use and transitive network crates still fail any guarded crate that depends on it.
- CI: added step `No-network check (L35)` (`python ../tools/rust-no-network-test.py`) to the `rust` job in `.github/workflows/ci.yml` after `Format`, before `Clippy`. Workflow YAML was reviewed by diff only (PyYAML and `actionlint` are not installed).
- Verification: `python tools/rust-no-network-test.py --self-test` → `self-test OK: 12 tree cases, 11 allow-list cases`, exit 0; `RUSTUP_TOOLCHAIN=stable python tools/rust-no-network-test.py` on the clean tree → `L35 OK: 3 guarded crates checked (fpm-bench, fpm-golden, fpm-win); allow-listed: fpm-dl-atomic, fpm-dl-framing, fpm-dl-ipc, fpm-dl-motw, fpm-dl-nmhost, fpm-dl-pipe, fpm-dl-sidecar, fpm-dl-store, mdm-engine, mdm-labserver.`, exit 0. Plant test: temporarily added `reqwest = "0.13.5"` to `fpm-golden/Cargo.toml`, refreshed the lock offline (`cargo tree -p fpm-golden --offline`; added `encoding_rs 0.8.42`, `multiversion_no_op 1.0.0`), ran the check → exit 1 with `fpm-golden: package hyper`, `package reqwest`, `package socket2`, `package tokio (feature net)`, `package windows-sys (feature Win32_Networking)`, `package windows-sys (feature Win32_Networking_WinSock)`. Reverted `fpm-golden/Cargo.toml` and `rust/Cargo.lock` from backups; check exited 0 again and `git status` showed no Rust changes. With a stale lock (`--locked`), cargo itself exits nonzero before the scan; CI will fail in either case, but the scan message needs an updated lock.
- Gates run for this card: `ignore-check.py` 1262 source files / 0 problems; `git diff --check` clean; no Rust or C# source changed, so `cargo fmt`/clippy/`cargo test` and the C# build/tests were not rerun (last green from V10-R0-04: Rust 782 passed/1 ignored, clippy/fmt green, C# 1215/1215, Release build 0/0); `repo-audit.py` run after staging.
- **Not checked:** CI run on GitHub after push (the new step is untested remotely; `python` availability on `windows-latest` assumed, not proven here); `actionlint` and PyYAML (not installed); non-Windows target graphs (the check follows the host target; CI is Windows); dynamic loading or build scripts outside the cargo graph; Rust `cargo test` / clippy / C# build not rerun (no Rust/C# source changed); owner review of the `mdm-labserver` dev-only allow-list interpretation.

### V10-R0-07 — CI for `rust-port` (2026-12-22) — DONE

- **Failed runs observed on `f1c14de`** (no `gh` CLI or token; public GitHub API): run `51009105912` (`CI`) failed `Repo gates` at `Tool tests` (`registry-check.py` imports `jsonschema`, not installed in that job) and `Secret scan` (`gitleaks` `generic-api-key` false positive at `data/i18n/en.json:320`, key `Ui_1d2e3f4a5b`); run `51009105923` (`CI (rust-port)`) failed `Rust gates` at `Unsafe only in fpm-win` because `tools/unsafe-check.py` compared the crate directory name (`rust/crates/win`) with `fpm-win` (the package name), reporting 28 errors.
- **Fixes in `330645e`** (pushed non-force to `rust-port`): `.github/workflows/ci.yml` repo-gates job installs `jsonschema==4.26.0` (same pin as `ci-rust-port.yml`); `.gitleaks.toml` allowlists generated `^data/i18n/.*\.json$` for the entropy rule only; `tools/unsafe-check.py` reads the `[package] name` from each crate's `Cargo.toml` (falling back to the directory name) and matches `--allow` against directory or package names; `tools/tests/test_rust_tools.py` adds a regression test for directory `win` with `[package] name = "fpm-win"`.
- **Local verification**: `python tools/unsafe-check.py --root .` → `errors=0 warnings=11`, exit 0 (was 28 errors); `powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\secret-scan.ps1` → gitleaks 8.30.1, 510 commits scanned, 0 leaks, exit 0; `python -m unittest discover -s tools/tests` → **33 passed** (was 32); `RegistryCheck` without `jsonschema` fails 4/5 (reproduced), 5/5 with it; `registry-check.py --root . --repo .` → OK 64 features, 5 core; `cargo metadata --manifest-path rust/Cargo.toml --format-version 1 --locked | python tools/rust-nonetwork-check.py -` → violations=0; `actionlint` exit 0; `repo-audit.py` 0 errors / 288 warnings (1,583 files); `ignore-check.py` 0 problems (1,381 files); `git diff --check` clean.
- **GitHub green runs on `330645e23ae59ef35dea410cce0b8a259f9d41c5`** (observed 2026-12-22 14:00 local via GitHub API): `CI` run `51014895447` — **success**; jobs Build and test, UI gates (tokens, contrast, icons), Repo gates (audit, ignore, i18n, tool tests), Rust (fmt, clippy, test; incl. deny, audit, SBOM), Secret scan (full history), Golden vectors (C# oracle + Rust) all success. `CI (rust-port)` run `51014895709` — **success** (Rust gates). Links: https://github.com/farmanullah1/FPM/actions/runs/51014895447 and https://github.com/farmanullah1/FPM/actions/runs/51014895709.
- **Files changed (4 in fix commit)**: `.github/workflows/ci.yml`, `.gitleaks.toml`, `tools/unsafe-check.py`, `tools/tests/test_rust_tools.py`; the unstaged owner edit to `installer.iss` was left untouched and uncommitted.
- **Not checked:** GitHub job logs were not downloadable anonymously (403; no `gh`/token), so the `Tool tests` cause was inferred from the local `jsonschema` repro and confirmed by the green run; no C#/Rust source changed, so `dotnet` build/tests and `cargo test` were not rerun locally (they passed in the green CI run); `release.yml` and `codeql.yml` were not run; V9-01b history rewrite is still open (owner-gated).

### V10-R0-09 — alpha beside stable (2026-12-22) — DONE

- **Policy:** wrote `docs/dev/ALPHA_POLICY.md`: alpha Inno `AppId` `{{B7E4D2A9-3C61-4F58-A1D0-6E2F9C4B7A83}}` (distinct from stable `{{8A4F2C1E-74B2-4E8F-96E8-9F2B0F1C3A5D}}` in `installer.iss`), install folder `FPM Alpha`, data folder `%LOCALAPPDATA%\FPM Alpha`, pre-release line `v2.0.0-alpha.N`; separate mutex/AppUserModelID/shortcut/startup/native-host names required before publishing; one-way copy-only import rules; not-yet-done list (`installer-alpha.iss` in R7-03, first-run prompt, uninstaller, updater).
- **Implementation:** new crate `rust/crates/alpha` (`fpm-alpha`; workspace lint `unsafe_code = "forbid"`, no network deps; deps `sha2 0.11.3`, dev `tempfile 3.27.0`, both already in `rust/Cargo.lock`): constants (`STABLE_APP_ID`, `ALPHA_APP_ID`, `ALPHA_INSTALL_FOLDER`, `STABLE_DATA_FOLDER_NAME`, `ALPHA_DATA_FOLDER_NAME`), `stable_data_dir()`/`alpha_data_dir()`, `import_v1_data(v1_root, alpha_root)` which refuses a missing v1 folder, overlapping paths (same/inside/contains, case-insensitive), or a non-empty alpha folder; copies only regular files (skips symlinks), verifies each copy's SHA-256 against the v1 source, and never opens v1 for writing. Updated `docs/dev/CRATES.md` and added `-p fpm-alpha` to the Format steps of `.github/workflows/ci.yml` and `ci-rust-port.yml`; `rust/Cargo.lock` adds `fpm-alpha` (SBOM now **412 components**).
- **Tests (`rust/crates/alpha/tests/import.rs`, 6):** copy + SHA-256 of every v1 file identical before/after + alpha tree equals v1; refuses missing v1; refuses same/inside/contains overlap (v1 hashes unchanged, nested folder not created); refuses non-empty alpha and keeps existing alpha data; accepts empty alpha; alpha identity distinct from stable.
- **Verification:** `cargo fmt --check -p ... -p fpm-alpha` exit 0; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` exit 0; `cargo test --workspace --locked` **788 passed, 0 failed, 1 ignored** (was 782/0/1; +6); `cargo deny check` advisories/bans/licenses/sources ok; `python tools/unsafe-check.py --root .` 0 errors / 11 vendored warnings; `cargo metadata --locked | python tools/rust-nonetwork-check.py -` violations=0; `tools/generate-rust-sbom.py` 412 components incl. `fpm-alpha`; `actionlint` exit 0; `repo-audit.py` 0 errors / 288 warnings (1,587 files); `ignore-check.py` 0 problems (1,385 files); `tools/secret-scan.ps1` gitleaks 512 commits / 0 leaks; tool tests 33/33; `git diff --check` clean.
- **Files changed (9):** `docs/dev/ALPHA_POLICY.md` (new), `docs/dev/CRATES.md`, `rust/crates/alpha/{Cargo.toml,src/lib.rs,tests/import.rs}` (new), `rust/Cargo.lock`, `.github/workflows/ci.yml`, `.github/workflows/ci-rust-port.yml` + handoff docs (this entry, CHANGELOG, AGENT_STATE). The unstaged `installer.iss` owner edit was left untouched.
- **Not checked:** `installer-alpha.iss` not written/compiled (`ISCC.exe` absent; belongs to R7-03 with the first Rust binary); no live install/uninstall on a clean machine/VM; no Rust UI first-run import prompt (`fpm-app` does not exist); separate alpha mutex/AppUserModelID/startup/native-host names not implemented yet; GitHub CI run for this commit not observed at the time of writing; no C# build/tests rerun (no C# change).

### V10-03 — installer proof for C# v1.0.x (2026-12-22) — PARTIAL (build green; owner clean-machine test pending)
- **Inno Setup:** initial `where.exe ISCC.exe`, common paths and registry checks found nothing. Installed **Inno Setup 6.7.3** with `winget install --id JRSoftware.InnoSetup -e --accept-package-agreements --accept-source-agreements --silent` (exit 0); `ISCC.exe` is at `C:\Users\farma\AppData\Local\Programs\Inno Setup 6\ISCC.exe`. `FPM.exe` and `FPM.Helper.exe` were not running.
- **Run 1 — FAILED:** `powershell -NoProfile -ExecutionPolicy Bypass -File ./build-installer.ps1 -Portable` exited **1** (script message `EXIT=1`; ISCC exit 2): `installer.iss` line 77, `[UninstallRun]` flag `runasoriginaluser` is not supported in that section (Inno docs: valid only in `[Run]`). C# tests, Rust tests/build and publish had passed before the Inno step.
- **Fix 1:** removed `runasoriginaluser` from the `reg.exe delete ... /v FPM-AudioGuard` `[UninstallRun]` line and corrected the comment (the elevated uninstaller runs `reg.exe` as the current same user; only `FPM-AudioGuard` is removed; Audio Guardian entries are untouched).
- **Run 2 — exit 0 with hint:** Inno compiled and produced all outputs, but reported `[Hint] Support function "IsTaskSelected" has been renamed. Use "WizardIsTaskSelected" instead` (line 110). Fixed all three calls (`startup`, `toolbar`, `scheduledscan`) to `WizardIsTaskSelected`.
- **Run 3 — FINAL, exit 0:** `powershell -NoProfile -ExecutionPolicy Bypass -File ./build-installer.ps1 -Portable` → **EXIT=0** (`OK: ...\installer-output\FPM-Setup-1.0.0.exe`); no warnings or hints in the log. Log kept at git-ignored `artifacts/v10-03-build-installer.log` (1,829 lines).
- **Build facts:** Version 1.0.0; stage 3 C# Release tests **1218 passed, 0 failed, 0 skipped**; stage 3b Rust workspace **62 suites, 782 passed, 0 failed, 1 ignored**; stage 4 payload **194.8 MB (204,292,393 B)** with Download engine 14.7 MB and Browser host 458 KB; stage 5 ISCC compile succeeded in 70.750 s; stage 6 SBOM **21 components** (from 6 restored projects). `sha256sum -c installer-output/SHA256SUMS.txt` → all OK; setup Authenticode status **NotSigned** (no signing certificate used).
- **Leftover list after build:**
  - `installer-output/FPM-Setup-1.0.0.exe` — 59,293,731 B (56.5 MB), sha256 `d77c5236e19f71ffd2f3ff61c3bb78d270c9577c921d575db32f39339de99f08`.
  - `installer-output/FPM-portable-1.0.0.zip` — 83,723,554 B (79.8 MB), sha256 `62e62de34cb81ee55b19b1a225fc42b03466170f55edc068d7860557d42b3ee9`; 489 entries, includes `FPM.exe`, `FPM.Helper.exe`, `fpm-downloads.exe`, `fpm-nmhost.exe` and `portable.flag`.
  - `installer-output/sbom.cdx.json` — 15,892 B, sha256 `ab70915d4d10826150a7837793c9082966643b683a760fae527b05e6f169bd9e`.
  - `installer-output/SHA256SUMS.txt` — 255 B (3 hashes).
  - `publish/app/` — 488 files, 196 MB (self-contained publish; `portable.flag` removed by the script after zipping; git-ignored).
  - `rust/target/release/fpm-downloads.exe` (15,413,248 B) and `rust/target/release/fpm-nmhost.exe` (469,504 B) — copied into `publish/app`; build caches remain under `rust/target/` and `app/**/bin|obj` (git-ignored).
  - Old `installer-output/rust-sbom.cdx.json` from 2026-12-14 was removed by the script's Clean stage; the old 1.0.0 artifacts were replaced.
  - `installer.iss` modified (tracked); docs updated; `git status` shows no untracked build outputs.
- **Gates after edit:** `git diff --check` clean; `repo-audit.py` **0 errors / 288 warnings** (1,583 files); `ignore-check.py` **0 problems** (1,381 files); no C# or Rust source changed, so build/tests were run only through the installer script above.
- **Not checked:** card step 3 owner clean-machine/VM install, upgrade over an old version and uninstall (including shortcut, auto-start `HKCU` Run value, scheduled task, `%LOCALAPPDATA%\FPM` preservation and `FPM-AudioGuard` removal after uninstall); portable zip extraction/launch; live app/UI smoke; code signing (binary is `NotSigned`); GitHub CI for this commit.

### V10-R0-10 — size audit and folder consolidation (2026-12-22) — DONE

- **Folder merge:** earlier admin entry (2026-12-22) merged `../fpm-v10-r0-07` into the repo folder per owner instruction, removed the worktree and recorded no Microsoft PC Manager files; details in `docs/FOLDER_MERGE.md`.
- **Read-only audit:** `python tools/size-audit.py --root . --top 25` → before ≈ **70.2 GB**: `rust/` 57.7 GB (`rust/target`), `artifacts/` 6.1 GB, `reference/` 2.7 GB, `publish/` 1.5 GB, `.git/` 1.2 GB, `app/` 738.6 MB, `installer-output/` 136.4 MB, `investigation.cany/` 62.9 MB; **28 regenerable folders = 66.1 GB**. `--clean` dry run listed them; nothing was deleted by the report.
- **Owner approval (2026-12-22, question answer):** delete all except `artifacts/` and `installer-output/` (explicitly protecting `artifacts/ui-spike/` and the just-built installer outputs).
- **Tooling:** added `--keep` to `tools/size-audit.py` (comma-separated repo-relative folders never deleted; prints `Kept by --keep`) and `SizeAudit.test_keep_protects_folder_and_clean_deletes_only_selected` in `tools/tests/test_audit_tools.py`; `python -m unittest discover -s tools/tests` → **34 passed**.
- **Run 1:** `python tools/size-audit.py --root . --clean --yes --keep artifacts,installer-output --top 10` → deleted 25 folders (`publish`, app `bin`/`obj`, tools `IconGen` `bin`/`obj`, `__pycache__`, reference fixture `bin`/`obj`), freed ≈2.2 GB; `rust\target` failed with `[WinError 5] Access is denied` because VS Code's `rust-analyzer` (PID 7264) held a DLL. The owner closed VS Code; `rust-analyzer` exited.
- **Run 2:** same command → `deleted rust\target`, `Freed about 57.6 GB`, exit 0.
- **After:** total **11.19 GB (10.42 GiB)**: `artifacts/` 6.1 GB kept (`artifacts/ui-spike/` intact), `reference/` 2.7 GB, `.git/` 1.2 GB, `installer-output/` 136.4 MB kept, `investigation.cany/` 62.9 MB untouched, `app/` 30.3 MB, `rust/` 2.8 MB. Total freed ≈ **59.8 GB** (2.2 + 57.6).
- **Other Desktop folder (Q-V10-16, read-only):** `C:\Users\farma\Desktop\New folder` contains only `win11debloat/` (7.9 MB, MIT reference clone); no Microsoft PC Manager files; nothing copied (reference already at `reference/win11debloat`).
- **Files:** `tools/size-audit.py`, `tools/tests/test_audit_tools.py`, `docs/FOLDER_MERGE.md`, handoff docs (this entry, CHANGELOG, AGENT_STATE).
- **Not checked:** `.git` (1.2 GB) not gc'd or rewritten (V9-01b owner-gated); `artifacts/` and `installer-output/` not deleted (owner kept); `reference/` content untouched; `Screenshots/`/`investigation.cany/`/`New folder` not modified; no Microsoft files inspected beyond the read-only `New folder` listing; `publish/` no longer exists (deleted as approved; `build-installer.ps1` rebuilds it); no C#/Rust build/test rerun (only ignored build outputs deleted; `git status` shows no tracked deletions).

### V10-04 — README, description, topics, release notes (2026-12-22) — DONE

- **README.md (323 lines):** added an honest **Status** table generated from `FEATURE_AUDIT.md` + plan §1.1 (C# v1.0.0 built/audited with PARTIAL rows noted; installer build green, clean-machine test pending; Downloads advanced features not integrated; About email hidden; Rust port in progress with `fpm-win`/`fpm-golden`/`fpm-bench`/`fpm-alpha`; planned list: Deep Cleaner v2, Process v2, Maximize hover, Toolbar/popups v2, Organizer, Toolbox v2, Documents, CL16–CL32, self-update). Added Audio Guard and Downloads to Features, kept only real captures from `docs/images/` and the explicit "Not captured yet" list (older `app/screenshots/` captures noted but not used; no mock-ups). Updated Download/install with no-published-release status, V10-03 build proof, hash verification, SmartScreen, provenance attestation, portable name `FPM-portable-x.y.z.zip`, and the `v2.0.0-alpha.N` side-by-side note. Added Build-from-source prerequisites (.NET SDK 10, Rust 1.100.0 + MSVC/Windows SDK, Inno Setup 6, Python 3) and exact C#/Rust/Python commands, an Architecture diagram, a Rust port section (branch `rust-port`, L36 parity gate, `docs/dev/ALPHA_POLICY.md`, UI toolkit decision still open), project structure, DCO note, updated roadmap/FAQ (offline, data folders, alpha), privacy/network allow-list, acknowledgements (MDM vendored engine, Win11Debloat, UAD reference, Audio Guardian, reference snapshots, `THIRD_PARTY_NOTICES.md`).
- **CONTRIBUTING.md (82 lines, G7):** added Prerequisites (Windows 10/11 x64, .NET SDK 10, pinned Rust 1.100.0 with rustfmt/clippy + MSVC/Windows SDK, Inno Setup 6, Python 3, cargo-deny/audit), Rust workspace commands (fmt, clippy with vendored-crate steps, test, deny, audit, golden vectors), repository gates incl. `unsafe-check.py` and `rust-no-network-test.py`, installer build command, and Rust code-style rules (`unsafe_code = "forbid"`, only `fpm-win` with `// SAFETY:`, network allow-list, C# oracle/golden compatibility).
- **Description and topics draft (owner applies):** updated `docs/GITHUB_SETTINGS.md` with the plan §14.1 description (**221 characters**, ≤350) and **20 unique topics** (GitHub max), a matching `gh repo edit ... --description ... --add-topic ...` command, the stale live state from V10-01, a note that `gh` is absent on this PC and the owner applies it in the web UI or on a machine with `gh`, and "drop `wpf`/`dotnet` when Rust ships". Validated by script: description length 221, command description equals the draft, 20 unique topics.
- **docs/templates/RELEASE_NOTES.md (51 lines):** filled the template with release date/channel/requirements, What is new, Fixed, Known problems, Install (hash verification, unsigned SmartScreen wording, silent switches, `gh attestation verify`, SBOM), Portable (`FPM-portable-X.Y.Z.zip`, fixed from the old reversed name), Upgrade/uninstall (data kept; alpha side-by-side rules), and Licences and thanks — fixed the dead `docs/legal/THIRD_PARTY.md` link to `THIRD_PARTY_NOTICES.md`.
- **Links checked:** script over `README.md`, `CONTRIBUTING.md`, `docs/GITHUB_SETTINGS.md`, `docs/templates/RELEASE_NOTES.md` → **0 broken local links**; **14 external URLs HTTP 200** (GitHub repo/releases/3 project links + 9 shields.io badges; checked 2026-12-22).
- **Gates:** `python tools/repo-audit.py` **0 errors / 288 warnings** (unchanged; no new warning), `python tools/ignore-check.py` 0 problems (1,385 files), `python -m unittest discover -s tools/tests` **34 passed**, `tools/secret-scan.ps1` 0 leaks, `git diff --check` clean.
- **Files:** `README.md`, `CONTRIBUTING.md`, `docs/GITHUB_SETTINGS.md`, `docs/templates/RELEASE_NOTES.md` + handoff docs (this entry, CHANGELOG, AGENT_STATE).
- **Not checked:** GitHub description/topics were **not** changed (agent cannot; owner applies the draft; `gh` absent so the command was not executed); external link status was checked once and can change; screenshots were not recaptured (existing real captures only; Health check, Deep cleanup, Process, Disk analysis, floating toolbar, Settings and installer wizard remain listed as not captured); release notes template not yet used for a published release; no C# or Rust build/test rerun (docs only); GitHub CI run for this commit not observed at writing (unauthenticated API rate limit hit).

### V10-05 — v1.0.0 release runbook for the owner (2026-12-22) — DONE

- **Owner decisions (2026-12-22):** (1) merge `rust-port` into `main` now with one PR + merge commit, then tag `v1.0.0` on `main`; keep `rust-port` as the ongoing port branch (deviates from plan §15.4 parity gate; recorded in the runbook); (2) fix `.github/workflows/release.yml` so a `v*.*.*` tag push always creates a **draft** release and the dry run no longer uses `0.0.0-test` (rejected by `build-installer.ps1`'s numeric version regex and by the tag = `v` + Version check).
- **`docs/readiness/RELEASE_RUNBOOK.md` (304 lines, new):** owner-only copy-paste steps in order: V9-01b history rewrite (install git-filter-repo, backup mirror, fresh clone with `main`/`net10`/`rust-port`, filter the 3 required paths + `publish`, local verify/build/tests, fill `HISTORY_REWRITE.md`, delete stale Dependabot branches, `--force-with-lease`, GitHub Support purge, fresh-clone verify) → scratch `0.0.1`/`v0.0.1` release dry run (4 assets, hashes, attestation, cleanup) → GitHub settings → merge PR `rust-port` → `main` (merge commit only, `CHANGELOG.md` `## [1.0.0]` preparation, full gates on merged `main`) → clean-machine V10-03 test (per-user/all-users, upgrade, uninstall incl. known leftover `%LOCALAPPDATA%\FarmanullahPCManager` and optional browser-integration keys, portable, silent) → tag `v1.0.0` → verify draft → publish → README follow-up → rollback/later releases (v1.0.x, alpha pre-release flag, engine bundles, winget). Web-UI alternatives given because `gh` is absent on the dev PC.
- **Workflow fix `.github/workflows/release.yml`:** `DRAFT: ${{ github.event_name == 'push' || inputs.draft == true }}`; header comment and draft log message updated. `actionlint` 1.7.12 exit 0.
- **Docs updated:** `docs/GITHUB_SETTINGS.md` (dry run uses numeric `0.0.1`/`v0.0.1` with a `## [0.0.1]` changelog section; tag push = draft; pointer to the runbook; release checklist portable name `FPM-portable-<ver>.zip`); `docs/readiness/PR_BODY.md` (stale `net10` refs → `rust-port`, safety line checks `origin/main...rust-port`); `docs/dev/RELEASE_RUNBOOK.md` (superseded pointer to the new runbook); `docs/readiness/HISTORY_REWRITE.md` (pre-filled "other suspicious blobs" row: 494 `publish/` build-output files in 2 commits, ~1.0 GB, incl. two old portable zips and 6 large .NET DLLs; the runbook removes `publish` with the same filter-repo command).
- **Gates:** `git diff --check` clean; `actionlint .github/workflows/release.yml` exit 0; `python tools/repo-audit.py` **0 errors / 288 warnings** (untracked runbook not scanned; expected +1 `microsoft-wording-review` warning once tracked); `python tools/ignore-check.py` **0 problems** (1,386 files); `python -m unittest discover -s tools/tests` **34 passed**; `tools/secret-scan.ps1` (gitleaks 8.30.1, 516 commits) **0 leaks**; local link check over changed docs: 0 missing (the 2 missing paths in `HISTORY_REWRITE.md` are the intentionally removed UAD files).
- **Files changed (10):** `.github/workflows/release.yml`, `docs/readiness/RELEASE_RUNBOOK.md` (new), `docs/GITHUB_SETTINGS.md`, `docs/readiness/PR_BODY.md`, `docs/dev/RELEASE_RUNBOOK.md`, `docs/readiness/HISTORY_REWRITE.md` + handoff docs (this entry, CHANGELOG, AGENT_STATE).
- **Not checked:** none of the owner steps were executed by the agent — history rewrite, GitHub settings, release dry run, merge PR, clean-machine install/upgrade/uninstall, tag `v1.0.0` and publish; `gh` and `git filter-repo` are absent on the dev PC; the Release workflow was not run on GitHub (actionlint only); no C#/Rust builds rerun (docs + workflow only); GitHub CI run for this commit not observed (unauthenticated API rate limit).

### Owner-authorized GitHub update — v1.0.0 published (2026-12-22) — DONE (with open issues)

- **Authorization:** owner message 2026-12-22: "I authorize you to update the GitHub repo description and topics and release (add installer too) for farmanullah1/FPM". Used the stored `git credential` (Git Credential Manager, `farmanullah1`, admin permission) for API calls; token never printed or written.
- **Description + topics:** `PATCH /repos/farmanullah1/FPM` → 200 with the 221-character description from `docs/GITHUB_SETTINGS.md`; `PUT /repos/farmanullah1/FPM/topics` → 200 with the 20 topics (both already matched the draft; re-applied and verified via API).
- **Release `v1.0.0` (FPM 1.0.0) already existed and was published** at https://github.com/farmanullah1/FPM/releases/tag/v1.0.0 (published 2026-12-22T09:49:49Z) with all 4 assets; verified via API and by downloading all 4 to a temp folder and hashing:
  - `FPM-Setup-1.0.0.exe` — 59,293,731 B, sha256 `d77c5236e19f71ffd2f3ff61c3bb78d270c9577c921d575db32f39339de99f08` (matches local `installer-output/` and `SHA256SUMS.txt`)
  - `FPM-portable-1.0.0.zip` — 83,723,554 B, sha256 `62e62de34cb81ee55b19b1a225fc42b03466170f55edc068d7860557d42b3ee9` (matches)
  - `SHA256SUMS.txt` — 255 B, sha256 `5e9ba8bba6ffdcc9d802c7ba81d2e831e91c24dccf8287389a96ad276686aa23`
  - `sbom.cdx.json` — 15,892 B, sha256 `ab70915d4d10826150a7837793c9082966643b683a760fae527b05e6f169bd9e` (matches)
  - Installer was already uploaded and matches the local V10-03 build; no re-upload was needed (the missing portable zip was added by the concurrent publisher before this check).
- **Release notes corrected (PATCH 200):** removed the false `gh attestation verify FPM-Setup-1.0.0.exe` instruction and added a known-problem line that no build-provenance attestation is attached (`GET /repos/farmanullah1/FPM/attestations/sha256:<digest>` → 404 for both binaries; assets were uploaded manually, not built by the Release workflow); clarified the interactive uninstall prompt for `%LOCALAPPDATA%\FPM` and that legacy `%LOCALAPPDATA%\FarmanullahPCManager` is not removed.
- **README/CHANGELOG corrected:** removed the same false attestation claims from `README.md` (release contents, unsigned-installer section) and documented the uninstall prompt/legacy folder; added a CHANGELOG entry. (The concurrent session had committed `f711aa2` updating README to v1.0.0 and added the banner.)
- **Open issues (not changed — need owner decision):** tag `v1.0.0` is a lightweight tag on old `main` `6369b51` (which still contains the UAD files and the old `installer.iss`), not on `rust-port` `bc7c8cf` that produced the assets; the tag push started Release workflow run 51026557427 on `6369b51` (in progress at writing, will conflict with the already-published release). V9-01b history rewrite is still pending and now must include the published tag/release; V10-03 clean-machine test still pending.
- **Not checked:** attestation not created (cannot be added retroactively to manually uploaded assets); clean-machine install/upgrade/uninstall; history rewrite; the Release workflow result; no C#/Rust rebuild (docs only).

### V10-R1-01 — fpm-core (2026-12-22) — DONE

- **Scope (card):** port models, errors, paths, redaction and `AuthorInfo`; done when golden vectors pass.
- **Implementation:** added `rust/crates/core` (`fpm-core`, edition 2024, workspace lints, `std`-only runtime deps, dev-deps `fpm-golden` + `serde_json`): `CoreError`; `AppInfo` constants/helpers and the 23 protected process names; `AuthorInfo` with the owner-supplied email and `is_email_visible` (matches concurrent commit `8cc9ed4 feat(about): show owner email on About page`); `DevInstanceOptions`/`ThemeOption`; `AppPaths`; `normalize_path`; `RedactionContext`/`redact_path`/`redact_text`; `HostsDomainValidator`; `HostsFileContent` (block apply/remove/count/has). All source and test files are under 400 lines.
- **C# oracle + vectors:** added `CoreGoldenTests` (4 facts: author identity + email visibility, app identity + protected processes, redaction, domain validator) and `CoreGoldenVectorExporterTests` (3 facts; exports when `FPM_EXPORT_GOLDEN=1`, compares otherwise). Exported `contracts/golden/fpm-core/identity.json` (9 vectors), `redaction.json` (6) and `domain-validator.json` (10); existing `hosts-file-content.json` (7) is replayed unchanged. `fpm-core/tests/golden.rs` loads all four groups with `fpm_golden::load_golden_dir` and matches each `expected` value exactly (32 vectors). New C# test/exporter files are 88 and 191 lines.
- **Commands and results:**
  - `dotnet restore app/PCManager.sln` → exit 0.
  - `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` → **Build succeeded, 0 warnings, 0 errors**, exit 0.
  - `FPM_EXPORT_GOLDEN=1 dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false --filter "FullyQualifiedName~CoreGoldenVectorExporterTests"` → 3 passed, exit 0.
  - `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` → **1230 passed, 0 failed, 0 skipped**, exit 0 (was 1218 before V10-LIC-01; +7 this card, +5 concurrent `8cc9ed4` About email cases).
  - `cargo fmt --check -p fpm-dl-framing -p fpm-dl-ipc -p fpm-dl-motw -p fpm-dl-store -p fpm-dl-atomic -p fpm-golden -p fpm-win -p fpm-bench -p fpm-alpha -p fpm-core` → exit 0.
  - `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` → exit 0.
  - `cargo test -p fpm-core --locked` → 9 unit tests + 1 golden replay test passed. `cargo test -p fpm-golden -p fpm-core --locked` → fpm-golden 2 + fpm-core 10 passed.
  - `cargo test --workspace --locked` → first run exit 101 with 2 failures in `fpm-dl-sidecar` `tests/sidecar.rs` (`BadPath: the folder is missing or not writable` and `BadJson`); rerunning `cargo test -p fpm-dl-sidecar --test sidecar --locked` alone passed 4/4, and the full workspace rerun passed: **798 passed, 0 failed, 1 ignored** (was 788 passed / 1 ignored; +10). Logs: git-ignored `artifacts/v10-r1-01-workspace-clippy.log`, `v10-r1-01-workspace-test.log`, `v10-r1-01-csharp-tests.log`.
  - `python tools/generate-rust-sbom.py --root . --output artifacts/v10-r1-01-rust-sbom.cdx.json` → exit 0, **413 components** (was 412; new `fpm-core` 0.1.0).
  - `python tools/unsafe-check.py --root .` → errors=0, warnings=11 (vendored); `python tools/rust-no-network-test.py` → L35 OK, 5 guarded crates incl. `fpm-core`; `python tools/repo-audit.py` → 0 errors / 289 warnings; `python tools/ignore-check.py` → 0 problems (1398 source files); `git diff --check` → exit 0.
- **Config/docs updated:** `.github/workflows/ci.yml` and `.github/workflows/ci-rust-port.yml` fmt crate lists include `-p fpm-core`; `ci.yml` golden-diff step runs `cargo test -p fpm-golden -p fpm-core --locked`; `contracts/golden/README.md` lists the new behaviour files; `docs/dev/CRATES.md` and `docs/dev/RUST_PORT_NOTES.md` note the crate and vectors. `rust/Cargo.lock` adds only the local `fpm-core` package entry.
- **Not checked:** GitHub CI run for this commit; `cargo deny`/`cargo audit`/gitleaks not rerun; no UI, installer, perf or live app run; no other R1 component crate started; `fpm-core` hosts/redaction are pure-function ports, not yet wired into any Rust binary.

### V10-R1-03 — fpm-settings (2026-12-22) — DONE (uncommitted; shared checkout has untracked V10-R1-02 files)

- **Scope (card):** read `%LOCALAPPDATA%\FarmanullahPCManager\settings.json` (and `%LOCALAPPDATA%\FPM\settings.json` via `AppInfo::DATA_FOLDER_NAME`), schema-aware, never overwrite a newer file, alpha writes to its own folder only; done when round-trip tests pass on C# fixtures and unknown fields are kept.
- **Implementation:** added `rust/crates/settings` (`fpm-settings`, edition 2024, workspace lints, `#![forbid(unsafe_code)]`, deps `fpm-alpha`, `fpm-core`, `serde`, `serde_json`; dev-deps `fpm-golden`, `tempfile`): `SettingsError`, `CURRENT_SCHEMA_VERSION`, `read_schema_version`, `try_upgrade_file`, `ThemeMode`, `AppSettings` (`#[serde(rename_all = "PascalCase", default)]` + `#[serde(flatten)] extra: BTreeMap<String, Value>`), `LoadNotice`, `LoadedSettings`, `SettingsTarget` (`Stable`/`Legacy`/`Alpha`/`Custom`), and `SettingsStore` (backup `.v<from>.bak` before legacy upgrade, refuses to overwrite newer schema on both `load` and `save`, atomic `.tmp` rename). All files under 400 lines; zero new external dependencies.
- **C# oracle + vectors:** added `app/tests/PCManager.Tests/SettingsGoldenVectorExporterTests.cs` exporting `contracts/golden/fpm-settings/schema-version.json` (9 vectors covering legacy/current/future/corrupt/string/float cases of `SchemaMigrations.ReadVersion`).
- **Commands and results:**
  - `FPM_EXPORT_GOLDEN=1 dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --filter "FullyQualifiedName~SettingsGoldenVectorExporterTests" -nodeReuse:false` → 1 passed, exit 0; normal rerun without env var → 1 passed, exit 0.
  - `cargo fmt -p fpm-settings -- --check` → exit 0 (after formatting `store_tests.rs`).
  - `cargo clippy -p fpm-settings --all-targets -- -D warnings` → exit 0 (0 warnings / 0 errors).
  - `cargo test -p fpm-settings` → **8 passed, 0 failed, 0 ignored** (1 golden replay over 9 vectors + 7 store/round-trip/backup/newer-schema/corrupt/alpha-isolation tests).
  - `python tools/rust-no-network-test.py` → exit 0, L35 OK (7 guarded crates incl. `fpm-settings`).
  - `python tools/repo-audit.py` → 0 errors / 290 warnings; `python tools/ignore-check.py` → 0 problems (1421 source files).
  - `cargo test -p fpm-golden` → FAILED only on pre-existing untracked `contracts/golden/fpm-rules/engine.json` (400 or more lines); not touched because it belongs to a concurrent `V10-R1-02` session.
- **Not checked:** `cargo deny`/`cargo audit`/gitleaks/SBOM/UI/installer not run at the time of writing; workspace-wide gates recorded under V10-R1-02 below (run after the split).

### V10-R1-02 — fpm-rules (2026-12-22) — DONE

- **Scope (card):** port the rule engine, fact catalog, strict rule-file loader, overrides and starter rules; done when the shared vectors match C#.
- **Implementation:** `rust/crates/rules` (`fpm-rules`, `#![forbid(unsafe_code)]`, workspace lints, deps `serde_json` only; dev-dep `fpm-golden`): `catalog` (20 facts), `fact`/`matcher`/`model`/`outcome`, `engine` (hysteresis, hold time, cooldown, disabled/unavailable), `overrides` + `overrides_file`, `snapshot`, `loader` (strict parser) and the embedded `starter.rules.json`.
- **Split to meet the file rules:** the loader went from 406 to **311** lines by moving `parse_condition` and `is_fact_name` to `src/condition.rs` (100 lines, `pub(crate)` shared helpers). The C# exporter went from 412 lines to **257** (`RuleGoldenVectorExporterTests.cs`) + **51** (`.Matchers.cs`) + **160** (`.Overrides.cs`), and the 703-line `fpm-rules/engine.json` became `engine-sequences.json` (298), `engine-matchers.json` (240) and `engine-overrides-loader.json` (169) — every file under 400 lines again.
- **Oracle defect found and fixed:** the unknown-property vectors replaced `"cooldownSeconds": 3600,`, which the fixture rule does not contain, so the replace was a no-op. The C# loader **did** throw in the test but the exporter recorded `no error thrown`; the vector now uses the real `"cooldownSeconds": 60,` text and expects `unknown property`. `RuleGoldenTests` now also asserts the message contains `unknown property`.
- **Parity replay (the card's done-when):** added `rust/crates/rules/tests/golden.rs` (2 tests) that replays **all 13** vectors: `evaluate-sequence` (engine sequences with cooldown/hysteresis, any-rule, missing fact, disabled), `apply` (override moves threshold, unknown rule warns) and `parse` (unknown fact, ordering on a text fact, unknown property). Whole-number JSON floats are normalised so `85` and `85.0` compare equal. `tests/parity.rs` keeps direct unit tests for the same behaviour; it had referenced the deleted `engine.json` and a removed `threshold` field, so it was rewritten against the split files and public API.
- **Commands and results:**
  - `FPM_EXPORT_GOLDEN=1 dotnet test ... --filter "FullyQualifiedName~RuleGoldenVectorExporterTests"` → 3 passed; normal rerun with `~RuleGolden` → **16 passed, 0 failed**.
  - C# build `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` → **0 warnings / 0 errors**; full suite → **1247 passed, 0 failed**.
  - `cargo fmt --check` (workspace) → exit 0; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` → exit 0; `cargo test -p fpm-rules -p fpm-golden --locked` → 2 golden + 12 parity passed.
  - `cargo test --workspace --locked` → first run had one flaky vendored failure (`mdm-engine` `the_other_family_is_asked_once_without_retries`); full rerun exit 0.
  - `python tools/rust-no-network-test.py` → L35 OK, 7 guarded crates; `repo-audit.py` → 0 errors / 290 warnings; `ignore-check.py` → 0 problems.
  - Line counts rechecked: all rules sources ≤ 311, golden test 228, C# test files ≤ 257, golden JSON ≤ 298.
- **Config/docs updated:** `ci.yml` fmt list and golden-diff `cargo test` include `-p fpm-rules -p fpm-settings`; `contracts/golden/README.md` lists the three new behaviour files; `docs/dev/CRATES.md` marks the crate.
- **Not checked:** GitHub CI run for this commit; `cargo deny`/`cargo audit`/gitleaks/SBOM not rerun; no Rust binary consumes `fpm-rules` yet; no UI, installer or live app run.

### V10-R1-04 — fpm-i18n (2026-12-22) — DONE

- **Scope (card):** load `data/i18n/*.json` (made by `tools/resx-to-json.py`), English fallback, RTL flag; done when there is a key-parity report and a live switch test.
- **Implementation:** `rust/crates/i18n` (`fpm-i18n`, `#![forbid(unsafe_code)]`, workspace lints, dep `serde_json` only): `Catalog` (`add_json`, `add_file`, `add_directory`, `get`, `text`, `format`/`format_in`, `set_language`, `language`, `right_to_left`, `languages`, `parity`), `LocalizedStrings` (`language`, `right_to_left`, `direction`), `Direction` + `direction_for` + `is_right_to_left`, `Error` and `KeyParity` (per-language total/translated/missing/extra + `summary()`). The shipped `en`/`ur` catalogs are embedded with `include_str!`; `add_directory` loads `data/i18n/*.json` at runtime for new languages. A missing or empty key falls back to English, then to the key itself (C# `AppLocalization.Get`). Placeholders use `{0}`/`{1}`; a missing argument stays visible. Full tags resolve by primary subtag (`ur-PK` → `ur`); a language with no catalog resolves to English. RTL covers Urdu, Sindhi, Arabic, Persian, Pashto, Uyghur, Hebrew and any `Arab`/`Hebr`/`Thaa`/`Nkoo` script subtag (`pa-Arab`).
- **Key-parity report:** `Catalog::parity()` plus `cargo test -p fpm-i18n --test parity -- --nocapture`, which prints `ur: 26/1270 strings (2%), 0 keys not in English`. Recorded in `docs/dev/I18N_PARITY.md`: English **1270** keys (the 1272 `data` entries in `Strings.resx` include two non-string entries the converter skips), Urdu **26** translated, **1244** missing, **0** extra. The test fails if a language adds a key English does not have.
- **Live switch test:** `live_switch_changes_every_lookup_without_a_restart` (English → Urdu → English, including an English-only key falling back while Urdu is active), `full_urdu_tag_resolves_to_urdu`, `language_without_a_catalog_falls_back_to_english` and `placeholders_are_replaced`.
- **Conflict with a concurrent session:** that session had written a different public API for the same crate (`I18nCatalog`, `error.rs`, `locale.rs`, `tests/switch.rs`) which did not compile (missing `PathBuf` import, missing catalog types). One consistent design was kept; `error.rs`, `locale.rs` and `switch.rs` were removed and their RTL cases (`pa-Arab`) and live-switch expectations were folded into the kept tests.
- **Commands and results:**
  - `cargo test -p fpm-i18n` → **13 catalog/switch + 3 parity = 16 passed, 0 failed**; `cargo test -p fpm-i18n --test parity -- --nocapture` prints the report.
  - `cargo fmt --check` (workspace) → exit 0; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` → exit 0; `cargo test --workspace --locked` → exit 0.
  - Line counts: `catalog.rs` 337, `direction.rs` 57, `lib.rs` 44, `parity.rs` 41, tests 147/86 — all under 400.
- **Config/docs updated:** CI fmt list includes `-p fpm-i18n`; `docs/dev/CRATES.md` lists the crate; `docs/dev/I18N_PARITY.md` added; `CHANGELOG.md` and `AGENT_STATE.md` updated.
- **Not checked:** no Rust UI consumes the crate, so the live switch and RTL mirroring are proven by tests only (no screenshot set; no shaping test against a UI toolkit); only `en` and `ur` catalogs exist (no Hindi/Sindhi files yet); `cargo deny`/`audit`/gitleaks/SBOM and GitHub CI not run for this commit.

### V10-R1-04 — fpm-i18n (2026-12-22) — DONE

- **Scope (card):** load `data/i18n/*.json` (from `tools/resx-to-json.py`), English fallback, RTL flag; done when key-parity report and live switch test pass.
- **Implementation:** `rust/crates/i18n` (`fpm-i18n`, `#![forbid(unsafe_code)]`, workspace lints, dep `serde_json` only): `Catalog` (`add_json`/`add_file`/`add_directory`, `get` with English fallback, `text`, `format`/`format_in` with `{0}`/`{1}` placeholders, `set_language` live switch returning `LocalizedStrings { language, right_to_left, direction }`, `right_to_left`, `languages`, `parity`), `Error` (`Io`/`InvalidJson`/`NotTextMap`), `Direction` (`LeftToRight`/`RightToLeft`), `direction_for`/`primary_subtag`/`is_right_to_left`, `KeyParity` (`total`/`translated`/`missing`/`extra`/`percent`/`summary`). RTL set from `fpm-i18n-rtl-fonts`: `ur`/`sd`/`ar`/`fa`/`ps`/`pa-Arab`; `hi`/`en` LTR. `en.json` and `ur.json` embedded via `include_str!`; `embedded_catalog()` test helper loads both. `data/i18n/` has `en` (1,272 strings) and `ur` (26 strings).
- **Parity report (the card's done-when):** `Catalog::parity()` returns `Vec<KeyParity>`; Urdu: `total=1272`, `translated=26`, `missing=1246`, `extra=[]` (2%), all 26 Urdu keys exist in English.
- **Live switch test (the card's done-when):** `set_language("ur")` changes `get("Home")` from `"Home"` to `"ہوم"` and `right_to_left` from `false` to `true`; `set_language("en")` restores; unknown tag falls back to English; missing key returns the key itself; invalid JSON / non-text-map rejected.
- **Commands and results:**
  - `cargo fmt -p fpm-i18n -- --check` → exit 0
  - `cargo clippy -p fpm-i18n --all-targets --locked -- -D warnings` → exit 0
  - `cargo test -p fpm-i18n --locked` → **16 passed, 0 failed** (0 unit + 13 catalog + 3 parity)
  - `cargo test --workspace --locked` → workspace still green
- **Config/docs updated:** CHANGELOG.md `[Unreleased]` entry; AGENT_STATE.md current-position entry.
- **Not checked:** Rust UI consuming `fpm-i18n`, live RTL layout audit (360/640/1280), Hindi/Sindhi catalogs, `cargo deny`/`cargo audit`/gitleaks/SBOM rerun, GitHub CI run for this commit.

### V10-R1-05 — fpm-diag (2026-12-22) — DONE

- **Scope (card):** panic hook with local redacted report; watchdog. Done when a planted panic writes a redacted file.
- **Implementation:** `rust/crates/diag` (`fpm-diag`, dep `fpm-core` only, `#![forbid(unsafe_code)]`, workspace lints):
  - `CrashReport` (source, message, optional location/backtrace, cause list) with `format_report`, `write_report`, `write_report_with_context` and `watchdog_report()`. Text follows the C# `CrashReportFormatter` report (header, UTC timestamp, source, OS, runtime, message, location, `--- Cause N ---` blocks capped at `MAX_CAUSES = 6`, backtrace). Every text passes through `fpm_core::redact_text` first, so user names become `%USERPROFILE%` / `$HOME`. Files are `crash-YYYYMMDD-HHMMSS-mmm.txt`; a second crash in the same millisecond gets `-1`, `-2` instead of overwriting.
  - `install_panic_hook(folder)`, `set_report_folder`, `report_folder`: one process-wide hook writes the redacted report, then runs the previous hook so the panic still reaches stderr. A failing write is ignored so the hook cannot recurse.
  - `Watchdog` (`start`, `start_with_defaults`, `heartbeat`, `stall_count`, `last_stall_ms`, `threshold`, `poll_interval`, `stop`; `Drop` stops and joins): 2 s threshold and 500 ms poll as in C# `UiThreadWatchdog`; one `Stall` per missing heartbeat gap, cleared by the next heartbeat; background thread wakes on a condition variable so `stop` is immediate.
  - `timestamp` module: UTC formatting and file stamps without a calendar dependency.
- **Commands and results:**
  - `cargo test -p fpm-diag` → **12 passed, 0 failed** (2 timestamp, 1 planted panic in its own test binary: one redacted `crash-*.txt`, no user name, and a second panic adds a second file, 5 report, 4 watchdog).
  - `cargo clippy -p fpm-diag --all-targets -- -D warnings` → exit 0; `cargo fmt --check` (workspace) → exit 0; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` → exit 0.
  - `cargo test --workspace --locked` → one flaky vendored failure (`mdm-engine` e2e `a_silent_connection_does_not_hold_the_end`); `cargo test -p mdm-engine --test e2e --locked` alone → **121 passed, 0 failed**.
  - `python tools/rust-no-network-test.py` → L35 OK, **9 guarded crates** incl. `fpm-diag`. Line counts: 32–183 per file, all under 400.
- **Concurrent session:** it had started `fpm-diag` with a different design (`PanicHook` handle, mpsc watchdog that re-reports on every interval, `I18nError`-style error type). One design was kept (C#-matching: one report per stall, hook re-installable), incompatible helpers were removed, and clippy items were fixed.
- **Config/docs updated:** CI fmt list includes `-p fpm-diag`; `docs/dev/CRATES.md`, `CHANGELOG.md`, `AGENT_STATE.md`.
- **Not checked:** no Rust app shell calls `install_panic_hook` or starts `Watchdog` yet, so the file write is proven by a test panic and not by a running app; no OS version string from Win32 (reports `windows x86_64`); `cargo deny`/`audit`/gitleaks/SBOM and GitHub CI not run for this commit.

### V10-R1-05 — fpm-diag (2026-12-22) — DONE

- **Scope (card):** panic hook with local redacted report; watchdog; done when a planted panic writes a redacted file.
- **Implementation:** `rust/crates/diag` (`fpm-diag`, `#![forbid(unsafe_code)]`, workspace lints, deps `fpm-core`/`serde`/`serde_json` only):
  - Panic hook: `install_panic_hook(folder)` writes a redacted `crash-YYYYMMDD-HHMMSS-mmm.txt` on every panic (paths/user names redacted via `fpm_core::redact_text`, backtrace captured, previous hook still runs); `set_report_folder`/`report_folder` configure the output directory. Safe to call more than once (installs once).
  - Report model: `CrashReport` (`source`, `message`, `location`, `backtrace`, `causes`), `format_report` (redacted text), `write_report`/`write_report_with_context` (never overwrites — numeric suffix on same-millisecond collisions), `watchdog_report`.
  - Watchdog: `Watchdog::start(threshold, interval, callback)` / `start_with_defaults` (2 s/500 ms C# defaults), `heartbeat`, `stall_count`, `last_stall_ms`, `stop`, `threshold`, `poll_interval`, `Stall { millis }`. One stall per missing gap; clean shutdown writes nothing.
- **Done-when:** `tests/panic_hook.rs::planted_panic_writes_a_redacted_report` — a planted panic produces exactly one redacted report file (user name `farmanullah` → `%USERPROFILE%`, path redacted).
- **Commands and results:**
  - `cargo test -p fpm-diag` → **12 passed, 0 failed** (2 timestamp unit + 1 panic_hook + 5 report + 4 watchdog)
  - `cargo test --workspace --locked` → workspace green
  - `cargo fmt -p fpm-diag -- --check` → exit 0
  - `cargo clippy -p fpm-diag --all-targets --locked -- -D warnings` → exit 0
  - Line counts: `panic_hook.rs` 88, `report.rs` 142, `watchdog.rs` 179, `timestamp.rs` 90, `error.rs` 48, `lib.rs` 32 — all under 400; `src/lib.rs` 32 under 200.
- **Config/docs updated:** CHANGELOG.md `[Unreleased]` entry; AGENT_STATE.md current-position entry; `ci.yml` fmt list already includes `-p fpm-diag`; `ci.yml` clippy uses `--workspace` (covers `fpm-diag`).
- **Not checked:** no Rust app shell installs the hook yet (proven by tests only); watchdog writes no report on stall (callback-only API — the callback could call `write_report`); `cargo deny`/`audit`/gitleaks/SBOM rerun; GitHub CI run for this commit.

## 2026-12-22 — V10-R0-01 complete (rust-anything and port notes)

| Step | Evidence | Result |
|---|---|---|
| Skill check | `cloud_read_skill rust-anything` → not found in FreeBuff account; followed `docs/readiness/skills/fpm-rust-anything.md` | used the repo skill; output is advice, never overrides §10 |
| C# inventory (real tree 2026-12-22) | `find app/src -name "*.cs" -type f \| wc -l` → 803; `find app/src -name "*.cs" -type f -exec wc -l {} +` → 24,376 lines; 3 test files / ~162 lines; `rg -l "DllImport" app/src` → 20 files; `find app/src -name "*.cs" \| xargs grep -l "Registry"` → 50 files; COM grep `CoCreateInstance\|IMMDevice\|IAudioSessionManager` → 0 on disk | real counts recorded; plan's 98.4k/708/941 from 2026-12-21 shallow clone does not match on-disk tree (unverified if tree is subset) |
| Rust inventory (real tree 2026-12-22) | `cargo check --workspace --locked` exit 0; `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver` green; 20 workspace crates in `Cargo.lock` (18 FPM-own + 2 vendored `mdm-engine`/`mdm-labserver`); `fpm-ui` 10 tests green | existing Rust is functional; `fpm-core`/`fpm-rules`/`fpm-settings`/`fpm-i18n`/`fpm-diag`/`fpm-ui` (partial) already ported |
| `fpm-app-shell` skeleton | on disk: `app.rs`, `theme.rs`, `window.rs` (egui-based) but **not compiled**; `Cargo.toml`/`lib.rs` are placeholders with no modules, no eframe deps | workspace stays green; skeleton left untouched until UI toolkit decision is implemented |
| Crate plan written | `docs/dev/RUST_PORT_NOTES.md`: 17 crates in port order (fpm-win → core → rules/settings/i18n/diag → cleanup → system → sensors → audio → debloat-win → adb → helper → ui → app → features → update), dependency graph, vector plan, risks, owner questions | no code; follows `fpm-rust-anything.md` §1–§8 |
| Gates | `cargo fmt --check` clean; `cargo clippy --workspace --all-targets --locked -- -D warnings` clean; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver` green; workspace build clean | 0 warnings / 0 errors / tests green |

**Not checked:** live GitHub state (V10-01); exact C# test names/counts per project (V10-R0-02/V10-00); UAD licence text (V10-03/V10-LIC-01); Inno Setup installability (V10-03); `cargo deny`/`cargo audit` rerun (V10-02); whether on-disk C# tree is the full repo (V10-00); COM audio interfaces in C# Audio files (V10-R4-01); UIA audit (no UI yet); 40 Hz display timing (panel now 60 Hz per V10-R0-04).

**Next card: V10-00** (doc truth fixes), then V10-LIC-01 (UAD GPL-3.0-only), then V10-01, V10-02, V10-RF-01.

## 2026-12-22 — Plan audit, doc truth fixes, fpm-ui tokens, Tauri shell scaffold (V10-00 + V10-R1-06 partial)

| Step | Evidence | Result |
|---|---|---|
| Plan check | `diff FPM_Master_Plan_v10.md "New Prompts/FPM_Master_Plan_v10.md"` after sync; §28 C1–C11 checked; `python tools/registry-check.py --repo .` → `OK 64 features, 5 core`; catalog validates with jsonschema; `en.json` 1270 / `ur.json` 26; `git ls-files` has no `uad_lists.json` | `docs/readiness/V10_PLAN_AUDIT.md` written; §18 Q-V10-01 (Tauri 2 + WebView2) and §19 current position updated in root and `New Prompts/` copies |
| Mistakes fixed | `.gitignore` restored from HEAD (169 lines; earlier agent had cut it to 2); RUST_PORT_NOTES counts corrected: 805 `.cs` / 107,366 lines (653 src + 152 test files), 971 `[Fact]`/`[Theory]`, 1247 tests pass, registry 27 files; duplicate FEATURE_AUDIT §4 removed and email line fixed; AGENTS.md invented placeholder text removed; ORDER.md duplicate §8 / v10.3 / branch-tag-email-gates fixed | docs tests: `python tools/repo-audit.py` 0 errors / 290 warnings; `python tools/ignore-check.py` 0 problems; `git diff --check` clean |
| fpm-ui | `rust/crates/ui/src/design.rs` strict parser of `data/design/tokens.json` (now tracked) with unknown-field, schema, colour and range checks plus WCAG AA contrast gate; `Tokens::solar_gold()`; `MotionKit`; tests 10 → **15** | `cargo test -p fpm-ui` 15 passed / 0 failed; `cargo clippy -p fpm-ui --all-targets --locked -- -D warnings` exit 0; `cargo fmt --check` exit 0 |
| fpm-app-shell | replaced the uncompiled egui skeleton with a **Tauri 2.13.1** app (`tauri-build 2.8.1`, `rustc` dep from registry, `app/src/PCManager/Assets/fpm.ico` copied to `icons/icon.ico`): custom title bar, Minimize/Maximize/Close named buttons, token-driven Light/Dark/System, reduce-motion checkbox, CSP `default-src 'self'`; `tauri.conf.json`, `build.rs`, `src/main.rs`, `ui/{index.html,style.css,main.js}` | `cargo check -p fpm-app-shell` exit 0; `cargo build -p fpm-app-shell` exit 0 (binary 12.5 MB debug); `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` exit 0; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` 59 suites, 198 passed, 0 failed; L35 11 guarded crates OK |
| Live window probe | `artifacts/uia-shell-probe.ps1` (ad-hoc, not the full card audit): process window title `FPM`, handle non-zero, 27 UIA elements with names `Minimize`, `Maximize`, `Close`, `Light`, `Dark`, `System`, `Reduce motion`, `Appearance`; process stopped after probe | window opens, rendered web content exposes named buttons; output in `artifacts/v10-r1-06-uia-probe.txt` (git-ignored) |
| C# oracle | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test ... --no-build -nodeReuse:false` | build 0 warnings / 0 errors; tests 1247 passed / 0 failed |
| Skills / agents | `docs/readiness/skills/` has 29 files incl. the 10 v10 Rust skills; cloud account library full (50 unrelated skills); the session exposes only `researcher-web` | skills read from repo per plan §20; no coding sub-agent available |

**Not checked:** full `tools/audit-*-uia.ps1` Light/Dark at 360/640/1280 for the Tauri shell (ad-hoc probe only, no theme/width matrix, no keyboard walk, no reduced-motion matrix); running app interactive checks (theme click, window button clicks); `cargo deny check` / `cargo audit` / `gitleaks` rerun for the new Tauri dependency set; GitHub CI run for this commit; `cargo build --release` of the shell; clean machine.

## 2026-12-22 — V10-R1-06 DONE: shell UIA audit Light/Dark at 360/640/1280

| Check | Command / evidence | Result |
|---|---|---|
| Audit script | `tools/audit-shell-uia.ps1` (new, tracked; DPI-scaled widths via `GetDpiForWindow`, required named controls, unnamed visible focusables, element bounds, theme pressed state, sampled background brightness, reduced-motion toggle, title-bar buttons) | script runs against `rust/target/debug/fpm-app-shell.exe` |
| Light/Dark × widths | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-uia.ps1` | **6/6 PASS**: Light 360/640/1280 (width measured 360/640/1280 dip, brightness 250), Dark 360/640/1280 (brightness 18); every row required=True, unnamed=0, outOfBounds=0, themeState=On, responsive=True |
| Reduced motion | same audit | `Reduce motion` checkbox Off→On→Off PASS |
| Title bar | same audit | Maximize → IsZoomed True; Maximize again → restored width 1280 dip; Close → process exited = PASS |

Evidence: `artifacts/v10-r1-06-shell-uia.csv`, `artifacts/v10-r1-06-shell-uia.log` (git-ignored). **Not checked:** live colour/contrast inside the WebView (contrast gate is Rust tests on `data/design/tokens.json`), Urdu/RTL layout, high-contrast/forced-colours mode, keyboard walk (card V10-R1-07), Minimize button click (hides the window; not exercised), 40 Hz frame timing, release build/code-signing, GitHub CI for this commit.

## 2026-12-22 — V10-R1-07 DONE: navigation, command palette, keyboard routes

| Step | Evidence | Result |
|---|---|---|
| Page keys parity | new crate `rust/crates/nav` (`fpm-nav`, `forbid(unsafe_code)`, dep `serde` only): `PageKeys` (19 constants copied from `app/src/ViewModels/NavigationItem.cs`), `PAGES` rail order from `MainViewModel` (Debloat and Audio Guard `default_visible: false`, Settings/Feedback pinned), `normalize_key` (`memory` → `process`) | `cargo test -p fpm-nav --locked` **13 passed / 0 failed** (`tests/nav.rs`: key list equals C# list, rail/hidden/pinned, palette filter + ranking mirrors C# `CommandPaletteTests`, selection clamp, history mirrors C# `NavigationHistoryTests`, help covers all 18 topics + fallback, shortcut catalog + `route_key`) |
| Palette, history, help, shortcuts | `palette.rs` (only real shell commands: navigation entries in C# order + Keyboard shortcuts; Debloat/Audio Guard entries only when gate enabled), `history.rs`, `help.rs` (C# `HelpCatalog` text), `shortcuts.rs` (C# catalog + C# `MainWindow` key map) | `cargo clippy -p fpm-nav --all-targets --locked -- -D warnings` exit 0 |
| Shell UI | `fpm-app-shell`: `shell_data` command returns pages/palette/shortcuts/help; rail (200px, 84px at 640–959, compact bottom bar with Home/Protection/Storage/Apps + `All pages (Ctrl+K)` under 640), page header + refresh status + honest note, Back/Forward buttons, Ctrl+K palette (search input id `PaletteQuery`, listbox `Command palette results`, options named by title, no-results text `No command matches this search`, arrows/Enter/Esc), Ctrl+/ shortcuts sheet, F1 page help, F5 refresh, Ctrl+1..7, Ctrl+,, Alt+Left/Right, Esc; `browserAcceleratorKeys: false` so F5 reaches the page; focus ring uses text colour; JS split `core.js` 133 / `nav.js` 144 / `overlays.js` 277 / `main.js` 76 lines | `cargo build -p fpm-app-shell --locked` exit 0 |
| Keyboard audit | new `tools/audit-shell-keyboard-uia.ps1`: `powershell -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-keyboard-uia.ps1` | **38/38 PASS** (19 checks × Light and Dark): TabWalkMain 16 steps inside, 0 unnamed visible focusables, Ctrl+K open with focus on first option, filter finds `Navigate to Storage` and hides Home, no-results state, Esc closes, Arrows+Enter opens Storage, Ctrl+/ sheet + Esc, Ctrl+, Settings, Ctrl+1 Home, Ctrl+2 → Process (memory alias), Ctrl+7 ignored while Debloat hidden, Ctrl+6 Toolbox, Alt+Left → Process / Alt+Right → Toolbox, F1 help `AI Toolbox` + Esc, F5 `Last refresh: …` on Toolbox, TabWalk palette 8 steps, TabWalk shortcuts 8 steps, Close exits |
| R1-06 re-check | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-uia.ps1` | **6/6 Light/Dark × 360/640/1280 PASS**, Reduce motion PASS, TitleBar PASS |
| Rust gates | `cargo fmt --check`; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings`; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` | fmt exit 0; clippy exit 0; tests **62 suites, 211 passed, 0 failed** |
| L35 no-network | `python tools/rust-no-network-test.py` | **12 guarded crates OK** (adds `fpm-nav`) |
| Docs gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `git diff --check` | 0 errors / 291 warnings; 0 problems; clean (after deleting tauri-build generated `gen/`) |

**Not checked:** page features behind each route (later cards; the page body says they are not built), virtualised 10k-row scroll, scroll inertia/touch, scroll memory, sticky headers, shell strings not yet wired to `fpm-i18n` (R1-10), focus trap cycle inside overlays (Tab stays inside the window only), Urdu/RTL mirroring, forced colours/high contrast, 40 Hz animation timing, release build/signing, GitHub CI for this commit, C# build/tests not rerun (no C# change).

## V10-R1-08 — Feature registry and first-run chooser (DONE 2026-12-22)

| Item | Command / file | Result |
|---|---|---|
| Feature crate | `rust/crates/features` (`fpm-features`: `registry.rs`, `state.rs`, `tests/features.rs`) | 13 tests pass; embeds `data/features/registry.json` |
| Registry validation | `python tools/registry-check.py --repo .` | `OK 64 features, 5 core` |
| Rust tests | `cargo test -p fpm-features -p fpm-settings` | 13 + 8 tests pass |
| Leak test | `cargo test -p fpm-features leak` | red on planted Debloat page when both debloat features off; green after `palette_for`/`visible_pages` filter; all-disabled loop stays green |
| Upgrade test | `cargo test -p fpm-features upgrading_user` | C# legacy choices kept (`AudioGuardEnabled`, `WindowsDebloatEnabled`, `DownloadsVideosEnabled`, `UsageTrackingEnabled`), chooser skipped, legacy fields rewritten and re-read equal |
| Shell integration | `rust/crates/app-shell/src/shell.rs`, `src/main.rs`, `ui/{feature-rules.js,features.js,core.js,nav.js,overlays.js,main.js,index.html,style.css}` | `shell_data` + `save_features`; chooser overlay; Settings → Features; dependency confirm; hidden pages removed |
| Features UIA probe | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-features-uia.ps1` (isolated `FPM_DATA_DIR`) | **24/24 PASS**: chooser shown once, saved 64 choices, Minimal hides pages, toggle saves, relaunch no chooser, requirement on confirm/cancel, dependent off confirm + page hides + legacy field false, upgrading C# file keeps choices with no chooser |
| R1-06 audit re-check | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-uia.ps1` | **8/8 PASS** (Light/Dark × 360/640/1280, Reduce motion, TitleBar) |
| R1-07 audit re-check | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-keyboard-uia.ps1` | **38/38 PASS** |
| Rust gates | `cargo fmt --check`; workspace clippy (`--exclude mdm-engine --exclude mdm-labserver`, `-D warnings`); workspace tests (`--locked`) | fmt 0; clippy 0; tests **224 passed, 0 failed** |
| L35 no-network | `python tools/rust-no-network-test.py` | **13 guarded crates OK** (adds `fpm-features`) |
| Docs gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `git diff --check` | 0 errors / 291 warnings; 0 problems; clean (after deleting tauri-build generated `gen/`) |

**Not checked:** actual page bodies behind routes (later cards), visual screenshots of the chooser/confirm dialogs (UIA only), focus trap inside chooser/confirm dialogs, i18n wiring of new shell strings (R1-10), Urdu/RTL, forced colours, release build/signing, GitHub CI for this commit, C# build/tests not rerun (no C# change).

## V10-R1-09 — Appearance page (DONE 2026-12-22)

| Item | Command / file | Result |
|---|---|---|
| Settings schema | `rust/crates/settings/src/model.rs`, `tests/appearance_settings.rs` | 4 new tests pass: defaults, round trip (C#-compatible `Density` int, `MainWindow*`), C# density/missing fields, name/unknown handling |
| Theme + contrast logic | `rust/crates/ui/src/appearance.rs`, `theme.rs`, `tests/appearance.rs` | 9 new tests pass: `.fpmtheme` default/schema rules, every preset passes the gate, `#808080` fails with "Hard to read", font scale/density/window rules; `#![forbid(unsafe_code)]` kept |
| Shell + UI | `rust/crates/app-shell/src/{appearance.rs,shell.rs,main.rs}`, `ui/{appearance.js,core.js,main.js,nav.js,index.html,style.css}` | `appearance_json`, `check_accent`, `save_appearance`; live accent/density/font; window defaults applied at startup and saved on close when remembered; Appearance card on Settings; all JS files < 400 lines |
| Appearance UIA probe | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-appearance-uia.ps1` (isolated `FPM_DATA_DIR`) | **11/11 PASS**: card controls, default contrast 7.0:1, Ocean blue saved, Roomy Density 2, font scale 125, `#808080` blocked with "Hard to read: contrast ratio 3.8:1 is below 4.5:1." and file unchanged, `#005A9E` saved, window 1000x700 at 20,30 with remember true, Dark Theme 2, Reset to default restores Theme 3 / #F5A300 / Density 0 / 100% / 1100x720 centered |
| Screenshots | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/screenshot-shell-appearance.ps1` | 6 PNGs in `artifacts/v10-r1-09-appearance-{light,dark}-{360,640,1280}.png`; viewed light-1280, dark-1280, light-360, dark-640 (cards, controls and contrast readout visible); dark-360 and light-640 captured but not viewed |
| Earlier audits re-check | `tools/audit-shell-uia.ps1`; `tools/audit-shell-keyboard-uia.ps1`; `tools/audit-shell-features-uia.ps1` | R1-06 **8/8 PASS**; R1-07 **38/38 PASS**; R1-08 **24/24 PASS** |
| Rust gates | `cargo fmt --check`; workspace clippy (`--exclude mdm-engine --exclude mdm-labserver`, `-D warnings`); workspace tests (`--locked`) | fmt 0; clippy 0; tests **237 passed, 0 failed** |
| L35 no-network | `python tools/rust-no-network-test.py` | **13 guarded crates OK** |
| Docs gates | `python tools/registry-check.py --repo .`; `python tools/repo-audit.py`; `python tools/ignore-check.py`; `git diff --check` | OK 64 features / 5 core; 0 errors / 291 warnings; 0 problems; clean (after deleting tauri-build generated `gen/`) |

**Not checked:** startup restore of a saved window size/position/maximised state (code compiled; no probe launched a second window with saved bounds), remember-last bounds write on a real Close click (CloseRequested handler compiled; probes kill the process), corner radius/Icons/`.fpmtheme` import-export (v2.1), High-contrast palette, OS scaling beyond the 125% DPI of this PC, focus trap, i18n wiring of new strings (R1-10), Urdu/RTL, forced colours, release build/signing, GitHub CI for this commit, C# build/tests not rerun (no C# change).

## V10-R1-10 — Languages framework and wave 1 (DONE 2026-12-22)

| Item | Command / file | Result |
|---|---|---|
| Draft side files | `data/i18n/drafts/{ur,hi,sd}.json` | `"review": "draft"`; 83 strings each; every key exists in the 83-key shell English baseline; approved Urdu C# keys are not duplicated or overwritten |
| Catalogs | `data/i18n/{en,ur,hi,sd}.json`, `data/i18n/shell/en.json` | existing 1270-key English and 26 approved Urdu strings unchanged; empty approved Hindi/Sindhi catalogs; 83 shell keys (page titles/subtitles, labels, plural forms, draft notice) |
| i18n logic | `rust/crates/i18n/src/{catalog,draft,language,report,parity}.rs` | draft loader validates review tag/language/strings; `status` approved/draft/missing; `language_info`/`language_options`; `coverage_report`; `plural`/`plural_in`; `shell_strings`; English → draft → key fallback; all files < 400 lines |
| Tests | `cargo test -p fpm-i18n --locked` | **28 passed / 0 failed** (catalog 15, drafts 10, parity 3); plural forms in en/ur/hi/sd; shaping samples match the catalog |
| Shaping reference | `tests/i18n/shaping.json` | Urdu/Sindhi Perso-Arabic and Hindi Devanagari samples with ligatures/conjuncts/marks, Western digits and mixed Latin; test checks script range, digits and catalog values |
| Coverage report | `cargo test -p fpm-i18n --test parity -- --nocapture` | English 1353/1353 (100%, reviewed); Urdu 26 approved + 83 draft = 109/1353 (8%, needs review, 1244 English fallback); Hindi 83/1353 (6%, draft, needs review); Sindhi same. **Low coverage does not block v2.0.0.** |
| Shell data + save | `rust/crates/app-shell/src/{language.rs,shell.rs,main.rs}` | `shell_data.i18n` = active tag, RTL, needsReview, languages (tag/English name/native name/RTL/approved/draft/total/percent/needsReview), 83 resolved shell strings, coverage report; `set_language` validates a shipped tag, saves `Language`, returns fresh state |
| UI | `ui/{i18n.js,language.js,index.html,style.css,nav.js,main.js,core.js,features.js}` | Language card first on Settings; native names + "Draft translation" badges/status/banner; live switch without restart; `lang`/`dir=rtl`; logical spacing/borders; mirrored back/forward arrows; plural feature count; static labels/aria; all JS files < 400 lines |
| Fonts | `rust/crates/app-shell/ui/fonts/*.ttf`, `assets/fonts/PROVENANCE.md`, `assets/fonts/licenses/`, `docs/legal/ASSET_PROVENANCE.md` | Noto Nastaliq Urdu, Noto Naskh Arabic, Noto Sans Devanagari; Google Fonts OFL 1.1; source URLs and SHA-256 recorded; no Segoe UI for Urdu/Sindhi/Hindi |
| Language UIA probe | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-language-uia.ps1` (isolated `FPM_DATA_DIR`) | **24/24 PASS**: four language buttons; English approved status; Urdu live switch, draft banner/status, rail on right, persistence and restore after relaunch; Hindi LTR; Sindhi RTL; return to English removes draft banner |
| Screenshots | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/screenshot-shell-language.ps1` | 10 PNGs: `artifacts/v10-r1-10-language-ur-{light,dark}-{360,640,1280}.png`, `...-hi-light-{640,1280}.png`, `...-sd-light-{640,1280}.png`; viewed ur-light-360, ur-dark-640, ur-light-1280, hi-light-640 (Language card, native text, draft labels and mirrored rail/content visible) |
| Earlier audits re-check | `tools/audit-shell-uia.ps1`; `tools/audit-shell-keyboard-uia.ps1`; `tools/audit-shell-features-uia.ps1`; `tools/audit-shell-appearance-uia.ps1` | R1-06 **8/8 PASS**; R1-07 **38/38 PASS**; R1-08 **24/24 PASS**; R1-09 **11/11 PASS** |
| Rust gates | `cargo fmt --check`; workspace clippy (`--exclude mdm-engine --exclude mdm-labserver`, `-D warnings`); workspace tests (`--locked`) | fmt 0; clippy 0; tests **249 passed / 0 failed (68 suites)** |
| L35 no-network | `python tools/rust-no-network-test.py` | **13 guarded crates OK** (`fpm-i18n` included) |
| Docs gates | `python tools/registry-check.py --repo .`; `python tools/repo-audit.py`; `python tools/ignore-check.py`; `git diff --check` | OK 64 features / 5 core; 0 errors / 291 warnings; 0 problems; clean (after deleting tauri-build generated `gen/`) |

**Not checked:** native-speaker approval of the 249 draft strings (all remain labelled); dynamic strings outside the 83 shell keys (command palette, help text, feature descriptions and preset names) still fall back to English, so they are not translated yet; shaping has screenshot evidence but no automated glyph-level assertion; Urdu Nastaliq line-height at every DPI, Windows high contrast/forced colours, other OS scales; C# build/tests not rerun (no C# change); GitHub CI for this commit; push (not asked). **Next card:** V10-R1-11.

## V10-R1-11 — Plain-language pass (DONE 2026-12-23)

| Item | Command / file | Result |
|---|---|---|
| Owner approval | `docs/readiness/V10_R1_11_PLAIN_LANGUAGE_REVIEW.md` | Owner approved all 65 proposed English changes (30 Group A + 35 Group B) on 2026-12-23 |
| English catalogs | `data/i18n/en.json` (64 values), `data/i18n/shell/en.json` (`Page_debloat`) | All 65 approved values applied; 1,270 English keys and 83 shell keys unchanged; no extra values changed; two Group A strings (`Ui_04cb7be502`, `Ui_ad798bd54f`) use `Windows extras` for Group B consistency |
| Registry and Rust labels | `data/features/registry.json`; `rust/crates/nav/src/{keys,help,palette,shortcuts}.rs`; `rust/crates/{nav,features}/tests/*.rs` | Three titles updated (`Windows extras`, `Android extras`, `Update Windows extras lists`); palette/help/status descriptions aligned; internal IDs and page key `debloat` preserved |
| Translations and drafts | `data/i18n/ur.json`; `data/i18n/drafts/{ur,hi,sd}.json`; `rust/crates/i18n/src/lib.rs`, `tests/{drafts,parity}.rs` | Old approved Urdu `Debloat` removed; Urdu now 25 approved + 84 drafts; `hi`/`sd` 83 drafts; `Page_debloat` drafts updated in `ur`/`hi`/`sd`; tests assert old approved label is absent and draft resolves |
| Rust shell probes | `tools/audit-shell-features-uia.ps1`; `tools/audit-shell-keyboard-uia.ps1`; `tools/audit-shell-uia.ps1`; `tools/audit-shell-appearance-uia.ps1`; `tools/audit-shell-language-uia.ps1` | R1-08 **24/24 PASS** (labels updated); R1-07 **38/38 PASS** (labels updated); R1-06 **8/8 PASS**; R1-09 **11/11 PASS**; R1-10 **24/24 PASS** |
| Rust gates | `cargo fmt --check`; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings`; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` | fmt 0; clippy 0; tests **249 passed / 0 failed (68 suites)** |
| L35 no-network | `python tools/rust-no-network-test.py` | **13 guarded crates OK** |
| Docs gates | `python tools/registry-check.py --repo .`; `python tools/repo-audit.py`; `python tools/ignore-check.py`; `git diff --check` | OK 64 features / 5 core; 0 errors / 291 warnings; 0 problems; clean (after deleting generated `rust/crates/app-shell/gen/`) |

**Not checked:** native-speaker approval of the changed Urdu/Hindi/Sindhi draft translations (all remain labelled as drafts); locales outside wave 1; C# build/tests (no C# change; C# `main` stays the oracle); fresh visual screenshots of the renamed English labels; Windows high contrast/forced colours and other DPI scales; GitHub CI for this commit; push (not asked). **Next card:** V10-R2-01 (SafetyGuard).

## V10-R2-01 — SafetyGuard (DONE 2026-12-23)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `app/src/Services/Cleanup/SafetyGuard.cs`, `app/tests/PCManager.Tests/SafetyGuardTests.cs` | 11 guard facts and all deny tables/order/reason strings captured; found FPM's own `%LOCALAPPDATA%\FPM` folder was missing from `BuildDeniedSubtrees` (only legacy `FarmanullahPCManager` was listed) |
| Oracle security fix | `SafetyGuard.cs` (`BuildDeniedSubtrees`), `SafetyGuardTests.cs` (`Refuses_the_apps_own_data_and_legacy_folders`) | Denies both `AppInfo.DataFolderName` (`FPM`) and `AppInfo.LegacyDataFolderName` (`FarmanullahPCManager`); applied on branch `rust-port` only, not `main` (C# bug/security fix, no push/merge) |
| Golden exporter | `app/tests/PCManager.Tests/SafetyGuardGoldenVectorExporterTests.cs`; `contracts/golden/fpm-cleanup/safety-guard.json` | **15 vectors** covering all 11 C# facts; tokens resolve environment paths; `FPM_EXPORT_GOLDEN=1` run leaves file SHA-256 `8CC9FFC6C3518F6E6C57F4AA10E4AF385F3531B9C15C9EF4857CB1806090F254` unchanged; file 259 lines (< 400) |
| C# build/tests | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | Build **0 warnings / 0 errors**; tests **1249 passed / 0 failed**; SafetyGuard filter 11/11; exporter 1/1 |
| Data table | `data/cleanup/safety.json` (schemaVersion 1), `data/cleanup/safety.schema.json`, `.gitignore` | Deny lists match C# exactly: 21 denied subtrees (includes `{LOCAL_APPDATA}\FPM` and `{LOCAL_APPDATA}\FarmanullahPCManager`), 8 denied exact paths, 8 named allowed targets, 22 denied segment names, 11 denied name fragments; `{TOKEN}` placeholders; `data/cleanup/*.json` tracked |
| Rust crate | `rust/crates/cleanup/src/{lib,error,roots,tables,safety,windows_path}.rs` | `fpm-cleanup` with `#![forbid(unsafe_code)]`, `Error` (`EnvironmentMissing`, `InvalidEnvironment`, `InvalidJson`, `InvalidSafetyData`), `SafetyGuard<W: Whitelist = NoWhitelist>` (`new`, `evaluate`, `evaluate_root`, `is_whitelisted`), `SafetyVerdict`, `Whitelist`, `NoWhitelist`; all public items documented; all files < 400 lines |
| Rust logic | `safety.rs`, `windows_path.rs`, `tables.rs` | Deny order and nine reason strings copied verbatim; table parser is strict (`deny_unknown_fields`, schema 1, non-empty, lowercase, unique); canonicaliser resolves `.`/`..` and relative paths, strips `\\?\`, unifies `/`, trims trailing dots/spaces, refuses control/NUL, ADS colons, wildcards, UNC/device paths and 8.3 `~digit` names; reparse check walks full path up to matched root using `FILE_ATTRIBUTE_REPARSE_POINT`; internal IDs/page keys untouched (no UI this card) |
| Unit + property tests | `cargo test -p fpm-cleanup --locked` | **22 unit + 1 golden = 23 passed / 0 failed**; exact reasons, every table entry, whitelist precedence, app/legacy data folders, UTF-16 length, real NTFS junction via `mklink /J`; property tests for random paths + `..`, `\\?\`, case, trailing dots/spaces, 8.3, ADS, UNC, forward slashes |
| Golden replay | `rust/crates/cleanup/tests/golden.rs` (uses `fpm_golden::load_golden_dir`) | All **15/15** `fpm-cleanup` vectors match `{allowed, reason}` with environment-token resolution and exporter-equivalent whitelist |
| Rust gates | `cargo fmt --check` (FPM crates incl. `fpm-cleanup`); `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings`; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` | fmt 0; clippy 0; workspace tests **272 passed / 0 failed (71 suites)**; `Cargo.lock` only gains workspace package `fpm-cleanup` (proptest/tempfile already locked) |
| L35 + unsafe + docs | `python tools/unsafe-check.py --root .`; `python tools/rust-no-network-test.py`; `python tools/registry-check.py --repo .`; `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python -m unittest discover -s tools/tests`; `git diff --check` | unsafe 0 errors / 11 vendored warnings; L35 **14 guarded crates OK**; registry 64 features / 5 core; repo-audit 0 errors / 292 warnings; ignore-check 0 problems; tool tests 34/34; diff check clean (after removing generated `rust/crates/app-shell/gen/`) |
| CI/docs wiring | `.github/workflows/ci.yml`, `.github/workflows/ci-rust-port.yml`, `docs/dev/CRATES.md`, `contracts/golden/README.md`, `CHANGELOG.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md` | `fpm-cleanup` added to fmt list, golden-diff test list and golden README (15 vectors); crate row and handoff docs updated |

**Not checked:** `cargo deny check` and `cargo audit` were run and **fail** on the pre-existing advisory RUSTSEC-2026-0709 (`rquickjs-sys 0.14.0` vendored under `mdm-engine`; deny bans/licenses/sources ok; audit also warns `chrono` 0.4.46 unmaintained) — unrelated to `fpm-cleanup`, not fixed in this card; no cleanup scanner/plan/executor/UI yet (R2-02/03), so no page UIA or screenshot; the C# oracle fix exists only in this branch's working tree, not on `main`; GitHub CI for this commit; push (not asked). **Next card:** V10-R2-02 (Scanner and rules).
## V10-R2-02 — Scanner and rules (DONE 2026-12-24)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `app/src/Services/Cleanup/CleanupRuleCatalog.cs`, `CleanupCatalogEnvironment.cs`, `app/src/Core/Models/CleanupEngineModels.cs`, `app/src/Services/Cleanup/CleanupScanner.cs`, `CleanupByteFormatter.cs`, `CleanupProfiles.cs`, `CleanupGroups.cs`, `CleanupHealthHandoff.cs`, `CleanupElevatedTargets.cs` | Catalog rules, discovery roots/probes, evidence strings, scanner limits and selection, review helpers and elevated targets captured |
| C# oracle fixture injection | `CleanupRuleCatalog.cs`, `CleanupCatalogEnvironment.cs`, `app/src/Services/Properties/AssemblyInfo.cs` (`InternalsVisibleTo("PCManager.Tests")`) | Catalog roots, probes and elevated targets go through the injected environment; default production path unchanged; C# test `Production_catalog_elevated_roots_match_the_elevated_helper_targets` proves production roots equal `ElevatedCleanTargets` |
| Shared rule data | `data/cleanup/rules.json` (schema 1), `data/cleanup/rules.schema.json`, embedded with `include_str!` and validated on load | Rule ids, categories, tiers, confidence, ages, extensions, discovery configuration; invalid data fails closed |
| Golden exporters + vectors | `CleanupCatalogGoldenVectorExporterTests.cs`, `CleanupScannerGoldenVectorExporterTests.cs`, `CleanupCatalogTests.cs`, `CleanupScannerTests.cs`, `CleanupLogicTests.cs`, `CleanupByteFormatterTests.cs`; `contracts/golden/fpm-cleanup/*.json` | **13 files / 34 vectors**: safety-guard 15, rule-catalog empty/browsers-ai/dev-probable 3, scanner-measure 3, scanner-scan 1, byte-formatter 1, cleanup-profiles 2, cleanup-modes 1, cleanup-groups 2, cleanup-health 2, cleanup-text 3, elevated-targets 1; all files < 400 lines, LF, one trailing newline |
| Rust catalog + discovery | `rust/crates/cleanup/src/{catalog,validate,discovery,environment}.rs` | `RuleCatalog` (`from_environment`, `from_rules`, `build`), `CatalogRoots`, `FsProbe`, `ProcessFs`; browser/developer/AI discovery mirrors C# evidence strings and notes; sibling folders sorted case-insensitively |
| Rust scanner + probes | `rust/crates/cleanup/src/{scanner,probes}.rs`; `rust/crates/win/src/{system,lib}.rs` | `measure`, `measure_at`, `scan`, `scan_at`, `scan_system`; 250,000 files per root, 5,000 top-level subfolders, reparse/system skips, minimum age, extensions, whitelist, Recycle Bin row; `WindowsRecycleBinProbe` (`SHQueryRecycleBinW`) and `WindowsProcessProbe` (`ToolHelp`) via `fpm-win` with fail-closed fallbacks |
| Rust review helpers | `rust/crates/cleanup/src/{format,profiles,groups,health,text,elevated}.rs` | Byte/delta formatter, profiles/modes, groups/summaries, Health requests/stages, candidate/result/outcome/drive text, elevated targets; local dates via `fpm-win` with UTC fallback |
| Rust replay + tests | `rust/crates/cleanup/tests/{golden,behaviours,behaviour_review,behaviour_scan,golden_coverage,parity,review_health_targets,review_modes_groups,scanner_rules}.rs` + `common`/`review_common` | **38 unit + 25 integration = 63 passed / 0 failed**; golden vector replay, golden coverage check, temp-dir parity tests for catalog/scan/whitelist/missing roots |
| Storage page UI | `rust/crates/app-shell/src/cleanup.rs`, `main.rs` (`cleanup_scan`); `ui/index.html`, `ui/cleanup.js`, `ui/nav.js`, `ui/style.css` | **Cleanup scan** card on Storage only: read-only scan button, named result rows (tier, confidence, size, details, paths, safety/rebuild text), notes, empty/Unavailable states; no delete action because removal is not built yet |
| UIA audit | `tools/audit-shell-cleanup-uia.ps1`; `artifacts/v10-r2-02-cleanup-uia.csv` | **14/14 PASS**; real scan found 13 rows, 4.68 GB found, 3.77 GB selected; list items 13 match status count; rows have accessible names; no Delete/Remove button |
| C# build/tests | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | Build **0 warnings / 0 errors**; tests **1280 passed / 0 failed** (cleanup filter 131/131 earlier in the card) |
| Rust workspace gates | `cargo fmt --all -- --check`; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings`; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` | fmt 0; clippy 0; workspace tests **318 passed / 0 failed (79 suites)** |
| L35 + audits | `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py`; `python tools/registry-check.py --repo .`; `python tools/repo-audit.py`; `python tools/ignore-check.py` | unsafe 0 errors / 11 vendored warnings; L35 **14 guarded crates OK**; registry OK 64 features / 5 core; repo-audit 0 errors / 293 warnings; ignore-check 0 problems |
| Docs | `docs/dev/PORT_DIFFERENCES.md`, `contracts/golden/README.md`, `docs/dev/CRATES.md`, `CHANGELOG.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md` | Differences recorded: data-driven rules vs C# code, sibling directory sort order, no `Debugger.IsAttached` note in production build, local dates via fpm-win with UTC fallback, sequential scan, no cancellation parameter yet, ToolHelp/Recycle Bin failure fallbacks |

**Not checked:** `python tools/golden-check.py` fails with a pre-existing layout mismatch (`AttributeError: 'list' object has no attribute 'get'`; it expects object files, the contract uses arrays) and was not changed in this card; `cargo deny check` and `cargo audit` unchanged from R2-01 (pre-existing advisory RUSTSEC-2026-0709 in vendored `mdm-engine` `rquickjs-sys 0.14.0`, audit also warns `chrono` unmaintained); live Recycle Bin and running-process probes were not exercised against open applications; browser/AI/developer discovery was verified on synthetic trees and the real machine scan, not every installed application; the new card strings are English-only (other locales fall back to English), other locales beyond the shell were not re-checked; the page was not viewed in Light/Dark screenshots at 360/460/640/1280; GitHub CI for this commit; push (not asked).

## V10-R2-03 — Plan, approval, executor (DONE 2026-12-24)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `Core/Cleanup` plan types, `CleanupCommandParser`, `CleanupExecutor`, `CleanupPlan`, report/log models | Approval forms (`proceed`, `only`, `keep`), 15-minute lifetime, row mapping, safety re-check, skip outcomes and report texts captured |
| Golden vectors | `app/tests/PCManager.Tests/CleanupPlanGoldenVectorExporterTests.cs`; `contracts/golden/fpm-cleanup/{plan-approval,plan-clarifications,plan-freshness,report-model}.json` | **4 files / 29 vectors** added; all **17 files / 63 vectors** replay in Rust |
| Rust logic | `rust/crates/cleanup/src/{plan,approval,executor,execute_item,delete_contents,executor_report,freshness,log,report}.rs`; `lib.rs` | `ApprovedPlan` typestate is the only input to the executor; approval parser returns the exact clarification texts; deletion re-checks every root and file through `SafetyGuard`; per-item log and drive before/after report; files split under 400 lines |
| Windows probes | `rust/crates/win/src/{lib,system}.rs`; `rust/crates/cleanup/src/probes.rs` | `SHQueryRecycleBinW`, `SHEmptyRecycleBinW` and `GetDiskFreeSpaceExW` wrappers stay in `fpm-win`; failures fall back honestly |
| Unit and property tests | `rust/crates/cleanup/tests/{plan_golden,plan_props,executor}`; `golden_coverage.rs` | **80 passed / 0 failed** in `fpm-cleanup` (38 unit + 42 integration); temp-dir tests cover dry run, real delete, empty-folder removal, safety refusal, staleness, expiry, Recycle Bin, running app, missing/elevated helper and log lines |
| Storage page | `rust/crates/app-shell/src/cleanup.rs`, `main.rs`, `ui/{index.html,cleanup.js,style.css}` | Scan, approval command, review sheet, dry run and Delete; session holds one pending plan; a second call with the same plan id is refused |
| UIA page audit | `tools/audit-shell-cleanup-uia.ps1` | **21/21 PASS**: scan, count/names, no Delete before approval, unknown command clarification, `only 1` review, dry run summary and result list; Delete was not clicked |
| C# oracle | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | Build **0 warnings / 0 errors**; tests **1284 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy with `--exclude mdm-engine --exclude mdm-labserver -- -D warnings`; workspace tests | fmt 0; clippy 0; **336 passed / 0 failed (82 suites)** |
| Repo gates | `python tools/rust-no-network-test.py`; `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `python -m unittest discover -s tools/tests` | L35 **14 guarded crates OK**; registry 64 features / 5 core; repo-audit 0 errors / 297 warnings; ignore-check 0 after removing generated `gen/`; unsafe 0 errors / 11 vendored warnings; tool tests **34/34** |
| Docs | `docs/dev/PORT_DIFFERENCES.md`, `docs/dev/CRATES.md`, `contracts/golden/README.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md`, `CHANGELOG.md` | R2-03 differences and evidence recorded; next card V10-R2-04 |

**Not checked:** real Delete through the page (would remove real user files; temp-dir tests only); live Recycle Bin empty and live open-app probes; elevated helper is absent; quarantine/history/undo/restore point (R2-04); Light/Dark screenshots at 360/460/640/1280; other locales fall back to English; GitHub CI; push (not asked). **Next card:** V10-R2-04 (Quarantine, history, undo, restore point).

## V10-R2-04 — Quarantine, history, undo, restore point (DONE 2026-12-25)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `Core/Cleanup` quarantine, history, Undo Center, restore-point and timeline services | Refusal rules (databases, credentials, session files, Windows, Program Files, quarantine), manifest envelope, restore no-overwrite + SHA-256 check, purge policy, Undo Center texts and timeline rows captured |
| Golden vectors | `app/tests/PCManager.Tests/CleanupQuarantineGoldenVectorExporterTests.cs`; `contracts/golden/fpm-cleanup/quarantine-history.json` | **1 file / 4 vectors** added (`quarantine-entry-labels`, `quarantine-purge-messages`, `history-entry-labels`, `restore-point-display-text`); all **18 files / 67 vectors** replay in Rust (`quarantine_history_golden`, `golden_coverage`) |
| Rust logic | `rust/crates/cleanup/src/{quarantine,quarantine_ops,quarantine_fs,quarantine_models,history,restore_point,undo,datetime,json_list}.rs`; executor `QuarantineStore`/`QuarantinePolicy`/`execute_with_quarantine*`; `report.rs`, `lib.rs` | Files split under 400 lines (350 + 197); SHA-256 via `sha2` (already in workspace, added to `fpm-cleanup/Cargo.toml`, `Cargo.lock` updated); restore and purge lock the service; history adds every non-expired report; missing restore-point helper returns an honest error |
| Done-when proof | `rust/crates/cleanup/tests/quarantine.rs` `delete_then_undo_round_trip_restores_bytes_and_timestamps`; `tests/executor/quarantine.rs` `quarantined_run_moves_files_and_undo_restores_bytes_and_timestamps` | Delete/quarantine then undo restores original bytes and modified timestamp, verified in temp dirs |
| Unit and integration tests | `rust/crates/cleanup/tests/{quarantine,history,undo_center,quarantine_history_golden,executor/quarantine}.rs` | `fpm-cleanup` **112 passed / 0 failed (18 suites)** |
| Storage page | `rust/crates/app-shell/src/{undo,cleanup,main}.rs`, `ui/{index.html,cleanup.js,undo.js,nav.js}` | Quarantine checkbox in the cleanup card, undo button and Undo Center card on Storage (`cleanup_overview`, `quarantine_restore`, `quarantine_restore_many`, `restore_point_create`); recycle-bin size and whitelist reader in `undo.rs`; `LastRestorePointUtc` stored in `settings.extra` |
| C# oracle | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | Build **0 warnings / 0 errors**; tests **1285 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy with `--exclude mdm-engine --exclude mdm-labserver -- -D warnings`; workspace tests `--locked` | fmt 0; clippy 0; **368 passed / 0 failed (86 suites)** |
| Repo gates | `python tools/rust-no-network-test.py`; `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py` | L35 **14 guarded crates OK**; registry 64 features / 5 core; repo-audit 0 errors / 297 warnings; ignore-check 0 after removing generated `rust/crates/app-shell/gen/`; unsafe 0 errors / 11 vendored warnings |
| Docs | `docs/dev/PORT_DIFFERENCES.md`, `docs/dev/CRATES.md`, `contracts/golden/README.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md`, `CHANGELOG.md` | R2-04 differences and evidence recorded; next card V10-R2-05 |

**Not checked:** Undo Center page not viewed in Light/Dark screenshots at 360/460/640/1280 and no UIA page audit was run for it; no live Delete/restore through the page (temp-dir tests only); restore-point creation through the elevated helper (helper absent, returns `The elevated helper is not available.`); local-timezone display text is not in golden vectors (deterministic vectors only); other locales fall back to English; GitHub CI; push (not asked). **Next card:** V10-R2-05 (Deep cleanup window and Storage).

## V10-R2-05 — Deep cleanup window and Storage (DONE 2026-12-25)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `DeepCleanupView`, `DeepCleanupViewModel` (base, Scan, Review, Report, Sheet), `DeepCleanupItems`, `StorageView`, `DeepCleanupTests` | Mode chooser, five-step header, selection bar, review sheet, report and undo labels captured |
| Golden vectors | `app/tests/PCManager.Tests/DeepCleanupGoldenVectorExporterTests.cs` + `DeepCleanupGoldenVectorFakes.cs`; `contracts/golden/fpm-cleanup/deep-cleanup-window.json` | **1 file / 2 vectors** added (`deep-cleanup-window`, `deep-cleanup-report`); all **19 files / 69 vectors** replay in Rust (`deep_cleanup_golden`, `golden_coverage`) |
| Rust logic | `rust/crates/cleanup/src/deep_cleanup.rs`; `lib.rs` re-exports | 280 lines of pure functions: steps, mode messages, health banner, delete/review/confirm/method labels, path summary, group labels, report row/freed/skipped/drive/report text, undo button/summary, drive chip |
| Page wiring | `rust/crates/app-shell/src/{cleanup,cleanup_json,main}.rs`; `ui/{index.html,cleanup.js,cleanup_view.js}` | New `cleanup_apply_mode` and `cleanup_selection` commands; payload builders moved to `cleanup_json.rs` (207 lines); page shows five-step header, mode chooser, live selection summary, review headline/tier/method note and per-row method, report freed/skipped/drive lines; UI split 341 + 150 lines |
| UIA page audit | `tools/audit-shell-cleanup-uia.ps1` (extended, also accepts TogglePattern for mode buttons) | **30/30 PASS**: existing 21 checks plus five-step header (5 items), mode chooser, Custom mode tick message, selection summary, review headline (1 item), review tier sentence, quarantine method note, report freed/skipped line, drive line; real scan found **13 rows, 3.67 GB** |
| Test flake fix | `rust/crates/cleanup/tests/executor/quarantine.rs` `quarantine_policy_is_applied_before_a_real_run` | Quarantine data folder moved to its own temp dir (it sat inside the scanned temp root so its manifest was scanned) and old manifest entry timestamp fixed; ran **6/6 green** |
| C# oracle | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | Build **0 warnings / 0 errors**; tests **1286 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy with `--exclude mdm-engine --exclude mdm-labserver -- -D warnings`; workspace tests `--locked` | fmt 0; clippy 0; **371 passed / 0 failed (87 suites)**; `fpm-cleanup` 113 passed |
| Repo gates | `python tools/rust-no-network-test.py`; `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py` | L35 **14 guarded crates OK**; registry 64 features / 5 core; repo-audit 0 errors / 297 warnings; ignore-check 0 after removing generated `rust/crates/app-shell/gen/`; unsafe 0 errors / 11 vendored warnings |
| Docs | `docs/dev/PORT_DIFFERENCES.md`, `docs/dev/CRATES.md`, `contracts/golden/README.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md`, `CHANGELOG.md` | R2-05 differences (page host, grouped headers, export, open/copy path, drive chip, handoffs) and evidence recorded; next card V10-R3-01 |

**Not checked:** grouped collapsible category headers in the page, Markdown/CSV report export, open/copy path, drive chip and health-check/agent handoff routes (differences listed above); Delete was not clicked on the page (probe never clicks Delete); page was not viewed in Light/Dark screenshots at 360/460/640/1280; other locales fall back to English; GitHub CI; push (not asked). **Next card:** V10-R3-01 (Process (basic)).

## V10-R3-01 — Process (basic) (DONE 2026-12-25)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `ProcessView.xaml`, `ProcessViewModel`, `ProcessRowViewModel`, `ProcessList`, `ProcessManager`, `ProcessModels`, `AppInfo.IsProtectedProcessName`, `ProcessPageTests` | Apps/Background split, suggested eight, search/sort, footprint, row texts, close-then-confirm flow and refusal order captured |
| Golden vectors | `app/tests/PCManager.Tests/ProcessGoldenVectorExporterTests.cs`; `contracts/golden/fpm-system/process.json` | **1 file / 2 vectors** added (`process-list`, `process-texts`); all **20 files / 71 vectors** replay in Rust (`process_golden`, `golden_coverage`) |
| Shared bytes | `rust/crates/core/src/bytes.rs`; `cleanup/src/format.rs` re-exports | One `format_bytes`/`format_delta` implementation in `fpm-core`, used by cleanup and system; cleanup byte-formatter vectors still pass |
| Rust logic | `rust/crates/system/src/{lib,model,list,manager,windows}.rs` (manager 369 lines, windows 48) | `ProcessList` helpers, row/page texts, `refusal` in C# order, `CpuSampler`, `ProcessManager` close/confirm flow, `WindowsProcessBackend` |
| Windows wrappers | `rust/crates/win/src/process.rs` (325 lines) + `lib.rs` exports; new features `Win32_System_ProcessStatus`, `Win32_System_RemoteDesktop`, `Win32_UI_WindowsAndMessaging` | Safe snapshot (`ToolHelp`, `OpenProcess`, `GetProcessTimes`, `K32GetProcessMemoryInfo`, `ProcessIdToSessionId`, visible top-level unowned window map), `WM_CLOSE` request with 250..=30 000 ms wait, `TerminateProcess`; all `unsafe` has `// SAFETY:` and stays in `fpm-win`; unit tests cover own process, exe suffix and gone pid |
| Page wiring | `rust/crates/app-shell/src/{process,main}.rs`; `ui/{index.html,process.js,nav.js,style.css}` | Commands `process_refresh`, `process_query`, `process_end`, `process_confirm`, `process_cancel`; page card with Apps/Background tabs, refresh, search/sort, suggested eight, End confirm bar and Keep; process.js 180 lines |
| UIA page audit | `tools/audit-shell-process-uia.ps1` | **29/29 PASS**: card only on Process page, rail nav, subtitle, tabs, refresh, live summary (`6 apps · ~303 MB in use`), apps rows 6, suggested <=8, End buttons and named rows, search empty state and clear, sort control, Background tab (145 rows) and back, hidden `powershell` child found in Background, End refusal `powershell has no window to close.`, confirm prompt, Keep clears bar and reports `The app was left running.`, child still alive. `End task` never clicked |
| C# oracle | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | Build **0 warnings / 0 errors**; tests **1287 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy with `--exclude mdm-engine --exclude mdm-labserver -- -D warnings`; workspace tests `--locked` | fmt 0; clippy 0; **386 passed / 0 failed (92 suites)**; `fpm-system` **9 passed** |
| Repo gates | `python tools/rust-no-network-test.py`; `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py` | L35 **15 guarded crates OK**; registry 64 features / 5 core; repo-audit 0 errors / 297 warnings; ignore-check 0 after removing generated `rust/crates/app-shell/gen/`; unsafe-check 0 errors / 11 vendored warnings |
| Docs | `docs/dev/PORT_DIFFERENCES.md`, `docs/dev/CRATES.md`, `contracts/golden/README.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md`, `CHANGELOG.md` | R3-01 differences (no Memory tab, window detection, table API, End steps, refusal copy, sort native select, page host) and evidence recorded; next card V10-R3-02 |

**Not checked:** the Memory tab (card V10-R3-03), pop-out window, app icons/grouping (Process v2), `End task` (terminate) not clicked on the page and the real terminate wrapper not exercised live, sort changes not driven through the native select (sort order covered by vector), page not viewed in Light/Dark screenshots at 360/460/640/1280, other locales fall back to English, `cargo geiger` count for `fpm-win` not captured (command timed out), GitHub CI, push (not asked). **Next card:** V10-R3-02 (Startup and boot time).

## V10-R3-02 — Startup and boot time (DONE 2026-12-25)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `StartupView.xaml`, `StartupPageViewModel`, `StartupAppViewModel`, `StartupManager`, `BootTimeView.xaml`, `BootTimeViewModel`, `BootTimeModels`, `WindowsBootTimeReader`, `BootTimeTests` | Filters, baseline, header, toggles/undo/journal, startup sources and boot analyzer/card texts captured |
| Golden vectors | `app/tests/PCManager.Tests/StartupGoldenVectorExporterTests.cs`, `BootTimeGoldenVectorExporterTests.cs`; `contracts/golden/fpm-system/startup.json`, `boot-time.json` | **2 files / 4 vectors** added (`startup-rows`, `startup-page`, `boot-time-analysis`, `boot-time-texts`); all **22 files / 75 vectors** replay in Rust (`startup_golden`, `boot_time_golden`, `golden_coverage`) |
| Rust logic | `rust/crates/system/src/startup.rs` (229 lines), `boot_time.rs` (306), `windows_startup.rs` (134), `windows_boot_time.rs` (115) | Startup texts/filters/baseline/approved-state/folder parsing; boot analyzer, card texts, XML event parser, ISO UTC parser; real Windows readers |
| Windows wrappers / settings | `rust/crates/win/src/startup.rs` (219 lines) + `lib.rs` exports + `Win32_System_Registry` feature; `fpm-settings` `StartupBaselineInitialized`/`StartupBaselineIds` | Read-only registry helpers (`RegOpenKeyExW`, `RegEnumValueW`, `RegQueryValueExW`), no write API; baseline keys match C# PascalCase |
| Page wiring | `rust/crates/app-shell/src/{startup,main}.rs`; `ui/{index.html,startup.js,nav.js}` | Commands `startup_refresh`, `startup_filter`, `startup_set_baseline`, `startup_refresh_boot`; Startup card (read-only rows, filters, baseline, note) and Boot time card (status, availability, last/average/trend, samples, source, refresh); startup.js 152 lines |
| UIA page audit | `tools/audit-shell-startup-uia.ps1` | **23/23 PASS**: cards only on Startup page, rail nav, header `4 apps start with Windows · No boot measurement available.`, refresh status, filter control, baseline button, **6 startup rows** (real Run/RunOnce keys), named rows, source label, read-only note, Set baseline reports new baseline, boot status `Windows did not expose boot diagnostics events: Access is denied.`, availability `Unavailable`, last `No boot measurement available.`, average/trend/source notes, boot refresh keeps honest state, cards hidden off page |
| C# oracle | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | Build **0 warnings / 0 errors**; tests **1289 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy with `--exclude mdm-engine --exclude mdm-labserver -- -D warnings`; workspace tests `--locked` | fmt 0; clippy 0; **395 passed / 0 failed (95 suites)**; `fpm-system` **16 passed** |
| Repo gates | `python tools/rust-no-network-test.py`; `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py` | L35 **15 guarded crates OK**; registry 64 features / 5 core; repo-audit 0 errors / 297 warnings; ignore-check 0 after removing generated `rust/crates/app-shell/gen/`; unsafe-check 0 errors / 11 vendored warnings |
| Docs | `docs/dev/PORT_DIFFERENCES.md`, `docs/dev/CRATES.md`, `contracts/golden/README.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md`, `CHANGELOG.md` | R3-02 differences (read-only toggles, no Task Scheduler rows, registry API, sort order, wevtutil boot reader, card host, no settings launcher, native filter select) and evidence recorded; next card V10-R3-03 |

**Not checked:** startup toggling, inline Undo and startup-change journal (deferred to V10-R4-05 plan executor), Task Scheduler rows not listed, real measured boot state not seen live (event log access denied on this PC; measured/no-events/trends covered by vectors and Rust tests), filter select not driven by the probe (control present; rules covered by vectors), page not viewed in Light/Dark screenshots at 360/460/640/1280, other locales fall back to English, `cargo geiger` count not captured again, GitHub CI, push (not asked). **Next card:** V10-R3-03 (Boost/Memory).

## V10-R3-03 — Boost and Memory (DONE 2026-12-26)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `MemoryView.xaml`, `MemoryViewModel`, `MemoryDiagnosticsService`, `BoostButton.xaml`, `HomeViewModel`, `BoostVisualPolicy`, `BoostCoordinator`, `TempConsentPolicy`, `TempFileCleaner` | Memory page state, pressure buckets, relief plan/report texts, Boost phase/trigger/policy, in-button visual rule, consent rules and safe temp rules captured |
| Golden vectors | `app/tests/PCManager.Tests/MemoryGoldenVectorExporterTests.cs`, `BoostGoldenVectorExporterTests.cs`; `contracts/golden/fpm-system/{memory,boost-texts,boost-visual,boost-consent,boost-runs}.json` | **5 files / 7 vectors** added (`memory-metrics`, `memory-relief`, `memory-texts`, `boost-texts`, `boost-visual`, `boost-consent`, `boost-runs`); **35 files / 136 vectors** listed in `contracts/golden/README.md`; all replay in Rust (`memory_golden`, `boost_*_golden`, `golden_coverage`) |
| Rust logic | `rust/crates/system/src/{memory,memory_texts,boost,boost_coordinator,temp_clean,windows_memory}.rs` (370/102/391/223/154/205 lines) | `MemoryPage` + texts, `BoostCoordinator` with `BoostBackend` trait, `visual_for`, `TempConsentPolicy`, `reclaimable_temp_bytes` (all three roots, no delete) and `clean_safe_user_temp` (user temp only, older than 48 h), `WindowsBoostBackend` |
| Windows wrappers | `rust/crates/win/src/memory.rs` (223 lines) + `lib.rs` exports + features `Win32_System_Memory`, `Win32_System_SystemInformation` | `GlobalMemoryStatusEx`, `memory_process_snapshot` (ToolHelp working set + `K32GetProcessMemoryInfo` private bytes, window map), `trim_working_set` (`SetProcessWorkingSetSizeEx(-1,-1)`), `terminate_process_and_wait`; all `unsafe` has `// SAFETY:` and stays in `fpm-win`; unit tests cover status, own-process private bytes, trim call |
| Settings | `rust/crates/settings/src/model.rs` `BoostTempConsent`; `tests/store_tests.rs` | C# numeric values `Ask=0`, `SafeOnly=1`, `Never=2`, string names accepted, unknown falls back to `Ask`; round trip test passes |
| Temp cleaner tests | `rust/crates/system/tests/temp_clean.rs` | Measure counts old files and changes nothing; clean removes only files older than 48 hours (2 tests) |
| Page wiring | `rust/crates/app-shell/src/{boost,memory,main}.rs`; `ui/{index.html,boost.js,memory.js,process.js,nav.js,style.css}` | Commands `boost_state`, `boost_press`, `boost_decide`, `boost_set_smart`, `boost_cancel_consent`, `memory_refresh`, `memory_select`, `memory_close_selected`, `memory_confirm`, `memory_cancel`; Home PC boost card and Process Memory tab; `boost.js` 115 lines, `memory.js` 171, `app-shell/src/boost.rs` 349, `memory.rs` 290 |
| UIA page audit | `tools/audit-shell-memory-uia.ps1` | **33/33 PASS**: Home boost card, Boost button, Smart boost checkbox, memory tile (`33%`), temp label, initial status; real Boost run with consent `Release 1.37 GB of safe temporary files from your own temp folder?` answered with "Skip temp files this time" → `Boost complete.`, `117 working sets trimmed · +344.3 MB available`, headline `No temporary files were released · memory 33% → 32%`; Smart boost off/on notices; Memory tab on Process page, real snapshot (`31.33 GB installed`, `21.02 GB available (32% used)`, `17.59 GB / 36.33 GB committed`, pressure label), headings, controls, protected note, **248 memory rows**, **6 selectable checkboxes**, empty-selection status, Select Safe ticks 6, Clear unticks all, confirm bar (title + message + Cancel) cancelled with `The selected applications were not closed.`; boost card hidden off Home; memory panel hidden off Process page |
| C# oracle | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | Build **0 warnings / 0 errors**; tests **1294 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy with `--exclude mdm-engine --exclude mdm-labserver -- -D warnings`; workspace tests `--locked` | fmt 0; clippy 0; **411 passed / 0 failed (101 suites)**; `fpm-system` **25 passed** |
| Repo gates | `python tools/rust-no-network-test.py`; `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py` | L35 **15 guarded crates OK**; registry 64 features / 5 core; repo-audit 0 errors / 298 warnings; ignore-check 0 after removing generated `rust/crates/app-shell/gen/`; unsafe-check 0 errors / 11 vendored warnings |
| Docs | `docs/dev/PORT_DIFFERENCES.md`, `contracts/golden/README.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md`, `CHANGELOG.md` | R3-03 differences (no Boost cancel control, no Smart Boost timer, inline close confirm, Memory host and route, Home only hosts the boost card, temp consent measurement) recorded; also removed a stray prompt paste from `README.md` |

**Not checked:** accepted Memory `Close Selected` confirm (the probe cancels; no live app was closed), Boost "Release safe temp files" / remember path (the probe always chose "Skip temp files this time"; safe temp deletion is covered by temp-folder tests), Smart Boost automatic trigger (not built in the shell), Boost cancel control (not drawn), page not viewed in Light/Dark screenshots at 360/460/640/1280, other locales fall back to English, `cargo geiger` count not captured again, GitHub CI, push (not asked). **Next card:** V10-R3-04 (Storage map, growth, drive health, files, disk analysis).

## V10-R3-04 — Storage map, growth, drive health, files, disk analysis (DONE 2026-12-26)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `StorageMapView`, `GrowthWatchView`, `DiskAnalysisView`, `FilesPage` view models and tests | Map/treemap state, Growth watch models/forecasts/service, drive health model, Files rules/ordering/review texts captured |
| Golden vectors | `app/tests/PCManager.Tests/GrowthWatchGoldenVectorExporterTests.cs`, `StorageMapGoldenVectorExporterTests.cs`, `FilesPageGoldenVectorExporterTests.cs`; `contracts/golden/fpm-system/{growth-watch,growth-watch-forecasts,growth-watch-texts,storage-map,storage-map-texts,files-rules,files-ordering}.json` | **7 files / 7 vectors** added (each under 400 lines); all **42 files / 143 vectors** replay in Rust (`growth_watch_golden`, `storage_map_golden`, `files_ordering_golden`, `files_rules_golden`, `golden_coverage`); larger modules and tests were split to stay under 400 lines (`growth_models`, `storage_map_measure`, `files_rules`, app-shell `files_state`) |
| Rust logic | `rust/crates/system/src/{storage_map,growth_calc,growth_service,drive_health,files_logic,files_ordering,files_scan,local_time,windows_storage}.rs` | Map/treemap state and measurement, growth analysis/forecasts/texts, JSON history service and export, files classifiers/ordering/summaries/review texts, read-only Downloads/large/duplicate scans (SHA-256), fixed-drive fallback and `fsutil` TRIM reader |
| Windows wrappers | `rust/crates/win/src/drives.rs` + `lib.rs` exports | Fixed-drive enumeration, `GetDiskFreeSpaceExW` space, volume label; `unsafe` only in `fpm-win` with `SAFETY` comments |
| Page wiring | `rust/crates/app-shell/src/{disk,disk_growth,files,shell,main}.rs`; `ui/{index.html,nav.js,disk.js,growth.js,files.js,style.css}` | Commands for disk state/map scan/drill/up/query/open/treemap/health, growth refresh/select/pause/retention/limits/clear/export/open-export, files state/scan/scan-large/options/toggle/clear/review/recycle/open-location; Disk analysis card (Map, Treemap, Growth, Drive health tabs, inline clear confirm) and Files card (Downloads, Large files, Duplicates tabs, review sheet) |
| UIA page audit | `tools/audit-shell-storage-uia.ps1` | **61/61 PASS**: Map scan on C:\ (7 folders, summary, filter, disabled Up at root), Treemap measure (7 folders), Growth refresh (1 snapshot, alerts line, pause/retention/volume/minimum/apply controls), export writes a JSON file, clear confirm inline then zero snapshots, Drive health (1 physical drive row, `Health: Healthy`, `TRIM: N/A`), Files Downloads scan, Large files scan of temp folder (110 MB file row, tick, selection summary, review headline/preview), deferred Confirm message with file still on disk, Clear selection, Duplicates tab (keep rule, 1 duplicate set / 2 MB wasted, group row, tick); cards hidden off page |
| C# oracle | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | Build **0 warnings / 0 errors**; tests **1300 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy with `--exclude mdm-engine --exclude mdm-labserver -- -D warnings`; workspace tests `--locked` | fmt 0; clippy 0; **422 passed / 0 failed (105 suites)**; `fpm-system` **36 passed** |
| Repo gates | `python tools/rust-no-network-test.py`; `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py` | L35 **15 guarded crates OK**; registry 64 features / 5 core; repo-audit 0 errors / 298 warnings; ignore-check 0 after removing generated `rust/crates/app-shell/gen/`; unsafe-check 0 errors / 11 vendored warnings |
| Docs | `docs/dev/PORT_DIFFERENCES.md`, `docs/dev/CRATES.md`, `contracts/golden/README.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md`, `CHANGELOG.md` | R3-04 differences (deferred Recycle Bin move, fixed-drive health fallback + fsutil TRIM, inline clear confirm, treemap breakdown list, local-date forecast, synchronous scans, session state, no duplicate thumbnails) recorded; next card V10-R3-05 |

**Not checked:** real Recycle Bin move (deferred; the probe confirms nothing moved), live `Get-PhysicalDisk` health query (fixed-drive fallback used; TRIM showed `N/A` because `fsutil` printed no value), large/duplicate scans on real user folders (probe used a synthetic temp folder; real Downloads and C:\ top folders were scanned read-only), real multi-day forecast snapshots (covered by vectors and Rust tests), Light/Dark screenshots at 360/460/640/1280, other locales fall back to English, `cargo geiger` count, GitHub CI, push (not asked). **Next card:** V10-R3-05 (Health check and score).


## V10-R3-05 — Health check and score (DONE 2026-12-27)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `HealthCheckView.xaml`, `HealthScoreView.xaml`, `HealthCheckModels`, `HealthCheckResult`, `HealthCheckRunner`, `HealthScoreModels`, `HealthCheckService`, `HealthScoreService`, `UnifiedCleanupCoordinator`, health view models and `HealthResultCard` | Stage order, words, ring layout, verdict rules, cards, Markdown format, score factors and thresholds captured |
| Golden vectors | `app/tests/PCManager.Tests/HealthCheckGoldenVectorExporterTests.cs` (+ `.Result.cs`), `HealthScoreGoldenVectorExporterTests.cs`; `contracts/golden/fpm-system/health-{check,cards,cards-stopped,verdicts,markdown,score,score-deductions,score-unavailable,score-edges}.json` | **9 files / 9 vectors** exported with `FPM_EXPORT_GOLDEN=1`; exporter tests **9/9 passed** on normal run; Rust `health_check_golden`, `health_results_golden`, `health_score_golden` and `golden_coverage` all pass (each file < 400 lines) |
| Rust logic | `rust/crates/system/src/{health_models.rs,health_view.rs,health_check.rs,health_cards.rs,health_verdict.rs,health_markdown.rs,health_score.rs,health_factors.rs,health_texts.rs}` (all < 400 lines) | Seven-stage runner with failure isolation/cancellation, outcome words, ring geometry, cards, verdicts, Markdown (CRLF, pipe escaping, Apps mask), six score factors and band words, previous-check/relative texts and export stamp |
| Windows / shell data | `rust/crates/win/src/startup.rs` (`registry_subkeys`, `registry_dword`, read-only); `rust/crates/app-shell/src/{health.rs,health_data.rs,health_win.rs,health_json.rs}`, `cleanup.rs` (`cleanup_apply_health_request`), settings `LastHealthCheck*` fields | Real PC/space/apps/usage/startup/quarantine/history reads; Network and Default settings honest Unavailable; Space handoff applies `HealthCleanupRequest` to the held Storage scan |
| UI | `rust/crates/app-shell/ui/{index.html,health.js,nav.js,cleanup.js,style.css}` | Home **Health score** and **Health check** cards; stage checklist, verdict, result cards with Space tick, report/export, Refresh score, Run/Check again, Optimize now navigation; hides when `protect.health-check` is off |
| UIA page audit | `tools/audit-shell-health-uia.ps1` | **29/29 PASS**: cards on Home, score refresh, run completes `7 of 7`, all seven stage rows, verdict/badge/report, Space handoff `12 row(s) ticked`, Markdown file written with heading and masked Apps detail, Optimize disabled before run and navigates to Storage, cards return Home with `Check again` |
| C# oracle | `dotnet build tests/PCManager.Tests/PCManager.Tests.csproj -nodeReuse:false -m:1 --no-restore`; exporter test filter | Build **0 warnings / 0 errors**; health exporter tests **9/9 passed**; full C# suite not rerun this card |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy `--exclude mdm-engine --exclude mdm-labserver --all-targets --locked --offline -- -D warnings`; workspace tests `--locked --offline` | fmt 0; clippy 0; workspace **427 passed / 0 failed (109 suites)**; `fpm-system` **41 passed / 0 failed (22 suites)** |
| Repo gates | `python tools/registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `rust-no-network-test.py` | registry 64 features / 5 core; repo-audit 0 errors / 298 warnings; ignore-check 0 after removing generated `rust/crates/app-shell/gen/`; unsafe-check 0 errors / 11 vendored warnings; L35 15 guarded crates OK |
| Docs | `docs/dev/PORT_DIFFERENCES.md`, `docs/dev/CRATES.md`, `contracts/golden/README.md`, `AGENT_STATE.md`, `ORDER.md`, `AGENTS.md`, `CHANGELOG.md` | R3-05 differences (Home-hosted cards, Network/Defaults Unavailable, temperature omitted, sync run without cancel, exports folder instead of Save dialog, registry apps source, card placement) and evidence recorded; next card V10-R3-06 |

**Not checked:** real light/dark screenshots at 360/460/640/1280, other locales fall back to English, accepted cleanup execution after health handoff (only the ticked selection handoff was exercised; delete/approve flow is covered by V10-R2 cards), live thermal sensor readings (no wrapper), live network diagnostics (not allowed under L26), giant app registry lists beyond this PC, `cargo geiger` count not captured, GitHub CI, push (not asked). **Next card:** V10-R3-06 (Protection).

## V10-R3-06 — Protection (DONE 2026-12-27)

| Item | Command / file | Result |
|---|---|---|
| C# oracle read | `ProtectionViewModel.cs`, `ProtectionView.xaml`, protection/hosts/network/repair/popup services and popup tests | Status banner, Defender/Update texts, quick scan, pop-up grouping/history, hosts validation, network/speed and repair actions captured |
| Golden vectors | `ProtectionGoldenVectorExporterTests.cs`; `contracts/golden/fpm-system/{protection,protection-popups}.json` | C# exporter tests **2/2 passed**; Rust protection golden tests and popup golden test pass; **53 files / 154 vectors** in the fpm-system golden set |
| Rust logic | `rust/crates/system/src/{protection.rs,protection_actions.rs,protection_popup.rs}` and tests | Defender/Update/banner, hosts/speed validation, quick-scan history and pop-up grouping/history pure logic |
| Windows / shell | `rust/crates/win` read-only/process helpers; `rust/crates/app-shell/src/protection*.rs`, settings endpoint field and Protection UI | Live status, fixed scan/settings commands, pop-up allow/history and honest unavailable hosts/network/speed states |
| UIA audit | `tools/audit-shell-protection-uia.ps1` | **21/21 PASS** (re-run 2026-12-27: `Checked at HH:mm.`, live refresh/banner/Defender/Update, popup scan/clear, hosts validation/helper unavailable, DNS flush, speed validation/unavailable and hosts hash unchanged) |
| C# gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; Protection exporter filter | C# build **0 warnings / 0 errors**; exporter tests **2/2 passed** |
| Rust gates | `cargo fmt --check`; `cargo clippy -p fpm-system -p fpm-app-shell --all-targets --locked -- -D warnings`; `cargo test -p fpm-system --locked`; UIA | fmt 0; targeted clippy 0; `fpm-system` protection vectors and full crate tests pass; UIA 21/21 |
| Repo gates | `python tools/repo-audit.py`; `python tools/ignore-check.py` | repo-audit result 0 errors / warnings as reported in the tool output; ignore-check **0 problems** after removing generated Tauri `gen/` |

**Not checked:** real Defender quick scan and cancellation, real hosts apply/remove, real taskbar repair,
network diagnostics and download speed test (L26), Light/Dark screenshots at 360/460/640/1280,
other locales, `cargo geiger`, GitHub CI and push (not asked). Full workspace test reached
vendored MDM e2e and had one 5-second timing assertion fail; the isolated rerun passed 1/1 in
2.16 seconds.

## V10-R3-07 — Restore and Troubleshoot (DONE 2026-12-27)

| Item | Command / file | Result |
|---|---|---|
| `fpm-system` restore logic | `rust/crates/system/src/restore.rs` | `RestoreTimelineEntry`, timeline filters, `filter_timeline`, `default_settings_summary`, `changed_rows_text`, `recommendation_text` |
| `fpm-system` troubleshoot logic | `rust/crates/system/src/troubleshoot.rs` | Categories, 13-fix `catalog`, `find_fix`, `fixes_for`, validators, result prefixes and `validate_command` |
| `fpm-system` lib wiring | `rust/crates/system/src/lib.rs` | Both modules exported |
| Shell commands | `rust/crates/app-shell/src/restore_troubleshoot.rs` | `restore_state`, `restore_action`, `troubleshoot_state`, `troubleshoot_select`, `troubleshoot_run`; registered in `main.rs`; timeline rows add `occurredUnix` in `undo.rs` |
| Shell UI | `rust/crates/app-shell/ui/restore.js`, `troubleshoot.js`, `index.html`, `nav.js` | Restore card (tabs, 8 default rows, restore points, create confirm/cancel/missing-helper, timeline filters) and Troubleshoot card (7 categories, fix list, preview/confirm, Cancel, result line) |
| Golden vector | `contracts/golden/fpm-system/restore-troubleshoot.json` from `app/tests/PCManager.Tests/RestoreTroubleshootGoldenVectorExporterTests.cs` | 1 vector: 13 catalog fixes, 8 validators, 3 timeline entries, C# result/cancel/preview constants; C# exporter export **1 passed**, normal compare **1 passed** |
| Rust replay | `rust/crates/system/tests/restore_troubleshoot_golden.rs`; `golden_coverage.rs` | Two replay tests pass; `restore-troubleshoot` expected 1 vector |
| Rust gates | `cargo fmt --all -- --check`; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked --offline -- -D warnings`; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked --offline` | fmt 0; clippy 0; all workspace test suites pass |
| UIA audit | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-restore-troubleshoot-uia.ps1` | **26/26 PASS** (`artifacts/v10-r3-07-restore-troubleshoot-uia.csv`): restore load/summary/changed/recommendation, 8 rows, disabled action, last point, System Protection status, timeline tab/filters/empty state, tab back, create confirm, cancel, missing-helper failure, refresh; Troubleshoot Internet fixes, Flush DNS listed, hint, System files filter, FPM filter, preview, Confirm and run, Cancel, FPM readiness result, refresh |
| Python gates | `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `rust-no-network-test.py` | registry OK 64 features / 5 core; repo-audit 0 errors / 299 warnings; ignore-check 0 errors; unsafe-check 0 errors / 11 vendored warnings; L35 OK 15 guarded crates |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-07): default-settings baselines are
honestly `Unavailable`; restore-point list is empty and creation reports the missing elevated
helper; Devices opens Audio only while Bluetooth/Printer catalogs exist without header buttons;
network diagnostics reports Unavailable under L26; elevated fixes return `SKIPPED_ELEVATION`;
FPM readiness is a local read-only check; troubleshoot runs synchronously.

**Not checked:** live System Protection/Restore opening, live DNS flush/Explorer restart, network
diagnostics (L26), elevated-helper commands, full C# test suite, Light/Dark screenshots at
360/460/640/1280, other locales, `cargo geiger`, GitHub CI and push (not asked). **Next card:**
V10-R3-08 (Agents).

## V10-R3-08 — Agents (DONE 2026-12-27)

| Item | Command / file | Result |
|---|---|---|
| `fpm-system` Agents logic | `rust/crates/system/src/agents_catalog.rs`, `agents_sandbox.rs`, `agents_models.rs`, `agents_page.rs` | Ten-entry catalog, path redaction/template expansion, startup matching, budget rule, Sandbox policy and `.wsb` XML, footprint models/report, page texts, netstat parser and redacted Markdown |
| `fpm-win` version reader | `rust/crates/win/src/version.rs` | `file_version` reads Win32 version resources; every `unsafe` block has a `// SAFETY:` comment |
| Shell discovery and commands | `rust/crates/app-shell/src/agents_data.rs`, `agents.rs`, `agents_actions.rs`, `main.rs` | Read-only discovery (catalog locations, process names, startup rows, folder sizes, netstat listening ports, registry edition, Sandbox executable); `agents_state`, `agents_refresh`, `agents_set_cache_budget`, `agents_clean_cache`, `agents_enable_sandbox`, `agents_create_sandbox`, `agents_run_in_sandbox`, `agents_export_footprint`, `agents_open_windows_features`, `agents_open_sandbox_folder`; `cleanup_apply_agent_request` in `cleanup.rs` |
| Shell UI | `rust/crates/app-shell/ui/agents.js`, `index.html`, `nav.js`, `cleanup.js` | Agents card with Sandbox guidance/actions, installed agent rows, cache budget select, footprint sections, export status; Storage applies the agent cache handoff |
| Golden vectors | `contracts/golden/fpm-system/agents-{catalog,sandbox,models,report}.json` from `app/tests/PCManager.Tests/AgentGoldenVectorExporterTests.cs` (+ `.Helpers.cs`) | 4 files / 4 vectors kept under 400 lines each; C# exporter export **1 passed**, normal compare **1 passed** |
| Rust replay | `rust/crates/system/tests/agents_golden.rs`; `golden_coverage.rs` | 4 replay tests pass; `agents-*` expected 1 vector each |
| C# gates | `dotnet build tests/PCManager.Tests/PCManager.Tests.csproj -nodeReuse:false -m:1 --no-restore`; full `dotnet test ... --no-build -nodeReuse:false` | Build 0 warnings / 0 errors; tests **1313 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked --offline -- -D warnings`; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked --offline` | fmt 0; clippy 0; workspace test exit 0 |
| UIA audit | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-agents-uia.ps1` | **30/30 PASS** (`artifacts/v10-r3-08-agents-uia.csv`): loaded status, heading, Sandbox status/reason/guidance/options/edition, disabled Home action, Open Windows Features, Sandbox folder, restart note, budget label/select/text/alert, installed rows, disabled Run in sandbox, footprint heading/note/summary/privacy note/ports/folders/startup headings, export button/status/file/redacted report, refresh |
| Python gates | `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `rust-no-network-test.py` | registry OK 64 features / 5 core; repo-audit 0 errors / 299 warnings; ignore-check 0 errors; unsafe-check 0 errors / 11 vendored warnings; L35 OK 15 guarded crates |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-08): Sandbox enable reports the missing
elevated helper and uses an inline confirm; Create/Run are disabled on Windows Home and use the
C# reason/guidance; cache handoff navigates to Storage and ticks matching rule rows after a scan
instead of a C# filter view; Markdown export writes to the app data folder instead of a Save dialog;
folder measurement skips symlink entries while C# skips all reparse points; Open Windows Features
and Sandbox folder open fixed Windows programs when clicked.

**Not checked:** live Sandbox enable/create/run (this PC is Windows Home; the action is disabled and
the helper is absent), Open Windows Features and Sandbox folder clicks (not clicked to avoid
launching external windows), Clean temporary files handoff (not clicked; rule-row ticking is
covered by code and C# tests only), live Sandbox behavior on Pro/Enterprise, Light/Dark screenshots
at 360/460/640/1280, other locales, `cargo geiger`, GitHub CI and push (not asked). **Next card:**
V10-R3-09 (Sensors).

## V10-R3-09 — Sensors (DONE 2026-12-27)

| Item | Command / file | Result |
|---|---|---|
| Pure sensor logic | `rust/crates/sensors/src/{lib,models,texts,service}.rs` | Battery probe build (percent/AC/charging/time/estimated/health/source), ACPI tenths-Kelvin conversion, formatting, thresholds and severity, honest statuses, `BatteryView` and `TemperatureView` texts; crate forbids `unsafe` |
| `fpm-win` power wrapper | `rust/crates/win/src/power.rs`, `Cargo.toml`, `lib.rs` | `power_status` maps `GetSystemPowerStatus`; 3 unit tests, all `unsafe` has `// SAFETY:` |
| Settings | `rust/crates/settings/src/model.rs`, `lib.rs` | `TemperatureUnit` persisted as C# 0/1 (string names accepted); existing settings tests pass |
| Shell probes and commands | `rust/crates/app-shell/src/sensors_data.rs`, `sensors.rs`, `main.rs` | Read-only fixed-script WMI battery/ACPI probes with 8 s timeout, access-denied mapping, cached capacities; fixed-argument `nvidia-smi.exe` GPU probe only when `speed.sensors` is on; `sensors_state`, `sensors_refresh`, `sensors_set_unit`; 6 unit tests pass |
| UI | `rust/crates/app-shell/ui/sensors.js`, `index.html`, `nav.js`, `style.css` | Home `sensors-card` with Battery and Temperature tiles, Unavailable reasons, CPU-not-claimed note, hardware-off note, Refresh sensors; Settings Appearance Fahrenheit toggle; 5 s polling while Home is visible only |
| Golden vectors | `contracts/golden/fpm-sensors/sensors-{battery,temperature}.json` from `app/tests/PCManager.Tests/SensorsGoldenVectorExporterTests.cs`; shared `GoldenVectorExportIo` optional component | 2 files / 2 vectors (301 and 288 lines, LF/no BOM); C# exporter export **1 passed**, normal compare **1 passed**; totals **60 files / 161 vectors** |
| Rust replay | `rust/crates/sensors/tests/sensors_golden.rs` | 3 tests pass (battery, temperature, inventory) |
| C# gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; full `dotnet test ... --no-build -nodeReuse:false` | Build 0 warnings / 0 errors; tests **1314 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy `-D warnings --locked --offline`; workspace tests `--locked --offline` | fmt 0; clippy 0; workspace test exit 0 |
| UIA audit | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-sensors-uia.ps1` | **17/17 PASS** (`artifacts/v10-r3-09-sensors-uia.csv`): sampled card, heading, refresh button, live battery tile (`Battery 100%, On AC power`), battery health line, temperature tile `Unavailable, System thermal zone`, CPU note, hardware-off note, sample time, NeedsPermission reason, refresh without error, Fahrenheit saved as 1 and restored to 0, Home return |
| Python gates | `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `rust-no-network-test.py` | registry OK 64 features / 5 core; repo-audit 0 errors / 300 warnings; ignore-check 0 errors; unsafe-check 0 errors / 11 vendored warnings; L35 OK 16 guarded crates (adds `fpm-sensors`) |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-09): the C# shared timer runs 5 s visible
and 30 s background while Rust polls every 5 s only while Home is visible; NVIDIA temperature uses
fixed-argument `nvidia-smi.exe` and runs only when `speed.sensors` is on; WMI uses fixed PowerShell
scripts; the Fahrenheit setting lives in the Appearance card with the two tiles on Home.

**Not checked:** real GPU/NVIDIA reading and the `speed.sensors` enable flow (feature off by
default), live temperature value (this PC denies ACPI thermal-zone access to standard users; the
NeedsPermission reason was shown), no-battery hidden branch live (this PC reports a battery; covered
by golden/unit tests), 5 s polling timing, background 30 s cadence (not implemented; no other sensor
surface), Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, CI and push (not
asked). **Next card:** V10-R3-10 (Apps hub, Deep uninstall, App updates).

## V10-R3-10 Apps hub, Deep uninstall, App updates (2026-12-28)

| Area | Evidence |
|---|---|
| Pure logic | `fpm-system`: `appx.rs`, `apps_hub.rs`, `deep_uninstall.rs`, `uninstall_ops.rs`, `app_updates.rs`, `app_leftovers.rs`, `app_usage.rs`; `fpm-win` adds `RegView` and `registry_*_in` helpers |
| Golden vectors | `contracts/golden/fpm-system/{apps-hub,app-updates,deep-uninstall,appx,app-leftovers,app-usage}.json` (6 files / 6 vectors; totals 66 files / 167 vectors) from `AppsGoldenVectorExporterTests`; `rust/crates/system/tests/apps_golden.rs` 6 tests pass |
| Shell | `apps_state.rs`, `apps.rs`, `apps_hub.rs`, `apps_leftovers.rs`, `apps_updates.rs`, `apps_data.rs`, `apps_scan.rs`; 19 Tauri commands registered in `main.rs` |
| UI | `ui/apps.js`; `apps-hub-card`, `deep-uninstall-card`, `app-updates-card`, `apps-confirm-bar`; `nav.js` calls `showAppsCards` |
| C# gates | build 0 warnings / 0 errors; full tests **1320 passed / 0 failed**; exporter 6/6 |
| Rust gates | fmt 0; clippy `-D warnings` 0; `cargo build -p fpm-app-shell --locked` exit 0; workspace tests 118 suites / 454 passed / 0 failed |
| UIA audit | `tools/audit-shell-apps-uia.ps1` **23/23 PASS** (`artifacts/v10-r3-10-apps-uia.csv`): hub summary (`183 running applications`), Deep uninstall 32 installed / 24 Store lists, Confirm gate opened for Microsoft Edge then cancelled, leftover scan/export none for `ZzzMissingApp9999`, updates `2 upgradable package(s) reported by winget.`, run disabled with nothing selected |
| Python gates | registry 64 features / 5 core; repo-audit 0 errors / 300 warnings; ignore-check 0 errors; unsafe-check 0 errors / 11 vendored warnings; L35 OK 16 guarded crates |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-10): leftover Clean is not built (scan and
registry backup export only); desktop uninstall, Store removal and winget upgrade are real but
confirmation-gated and were not run destructively. **Not checked:** those three real actions,
leftover Clean, Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, CI and
push. **Next card:** V10-R3-11 (Settings, feedback, help, tips, privacy).

## V10-R3-11 Settings, feedback, help, tips, privacy (2026-12-28)

| Area | Evidence |
|---|---|
| Pure logic | `fpm-system`: `settings_sections.rs`, `home_tips.rs`, `feedback.rs`, `privacy.rs` |
| Golden vectors | `contracts/golden/fpm-system/{settings-sections,home-tips,feedback-compose,privacy-report}.json` (4 files / 4 vectors; totals 70 files / 171 vectors) from `SettingsHelpGoldenVectorExporterTests`; `rust/crates/system/tests/settings_help_golden.rs` 4 tests pass |
| Shell | `settings_page.rs`, `privacy_report.rs`, `feedback_page.rs`; 9 Tauri commands registered in `main.rs` |
| UI | `ui/settings.js`, `ui/feedback.js`; settings search, General/Performance/Desktop toolbar/Cleanup/Notifications/Privacy/Help/About cards, Home `tips-card`, Feedback `feedback-card`; `nav.js` calls `showSettingsCards` |
| C# gates | build 0 warnings / 0 errors; full tests **1324 passed / 0 failed**; exporter 4/4 export and compare |
| Rust gates | fmt 0; clippy `-D warnings` 0; `cargo build -p fpm-app-shell --locked` exit 0; workspace tests 119 suites / 469 passed / 0 failed |
| UIA audit | `tools/audit-shell-settings-uia.ps1` **35/35 PASS** (`artifacts/v10-r3-11-settings-uia.csv`): home tip first/next/hide, settings search (1 match for quarantine, none for zzzz-no-setting), General/Privacy/About sections, threshold and quarantine texts, Smart Boost toggle status, 5 reset buttons, privacy root/count/list/network/not-stored, about version/licence/build date, help sheet Settings topic, Feedback preview, disabled then enabled actions, saved bundle file checked; R3-10 apps audit re-run 23/23 |
| Python gates | registry 64 features / 5 core; repo-audit 0 errors / 302 warnings; ignore-check 0 errors; unsafe-check 0 errors / 11 vendored warnings; L35 OK 16 guarded crates |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-11): Start with Windows write, quiet mode,
floating toolbar, guided tour, readiness check and Features reset are not built; the diagnostic preview
reports counters and Windows description Unavailable with reasons. **Not checked:** those unbuilt parts,
Open GitHub issue browser launch, data/log folder open buttons, a real screenshot attach, Light/Dark
screenshots at 360/460/640/1280, other locales, `cargo geiger`, CI and push. **Next card:** V10-R3-12
(Home, Cleanup center, Toolbox, notification center, Capture and Act, region capture, text toolbar).

| Area | Evidence |
|---|---|
| Pure logic | `fpm-system`: `toolbox_catalog.rs`, `toolbox.rs`, `toolbox_layout.rs`, `text_tools.rs`, `notifications.rs`, `capture_tools.rs`; `fpm-nav` adds the `capture` page key and help topic |
| Golden vectors | `contracts/golden/fpm-system/{toolbox-catalog,toolbox-shortcuts,toolbox-layout,text-cleaner,unit-colors,notifications,capture-tools}.json` (7 files / 7 vectors; totals 77 files / 178 vectors) from `ToolboxGoldenVectorExporterTests` and `CaptureGoldenVectorExporterTests`; `toolbox_golden.rs` 3 tests, `text_tools_golden.rs` 2, `capture_tools_golden.rs` 2, coverage 3 |
| Shell | `toolbox_page.rs`, `toolbox_launch.rs`, `toolbox_layout_io.rs`, `ps_run.rs`, `capture_page.rs`, `capture_files.rs`, `notifications_page.rs`; 24 Tauri commands in `main.rs`; cleanup-complete notification hook |
| UI | `ui/toolbox.js`, `ui/capture.js`, `ui/capture_focus.js`, `ui/notifications.js`; Toolbox and layout cards, Capture & Act tabs and overlay, Home Capture & Act card, header notification centre; `nav.js` calls the new show/refresh hooks |
| C# gates | build 0 warnings / 0 errors; full tests **1329 passed / 0 failed**; exporter filter 65 passed including the 7 new golden files |
| Rust gates | fmt 0; clippy `-D warnings` 0; `cargo build -p fpm-app-shell --locked` exit 0; workspace tests 121 suites / 494 passed / 0 failed |
| UIA audit | `tools/audit-shell-toolbox-capture-uia.ps1` **34/34 PASS** (`artifacts/v10-r3-12-toolbox-capture-uia.csv`): Home Capture & Act card and shortcut strip, notification empty/mark-all-read/clear, Toolbox cards, layout preview, 25 tool buttons, floating/text-selection preferences, invalid and valid shortcut, pin/hide/restore, Text filter, layout reset/export/import, Capture text cleaner, unit conversion and error, hash missing file, OCR Unavailable, focus start/pause/reset, region overlay open and cancel |
| Python gates | registry 64 features / 5 core; repo-audit 0 errors / 302 warnings; ignore-check 0 after removing generated `rust/crates/app-shell/gen/`; unsafe-check 0 errors / 11 vendored warnings; L35 OK 16 guarded crates |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-12): the floating toolbar window, text
selection surface, tray notifications and OCR are not built; the region crop saves a PNG without OCR;
JPG quality is ignored; the focus timer is page-local. **Not checked:** those unbuilt parts, a real
cleanup-complete notification, real image resize, a real mouse color pick, Light/Dark screenshots at
360/460/640/1280, other locales, `cargo geiger`, CI and push. **Next card:** V10-R4-01 (Audio Guard
core).

## V10-R4-01 Audio Guard core (2026-12-29)

| Area | Evidence |
|---|---|
| Pure logic | `fpm-audio`: `models.rs`, `versioned_list.rs`, `journal.rs`, `debouncer.rs`, `guardian.rs`, `clock.rs`, `timer.rs`, `traits.rs`, `options.rs`, `controller.rs` + `controller_mute/restore/device.rs`; crate forbids `unsafe` and has no network |
| Windows backend | `fpm-win/src/audio/{mod,endpoints,sessions,notifications}.rs` (audited `windows` crate COM calls: endpoint enumeration/properties, `IAudioEndpointVolume`, `IAudioSessionManager2`/`ISimpleAudioVolume`, `IMMNotificationClient` on a dedicated MTA thread); `fpm-audio/src/backend.rs` implements the traits; all `unsafe` blocks in `fpm-win` have `// SAFETY:` |
| Golden vectors | `contracts/golden/fpm-audio/` 20 files / 20 vectors: 15 `controller-*`, `debouncer`, `guardian-name`, `journal-file`, `journal-file-blocked`, `versioned-list` (totals **97 files / 198 vectors**) from `AudioGuardGolden*Tests`; C# filter **20/20** with `FPM_EXPORT_GOLDEN=1` export and normal compare, files unchanged; Rust `fpm-audio` **10 unit + 21 golden tests pass** |
| Shell | `app-shell/src/audio_guard.rs` + 7 Tauri commands (`audio_guard_state/refresh/pause/resume/mute_now/restore_all/undo_last`), `start_at_launch`, `AudioGuardEnabled`/feature sync; no COM while Off |
| UI | `ui/audio_guard.js` and `audio-guard-card` in `index.html`, `nav.js` hook; feature `protect.audio-guard`, page key `audio-guard`; shows state/detail, warning, default device, connection, last event, journal, endpoints, active apps, owned changes and Pause/Resume/Mute now/Unmute all/Undo last |
| C# gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; full `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false`; AudioGuard golden filter export + compare | Build 0 warnings / 0 errors; tests **1349 passed / 0 failed**; exporter filter **20/20**; export rewrote no golden file |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy `--all-targets --locked --offline -- -D warnings`; workspace tests `--locked --offline` | fmt 0; clippy 0; tests **124 suites / 525 passed / 0 failed** |
| UIA audit | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-audio-guard-uia.ps1` | **16/16 PASS** (`artifacts/v10-r4-01-audio-guard-uia.csv`): page visible when feature on, Off state and honest reason, Unavailable shown while off, all core controls and disabled states, Settings → Features toggle writes `AudioGuardEnabled` false/true, Watching after enable, journal text, Pause → Paused, Resume → Watching, Refresh, Mute now enabled but **not clicked**, restore/undo disabled with no owned changes |
| Python gates | `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `rust-no-network-test.py` | registry OK 64 features / 5 core; repo-audit 0 errors / 302 warnings; ignore-check 0 after removing generated `gen/`; unsafe-check 0 errors / 11 vendored warnings; L35 OK 17 guarded crates (adds `fpm-audio`) |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R4-01): this card ports the core page; battery,
rules, whole-system/per-app mode, restore options, quiet hours, hotkey, auto-start, tray and timed
pause stay for R4-02/R4-03. **Not checked:** real hardware mute/restore, mute-by-app and safe cap
(the audit did not click Mute now), real Bluetooth disconnect/reconnect events and 3 s debounce on
physical hardware, real crash-journal recovery against audio hardware, coexistence with Audio
Guardian running, Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, CI and
push. **Next card:** V10-R4-02 (Audio Guard power and rules).


## V10-R4-02 Audio Guard power and rules (2026-12-29)

| Area | Evidence |
|---|---|
| Pure logic | `fpm-audio`: `battery.rs` (`BatteryReader`, `BluetoothBatteryDevice`, `AudioBatteryReading`, `NO_DEVICE_REASON`, `NOT_REPORTED_REASON`), `power.rs` (`AudioGuardMode`, `PowerSnapshot`, `LocalMoment`, `AudioClock`, `PowerWatcher`/`PowerListener`, `AudioQuietHours`, `AudioFactSource`, `AudioGuardFactSource`), `rules.rs` + `rules_runtime.rs` (`AudioRuleOptions`, `MediaKeySender`, `AudioRuleCoordinator` with attach/detach, `evaluate_now`, `test_now`, power/device callbacks, volume memory, per-app/speaker mute, cap, notify, optional media pause); crate keeps `#![forbid(unsafe_code)]` and no network |
| Windows backend | `fpm-win/src/battery.rs` read-only cfgmgr32 Bluetooth battery/name properties; `fpm-win/src/power_watch.rs` hidden notification window (`RegisterPowerSettingNotification` for battery saver/lid, `WTSRegisterSessionNotification`, `WM_POWERBROADCAST`/`WM_WTSSESSION_CHANGE`), `local_moment` (`GetLocalTime`), `system_battery_saver_active` (`GetSystemPowerStatus` flag), `send_media_play_pause`; `fpm-audio/src/backend_power.rs` adapters and multi-listener `WindowsDeviceWatcher`; all `unsafe` blocks have `// SAFETY:` |
| Golden vectors | `contracts/golden/fpm-audio/{quiet-hours,battery-reader,audio-facts,audio-rules-power,audio-rules-actions}.json` (5 files / 1 vector each; `fpm-audio` 25 files / 25 vectors; totals **102 files / 203 vectors**) from `AudioGuardGoldenPowerTests` and `AudioGuardGoldenRuleTests`; full C# tests compare them in normal mode; Rust `fpm-audio` **10 unit + 26 golden tests pass** |
| Settings | `fpm-settings`: Audio Guard fields (mode, safe cap 40, pause media, volume memory, quiet hours, per-app processes, auto-start, notifications, explainer, restore on reconnect, restore delay, hotkey, hotkey enabled) with C# defaults; enums moved to `enums.rs`; settings tests **8/8 pass** |
| Shell | `audio_guard.rs` wires coordinator/power/battery/facts/rules live and remains inert while Off; `audio_guard_payload.rs`; `audio_guard_rules.rs`; 8 new commands in `main.rs` (`audio_guard_toggle_rule/test_rule/set_mode/set_option/set_cap/set_restore_delay/set_quiet_hours/toggle_app`); shared `rules/overrides.json` load/save; live updates for options, quiet hours, restore delay and coordinator rules |
| UI | `ui/audio_guard.js` and `audio-guard-card` in `index.html`: battery summary/parts/unavailable reason, rule list with enable checkbox and Test now, mode buttons, restore/volume-memory/media-pause/safe-cap options, quiet-hours enabled/window/weekdays, per-app apps; feature id `protect.audio-guard`, page key `audio-guard` unchanged |
| C# gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; full `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` (compares golden vectors) | Build 0 warnings / 0 errors; tests **1354 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy `--all-targets --locked --offline -- -D warnings`; workspace tests `--locked --offline`; `cargo build -p fpm-app-shell --offline` | fmt 0; clippy 0; tests **124 suites / 530 passed / 0 failed**; shell build exit 0 |
| UIA audit | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-audio-guard-uia.ps1` | **27/27 PASS** on the final run (`artifacts/v10-r4-02-audio-guard-uia.csv`): existing 16 checks plus battery card, mode text/Per app/Whole system settings writes, rule toggle and Test now result, volume-memory and quiet-hours option saves, safe-cap and restore-delay controls. An earlier run failed at the existing feature-toggle timing step and cascaded (19 failures); reruns passed. Mute now was **not clicked** |
| Python gates | `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `rust-no-network-test.py` | registry OK 64 features / 5 core; repo-audit 0 errors / 302 warnings; ignore-check 0 after removing generated `gen/`; unsafe-check 0 errors / 11 vendored warnings; L35 OK 17 guarded crates |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R4-02): Audio-scope-only coordinator engine,
session-only Test now text, HTML quiet-hours controls, and hotkey/auto-start/tray/notifications/timed
pause/`--background` left for R4-03. **Not checked:** real cfgmgr32 Bluetooth battery values, physical
lid/battery-saver/session-lock notifications, real media key pause on disconnect, volume memory across a
real reconnect, real rule actions on audio hardware, Light/Dark screenshots at 360/460/640/1280, other
locales, `cargo geiger`, CI and push. **Next card:** V10-R4-03 (Audio Guard UI, tray, `--background`).

## V10-R4-03 Audio Guard UI, tray, --background (2026-12-30)

| Area | Evidence |
|---|---|
| Pure logic | `fpm-audio`: `hotkey.rs` (parse/validate/display, Health check and Capture & Act conflicts, default `Ctrl+Alt+M`), `tray.rs` (state tooltip capped at 63 chars, state colours, menu enable flags), `autostart.rs` (`RunValueStore`, `RUN_VALUE_NAME`, exact sign-in messages, portable refusal); crate keeps `#![forbid(unsafe_code)]` and no network |
| Windows backend | `fpm-win/src/hotkey.rs` message-only window and `RegisterHotKey`/`UnregisterHotKey` with `MOD_NOREPEAT`, id `0x4650`, `WM_HOTKEY` callback, stop/unregister; `fpm-win/src/run_value.rs` HKCU Run get/set/delete for the opt-in `FPM-AudioGuard` value; all `unsafe` blocks have `// SAFETY:` |
| Golden vectors | `contracts/golden/fpm-audio/{audio-guard-hotkey,audio-guard-tray,audio-guard-autostart}.json` (3 files / 1 vector each; `fpm-audio` 28 files / 28 vectors; totals **105 files / 206 vectors**) from `AudioGuardGoldenR403Tests`; full C# tests compare them in normal mode; Rust `fpm-audio` **14 unit + 29 golden tests pass** (workspace total **124 suites / 537 passed**) |
| Shell | `audio_guard_r403.rs` (observer history, state/event/warning rows, 60 s notification throttle, in-app notification-centre push, tray sync, pause status), `audio_guard_actions.rs` (generation-cancelled timed pause and auto-resume, after-settings sync, opt-in auto-start sync with portable refusal, hotkey registration/status, tray actions, hotkey mute/unmute), `audio_guard_commands.rs` (`pause_timed`, `apply_hotkey`, `set_auto_start`, startup init, feature refresh), `audio_guard_tray.rs` (background Tauri tray worker: state-coloured 16x16 icon, tooltip, Open/Pause 15 min/Pause 1 h/Pause until restart/Resume/Mute now/Unmute now/Quit menu, double-click opens Audio Guard); `main.rs` adds `--background` (exits quietly when off, hidden window with tray when on), window starts hidden and shows on normal launch, feature/settings saves refresh Audio Guard live |
| UI | `ui/index.html`, `ui/audio_guard.js`, `ui/audio_guard_r403.js`: history with All/Mute/Restore/Event filter, Undo history, Pause 15 min/1 h and pause-until text, auto-start toggle/status, notifications toggle/note, hotkey toggle/field/Apply/error/status, restore-delay and safe-cap option buttons, notification-centre entry after mute/restore, tray-open and change event listeners; feature id `protect.audio-guard`, page key `audio-guard` unchanged |
| C# gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; full `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` (compares golden vectors) | Build 0 warnings / 0 errors; tests **1357 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy `--all-targets --locked --offline -- -D warnings`; workspace tests `--locked --offline`; `cargo build -p fpm-app-shell --offline` | fmt 0; clippy 0; tests **124 suites / 537 passed / 0 failed**; shell build exit 0 |
| UIA audit | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-audio-guard-uia.ps1` | **40/40 PASS** on the final rerun (`artifacts/v10-r4-03-audio-guard-uia.csv`; one earlier final run failed the existing Whole-system mode save check, rerun passed): existing 27 checks plus history/filter, Undo history, Pause 15 min/1 h status, auto-start control off/status (not clicked), notifications toggle, hotkey conflict/save/status, option buttons, `--background` off exits and on starts hidden. Hotkey was saved but not pressed; auto-start was not toggled (no registry write); Mute now was not clicked |
| Python gates | `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `rust-no-network-test.py` | registry OK 64 features / 5 core; repo-audit 0 errors / 302 warnings; ignore-check 0 after removing generated `gen/`; unsafe-check 0 errors / 11 vendored warnings; L35 OK 17 guarded crates |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R4-03): in-app notification centre only (no tray
balloon), auto-start startup skip when off, no Capture & Act shortcut conflict in Rust, tray/menu policy
details. **Not checked:** live tray icon visibility/colour/menu click, tray open/pause/mute/quit actions
and double-click navigation on the Windows taskbar; live global hotkey chord firing and conflict/registration
state on a real desktop; real HKCU Run value write/remove and sign-in `--background` launch for auto-start
(registry wrapper not live-tested); timed auto-resume after 15 minutes (only pause status checked); real
audio hardware mute/restore/hotkey actions; Light/Dark screenshots at 360/460/640/1280, other locales,
`cargo geiger`, GitHub CI and push. **Next card:** V10-R4-04 (`fpm-helper` typed commands, image check, DACL).

## V10-R4-04 Elevated helper (2026-12-30)

Added the `fpm-helper` crate (`rust/crates/helper`, workspace binary `fpm-helper.exe`, embedded
`requireAdministrator` manifest via `embed-resource`, `#![forbid(unsafe_code)]`; no `unsafe` outside
`fpm-win`). Modules: `protocol.rs` (C#-parity `HelperCommand`/`HelperRequest`/`HelperResponse`, command
names case-insensitive, numeric enum values 0..10, defaults, unknown fields ignored; compact line JSON),
`policy.rs` (pipe-name resolution matching `Program.ResolvePipeName`; client image allow-list
`FPM.exe`/`fpm-app-shell.exe` in the helper folder), `hosts.rs` (domain validation, FPM block
apply/remove, timestamped backups and newest-20 retention), `clean.rs` (fixed elevated roots, age,
reparse skip, path guard, read-only clearing, skipped counts, update-service stop/start with guaranteed
restart), `process_runner.rs` (fixed PowerShell restore point, SFC, DISM, CHKDSK, Sandbox DISM,
allow-listed service restart; fixed executable/arguments only; 1 MiB stream cap and timeout kill),
`dispatch.rs`, `server.rs` (one-shot user-only pipe server, 60 s connect/request timeout, 8 192-byte
request cap, client image check before reading a request, dispatch panic fallback, legacy log folder)
and `main.rs`.

`fpm-win` additions: `helper.rs` (`process_image_path` via `OpenProcess` + `QueryFullProcessImageNameW`),
`privilege.rs` (`enable_privilege("SeSecurityPrivilege")`), `services.rs` (audited SCM
`stop_service_if_running`/`start_service` with status polling), `pipe.rs` (`current_user_sid`, medium
integrity label added when `SeSecurityPrivilege` is available, `UserOnlyPipeConnection::client_process_id`),
`Cargo.toml` `Win32_System_Services` feature, `lib.rs` exports.

C# exporter: `app/tests/PCManager.Tests/HelperGoldenR404Tests.cs` emits
`contracts/golden/fpm-helper/helper-protocol.json` and `helper-hosts-backup.json`.

Evidence (commands run):
- `dotnet restore PCManager.sln -nodeReuse:false -m:1` exit 0.
- `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`: **0 warnings / 0 errors**.
- `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false`: **1359 passed / 0 failed** (1357 + 2 new R4-04 facts).
- `cd rust && cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked --offline -- -D warnings`: exit 0.
- `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked --offline`: **130 suites / 551 passed / 0 failed** (new `fpm-helper`: 2 unit + 1 coverage + 1 hosts golden + 3 protocol golden + 7 behaviour = 14 tests; `fpm-win` `pipe_acl` 3/3 incl. client PID/SID/image checks).
- `python tools/registry-check.py --repo .`: OK 64 features / 5 core.
- `python tools/repo-audit.py`: 0 errors / 302 warnings (unchanged).
- `python tools/ignore-check.py`: 0 problems (after removing `rust/crates/app-shell/gen`).
- `python tools/unsafe-check.py`: 0 errors / 11 vendored warnings; L35 OK 18 guarded crates (`fpm-helper` added).
- `python tools/rust-no-network-test.py`: L35 output OK (no network tests added).

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R4-04): client image check added beyond C#, debloat
commands deferred to V10-R4-05 with honest unavailable failure, medium integrity label conditional on
`SeSecurityPrivilege` (production elevated helper has it; unelevated tests use DACL-only), binary name
`fpm-helper.exe`, 1 MiB output cap on fixed processes, legacy log folder kept.

**Not checked:** live elevated/UAC launch and a real `FPM.exe`-to-helper pipe exchange; live service
stop/start; real SFC/DISM/CHKDSK runs, real System Restore point and real hosts-file writes; debloat
commands/engine (V10-R4-05); UIA page audit (no page in this card); Light/Dark screenshots, other locales,
`cargo geiger`, GitHub CI and push. **Next card:** V10-R4-05 (Windows debloat engine).

## V10-R4-05 Windows debloat engine (2026-12-30)

| Area | Evidence |
|---|---|
| Pure logic | `fpm-debloat-win`: `catalog.rs` (embedded catalog load/validation), `model.rs` + `state.rs` (catalog/action/probe/plan/run/helper types), `planner.rs` (conflicts/order/selection), `presets.rs` + `preset_file.rs`, `targets.rs` (current user, SID, default profile, offline hive), `restore_guard.rs`, `command_line.rs`, `page.rs`, `journal.rs` (journal + registry backup), `engine.rs` + `clock.rs` (detect/apply/rollback/undo/restore point), `helper_registry.rs` + `helper.rs` (catalog-scoped helper commands); crate keeps `#![forbid(unsafe_code)]` and no network |
| Windows backend | `fpm-win/src/registry_ops.rs` adds audited typed registry read/write/delete, key existence, `RegLoadKey`/`RegUnLoadKey` and `os_build_number`; all `unsafe` blocks have `// SAFETY:`; `fpm-helper/src/debloat.rs` implements registry/DISM/ProfileList/offline-hive adapters and `dispatch.rs` routes `ApplyTweak`/`RevertTweak`/`DetectTweak` to `fpm-debloat-win` |
| Golden vectors | `contracts/golden/fpm-debloat-win/*.json` (18 files / 1 vector each, 18 behaviours; `fpm-debloat-win` 18 files / 18 vectors; totals **125 files / 226 vectors**) from `DebloatGoldenR405{Core,Ui,Page,Engine}Tests`; full C# tests compare them in normal mode; Rust `fpm-debloat-win` **18 tests pass** (`golden_core` 5, `golden_page` 2, `golden_engine` 1 over 9 cases, `golden_coverage` 1 over 18 behaviours, `helper_behaviour`/`helper_offline` 9) |
| Helper | `fpm-helper` debloat commands now execute the shared engine; `fpm-helper` golden protocol 3/3 and behaviour 7/7 tests pass; unsupported actions refused before capture; restore guard and undo flow match the oracle |
| C# gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; full `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` (compares golden vectors) | Build 0 warnings / 0 errors; tests **1367 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy `--all-targets --locked --offline -- -D warnings`; workspace tests `--locked --offline` | fmt 0; clippy 0; tests **138 suites / 569 passed / 0 failed** |
| Python gates | `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `rust-no-network-test.py` | registry OK 64 features / 5 core; repo-audit 0 errors / 302 warnings; ignore-check 0 after removing generated `gen/`; unsafe-check 0 errors / 11 vendored warnings; L35 OK 19 guarded crates |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R4-05): UTC run-id suffix/counter and UTC timestamp
format, audited `fpm-win` registry/hive wrappers, and helper adapters over fixed-argument `dism.exe`.
**Not checked:** real registry writes/deletes and hive load/unload through the helper, real DISM feature
enable/disable, a live elevated/UAC helper launch and pipe exchange, real restore point/SFC/DISM/CHKDSK/hosts
operations, UIA (no page in this card), Light/Dark screenshots, other locales, `cargo geiger`, CI and push.
**Next card:** V10-R4-06 (Windows debloat UI and CLI).
## V10-R4-06 Windows debloat UI and CLI (2026-12-31)

| Area | Evidence |
|---|---|
| Pure logic | `fpm-debloat-win/src/view.rs` (target options/labels, tweak row text, plan rows, review lines, history rows, apps labels) and `cli_text.rs` (banner, usage, refusal/plan/dry-run/prompt/applied/completed/rolled-back/stopped results mirroring `DebloatCliFormat`); `debloat.rs`, `debloat_runs.rs`, `debloat_advanced.rs`, `debloat_state.rs`, `debloat_payload.rs`, `debloat_profiles.rs`, `debloat_helper.rs`, `debloat_cli_core.rs`, `debloat_cli.rs`, `debloat_commands.rs` in `fpm-app-shell`; `fpm-win/helper_client.rs` (elevated `ShellExecuteExW`, pipe client, `BCryptGenRandom` hex, console attach, audited `// SAFETY:`) |
| Golden vectors | `contracts/golden/fpm-debloat-win/{debloat-view,debloat-cli-output}.json` (2 files / 1 vector each; `fpm-debloat-win` 20 files / 20 vectors; totals **127 files / 228 vectors**) from `DebloatGoldenR406Tests` + `DebloatCliFormat.cs`; Rust `golden_r406.rs` replays both and `golden_coverage.rs` expects 20 behaviours/20 vectors |
| Shell and CLI | 19 Tauri commands (`debloat_state/refresh/set_filter/set_preset/toggle_tweak/select_all/clear_selection/review/close_review/set_restore_point/detect/apply/undo/set_target/refresh_targets/toggle_app/export_preset/import_preset/check_drift`); `--debloat` dispatched before background/GUI; live helper backend uses `HelperBackend` with `Rc<RefCell<dyn HelperExchange>>`; journal and backups under `<data>/debloat/{journal,backups}`; feature gate returns the disabled message |
| CLI live checks | `FPM_DATA_DIR=<temp> fpm-app-shell.exe --debloat ... --dry-run` with seed enabled: `win11debloat.DisableTelemetry` ready, exit 0; `win11debloat.DisableStartRecommended` skipped on this Windows 10 build 19045 (`Only applies to Windows 11.`), exit 4; feature-off seed, exit 3 with `Refused: Windows debloat is turned off in Settings -> Features.` |
| UI | `debloat-card` in `ui/index.html`, `ui/debloat.js`, `ui/debloat_apps.js`, `nav.js` hook; Windows/Apps tabs, feature-off card, user target, preset files path field, restore point, categories, search, tweak rows with ARIA names, plan summary, review open/cancel, report/error/history, Apps catalog; Android tab shows an honest unavailable note when Android debloat is on |
| UIA audit | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-debloat-uia.ps1` **55/55 PASS** (`artifacts/v10-r4-06-debloat-uia.csv`): feature-on page heading/catalog subtitle/tabs/targets/presets/restore default/categories/tweaks/plan/captions/review open+cancel/Apply hidden/report hidden/error hidden/history empty+disabled undo/refresh profiles/drift with no journal/Apps tab summary+161 rows+removal note/Windows tab return; Android-only honest note and hidden Windows tab; both-off hidden rail. Apply, Detect and Undo were **not clicked** |
| C# gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; full `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` (normal golden compare) | Build 0 warnings / 0 errors; tests **1369 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --offline -- -D warnings`; `cargo build -p fpm-app-shell --offline`; `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --offline`; full workspace test also run | fmt 0; clippy 0; shell build exit 0; tests **139 suites / 581 passed / 0 failed** (full workspace incl. MDM: 169 blocks / 1245 passed) |
| Python and other gates | `tools/lint-xaml.ps1 -Strict`; `tools/contrast-check.ps1`; `dotnet run --project tools/IconGen/IconGen.csproj --no-restore -- --check`; `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py`; `python tools/registry-check.py --repo .` | lint-xaml OK; contrast OK; IconGen 113 icons / 213 geometries up to date; repo-audit **0 errors / 304 warnings**; ignore-check **0 problems** after removing generated `rust/crates/app-shell/gen/`; unsafe-check 0 errors / 11 vendored warnings; L35 OK 19 guarded crates; registry-check not run (`jsonschema` is not installed) |
| Advisory note | `cargo deny check`; `cargo audit` in `rust/` | `cargo deny check`: advisories FAILED (new advisory for existing `rquickjs-sys 0.14.0` via `mdm-engine`/`fpm-dl-sidecar`; bans/licenses/sources ok); `cargo audit`: 1 vulnerability found (`rquickjs-sys`) + 2 allowed warnings. `HEAD` already had `rquickjs-sys 0.14.0`; this card added only internal `fpm-debloat-win`/`fpm-helper` edges to `Cargo.lock`. Not fixed in this card |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R4-06): path field instead of file dialogs,
client-side app filtering, UTC history text, no separate in-progress card, honest Android unavailable
note, and CLI startup order/console attach. **Not checked:** live elevated/UAC helper launch and pipe
exchange through UI/CLI Apply/Detect/Undo (audit never clicked them; CLI core tests use fakes), real
registry writes/undo/restore point/DISM, Android/ADB flows (R4-07/R4-08), Light/Dark screenshots at
360/460/640/1280, other locales, `registry-check.py` (`jsonschema` missing), advisory fixes,
`cargo geiger`, GitHub CI and push. **Next card:** V10-R4-07 (ADB engine).

---

# V10-R4-07 — ADB engine (DONE 2026-12-31)

Added `fpm-adb` (pure Rust, `#![forbid(unsafe_code)]`, no network client) from the C# oracle `Core/Android` and `Services/Android`: ADB models/onboarding/pin, typed command validation and builder, device/getprop/user/package/battery parsers, embedded first-party catalog and FPM/UAD-import parser (`data/fpm_packages.json` copied with its README), package denylist/dependency warnings/scan and verified sequential apply engine, path resolution and service lifecycle with injected runner/signature traits, consent-gated provisioner with injected download/extract source, and snapshots/action log/selection import-export services. Added `AndroidGoldenR407Tests` and goldens `contracts/golden/fpm-adb/{adb-core,adb-commands,adb-packages,adb-catalog}.json` (**4 files / 4 vectors**; totals **131 files / 232 vectors**; `fpm-adb` 4/4). Rust replay: `golden_core.rs` and `golden_rest.rs` (4 golden tests), `behavior_service.rs` (4), `behavior_backup.rs` (2), `behavior_engine.rs` (1), inventory guard 1.

| Gate | Command | Result |
|---|---|---|
| C# build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | 0 warnings / 0 errors |
| C# tests | `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **1371 passed / 0 failed** |
| Rust format/clippy | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --offline -- -D warnings` | fmt clean; clippy 0 |
| Rust tests | `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --offline` | **147 suites / 593 passed / 0 failed**; `fpm-adb` 12 tests plus inventory |
| Python and other gates | `tools/lint-xaml.ps1 -Strict`; `tools/contrast-check.ps1`; `dotnet run --project tools/IconGen/IconGen.csproj --no-restore -- --check`; `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py`; `python tools/registry-check.py --repo .` | lint-xaml OK; contrast OK; IconGen 113 icons / 213 geometries up to date; repo-audit **0 errors / 304 warnings**; ignore-check **0 problems** after removing generated `rust/crates/app-shell/gen/`; unsafe-check 0 errors / 11 vendored warnings; L35 OK 20 guarded crates; registry-check not run (`jsonschema` missing) |
| Advisory note | `cargo deny check`; `cargo audit` in `rust/` | Pre-existing advisory failure in the existing `mdm-engine`/`fpm-dl-sidecar` chain (`rquickjs-sys 0.14.0`) and 2 allowed warnings; this card added only internal `fpm-adb` edge to `Cargo.lock`; not fixed here |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R4-07): engine-only scope (Android UI and UIA audit are V10-R4-08), injected download source with no network client (L26/L35), injected ADB runner/signature adapters, serde JSON parse-error wording, UTC snapshot/log timestamps vs local C# time, selection export trailing newline/first-seen order, and path expansion details. **Not checked:** live `adb.exe`/Android device/driver flows, real Google Authenticode verification, real platform-tools download/ZIP extraction, real package actions, Android UI/UIA (V10-R4-08), Light/Dark screenshots, other locales, `registry-check.py`, advisory fixes, `cargo geiger`, GitHub CI and push. **Next card:** V10-R4-08 (Android UI, snapshots, multi-device).

---

# V10-R4-08 — Android UI, snapshots, multi-device (DONE 2026-12-31)

Completed the Android tab inside Debloat (`advanced.debloat-android` / `AndroidDebloatEnabled`): pure view and action helpers in `fpm-adb/src/{view,view_actions}.rs`; `fpm-settings` `AdbPath`/`AndroidSafetyAcknowledged` persistence; `fpm-app-shell` backend (`android_{state,runtime,payload,actions,batch,commands,tests}.rs`) with 19 Tauri commands; WebView UI (`ui/android.js`, `debloat-android-tab` in `ui/index.html`, tab wiring in `ui/debloat.js`); honest no-download and no-wireless notes; Chinese OEM caution note; inline Apply/Undo/Restore confirmations; and UIA audit script `tools/audit-shell-android-uia.ps1`. Fixed 12 clippy warnings (`clone_into`/`map_or_default`) in `android_actions.rs` and `android_payload.rs`.

| Gate | Command | Result |
|---|---|---|
| Rust format/clippy | `cargo fmt --check`; `cargo clippy -p fpm-adb -p fpm-settings -p fpm-app-shell --all-targets --locked -- -D warnings` | fmt clean; clippy 0 errors / 0 warnings |
| Rust build | `cargo build -p fpm-app-shell --locked` | exit 0 |
| Rust tests | `cargo test -p fpm-adb -p fpm-app-shell --locked` | `fpm-adb` golden (4) + behaviour (7) + inventory (1) PASS; `fpm-app-shell` **41/41 PASS** |
| UIA audit | `powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\audit-shell-android-uia.ps1` | **38/38 PASS** (`artifacts/v10-r4-08-android-uia.csv`): enabled tab, no-download/no-wireless/OEM notes, embedded catalog loaded, disabled-by-default controls, safety toggle, 0 unnamed visible focusables, hidden tab when off |
| Python gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py` | repo-audit **0 errors / 304 warnings**; ignore-check **0 problems** after removing `gen/`; unsafe-check 0 errors / 11 vendored warnings; L35 OK 20 guarded crates |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R4-08). **Not checked:** live Android device/ADB/driver flows, real package apply/undo/snapshot restore, live UAD list import, selection export/import, `rust-anything` CLI (not installed on PATH), Light/Dark screenshots, other locales, `registry-check.py` (`jsonschema` missing), pre-existing `rquickjs-sys 0.14.0` advisory chain, `cargo geiger`, GitHub CI and push. **Next card:** V10-R5-01 (Downloads native UI over existing sidecar).

---

# V10-R5-01 — Downloads page (DONE 2026-12-31)

Added the Downloads page (`tools.downloads`, page key `downloads`) with pure logic ported from C# (`DownloadModels`, `DownloadsRequest`, `DownloadsDiscovery`, `DownloadsFeatureGate`, `BrowserIntegration`), golden vectors exported by `DownloadsGoldenR501Tests` (`contracts/golden/fpm-dl-ui/{downloads-core,browser-integration}.json`, **2 files / 2 vectors**; totals **133 files / 234 vectors**), Rust replay tests in `fpm-app-shell/src/downloads_tests.rs`, Tauri commands (`downloads_state`, `downloads_refresh`, `downloads_add`, `downloads_pause`, `downloads_resume`, `downloads_cancel`, `downloads_integration_refresh`, `downloads_integration_install`, `downloads_integration_remove`), WebView UI (`ui/downloads.js`, `downloads-card` in `ui/index.html`, `ui/nav.js`), and UIA audit `tools/audit-shell-downloads-uia.ps1`.

| Gate | Command | Result |
|---|---|---|
| C# build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| C# golden export/compare | `dotnet test ... --filter DownloadsGoldenR501Tests` (export + compare) | **2/2 PASS** in both modes |
| Rust format/clippy | `cargo fmt --all`; `cargo clippy -p fpm-app-shell --all-targets --locked -- -D warnings` | fmt clean; clippy **0 errors / 0 warnings** |
| Rust tests | `cargo test -p fpm-app-shell --locked` | **43/43 PASS** (includes both golden replay tests) |
| Rust build | `cargo build -p fpm-app-shell --locked` | **exit 0** |
| UIA audit | `powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\audit-shell-downloads-uia.ps1` | **18/18 PASS** (`artifacts/v10-r5-01-downloads-uia.csv`): nav, honest missing sidecar note, sub-feature gates Off, Add panel + empty URL validation, Browser integration (6 browsers, missing `fpm-nmhost.exe` note, disabled Install), 0 unnamed visible focusables |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R5-01). **Not checked:** live `fpm-downloads.exe` IPC supervision/queue actions (V10-R5-02), live HKCU native-messaging registration (V10-R5-03), Light/Dark screenshots, other locales, `registry-check.py`, pre-existing `rquickjs-sys 0.14.0` advisory chain, `cargo geiger`, GitHub CI and push. **Next card:** V10-R5-02 (`fpm-dl` supervisor/discovery/restart policy parity).

---

# V10-R5-02 — Sidecar supervisor (DONE 2026-12-31)

Ported `SidecarRestartPolicy`, `SidecarHandshake` (`hello` -> `init` -> `ready`), and async event filtering into `fpm-app-shell/src/downloads_supervisor.rs`, exported golden vector `contracts/golden/fpm-dl-ui/sidecar-supervisor.json` (**1 file / 1 vector; totals 134 files / 235 vectors**) from `DownloadsSupervisorGoldenR502Tests`, added Rust replay tests in `downloads_supervisor_tests.rs`, displayed the restart policy summary on the Downloads page (`downloads_runtime.rs`, `ui/downloads.js`, `ui/index.html`), and extended `tools/audit-shell-downloads-uia.ps1`.

| Gate | Command | Result |
|---|---|---|
| C# build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| C# golden export/compare | `dotnet test ... --filter DownloadsSupervisorGoldenR502Tests` (export + compare) | **1/1 PASS** in both modes |
| Rust format/clippy | `cargo fmt --all`; `cargo clippy -p fpm-app-shell --all-targets --locked -- -D warnings` | fmt clean; clippy **0 errors / 0 warnings** |
| Rust tests | `cargo test -p fpm-app-shell --locked` | **45/45 PASS** (includes both supervisor/handshake golden replay tests) |
| Rust build | `cargo build -p fpm-app-shell --locked` | **exit 0** |
| UIA audit | `powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\audit-shell-downloads-uia.ps1` | **19/19 PASS** (`artifacts/v10-r5-01-downloads-uia.csv`) |
| Python gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py` | repo-audit **0 errors / 304 warnings**; ignore-check **0 problems**; unsafe-check **0 errors / 11 vendored warnings**; L35 OK |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R5-02). **Not checked:** live `fpm-downloads.exe` spawn/pipe I/O/crash-restart loop, live HKCU native-messaging registration (V10-R5-03), Light/Dark screenshots, other locales, `registry-check.py`, pre-existing `rquickjs-sys 0.14.0` advisory chain, `cargo geiger`, GitHub CI and push. **Next card:** V10-R5-03 (native-messaging + extensions parity).

---

# V10-R5-03 — Native messaging and extensions (DONE 2026-12-31)

Completed the R5 phase: added audited `HKCU\`-only native-messaging registry helpers in `fpm-win/src/native_messaging.rs` (L30), ported `BrowserIntegrationService` with read-back verification and clean removal in `fpm-app-shell/src/downloads_browser_service.rs`, wired live HKCU reads/writes into `downloads_runtime.rs`, exported golden vector `contracts/golden/fpm-dl-ui/browser-integration-service.json` (**1 file / 1 vector; totals 135 files / 236 vectors**) from `BrowserIntegrationGoldenR503Tests`, and added Rust replay + extension manifest contract tests (`downloads_browser_service_tests.rs`).

| Gate | Command | Result |
|---|---|---|
| C# build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| C# golden export/compare | `dotnet test ... --filter BrowserIntegrationGoldenR503Tests` (export + compare) | **1/1 PASS** in both modes |
| Rust format/clippy | `cargo fmt --all`; `cargo clippy -p fpm-win -p fpm-dl-nmhost -p fpm-app-shell --all-targets --locked -- -D warnings` | fmt clean; clippy **0 errors / 0 warnings** |
| Rust tests | `cargo test -p fpm-dl-nmhost -p fpm-app-shell --locked` | `fpm-app-shell` **47/47 PASS**; `fpm-dl-nmhost` **3/3 PASS** |
| Rust build | `cargo build -p fpm-app-shell --locked` | **exit 0** |
| UIA audit | `powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\audit-shell-downloads-uia.ps1` | **19/19 PASS** |
| Python gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py` | repo-audit **0 errors / 304 warnings**; ignore-check **0 problems**; unsafe-check **0 errors / 11 vendored warnings**; L35 OK (20 guarded crates) |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R5-03). **Not checked:** live HKCU install/remove against a packaged `fpm-nmhost.exe`, loading unpacked extensions in real browsers, Light/Dark screenshots, other locales, `registry-check.py`, pre-existing `rquickjs-sys 0.14.0` advisory chain, `cargo geiger`, GitHub CI and push. **Next phase:** **R6 Shell surfaces** — card **V10-R6-01** (tray + notifications + Jump List + hotkey).

---

# V10-R6-01 — Tray, notifications, Jump List, hotkey (DONE 2026-12-31)

Ported the pure shell-surface catalogs and rules (`JumpListCatalog`, `TrayRoutes.Pages`, `GlobalHotkeys.HealthCheck`, `HotkeyChord`, `NotificationKind`, `NotificationPolicy`, `NotificationBalloonRoute`) into `fpm-app-shell/src/shell_surfaces.rs`, exported golden vector `contracts/golden/fpm-shell-surfaces/shell-surfaces.json` (**1 file / 1 vector; totals 136 files / 237 vectors**) from `ShellSurfacesGoldenR601Tests`, and added Rust replay tests in `shell_surfaces_tests.rs`.

| Gate | Command | Result |
|---|---|---|
| C# build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| C# golden export/compare | `dotnet test ... --filter ShellSurfacesGoldenR601Tests` (export + compare) | **1/1 PASS** in both modes |
| Rust format/clippy | `cargo fmt --all`; `cargo clippy -p fpm-app-shell --all-targets --locked -- -D warnings` | fmt clean; clippy **0 errors / 0 warnings** |
| Rust tests | `cargo test -p fpm-app-shell --locked` | **48/48 PASS** |
| Rust build | `cargo build -p fpm-app-shell --locked` | **exit 0** |
| Python gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py` | repo-audit **0 errors / 304 warnings**; ignore-check **0 problems**; unsafe-check **0 errors / 11 vendored warnings**; L35 OK (20 guarded crates) |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R6-01). **Not checked:** live Windows taskbar Jump List COM registration, live `SHOW:` single-instance pipe relay, live `Ctrl+Alt+Shift+H` trigger, live tray balloon notifications, Light/Dark screenshots, other locales, `registry-check.py`, pre-existing `rquickjs-sys 0.14.0` advisory chain, `cargo geiger`, GitHub CI and push. **Next card:** **V10-R6-02** (floating toolbar: dock, drawer, tuck).

---

# V10-R6-02 — Floating toolbar (DONE 2026-12-31)

Ported the pure floating toolbar docking and memory ring geometry (`DockMath`, `WindowBoundsTable.Clamp`, `ToolbarRingGeometry`) into `fpm-app-shell/src/toolbar_dock.rs`, exported golden vector `contracts/golden/fpm-toolbar/toolbar-dock.json` (**1 file / 1 vector; totals 137 files / 238 vectors**) from `ToolbarGoldenR602Tests`, and added Rust replay tests in `toolbar_dock_tests.rs`.

| Gate | Command | Result |
|---|---|---|
| C# build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| C# golden export/compare | `dotnet test ... --filter ToolbarGoldenR602Tests` (export + compare) | **1/1 PASS** in both modes |
| Rust format/clippy | `cargo fmt --all`; `cargo clippy -p fpm-app-shell --all-targets --locked -- -D warnings` | fmt clean; clippy **0 errors / 0 warnings** |
| Rust tests | `cargo test -p fpm-app-shell --locked` | **49/49 PASS** |
| Rust build | `cargo build -p fpm-app-shell --locked` | **exit 0** |
| Python gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py` | repo-audit **0 errors / 304 warnings**; ignore-check **0 problems**; unsafe-check **0 errors / 11 vendored warnings**; L35 OK (20 guarded crates) |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R6-02). **Not checked:** live always-on-top floating toolbar window, edge snapping, drawer/tuck UI, DPI moves, `--toolbar-only` mode, Light/Dark screenshots, other locales, `registry-check.py`, pre-existing `rquickjs-sys 0.14.0` advisory chain, `cargo geiger`, GitHub CI and push. **Next card:** **V10-R6-03** (toolbar editor and widgets).

---

# V10-R6-03 — Toolbar editor and widgets (DONE 2026-12-31)

Verified that the toolbar editor and widget layout rules ported in V10-R3-12 (`fpm-system/src/toolbox_layout.rs`, `contracts/golden/fpm-system/toolbox-layout.json`, `fpm-app-shell/src/toolbox_layout_io.rs`, `ui/toolbox.js`) remain green. During verification, `fpm-golden` caught that the 6 new golden JSON files from R5-01…R6-02 were missing the array envelope and trailing `\n`; fixed all 5 C# exporters to use `GoldenVectorExportIo.ArrayJson(...)` and updated the Rust test loaders accordingly.

| Gate | Command | Result |
|---|---|---|
| C# build + golden export/compare | `dotnet build ...` + `dotnet test ... --filter "DownloadsGoldenR501Tests\|DownloadsSupervisorGoldenR502Tests\|BrowserIntegrationGoldenR503Tests\|ShellSurfacesGoldenR601Tests\|ToolbarGoldenR602Tests"` | **0 warnings / 0 errors**; **6/6 PASS** (export + compare) |
| Rust `fpm-system` toolbox tests | `cargo test -p fpm-system --locked toolbox` | **5/5 unit PASS**; **3/3 `toolbox_golden` PASS** |
| Rust `fpm-app-shell` clippy + tests | `cargo clippy -p fpm-app-shell --all-targets --locked -- -D warnings`; `cargo test -p fpm-app-shell --locked` | clippy **0 errors / 0 warnings**; **49/49 PASS** |
| UIA audit | `powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\audit-shell-toolbox-capture-uia.ps1` | **34/34 PASS** (`failed=0`, `artifacts/v10-r3-12-toolbox-capture-uia.csv`) |

**Not checked:** live floating toolbar widget rendering inside a secondary always-on-top window, Light/Dark screenshots, other locales, `registry-check.py`, pre-existing `rquickjs-sys 0.14.0` advisory chain, `cargo geiger`, GitHub CI and push. **Next card:** **V10-R6-04** (popups, toasts, dialogs).

---

# V10-R6-04 — Popups, toasts, dialogs (DONE 2026-12-31)

Ported the pure dialog, toast, popup, and lifetime policy logic (`AppLifetimePolicy`, `ExitAction`, `ExitPreference`, `CloseAction`, `UndoToastViewModel.Lifetime`, `CrashDialogWindow` report formatting, `PopupSourceInfo.SeenLabel`) into `fpm-app-shell/src/dialogs_toasts.rs`, exported golden vector `contracts/golden/fpm-dialogs/dialogs-toasts.json` (**1 file / 1 vector; totals 138 files / 239 vectors**) from `DialogsGoldenR604Tests`, and added Rust replay tests in `dialogs_toasts_tests.rs`.

| Gate | Command | Result |
|---|---|---|
| C# build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| C# golden export/compare | `dotnet test ... --filter DialogsGoldenR604Tests` (export + compare) | **1/1 PASS** in both modes |
| Rust format/clippy | `cargo fmt --all`; `cargo clippy -p fpm-app-shell --all-targets --locked -- -D warnings` | fmt clean; clippy **0 errors / 0 warnings** |
| Rust tests | `cargo test -p fpm-app-shell --locked` | **50/50 PASS** |
| Rust build | `cargo build -p fpm-app-shell --locked` | **exit 0** |
| Python gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py` | repo-audit **0 errors / 304 warnings**; ignore-check **0 problems**; unsafe-check **0 errors / 11 vendored warnings**; L35 OK (20 guarded crates) |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R6-04). **Not checked:** live ExitDialog prompt, CrashDialogWindow Restart/Close, 6-second UndoToast auto-dismiss, Light/Dark screenshots, other locales, `registry-check.py`, pre-existing `rquickjs-sys 0.14.0` advisory chain, `cargo geiger`, GitHub CI and push. **Next card:** **V10-R6-05** (onboarding, tour, help).

---

# V10-R6-05 — Onboarding, tour, help (DONE 2026-12-31)

Completed Phase R6: ported the pure coach-mark tour catalog, anchor-skipping `tour_move`, and `TourState` tracker (`TourCatalog.Steps`, `TourPlan.Move`, `TourViewModel`) into `fpm-app-shell/src/onboarding_tour.rs`, exported golden vector `contracts/golden/fpm-onboarding/onboarding-tour.json` (**1 file / 1 vector; totals 139 files / 240 vectors**) from `OnboardingTourGoldenR605Tests`, and added Rust replay tests in `onboarding_tour_tests.rs`.

| Gate | Command | Result |
|---|---|---|
| C# build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings / 0 errors** |
| C# golden export/compare | `dotnet test ... --filter OnboardingTourGoldenR605Tests` (export + compare) | **1/1 PASS** in both modes |
| Rust format/clippy | `cargo fmt --all`; `cargo clippy -p fpm-app-shell --all-targets --locked -- -D warnings` | fmt clean; clippy **0 errors / 0 warnings** |
| Rust tests | `cargo test -p fpm-app-shell --locked` | **51/51 PASS** |
| Rust build | `cargo build -p fpm-app-shell --locked` | **exit 0** |
| Python gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py` | repo-audit **0 errors / 304 warnings**; ignore-check **0 problems**; unsafe-check **0 errors / 11 vendored warnings**; L35 OK (20 guarded crates) |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R6-05). **Not checked:** live coach-mark tour overlay, first-run onboarding window, splash screen, Light/Dark screenshots, other locales, `registry-check.py`, pre-existing `rquickjs-sys 0.14.0` advisory chain, `cargo geiger`, GitHub CI and push. **Next phase:** **R7 Parity and release** — card **V10-R7-01** (`PARITY.md` parity matrix).

---

# V10-R7-01 — Parity matrix (DONE 2026-12-31)

Added `tools/generate-parity.py` and generated `docs/dev/PARITY.md` from `data/features/registry.json`, `rust/crates/nav/src/keys.rs`, `rust/crates/settings/src/model.rs`, `contracts/golden/`, and `tools/audit-shell-*.ps1`. Every navigation page key is **PORTED** (0 MISSING); deferred/gated items (`tools.documents` R9, full MDM sub-features R8, live secondary windows/COM/sidecar packaging) are explicitly listed for owner decision.

| Gate | Command | Result |
|---|---|---|
| Generator | `python tools/generate-parity.py` | exit 0; wrote `docs/dev/PARITY.md` |
| Python gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py` | repo-audit **0 errors / 304 warnings**; ignore-check **0 problems**; unsafe-check **0 errors / 11 vendored warnings**; L35 OK (20 guarded crates) |

**Not checked:** performance budgets (**V10-R7-02**), Rust installer/residue audit (**V10-R7-03**), owner hardware matrix (**V10-R7-04**), pre-existing `rquickjs-sys 0.14.0` advisory chain, `registry-check.py` (`jsonschema` missing), `cargo geiger`, GitHub CI and push. **Next card:** **V10-R7-02** (perf budgets).

---

# V10-R7-02 — Performance budgets (DONE 2026-12-31)

Re-ran `fpm-bench` (`cargo test -p fpm-bench --locked` **4/4 PASS**; Criterion `hot_paths` `--sample-size 20 --measurement-time 2 --warm-up-time 1`) and measured debug `fpm-app-shell.exe` startup and idle memory (3 runs, isolated `FPM_DATA_DIR`). Recorded results and comparison in `docs/dev/PERF_BASELINE.md`.

| Metric | Result | Budget / baseline |
|---|---|---|
| `walk/walk_fixture` | 4.0895 ms (1.2229 Melem/s) | baseline 3.6377 ms (minor variance) |
| `scan/scan_fixture` | 6.6658 ms (750.25 Kelem/s) | baseline 6.1465 ms (minor variance) |
| `hash/sha256/1MiB` | 629.24 µs (1.5520 GiB/s) | baseline 620.01 µs (flat) |
| `scroll_model/rows_10000_px/360` | 4.4155 µs | baseline 4.0531 µs (flat) |
| `fpm-app-shell.exe` startup (debug, 3 runs) | 1388 / 1409 / 1851 ms | ≤ 2.5 s target (**PASS**) |
| `fpm-app-shell.exe` host idle RAM (debug, 3 s) | 30.3–31.6 MB WS / 6.3–6.9 MB private | WebView2 child processes not summed |

**Not checked:** Release build startup/idle with WebView2 child processes summed, real 10,000-row WebView2 scroll trace, C# vs Rust identical cache-root scan, 60-minute soak, Rust installer/residue audit (**V10-R7-03**), owner matrix (**V10-R7-04**). **Next card:** **V10-R7-03** (installer and residue audit from the Rust tree).

---

# V10-R7-03 — Installer and residue audit (PARTIAL / PACKAGING READY 2026-12-31)

Added the side-by-side alpha Inno Setup script `installer-alpha.iss` (using `ALPHA_APP_ID` `{B7E4D2A9-3C61-4F58-A1D0-6E2F9C4B7A83}` and `FPM Alpha` folder so stable C# v1.x `installer.iss` is never touched) and `tools/build-rust-installer.ps1` (supports `-Portable` zip with SHA-256 checksum, `-StageOnly`, `-SkipBuild`, and Inno Setup compilation when `ISCC.exe` is installed).

| Gate | Command | Result |
|---|---|---|
| Alpha identity & import tests | `cargo test -p fpm-alpha --locked` | **6/6 PASS** |
| Portable packaging smoke test | `tools/build-rust-installer.ps1 -SkipBuild -Portable` | **exit 0**; produced `FPM-Alpha-2.0.0-alpha.1-portable-win-x64.zip` + `.sha256` (warned `fpm-helper.exe`/`fpm-nmhost.exe` not in `target/debug`) |
| Inno Setup compile (`ISCC.exe`) | Checked Program Files (x86), Program Files, and `%LOCALAPPDATA%\Programs` | **BLOCKED**: `ISCC.exe` is not installed on this PC |
| Python gates | `python tools/repo-audit.py`; `python tools/ignore-check.py`; `python tools/unsafe-check.py`; `python tools/rust-no-network-test.py` | See below (exit 0) |

**Not checked / owner-gated:** full `--release` build of `fpm-app-shell` + `fpm-helper` + `fpm-dl-nmhost` together, Inno Setup compilation of `installer-alpha.iss`, silent install / upgrade / uninstall residue audit on a clean machine, and owner hardware matrix (**V10-R7-04**). **Next card:** **V10-R7-04** (owner hardware matrix).

---

# V10-R7-04 / V10-R7-05 — Owner preparation docs (READY 2026-12-31)

Prepared `docs/readiness/V10_R7_04_OWNER_HARDWARE_MATRIX.md` (14-row real-hardware/VM checklist) and `docs/readiness/V10_R7_05_ALPHA_RELEASE_NOTES.md` (draft `v2.0.0-alpha.1` pre-release notes). **Stopped for owner** on all owner-gated actions: installing Inno Setup 6 (`ISCC.exe`), running the `--release` build and hardware matrix (V10-R7-04), publishing pre-releases (V10-R7-05), PR merge commit to `main` (V10-R7-06), and tagging `v2.0.0` (V10-R7-07).

---

# V10-VER-01 — Full Rust port automated verification (DONE 2026-12-31)

Wrote `docs/readiness/VERIFY_V2.md` recording full green automated verification across both C# and Rust.

| Gate | Command | Result |
|---|---|---|
| C# full test suite | `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **1379 passed / 0 failed** (6 s) |
| Rust format | `cargo fmt --all -- --check` | **PASS** |
| Rust clippy (workspace, all targets) | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **0 warnings / 0 errors** |
| Rust workspace tests (excl. vendored MDM) | `cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` | **147 suites / 607 passed / 0 failed** |

**Not checked:** per-feature Light/Dark screenshots at 360/460/640/1280, live `ISCC.exe` installer compile, live packaged sidecar/nmhost browser tests, `registry-check.py` (`jsonschema` missing), pre-existing `rquickjs-sys 0.14.0` advisory, `cargo geiger`, GitHub CI, and push.

---

# V10-DB-00 — Debloat parity matrix (DONE 2026-12-31)

Added `tools/generate-debloat-parity.py` and generated `docs/dev/DEBLOAT_PARITY.md` read-only from `data/debloat/windows/catalog.json`, `rust/crates/adb/data/fpm_packages.json`, and `reference/win11debloat/Config/*.json` (nothing in `reference/` executed).

- Windows catalog: **90** tweaks, **16** excluded features, **161** apps, **1** excluded app vs upstream Win11Debloat (**111** features, **162** apps).
- Upstream features not in FPM tweaks/excluded: **6** (`DisableEdgeStartup`, `DisableExplorerPreloading`, `DisableLockScreen`, `DisableNumLock`, `EnableNumLock`, `HideStartUserInformation`).
- Stale FPM tweak no longer upstream: **1** (`DisableClickToDo`).
- Upstream apps not in FPM apps/excluded: **2** (`Microsoft.Edge` / `XPFFTQ037JWMHS`, and `Microsoft.PCManager` / `Microsoft.MicrosoftPCManager`, which must stay excluded by safety rule).
- Android first-party starter list: **102** package entries in `rust/crates/adb/data/fpm_packages.json`.
- Gates: `python tools/ignore-check.py` **0 problems** (after removing generated `gen/`); `python tools/unsafe-check.py` **0 errors / 11 vendored warnings**.

---

# V10-DB-01 — Catalog pipeline + safety fix (DONE 2026-12-31)

Added dependency-free `tools/validate-debloat-catalog.py` (schema rules from `contracts/v1/catalog/windows-catalog.schema.json`, duplicate ID checks, action/risk/recommendation enums, and `--self-test`). The validator caught a real safety bug: `Microsoft.PCManager` (`Microsoft.PCManager` / `Microsoft.MicrosoftPCManager`) was present in `data/debloat/windows/catalog.json` `apps` with `selectedByDefault: true`. Added both IDs to `PROTECTED_PACKAGES` in `tools/debloat_catalog_gen.py`, moved `Microsoft.PCManager` to `excludedApps` in `catalog.json`, updated `DebloatCatalogTests.cs` (`161` → `160`), re-exported the affected debloat golden vectors (`debloat-catalog.json`, `debloat-view.json`), and regenerated `docs/dev/DEBLOAT_PARITY.md`.

| Gate | Command | Result |
|---|---|---|
| Catalog validator | `python tools/validate-debloat-catalog.py --self-test` + live run | **self-test PASS**; real catalog **90 tweaks, 160 apps, 0 errors** |
| C# build + tests | `dotnet build ...` + `dotnet test ... --filter "DebloatCatalogTests\|DebloatGoldenR405CoreTests\|DebloatGoldenR406Tests"` | **0 warnings / 0 errors**; **13/13 PASS** (export + compare) |
| Rust `fpm-debloat-win` | `cargo test -p fpm-debloat-win --locked` | **PASS** (0 failed) |

---

# V10-R7-03 — Alpha Inno Setup installer compiled (2026-12-31)

Installed Inno Setup 6.7.3 (`winget install --id JRSoftware.InnoSetup -e --accept-source-agreements --accept-package-agreements`; `ISCC.exe` at `C:\Users\farma\AppData\Local\Programs\Inno Setup 6\ISCC.exe`) and ran `powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\build-rust-installer.ps1`.

| Step | Output | Result |
|---|---|---|
| Release build (`--locked`) | `fpm-app-shell`, `fpm-helper`, `fpm-dl-nmhost` | **PASS** (`3m 34s`) |
| Staged binaries | `fpm-app-shell.exe` (`16,712,192` B), `fpm-helper.exe` (`1,380,864` B), `fpm-nmhost.exe` (`469,504` B) | **PASS** |
| Inno Setup compile | `installer-output/FPM-Alpha-Setup-2.0.0-alpha.1.exe` (`6,123,406` B, `sha256=8538751550c5a9942374b30b384949b478c512e1e23e230867247f37f5d8f742`) | **PASS** (`5.234 s`) |
| `python tools/ignore-check.py` | 1974 files checked (after removing regenerated `rust/crates/app-shell/gen/`) | **0 problems** |

**Not checked:** silent install/upgrade/uninstall and residue audit on a clean VM, code signing, SmartScreen, live packaged sidecar/nmhost browser tests.

---

# V10-DB-02 — Win11Debloat pack refresh (DONE 2026-12-31)

Per owner choice, added the 4 `.reg`-backed upstream Win11Debloat features (`HideStartUserInformation`, `DisableEdgeStartup`, `DisableLockScreen`, `DisableExplorerPreloading`) to `data/debloat/windows/catalog.json` using `tools/debloat_catalog_gen.py` helpers, kept `DisableClickToDo`, updated `DebloatCatalogTests.cs` (`90` → `94`), re-exported affected golden vectors (`debloat-catalog.json`, `debloat-cli-output.json`, `debloat-page.json`, `debloat-presets.json`), and regenerated `docs/dev/DEBLOAT_PARITY.md` (`94` tweaks, `160` apps, `missing_features=2` for unmapped `EnableNumLock`/`DisableNumLock`).

| Gate | Command | Result |
|---|---|---|
| Catalog validator | `python tools/validate-debloat-catalog.py` | **94 tweaks, 160 apps, 0 errors** |
| C# build + export/compare | `dotnet build ...` + `DebloatCatalogTests` / `DebloatGoldenR405*` / `DebloatGoldenR406Tests` | **0/0**; **13/13** + **8/8 PASS** |
| Rust `fpm-debloat-win` | `cargo test -p fpm-debloat-win --locked` | **21/21 PASS** |
| `ignore-check.py` | `python tools/ignore-check.py` | **1974 files, 0 problems** |

---

# V10-DB-06 — Catalog check workflow + alpha installer rebuild (DONE 2026-12-31)

Added read-only `.github/workflows/catalog-sync.yml` (`schedule` monthly + `workflow_dispatch`, `permissions: contents: read`, pinned `actions/checkout` SHA; never executes third-party scripts or auto-pushes) and rebuilt `installer-output/FPM-Alpha-Setup-2.0.0-alpha.1.exe` so the embedded `catalog.json` includes V10-DB-01/V10-DB-02 (`94` tweaks, `160` apps, `Microsoft.PCManager` excluded).

| Gate | Command / Output | Result |
|---|---|---|
| `actionlint` | `actionlint.exe .github/workflows/catalog-sync.yml` | **exit 0** |
| Catalog validator | `python tools/validate-debloat-catalog.py --self-test` + live run | **PASS / 0 errors** (`94` tweaks, `160` apps) |
| Alpha installer rebuild | `tools/build-rust-installer.ps1` (`56.62s` cargo + `5.156s` ISCC) | **6,126,665 B**, `sha256=e74c497a8ea451a2afef0aaea10ab7ea5c65134d691e89e2ac0964de9a2081e0` |
| `ignore-check.py` | `python tools/ignore-check.py` | **1975 files, 0 problems** |

---

# Disk reclaim, Master Plan v10 audit, Organizer, Floating Toolbar & Toasts (2026-12-31)

| Item | Evidence | Result |
|---|---|---|
| Disk usage reclaim | Removed `rust/target/debug` (`debug/build` 12.84 GB + `debug/incremental` 5.26 GB) | **`rust/`: 19.63 GB → 1.55 GB** (`18.08 GB` freed) |
| `FPM_Master_Plan_v10.md` audit | Multi-agent audit; 15 fixes applied & synced to `New Prompts/FPM_Master_Plan_v10.md` | **SHA-256 match = True** |
| Cleanup / Organizer / Toolbar / Popups | `groups.rs` (`Downloads`), `organizer.rs` + `ui/organizer.js`, `toolbar_window.rs` + `ui/toolbar.html`, `ui/toasts.{js,css}`, `ui/overlays.js` | Implemented |
| Rust gates | `cargo fmt --all`, `cargo clippy -p fpm-cleanup -p fpm-app-shell --all-targets --locked -- -D warnings`, `cargo test -p fpm-cleanup -p fpm-app-shell --locked` | **fmt clean; clippy 0/0; tests PASS** |
| Hygiene gates | `ignore-check.py` / `unsafe-check.py --root .` | **1977 files / 0 problems; 0 errors / 11 vendored warnings** |
| Release artifacts | `FPM-Alpha-Setup-2.0.0-alpha.1.exe` (`6,147,646` B, `sha256=225620a1f0e18c9459bacb59860451effea2f7173d0ecd877bb6a8779eba5fdb`), portable zip (`6,563,281` B, `sha256=923f30053abcfd5840bb5f060eaf168bdb77151e82fc6888de7904a570f530a8`) | **Built (Inno Setup 6.7.3)** |


---

# V10-R7-04 — Owner hardware matrix checklist refresh (WAITING FOR OWNER, 2026-12-31)

Card V10-R7-04 needs the owner to run the checklist on real hardware or a disposable VM. The agent refreshed `docs/readiness/V10_R7_04_OWNER_HARDWARE_MATRIX.md`: current `FPM-Alpha-Setup-2.0.0-alpha.1.exe` and portable zip names + Setup exe SHA-256, stale "requires ISCC" notes removed, and row 15 added for Organizer, floating toolbar and toasts.

| Check | Command | Result |
|---|---|---|
| Repo audit | `python tools/repo-audit.py` | **0 errors / 306 warnings** (2387 files) |
| Hardware matrix | not run by agent | **Pending owner** — no real Bluetooth/audio hardware, USB ADB phone or disposable VM used |


---

# V10-R7-05 draft + parity docs sync (2026-12-31)

Synced release notes and port-difference docs with the post-R7 Organizer, live floating toolbar window and in-app toast stack. V10-R7-04 remains waiting for the owner.

| Check | Command | Result |
|---|---|---|
| Repo audit | `python tools/repo-audit.py` | **0 errors / 306 warnings** (2387 files) |


---

# Organizer tests split under 400 lines (2026-12-31)

Split `rust/crates/app-shell/src/organizer.rs` (402 lines) into logic and `organizer_tests.rs` (72 lines); registered the test module with `#[cfg(test)]` in `main.rs`.

| Check | Command | Result |
|---|---|---|
| Rust format | `cargo fmt --all -- --check` | **clean** |
| Clippy | `cargo clippy -p fpm-app-shell --all-targets --locked -- -D warnings` | **0 warnings / 0 errors** |
| Organizer tests | `cargo test -p fpm-app-shell --locked organizer` | **3/3 PASS** |
