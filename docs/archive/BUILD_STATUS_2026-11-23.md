# Build Status Snapshot

Snapshot date: **2026-11-23**. Code state: FPM Master Prompt v4, v5, and v6 progress:
FPM canonical rebrand, transactional legacy migration service, memory diagnostics and safe relief,
unified Clean Everything coordinator and entry points, Inno Setup installer script (now at the repo root as `installer.iss`; V8-02 moved it),
floating toolbar position persistence, and canonical Obsidian & Gold Dark Mode tokens. Everything
below was verified on the machine with unit tests and live CLI execution.

## 2026-11-28 — R3 installer (partial)

| Check | Result |
|---|---|
| Publish | `dotnet publish` produced self-contained `win-x64` FPM and helper executables; helper is published beside FPM. |
| Inno compiler | Inno Setup 6.7.3 compiled `publish/installer/FPM-Setup-3.23.3.0.exe`, 379,895,612 bytes. |
| Portable | `publish/FPM-portable-3.23.3.0.zip`, 360,406,830 bytes; contains `portable.flag`. |
| Checksums | portable `e62421a4c419d1da89998e56fc1253e3f18b93a621d4e496b53e7340216f15f7`; installer `0788aa920ca1df597b8db3f6285b166b43fe7a38faed0208cdff2a1b330bb2ab`. |
| Graceful close | Published FPM PID 21272 launched and stopped after the `--exit` named-pipe request; unrelated processes were not touched. |
| Silent install | Two silent attempts exited 0 but did not leave a visible install directory or Add/Remove Programs entry; not claimed as pass. |
| Upgrade/uninstall/Win10/Win11/coexistence | Not executed. |

## 2026-11-28 — R5 README/screenshots (partial)

| Check | Result |
|---|---|
| Logo/social assets | Original SVG and rasterized 512 px logo / 1280×640 banner PNG created. |
| Real captures | Running-app PrintWindow/UIA captures: Home Light/Dark, Storage Light, Memory Light, Windows Debloat Light, Android Debloat Light. |
| Toolbar capture | Existing real FPM floating-toolbar capture copied to `docs/images/toolbar-docked.png`. |
| Capture size | Every PNG under 300 KB. |
| Not captured | Installer wizard, compact/mini mode at this card, and a complete 360/560/1280 × Light/Dark matrix. |

## 2026-11-28 — U12 app cleanup (partial)

| Check | Result |
|---|---|
| Package inventory | top-level package references are present and no clearly unused package was removed without evidence. |
| dotnet format | applied 16 whitespace-only fixes in `PackageEngineRules.cs`, `DebloatViewModel.cs`, and `MainWindow.xaml.cs`; verify mode passes. |
| Build | 0 warnings / 0 errors after testhost and FPM processes were stopped. |
| Tests | 350 passed, 0 failed. |
| Static gates | lint 360; contrast passes Light/Dark; 113 icons/213 geometries up to date. |
| Remaining | dead-code scan, duplicate style/converter merge and obsolete-screen cleanup remain open. |

## 2026-11-28 — T3 toolbox layout (partial)

| Check | Result |
|---|---|
| Layout persistence | `ToolboxLayoutService` reads/writes `%LOCALAPPDATA%\FPM\toolbox.layout.json`. |
| Layout editor | Toolbox page exposes enable, move up/down, reset, export and import controls. |
| Toolbar wiring | Floating toolbar hides enabled/disabled metrics and tools from the shared layout service. |
| Tests | 4 layout tests cover defaults, persistence, move/reset, export/import and unknown ids. |
| Build/tests/gates | 0/0 build; 354 tests; lint 360; contrast OK; 113 icons up to date. |
| Not verified | live reorder reflection, toolbar-only restart and optional Home live card. |

## Environment

| Item | Value |
| --- | --- |
| OS | Windows 11 Home, build **26300** |
| .NET SDK | **8.0.428** (`app/global.json` pins `8.0.0`, `rollForward: latestFeature`) |
| Runtime target | `net8.0` (Core), `net8.0-windows` (Services, ViewModels, shell, tests) |
| UI framework | WPF — **no Wpf.Ui** (final decision: hand-written Fluent XAML) |
| MVVM / DI | `CommunityToolkit.Mvvm` 8.3.2, `Microsoft.Extensions.DependencyInjection` 8.0.1 |
| Tests | `xunit` 2.9.2, `Microsoft.NET.Test.Sdk` 17.11.1 |
| IDE | Antigravity (language server holds project DLLs, which can cause transient `MSB3026` retries) |
| Build host path | `app/PCManager.sln` |

## Build

| Field | Value |
| --- | --- |
| Command | `cd app && dotnet build PCManager.sln -nodeReuse:false -m:1` |
| Result | **PASS** |
| Warnings | **0** |
| Errors | **0** |
| Output | `app/src/PCManager/bin/Debug/net8.0-windows/FarmanullahPCManager.exe` and `FarmanullahPCManager.Helper.exe` (copied by the build) |

Troubleshooting observed this session: deleting `src/PCManager/obj` and `bin` while the SDK
build server held WPF state produced `CS2001` for the generated `*.g.cs` files (the markup
compile pass was skipped). `dotnet build-server shutdown`, then
`dotnet build src/PCManager/PCManager.csproj -t:Rebuild -nodeReuse:false -m:1`, rebuilt
successfully. This is a tooling issue, not a source error.

## Tests

| Field | Value |
| --- | --- |
| Command | `cd app && dotnet test PCManager.sln -c Release` |
| Result | **PASS — 84 passed, 0 failed, 0 skipped** |
| Coverage | approval parser (`proceed`, `only`, ranges, `keep`, invalid/duplicate/out-of-range), safety guard (outside-root, traversal, drive root, Windows root, credential/database names, whitelist precedence, Microsoft state, Edge exception, root-vs-contents), elevated target allow-list, fixed Windows roots, missing-helper refusal, restore-point command routing, changed-file invalidation tolerances, history persistence/corruption/cap, Markdown/CSV export, cleanup profile matching, whitelist persistence/boundaries/deduplication, Store/MSIX JSON parsing and protected-package filtering, quarantine batch move/manifest/SHA-256/restore-conflict/path-traversal/database-refusal/manifest-failure-rollback/purge-by-age-and-size, duplicate recycling (re-hash, whitelist, keep-not-in-group, shell refusal), memory diagnostics, non-destructive per-app memory relief, and network throughput monitoring |

## Cleanup CLI verification (real run)

| Check | Result |
| --- | --- |
| `FarmanullahPCManager.exe --scan` | **Exit 0 in 18.5 s**; 16 rows, **4.64 GB measured**; header states nothing is deleted |
| Omnirush discovery | Reported: "no supported cleanup target found. Its state folders were left untouched." |
| `--clean --ids 12,13 --dry-run` | **Exit 0**; plan 84.09 MB (76.36 MB + 7.73 MB, 475 + 35 files); **nothing deleted** |
| Bytes before → after dry run | `66 430 925` → `66 430 925` (identical) |
| `--clean --ids 999 --dry-run` | **Exit 2**, "Numbers must be between 1 and 16", nothing deleted |
| `cleanup_log.txt` | Plan start, both DRYRUN item lines with paths/sizes, plan end |
| Elevated helper packaging | `FarmanullahPCManager.Helper.exe` copied next to the UI; embedded manifest contains **`requireAdministrator`** |
| Helper IPC smoke test | Helper launched with `RunAsInvoker` (no UAC) on a test pipe and sent `CleanRule` with a bogus id. It replied `success=false`, `"Unknown cleanup rule 'not-a-real-rule'."`, matching request id, **0 files deleted**. The pipe, JSON contract, correlation and rule rejection are verified without elevation |

No real (non-dry-run) cleanup was executed, because the owner did not authorize deleting
files in this session. The dry-run path and the parser gate are verified; the delete path is
implemented but **not exercised against live data**. The elevated helper was **not** run with
administrator rights, so its actual system-folder deletion, service stop/restart and restore-point
creation remain unverified end-to-end.

## Run

| Check | Result |
| --- | --- |
| App launches (Debug build) | **Y** — starts on Home with live memory %, temp size, drive usage |
| Mutex blocks a second instance | **Y** — second process exited within 4 s while the first stayed alive |
| Window title reads "Farmanullah PC Manager" | **Y** — UI Automation |
| Six rail entries + pinned Settings render | **Y** — captured in `app/screenshots/` (Light only, before the Cleanup Center change) |
| Cleanup Center layout | **Not visually verified** — the new Storage section compiled and the engine was exercised through the CLI, but the 16-row UI and approval box were not viewed in a running window |
| Tray icon | **Not verified visually** |
| `mspcmanager://` or `pcmanager://` registered | **N** (both `HKCU\Software\Classes` keys absent) |

## Feature Completion Matrix

| Area | Status | Notes |
| --- | --- | --- |
| Identity / exe | **[DONE]** | `FPM.exe` / `FPM.Helper.exe`, product "FPM", v3.23.3.0 |
| Mutex | **[DONE]** | `Global\FPM_SingleInstance_8A4F2C1E`; second launch exits |
| AppUserModelID | **[DONE]** | `FPM.Desktop.8A4F2C1E` (canonical FPM identity) |
| Data paths | **[DONE]** | `%LOCALAPPDATA%\FPM\` only; auto-migrates from legacy `%LOCALAPPDATA%\FarmanullahPCManager` |
| Registry root | **[DONE]** | `HKCU\Software\FPM\`; Run value `FPM` |
| Theme Light | **[DONE]** | Canonical palette in `Styles/Themes/Light.xaml` |
| Theme Dark | **[DONE]** | Canonical v5 Obsidian & Gold palette in `Styles/Themes/Dark.xaml` |
| Home tab | **[DONE]** | Hero, honest Boost result, Smart Boost, quick cards, Clean Everything entry point |
| Protection tab | **[DONE]** | Banner, Defender/Update detail, four repair cards |
| Storage tab | **[DONE]** | Drive card, Clean Everything + Cleanup Center (15+ measured rows + approval gate + report), large files with 10/50/100/500 MB/1 GB filters, duplicate detection (read-only), Storage Sense |
| Unified Cleanup | **[DONE]** | Single coordinator across all categories, immutable scan manifest, verified approval gate |
| Memory Diagnostics | **[DONE]** | Read-only physical/available/load/commit metrics, multi-signal pressure evaluation, safe graceful application relief |
| Cleanup Phase 1 (scan) | **[DONE]** | Read-only scanner; numbered rows with path, size, file/subfolder count, age, tier, confidence, running/elevation state; no delete API in the scanner |
| Cleanup Phase 2 (approval + execute) | **[DONE]** | `proceed`, `only 1, 2`, `only 3-7`, `keep 1, 2`; invalid input clarifies and deletes nothing; plan expires after 15 min; any tick change discards a pending plan; dry run; safety guard before every file; cleanup log; re-measure + per-drive before/after. Machine-wide rules are delegated to the fixed-command helper |
| Changed-file approval invalidation | **[DONE]** | Before execution every row is re-measured; a change beyond 5% / 64 KB (or 5% / 3 files) returns `CHANGED_SINCE_SCAN` and deletes nothing from that row. The tolerance function is unit-tested; the executor branch was not exercised on live files |
| Cleanup history / export | **[DONE]** | Last 50 runs in `cleanup_history.json`; last 5 shown in Storage; Markdown and CSV exports under `reports\`. Unit-tested; buttons not visually inspected |
| Cleanup profiles | **[DONE]** | Six presets (Quick Clean, Developer Clean, AI Workspace Clean, Browser Clean, Windows Clean, Deep Review) tick rows only; Opt-in and running-app rows are always excluded. Unit-tested; the profile buttons were not visually inspected |
| Quarantine | **[PARTIAL]** | Opt-in checkbox in the approval gate moves eligible non-elevated files into `%LOCALAPPDATA%\FarmanullahPCManager\quarantine` with a JSON manifest (original path, stored path, time, size, SHA-256 up to 64 MB, rule, reason). Windows/Program Files, the quarantine itself, databases, keys, cookies, login/session files and locked files are refused. Restore refuses an occupied destination and a hash mismatch. Retention days and maximum size are set in Settings and applied before a quarantined run (or by Delete quarantined files). **Exercised only with temporary test files; no real cache cleanup was quarantined.** The new cards were not visually inspected |
| Safety guard | **[DONE]** | Allow-list roots, deny-list trees/names, canonical paths, reparse refusal, whitelist precedence |
| Whitelist service + UI | **[DONE]** | `whitelist.json` load/add/remove/reload, guard precedence and a Settings card to add an existing folder/file, remove the selected entry, reload and open the whitelist folder. Unit-tested; the Settings card was not visually inspected |
| Cleanup log | **[DONE]** | `logs\cleanup_log.txt`, one line per item, 5 MB rotation |
| AI/IDE discovery | **[DONE]** for detected apps | Antigravity, Freebuff, Cursor, VS Code, Windsurf: cache/code/GPU/shader/log folders only. Omnirush reported as having no supported target. State folders, Partitions, Local/Session Storage, IndexedDB untouched |
| Browser caches | **[DONE]** | Every detected Edge/Chrome/Brave profile + Firefox `cache2`; skipped while the browser runs; cookies/passwords/history/bookmarks/extensions excluded by rule and deny-list |
| Developer caches | **[DONE]** | npm, NuGet, pip, Yarn, pnpm; project `node_modules`, global NuGet packages and environments excluded |
| Store/MSIX apps | **[PARTIAL]** | Read-only `Get-AppxPackage` listing with framework, resource, system and Microsoft PC Manager packages filtered out; current-user `Remove-AppxPackage` only after a Yes/No confirmation, an immediate re-query of the exact package and a post-removal list check before reporting success. Parser/filtering tested and the compiled listing was exercised on this machine (57 eligible packages); the actual removal path was **not exercised**. Apps list not visually inspected |
| Win32 uninstall completion | **[PARTIAL]** | After the Yes/No confirmation the service waits up to 10 minutes for the uninstaller process, then up to 1 more minute for that app's Uninstall registry entry to disappear (the whole 10 minutes when the shell started it and no wait handle exists). Success is reported only after the entry is gone; the list is then refreshed and any remaining `InstallLocation` is measured and reported read-only. `MsiExec /I` is rewritten to `/X`. **No live uninstall was run** |
| Automated tests | **[DONE]** | 73 tests, see above |
| Elevated helper | **[PARTIAL]** | Separate `requireAdministrator` WinExe, one typed request per launch over a `CurrentUserOnly` pipe, closed command set, fixed paths, service stop/restart for the update cache, helper log. IPC/rejection smoke-tested unelevated; **not yet run with UAC, so no elevated deletion was verified**. No HKLM startup/hosts/network commands yet |
| Duplicate deletion | **[PARTIAL]** | Detection now uses **full SHA-256** for equal-size files and marks the oldest copy as the keeper. "Recycle extras" asks Yes/No, re-hashes the kept copy and every extra immediately before acting, and refuses whitelisted paths, reparse points, Windows/Program Files/ProgramData/app-data/package folders, vanished files and anything whose size or hash changed since the scan. Files go to the Recycle Bin through `SHFileOperation` + `FOF_ALLOWUNDO`; there is no permanent-delete path. The shell move was verified live on one temporary file and the service logic is unit-tested, but no real duplicate group was recycled through the UI and the card was not visually inspected |
| Floating toolbar | **[PARTIAL]** | Works; position not persisted |
| Restore point | **[PARTIAL]** | UI checkbox (default on for Caution/Opt-In plans) and CLI `--restore-point` call the helper's fixed `Checkpoint-Computer` command; failure is reported and cleanup can continue. **No restore point was created during verification** |
| Simultaneous run with MS PC Manager | **[PARTIAL]** | Side-by-side install + identity checks only; no 10-minute dual-run test |

## Screenshots

All captures are **Light theme** and predate the Cleanup Center; the Storage screenshot no
longer matches the current page.

| Tab | File |
| --- | --- |
| Home | `app/screenshots/Home.png` |
| Protection | `app/screenshots/Protection.png` |
| Storage (outdated) | `app/screenshots/Storage.png` |
| Apps | `app/screenshots/Apps.png` |
| Toolbox | `app/screenshots/Toolbox.png` |
| Settings | `app/screenshots/Settings.png` |
| Floating toolbar | `app/screenshots/FloatingToolbar.png` |

**Dark theme: none [MISSING].**

## Manual verification observed

- `--scan` on this machine: 4.64 GB across 16 rows — Windows Update 1.62 GB, npm 1.94 GB,
  Brave 601.7 MB, Windows logs 238.63 MB, Antigravity 76.36 MB, Chrome 66.27 MB,
  Windsurf 46.3 MB, shader caches 25.01 MB, NuGet 22.88 MB, Firefox 8.51 MB,
  Freebuff 7.73 MB, user temp 5.16 MB, WER 3.01 MB, Cursor 1.63 MB, VS Code 1.18 MB,
  Edge 1.06 MB.
- `--dry-run --ids 12,13`: 84.09 MB, measured bytes unchanged afterwards.
- Log file `…\logs\app-20261122.log` records scan totals and slow rules; the 2 MB/day cap
  applies.
- Boost still reports working sets trimmed + measured available-memory delta + temp bytes.
- App launch after the history/export DI changes: process stayed alive; no new crash was logged.
- `--clean --ids 12,13 --dry-run` after the changed plan model: exit 0, DRYRUN for both rows,
  report completed; no elevation prompt.
- History/export buttons, the history card and the new profile buttons were not visually inspected.
- App launch after the profile changes: process stayed alive; the Storage page itself was not
  opened in a running window.
- Read-only Store check on this machine: 139 packages total; 58 after hiding framework/resource/
  System packages; the compiled `AppxPackageService` returned 57 UI-eligible packages after also
  filtering `Microsoft.MicrosoftPCManager`. Zero System/framework/resource/PC Manager rows.
  No package was uninstalled.
- Apps page Store list was not visually inspected.
- The Win32 uninstall completion path (process wait, registry re-check, leftover measurement)
  compiled but was **not exercised**: no application was uninstalled during verification.
- Quarantine service tests ran against temporary folders: move + manifest + SHA-256, restore,
  occupied destination refusal, traversal refusal, database/credential refusal, purge by age
  and by size cap. No real cache cleanup was run in quarantine mode.
- `ShellFileRecycler` was exercised live through its compiled class on a temporary file:
  `SUCCESS=True EXISTS=False`, so the shell move to the Recycle Bin works. That one temporary
  file remains in the user's Recycle Bin. No real duplicate group was recycled from the UI.
- UIA navigation opened Storage and Settings in a running window after the quarantine UI was
  added; both pages loaded (`Cleanup Center`, `Quarantine`, `Appearance`) and the app stayed
  alive. Their layout was not visually inspected.

## Remaining phases (Master Prompt v2/v3)

1. Elevated helper end-to-end test with UAC; verify Temp/update/logs/Prefetch/`$PatchCache$` deletion and restore-point creation. Add HKLM startup, hosts and network reset commands.
2. Visually check the profile, history, quarantine and Settings retention controls.
3. Storage treemap/downloads manager.
4. New screens: AI Tools, Restore, Agents, Feedback, Health Check.
5. Scheduler, portable mode, localisation (Urdu RTL), floating-toolbar persistence.
6. Dark-theme screenshots, contrast script, accessibility, dual-run test, installer.

## 2026-11-24 - A1 close-out (deep uninstall leftovers)

- Build `cd app && dotnet build PCManager.sln -nodeReuse:false -m:1`: **0 warnings / 0 errors**.
- Tests: **104 passed, 0 failed** (`--no-build`).
- Registry leftovers now export **one `.reg` file per key**; the previous implementation wrote every key to the same file with `/y`, so only the last key survived.
- `CleanLeftoversAsync` now **fails closed** when the registry backup fails: no registry key is removed without a readable backup.
- New test `ExportRegBackupAsync_WritesOneFilePerKeyInsteadOfOverwriting` creates a temporary `HKCU\Software\FPM` key, exports two keys through `reg.exe` with `ArgumentList`, and asserts two readable `.reg` files.
- Leftover cleanup still sends folders to the Recycle Bin; no real uninstall was run during this verification.
- Runtime smoke check: `FPM.exe` launched and rendered the shell and Home; it restored a **maximized** window on this 1536x864 (125% DPI) display, where the compact Home stack stretches to full width. The wide-window Home layout is still D3.

## 2026-11-24 - N1 complete (speed test, pop-up monitor, hosts block) + Home width

- Build: **0 warnings / 0 errors**; tests: **115 passed, 0 failed** (11 new).
- User-started speed test (`INetworkSpeedTestService`): absolute http(s) endpoints only, 20 s cap, reports Mbps, bytes, seconds and host. Live check against the default endpoint returned **10.9 Mbps - 9.54 MB in 7.3 s from speed.cloudflare.com**.
- Pop-up monitor (`IPopupMonitorService`): read-only `EnumWindows` scan of visible, titled, non-tool windows owned by non-system processes; per-app allow list stored in `%LOCALAPPDATA%\FPM\popup-allow.json`. Live scan listed 5 apps and Allow persisted (row shows "Allowed"). FPM never closes or blocks windows; the UI states this.
- Hosts block (`HelperCommand.ManageHostsBlock` + `IHostsBlockService`): domain validation (max 100, DNS labels only), fixed hosts path, timestamped backup under `%LOCALAPPDATA%\FPM\backups`, marker block `# BEGIN FPM` / `# END FPM`, and removal restores the file without that section. **Not run live**: requires accepting a UAC prompt. Parser/count logic covered by tests.
- Home: content capped at **900 DIP** and centred on wide/maximized windows instead of stretching to the full width; verified with a maximized 1936x1096 screenshot.
- Protection layout visually checked at maximized width: new pop-up/hosts card and speed-test row render without overlap.

## 2026-11-24 - N1 live verification

- Build **0 warnings / 0 errors**; tests **121 passed, 0 failed** (6 new hosts-transform tests).
- Quick scan triggered from Protection: Defender recorded `QuickScanStartTime 2:44:15 PM` and `QuickScanEndTime 2:47:13 PM` on this machine, so the button starts a real scan.
- Test Network ran live: Wi-Fi adapter, IPv4 `192.168.100.4`, gateway `fe80::1%4`, DNS `192.168.100.1`, 57 Mbps link; gateway 8 ms, primary DNS 8 ms, Cloudflare 18 ms, Google 28 ms - "Internet connection is active and responsive".
- Speed-test endpoint is now saved in `%LOCALAPPDATA%\FPM\settings.json` (`SpeedTestEndpoint`) and restored on startup; user edits survive restarts.
- Pop-up scans now record one sighting per app per scan in `popup-history.json`, pruned to 30 days. Two live scans displayed "Seen 2x in 30 days"; the allowed app stays listed with a disabled "Allowed".
- Hosts section reads "No FPM hosts block is active"; apply/remove still requires a UAC prompt and was not run.

## 2026-11-24 - Home responsive Bento

- Home now switches layouts from the content-area width: below 760 DIP it keeps the compact single-column stack; at 760+ it becomes a two-column Bento with the PC Boost hero on the left and the 2x2 Health/Process/Cleanup/Startup grid on the right, tips banner above and capture strip below.
- Content is capped at **1280 DIP** and centered, so maximized windows no longer stretch cards across the monitor.
- Verified with PrintWindow captures at the restored 560 x 780 window and maximized 1936 x 1096 (125 % DPI); the status line stays below the cards in both modes.
- Build 0 warnings / 0 errors; tests 121 passed.

## 2026-11-24 - Compact and maximized visual audit

- Captured shell, command palette, Home, Protection and Apps at 560 x 780 and maximized 1936 x 1096 (125 % DPI), Light theme.
- Shell: icon-only rail at compact, 220 px labelled sidebar at maximized, active pill and title bar render correctly; no clipping.
- Command palette: 420 px card stays centered and scrollable at both sizes; overlay, input and rows render.
- Home: single column at compact, two-column Bento at maximized; no clipped cards.
- Apps: process rows, End buttons, startup rows and toggles fit at both sizes; only normal inner scrolling.
- Protection: fixed two compact-width clips found by the audit - the "Windows Update needs attention" banner title/detail now wrap instead of running under the Check for updates button, and the Pop-up management heading/buttons now use two rows so the heading and description are no longer truncated.
- No missing theme colours observed: card, row, hover, gold and subtle-text aliases resolve in both layouts. The maximized PrintWindow black strip and the left-edge scrollbar seen in captures were verified as capture artifacts (the scrollbar persists with FPM minimized and belongs to another window), not FPM rendering.
- Build 0 warnings / 0 errors. Dark theme and intermediate breakpoints were not visually audited.

## 2026-11-24 - D3 Home complete (except N2-dependent Circle to Act)

- Tips banner is now a three-tip carousel with dots, previous/next buttons and dismiss; each tip links to its real destination (shortcut help, Cleanup Center, startup apps). Verified by activating Next twice: "Scan once, clean once" then "Trim what starts with Windows", with the active dot moving.
- Added the **One-Click Cleanup** entry ("Scan, review and clean supported junk", Scan & review -> Cleanup Center) with live **Memory 41%** and **Disk 173.4/197.9 GB** chips that open Memory and Storage, plus the explicit "Nothing is removed without review." note.
- Bento placement updated: compact keeps the single column (tips, Boost, 2x2, cleanup, capture); wide puts cleanup and capture side by side beneath Boost/utilities. Captured at 560 x 780 and maximized 1936 x 1096.
- Circle to Act is intentionally not shown yet: OCR, image translate and smart copy depend on the N2 AI Tools services. The functional Quick capture card stays until those APIs exist, per L2 (no fake success).
- Build 0 warnings / 0 errors; tests 121 passed.
