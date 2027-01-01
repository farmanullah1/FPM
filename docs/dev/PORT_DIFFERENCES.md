# Rust port differences (PORT_DIFFERENCES)

This file records known behaviour differences between the C# oracle and the Rust port.
Card V10-R2-02 added the `fpm-cleanup` rule catalog, scanner, review helpers and elevated
targets. Each difference below is deliberate and does not weaken a safety rule or a golden
vector.

## fpm-cleanup (card V10-R2-02)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Rule source | Rules and discovery configuration are built in `CleanupRuleCatalog.cs` | Same rule set, descriptions, tiers, ages and discovery configuration embedded from `data/cleanup/rules.json` (schema 1, `data/cleanup/rules.schema.json`, validated on load) | One data file drives the Rust engine; `contracts/golden/fpm-cleanup/rule-catalog-*.json` proves discovered rules and notes match the C# oracle, and `Production_catalog_elevated_roots_match_the_elevated_helper_targets` guards the C# side |
| Profile/root order | `Directory.GetDirectories` returns file-system order | `ProcessFs::directories` sorts child folders case-insensitively, so profile and root order is stable on every machine | Safety decisions do not depend on order; counts and evidence text match the oracle vectors |
| Debug note | `Debugger.IsAttached` adds the debug log note | `RuleCatalog::from_environment()` never emits the debug note (there is no Rust `Debugger.IsAttached`). `RuleCatalog::build(..., debug_attached)` accepts the flag so tests and vector replay reproduce the oracle | The note is informational only; the golden vector `browsers-and-ai-discover-rules-and-notes` covers the C# behaviour |
| Elevated targets | `ElevatedCleanTargets` resolves the real Windows folder in a static table | `elevated::all(windows_folder)` takes the folder; production callers pass `CatalogRoots.windows` | Removes machine paths from vectors; the C# catalog reads elevated targets through the injected environment, and a C# test proves production roots equal `ElevatedCleanTargets` |
| Modified dates in `DetailText` | `CleanupCandidate.DetailText` formats `ToLocalTime()` dates | `ScanCandidate::detail_text` calls `fpm-win::local_date` (`FileTimeToLocalFileTime` + `FileTimeToSystemTime`) on Windows and falls back to UTC if the conversion fails; non-Windows test builds use UTC | Matches the oracle's local calendar date; FFI stays in `fpm-win` (L30) |
| Scanner order | Rules are measured with bounded parallelism (2–4 workers) and then ordered by catalog order | Rules are measured sequentially and kept in catalog order | Same rows, numbers and texts; golden vector `scanner-scan` proves parity |
| File enumeration cap | `DirectoryInfo.GetFiles(..., RecurseSubdirectories = true)` materialises the filtered file array, then `Take(250_000)` | The walk stops after 250,000 eligible files per root | Both cap at the same number and skip reparse points and system entries; when a root holds more than 250,000 files the exact cut-off subset can differ because enumeration order is not an API contract |
| Cancellation | `CleanupScanner.ScanAsync` accepts a `CancellationToken` | No cancellation parameter yet | Read-only scan of the same bounded file limits (250,000 files per root, 5,000 top-level subfolders); a token can be added with the UI wiring if a long scan needs it |
| Scan timestamp | `CleanupScanResult.ScannedUtc` records when the scan ran | `ScanResult` carries `items` and `notes` only | The review and sticky bar do not read the timestamp yet; `scan_at` takes an explicit `now` for deterministic tests |
| Missing Recycle Bin rule | `rules.First(rule => rule.Action == EmptyRecycleBin)` throws when no such rule exists and the bin is non-empty | `scan_at` adds the Recycle Bin row only when a matching rule exists | The shipped catalog always contains `windows.recycle-bin`; the Rust path fails closed instead of panicking on a custom catalog |
| Running-process probe | `Process.GetProcessesByName`; any failure returns "not running" | `WindowsProcessProbe` uses the ToolHelp snapshot helper in `fpm-win`; failure returns "not running" | Same fallback; FFI stays in `fpm-win` (L30) |
| Recycle Bin size | `ICleanupRecycleBinService.GetSize()`; any failure returns 0 | `WindowsRecycleBinProbe` uses `SHQueryRecycleBinW` via `fpm-win`; failure returns 0 | Same fallback |
| Storage page cleanup surface | C# Deep cleanup has a full review/plan/execute window; Storage links to it | The Tauri Storage page offers a read-only **Cleanup scan** card (`cleanup_scan`, `ui/cleanup.js`); no delete/plan/executor in this card | R2-02 delivers scanning and review only; removal needs `ApprovedPlan` and the executor in later cards (L20 safety chain) |
| Validation | Catalog constants are fixed in code | `data/cleanup/rules.json` is validated on every load against the schema rules (schema version, unique ids, token templates, discovery-specific requirements) | Fails closed if the shipped data file is edited incorrectly |

## Not checked in V10-R2-02

- Real Recycle Bin and running-process paths through the Windows probes were not exercised
  against live applications in this card (unit and golden vectors use probes/fakes).
- Browser, developer-cache and AI-cache discovery was verified against synthetic folder trees
  (golden vectors and temp-dir tests), not against every installed application.
- The Storage page Cleanup scan card was verified with `tools/audit-shell-cleanup-uia.ps1`
  (14/14 PASS, including a real scan of 13 rows) but was not viewed in Light/Dark screenshots
  at 360/460/640/1280; other locales fall back to English for the new strings; the Deep cleanup
  window, plan/approval/executor, quarantine and history remain for V10-R2-03/V10-R2-05.

## fpm-cleanup (card V10-R2-03)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Approval typestate | `CleanupCommandParser` returns `CleanupPlan`; the executor accepts the plan object | `ApprovedPlan` has a private field, and only `approval::parse`/`parse_at` construct it; `Executor::execute` accepts only `ApprovedPlan` | The compiler now enforces the rule that nothing deletes without explicit approval; approval and clarification vectors replay the oracle texts |
| Plan id and lifetime | `CleanupPlan` uses a generated id and a 15-minute lifetime | Plan id is the approval time in hex plus a process-local counter; lifetime is 15 minutes | Fields are opaque to the UI; `plan_props` and `plan-freshness` cover uniqueness and the exact lifetime |
| Quarantine | The C# executor can move files to quarantine and reports quarantined bytes/files | R2-03 deletes approved files and reports quarantine fields as 0 | Quarantine, history and undo are card V10-R2-04; the report model keeps the fields so the C# JSON shape is stable |
| Elevated rows | `IElevationService` runs the typed helper when it is installed | `MissingElevatedHelper` is the only production cleaner; elevated rows are skipped with the C# message for a missing helper | The typed helper is not built yet; the Rust app never claims an elevated clean happened |
| Recycle Bin | `IRecycleBinService` queries and empties the bin | `WindowsRecycleBinControl` calls `SHQueryRecycleBinW`/`SHEmptyRecycleBinW` through `fpm-win`; failures report 0 | FFI stays in `fpm-win`; unit tests use `FakeRecycleBin`; the live empty path was not run by the page probe |
| Free space | C# measures drive free space around the run | `WindowsFreeSpaceProbe` calls `GetDiskFreeSpaceExW` through `fpm-win`; unavailable drives are omitted | Same before/after text shape; unit tests use a sequence probe |
| Read-only attribute | C# clears the Windows ReadOnly attribute before deleting | Rust clears the read-only permission bit, then calls `fs::remove_file` | Cleanup stays in safe Rust; the lint allows this one Windows semantic |
| Plan expiry | The C# executor refuses an expired plan | `execute_at` logs `PLAN_EXPIRED` and returns an expired report with no item results | Same 15-minute cutoff; `plan-freshness` and the executor tests cover it |
| Page surface | C# Deep cleanup opens a full review/execute window | The Tauri Storage card keeps the scan, approval box, review sheet, dry run and Delete on one page | One page for this card; screenshots were not captured |
| Live Delete in UIA | C# tests use temp folders | The page probe stops after a dry run and never clicks Delete | The probe must not remove real user files; deletion is covered by temp-dir executor tests |

## Not checked in V10-R2-03

- The real Delete button was not clicked on the page because the scan targets real user folders;
  deletion was tested only inside `tempfile` directories.
- The live Recycle Bin empty action and live running-process checks were not forced against open apps.
- The elevated helper is not present, so elevated rows were proven only with fakes and a missing helper.
- Quarantine, history, undo and restore point are not built (V10-R2-04).
- The page was not viewed in Light/Dark screenshots at 360/460/640/1280; other locales fall back
  to English for the new strings.

## fpm-cleanup (card V10-R2-04)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Undo Center host | C# hosts the Undo Center in Settings → Cleanup | The Tauri Undo Center card lives on the Storage page beside the cleanup cards | Same feature id and page key `storage`; the cleanup cards are already on that page; no navigation route was added |
| Restore point helper | `IRestorePointService` calls the elevated helper that runs `Checkpoint-Computer` | Production uses `MissingRestorePointHelper`: `is_available()` is false and `create()` returns `The elevated helper is not available.` | The typed Rust helper is not built yet; the app never claims a restore point exists, matching the C# missing-helper message |
| History recording | `StorageViewModel` adds a history row for every non-expired report | `CleanupHistoryService::add` is called for every non-expired report from the shell | Same rule; expired plans are refused and not recorded |
| Golden vectors for dates | Quarantine/history/undo texts include local-time fields | Golden vectors cover deterministic labels, purge messages, entry labels and restore-point display text only | Local timezone output cannot be a stable vector; local-time helpers are covered by Rust unit tests and `datetime` formatting |
| Page UIA audit | C# UI tests cover the Undo Center | No UIA probe was added or run for the Undo Center in this card; logic is covered by `quarantine`, `history`, `undo_center`, `executor/quarantine` and `quarantine_history_golden` tests | The page was not viewed or clicked; real Delete/restore through the page was not run (temp-dir tests only) |

## Not checked in V10-R2-04

- The Undo Center page card was not viewed in Light/Dark screenshots at 360/460/640/1280 and no UIA
  probe was run for it.
- No live Delete then Restore was done through the page; the round-trip is proven by
  `delete_then_undo_round_trip_restores_bytes_and_timestamps` and
  `quarantined_run_moves_files_and_undo_restores_bytes_and_timestamps` in temp directories.
- Restore-point creation through the elevated helper was not run because the helper is absent;
  the missing-helper error is the only production path.
- Local-timezone display strings are not part of the golden vectors (deterministic vectors only).
- Other locales fall back to English for the new strings; GitHub CI was not run; push was not done.

## fpm-system (card V10-R3-01)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Memory tab | Process page hosts Apps, Background and Memory tabs | Apps and Background tabs are on the Process page; the Memory tab button is absent | The Memory page is card V10-R3-03 (Boost/Memory). The `memory` route still resolves to the Process page (nav alias). No stub Memory view is shown |
| Main-window detection | `Process.MainWindowHandle` is non-zero when the process owns a main window | `fpm-win` enumerates visible top-level unowned windows with `EnumWindows` and maps the first window per process id | Same Apps/Background split and the same oracle limit of eight suggested apps; verified live (6 apps, ~303 MB; 145 background rows) |
| Table API | `Process.GetProcesses`, `TotalProcessorTime`, `WorkingSet64`, `SessionId` | `ToolHelp` snapshot plus `OpenProcess`, `GetProcessTimes`, `K32GetProcessMemoryInfo`, `ProcessIdToSessionId` | CPU percent uses the same cumulative delta, clamp to 0..100 and one-decimal rounding; rows sorted by CPU then memory like the oracle |
| End step one | `CloseMainWindow` + bounded wait (5 s from the view model) | `PostMessageW(WM_CLOSE)` to the main window, wait clamped to 250..=30 000 ms, 5 s from the shell | Never terminates. A no-window process or a still-running app returns failure and opens the second confirm bar, matching the observed oracle behaviour; the prompt and status texts match `process-texts` vectors |
| End step two | `Process.Kill(entireProcessTree: false)` after the explicit confirm | `TerminateProcess` through `OpenProcess(PROCESS_TERMINATE)` after the explicit confirm, guarded by the same refusal rules | The probe never clicks `End task`; the confirm step is covered by fake-backend tests only. The real wrapper is not exercised live |
| Protected-process refusals | `ProcessManager.Refuse`: pid <= 4 or critical name, own process, `AppInfo` protected list, session 0 | Same checks, order and texts in `fpm_system::refusal`, applied before any Win32 action | Refusal copy cannot be exported as a golden vector without a live protected process; covered by Rust tests (`process_logic.rs`). `fpm-core` identity vectors still cover the protected-name list |
| System rows | Apps/Background filter out `IsSystem` (session 0, critical names, protected list) | Same `is_system` rule from the snapshot; system processes never appear in either list and have no End button | Checked live: process list showed no protected row and only non-system rows were counted |
| Sort and search | Search box and sort combo live in the Apps tab; search matches name substring case-insensitively; summary keeps all apps | Same controls in the Apps panel (native `select` and text input); `process_query` reuses the held snapshot without rescanning | Search empty state shows `No running app matches this search`; the summary still reports all apps, like the oracle |
| Page host | In-app page with back arrow and Pop-out | In-app Process page card in the Tauri shell rail | Same feature id and page key `process`; no pop-out window in the shell yet |
| Result metadata | Row template shows name, PID + memory and CPU chip | Same three items plus the End button | Publisher, signature and impact fields exist in the model with the oracle defaults but are not shown in either row template |

## Not checked in V10-R3-01

- The Memory tab is not on the page (card V10-R3-03). No pop-out window, no app icons or grouping
  (Process v2, V10-F-PR1).
- `End task` (terminate) was not clicked on the page; the probe cancels the confirm bar and the child
  process stays alive. The real terminate wrapper is covered only by compilation, not by a live kill.
- The page probe ran in the default theme at the default window size; it was not viewed in Light/Dark
  screenshots at 360/460/640/1280.
- Sort changes through the native select were not driven by the probe (the control is present); sort
  order is covered by the `process-list` vector.
- Other locales fall back to English for the new strings; `cargo geiger` count for `fpm-win` was not
  captured in this card (timed out); GitHub CI was not run; push was not done.

## fpm-system (card V10-R3-02)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Startup toggle writes | Checkbox toggles write `StartupApproved` bytes, rename Startup shortcuts or run `Enable/Disable-ScheduledTask`, with inline Undo and a startup-change journal | The Startup page is read-only: it shows Enabled/Disabled badges, the source label and a note that turning entries on or off is not available in the Rust build yet. No toggle, Undo bar or journal is shown | `fpm-win`'s registry surface is read-only by project rule: startup writers must go through the reviewed plan executor (card V10-R4-05). No stub button or fake state is shown. Texts for toggles and undo are ported and covered by `startup.json` for when the writer lands |
| Task Scheduler source | `StartupManager.GetScheduledTasks` reads all tasks through a PowerShell script and marks `\Microsoft\` tasks as system/untoggleable | Only the Run/RunOnce keys (HKCU and HKLM, including `WOW6432Node`) and the per-user/all-users Startup folders are read; scheduled tasks are not listed | The fixed-argument process use and the Microsoft task filtering belong with the V10-R4-05 plan executor; the golden vectors still cover `TaskScheduler` row labels and `IsSystem` from the oracle |
| Registry reads | .NET `RegistryKey` enumeration plus `StartupApproved` binary byte 0 even/odd check | `fpm-win` safe read-only helpers (`RegOpenKeyExW`, `RegEnumValueW`, `RegQueryValueExW`) with the same rule: missing/empty blob or even byte 0 means enabled, odd means disabled | No registry write API exists in `fpm-win`; unsafe blocks stay inside `fpm-win` with `SAFETY` comments |
| Startup row order | `OrderBy(a => a.Name, StringComparer.CurrentCultureIgnoreCase)` | Lower-case ordinal sort by name, the same as the other Rust lists | Avoids locale-dependent ordering in vectors and on mixed-language machines; one entry per source is shown, and the difference is recorded here |
| Startup settings baseline | `StartupBaselineInitialized` and `StartupBaselineIds` saved on first refresh or Set baseline | Same settings keys in `fpm-settings` (PascalCase), saved to the isolated `FPM_DATA_DIR` in tests and audits; `New` compares against those ids | C# and Rust settings files can read each other's baseline fields; unknown fields are preserved |
| Boot time source | `WindowsBootTimeReader` uses `EventLogReader` against `Microsoft-Windows-Diagnostics-Performance/Operational`, event ID 100, `BootTime` data | Fixed-argument `wevtutil qe <log> /q:*[System[(EventID=100)]] /f:xml /rd:true /c:20` with a 15 s timeout, parsed by the pure `parse_boot_events` parser, then local `yyyy-MM-dd HH:mm` timestamps | No free-form script or user input; same event, same messages, same measured-only rule. On the dev PC the log returns `Access is denied.` and the page shows `Unavailable` with `Windows did not expose boot diagnostics events: Access is denied.` as the oracle does on a restricted log |
| Boot card host | `BootTimeViewModel` is a property of `StartupPageViewModel` and the `BootTimeView` user control shows it | The same startup and boot-time content is shown as two cards on the Startup page (`#startup-card`, `#boot-time-card`); no Pop-out window | Same feature id `speed.startup` and page key `startup`; no stub or placeholder card |
| Open Windows startup settings | `OpenSettingsCommand` launches `ms-settings:startupapps` | Not on the Rust page yet | The shell has no URI launcher wrapper; listed here so the missing button is not mistaken for a bug |
| Filter control | WPF `ComboBox` bound to `Filters` | Native `select` with the same `All`, `Enabled`, `Disabled`, `New` options | Filter rules and baseline behavior match `startup.json`; the UIA probe checks the control is present and enabled, but does not drive the native select |

## Not checked in V10-R3-02

- Turning startup entries on or off, the inline Undo bar and the startup-change journal are not on the
  page (writes wait for V10-R4-05). Scheduled task rows are not listed.
- The boot measured state was not seen live on this PC because Windows refuses event log access here;
  the page showed the honest `Unavailable` state. Measured, no-events and trend texts are covered by
  `boot-time.json` vectors and Rust tests.
- The UIA probe does not drive the native filter `select` (the control is present and enabled); filter
  and baseline rules are covered by `startup.json` and Rust tests.
- The page was not viewed in Light/Dark screenshots at 360/460/640/1280.
- Other locales fall back to English for the new strings; `cargo geiger` count was not captured again;
  GitHub CI was not run; push was not done.

## fpm-cleanup (card V10-R2-05)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Deep cleanup host | C# opens a `DeepCleanupView` window with Cleanup/Advanced tabs; Advanced hosts the Cleanup Center | The Tauri Storage page hosts the cleanup card (five-step flow, mode chooser, review sheet, report) and the Undo Center card; no separate window or Advanced tab | Same feature id and page key `storage`; one page avoids a second copy of the Cleanup Center. Text and step logic match the C# oracle vectors `deep-cleanup-window.json` |
| Grouped category headers | C# shows collapsible category groups with a tri-state group checkbox | The page lists rows flat; `build_groups` and group labels exist in `fpm-cleanup` and are replayed by the R2-02 group vectors and R2-05 label vectors | The UIA probe counts one named result list; grouping can be added without changing the data model |
| Report export | C# exports Markdown/CSV to the reports folder and opens the folder | Not on the Tauri page yet; report labels (`freedText`, `skippedText`, `driveText`, `reportText`, row details) match the oracle | Export is file writing outside the cleanup chain and belongs to a later Storage card |
| Open/copy path, drive chip | Row has Open folder/Copy path buttons and the header shows a drive chip | Not on the Tauri page yet; `path_summary`, `why_text`, `drive_chip_text` are ported and covered by vectors | The shell has no folder-opener/CLI launcher wrapper yet; the drive chip needs total/used drive data from a later Storage card |
| Health-check and agent handoffs | `OpenFromHealthCheck` and `OpenFromAgentCache` pre-tick or filter rows | `from_health_check_text` is ported; no handoff route enters the page yet | Those callers (Health check, Agents) are later cards (R3-05, R3-08); no fake handoff is shown |
| Mode chooser | Default One-Click ticks Safe rows after the scan | The page shows the selectable modes and applies them on click through `cleanup_apply_mode`; the initial tick comes from the scanner selection | Same mode rules and messages (`mode_message`); the probe clicks Custom and sees the ticked count |
| Quarantine checkbox default | Review sheet defaults to quarantine on | Page checkbox is checked by default and the review sheet shows `Quarantine (restorable)` or `Delete permanently` per row | Matches the oracle default (`CleanupQuarantineByDefault`) |

## Not checked in V10-R2-05

- The grouped collapsible category headers, Markdown/CSV report export, open/copy path, drive chip and
  health-check/agent handoff routes are not on the Tauri page (listed above as differences).
- The page probe was run once in Light/default theme at the default window size; it was not viewed in
  Light/Dark screenshots at 360/460/640/1280.
- The Delete button was not clicked; deletion/quarantine remains covered by temp-dir tests.
- `cargo test` flake fix: `quarantine_policy_is_applied_before_a_real_run` now uses a quarantine root
  outside the scanned temp root and a fixed old manifest timestamp; the test ran 6 times green.
- Other locales fall back to English for the new strings; GitHub CI was not run; push was not done.

## fpm-system (card V10-R3-03)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Boost cancel control | `BoostButton` shows a cancel control while `Measuring` or `Working` and cancels the run | The Home boost card passes `showCancel` in its visual payload, but no cancel button is drawn: `boost_press` / `boost_decide` run Boost synchronously inside the command, so a cancel press cannot reach the running state | The run is bounded (working-set trim over the process list plus an optional safe temp clean) and the probe finishes a real Boost in one command call. Text and visual rules match `boost-visual.json` and `boost-runs.json` |
| Smart Boost automatic trigger | A timer on Home fires an automatic Boost when load is at or above the threshold, at most once per minute, with `allowTemp: false` | The Smart boost checkbox saves `SmartBoostEnabled` and shows the oracle on/off status text (`Smart Boost on - memory is trimmed automatically above N%` / `Smart Boost off.`), but no background timer fires an automatic run in the Rust shell yet | The coordinator already accepts `BoostTrigger::Automatic` and is covered by the `automatic` run in `boost-runs.json`; the timer belongs with the shell's background scheduler. The toggle is a real persisted setting, not a stub |
| Temporary-file consent | Inline panel on the PC boost card; `GetReclaimableBytes` covers user temp, legacy user temp and machine temp; `CleanSafeUserTemp` deletes only user temp files older than 48 h | Same flow: `boost_press` asks inline when the standing choice is `Ask` and something is reclaimable; Allow/Skip with optional "Don't ask again" persist `BoostTempConsent` (`Ask=0`, `SafeOnly=1`, `Never=2`); `reclaimable_temp_bytes` measures all three roots and `clean_safe_user_temp` deletes only user temp files older than 48 h | The probe answers the consent with "Skip temp files this time", so no temp file is deleted by the audit. The settings field round-trips with the C# numeric values (`store_tests.rs`) |
| Temp-file consent question size | `ByteFormatter.Format(GetReclaimableBytes())` uses the same all-roots measurement | Same measurement; the question text matches `consent_question` in `boost-texts.json` | Kept the oracle measurement even though the delete step is safe-tier only |
| Memory page host | C# has `PageKeys.Memory`; `MemoryView` is hosted in the Process page Memory tab and the `memory` route lands on it | The Memory Care panel is the third tab (Apps · Background · Memory) on the Process page; the legacy `memory` route still normalizes to the Process page with the previously open tab (the R3-01 alias is unchanged) | Same feature id `speed.memory` and page key surface; the probe checks the tab, real snapshot and rows |
| Close confirmation | `IUserConfirmationService.Confirm` shows a modal dialog with Cancel/OK | Inline confirm bar inside the Memory tab with the same title (`Close Selected Applications`), the same message (`relief_confirm_message`) and Cancel / Close applications buttons | The probe cancels the bar and checks `The selected applications were not closed.`; the confirmed close never ran in the audit |
| Memory relief execution | Graceful close first, then terminate; report shows load before/after and available-memory increase | `execute_relief_plan` in `fpm-system` uses `WM_CLOSE` first (3 s wait) and `TerminateProcess` as the fallback after the explicit confirm, guarded by the same protected-process rules; the report text matches `memory.json` | The probe never confirms, so the real close wrapper is covered only by the `fpm-win` unit tests and compilation, not by a live close |
| Home page other tiles | Home also shows battery, temperature, health score, tips, clean-everything and the storage chip | The Rust Home page hosts only the PC boost card (memory load, temporary files, Smart boost, consent, Boost, result lines) | Those tiles belong to later cards (Health/Storage/Process v2); no fake tiles are shown |
| Memory status after relief | `RelieveSelectedAsync` leaves `StatusMessage` at `Closing selected applications safely...` after `RefreshAsync` succeeds and shows `ReliefReportText` | Same status and report text as the oracle; the page also shows the report line after the relief | Parity kept; the status wording is the oracle's |

## Not checked in V10-R3-03

- The Memory `Close Selected` confirm was never accepted in the UI probe, so closing a real app
  through the page (graceful close then terminate) is not verified live; only the temp-dir and
  compile-level paths cover it.
- The Boost temp-file Allow path (`Release safe temp files`) and a remembered consent were not
  clicked in the probe; the probe always chose "Skip temp files this time". Safe temp deletion is
  covered by `temp_clean.rs` tests on a temp folder.
- The Smart Boost automatic trigger is not in the shell yet (recorded above).
- The cancel control during a Boost run is not drawn (recorded above).
- The page was not viewed in Light/Dark screenshots at 360/460/640/1280.
- Other locales fall back to English for the new strings; `cargo geiger` count not captured again;
  GitHub CI was not run; push was not done.

## fpm-system (card V10-R3-04)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Recycle Bin move | `FilesPageViewModel.RecycleSelectedAsync` moves selected files (and duplicate extras) to the Recycle Bin through the Windows shell | The review preview, headline and confirm button are real; confirming calls `files_recycle`, which changes nothing and sets the status to `Recycling files is unavailable in the Rust build; nothing was changed.` | The Rust Recycle Bin move wrapper is not built yet (it belongs with the reviewed cleanup action chain); the button does not pretend to move files. The UIA probe confirms the large test file is still on disk after Confirm |
| Drive health source | `StorageIntelligenceService` queries physical disks (`Get-PhysicalDisk` through a PowerShell/storage query) for model, media, bus, health, operational status and size | `read_drive_health` builds one row per fixed drive from `GetDriveTypeW == DRIVE_FIXED` and `GetDiskFreeSpaceExW`: model is the volume label or `Local Disk (C:)`, media `Fixed Drive`, bus `Local`, health `Healthy`, status `OK`, size from the drive total | No PowerShell script or WMI query in the Rust shell; the row is the honest fixed-drive fallback with the oracle model/fields. Real disk health is not claimed |
| TRIM state | Oracle reads the physical disk TRIM support field | Fixed-argument `fsutil.exe behavior query DisableDeleteNotify` with a 5 s read timeout: `= 0` → `TRIM: Enabled`, `= 1` → `TRIM: Disabled`, anything else or failure → `TRIM: N/A` | No free-form script; on the dev PC the command printed neither value, so the page showed `TRIM: N/A` (honest unavailable state, not a fake Enabled) |
| Growth clear confirmation | Modal confirmation dialog (`Clear growth history?`) | Inline confirmation panel (`#growth-clear-panel`) with the same oracle title and body texts and Clear history / Cancel buttons | The shell has no modal dialog; the action still needs the explicit second click. Texts match `growth-watch-texts.json` |
| Treemap view | `DiskAnalysisView` treemap is drawn as a rectangle treemap canvas | Proportional breakdown list of the same top-level folders with size, percentage bar and drive percent from `disk_treemap_measure`; no canvas drawing | Same measurement and numbers (`storage-map.json`, `storage-map-texts.json`); the list is accessible to UIA and keyboard |
| Low-space date | Forecast date formatted in local time (`yyyy-MM-dd`) | `low_space_date` is the local calendar date from the local-time formatter applied to the forecast epoch seconds | Matches C# on the same PC time zone; golden vectors were exported from the C# oracle on this PC and pass in Rust |
| Scan execution | Storage, growth, health and file scans run as async tasks | Tauri commands run the scans synchronously on the command worker; the UI shows the oracle scanning/measuring status line while waiting | Same scans and caps (`LARGE_FILE_CAP` 400,000 files, `DUPLICATE_FILE_CAP` 80,000, top 200 large files, top 100 duplicate groups); no cancellation token yet |
| Files page session | View model keeps the open tab, filters and selection in memory | Shell `FilesState` keeps the same tab, filters, sort, keep rule, scan path, preferred folder and ticks; tab clicks call `files_set_options { tab }` without rescanning | Same tab keys (`downloads`, `large`, `duplicates`) and summaries; scans stay explicit |
| Duplicate thumbnails | Duplicate row shows a local thumbnail for image copies | `thumbnailPath` is computed in the row model but the page shows the text rows only | No image preview on the page yet; paths, keep rule, extras and summaries match `files-rules.json` and `files-ordering.json` |

## Not checked in V10-R3-04

- The Recycle Bin move is deferred; `files_recycle` was confirmed in the probe only to report the honest unavailable message and leave the file on disk.
- Drive health used the fixed-drive fallback, not a live `Get-PhysicalDisk` query; TRIM showed `N/A` on this PC because `fsutil` printed no value.
- Large-file and duplicate scans were run in the probe on a synthetic temp folder (110 MB file plus two 2 MB duplicates); real Downloads and C:\ top folders were scanned read-only for the map/treemap.
- Growth history export was verified to write a JSON file in the isolated data folder; real multi-day forecasts and alerts are covered by `growth-watch*.json` vectors and Rust tests, not by waiting for real snapshots.
- The pages were not viewed in Light/Dark screenshots at 360/460/640/1280; other locales fall back to English for the new strings; `cargo geiger` count was not captured; GitHub CI was not run; push was not done.


## fpm-system / fpm-app-shell (card V10-R3-06)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Protection host | `ProtectionViewModel` hosts Defender, Windows Update, pop-up, hosts, network, speed and repair actions | The Rust Protection page hosts the same feature id and page key with live status/repair controls and honest unavailable states | Golden vectors cover banner, hosts, speed and pop-up logic; the 21-check UIA audit passed (re-run 2026-12-27) |
| Defender and Windows Update | C# reads WMI/SecurityCenter2 and Windows Update service/reboot state | Rust reads `MSFT_MpComputerStatus`, falls back to `SecurityCenter2`, queries `wuauserv` and three pending-reboot registry locations | Read-only Windows probes stay in `fpm-win` or fixed PowerShell/`sc.exe` commands; live UI showed Defender healthy and a pending reboot |
| Quick virus scan | C# starts/cancels Defender quick scan asynchronously | Rust dispatches fixed `Start-MpScan -ScanType QuickScan`/`Stop-MpScan` commands and tracks a bounded elapsed timer/history | No real quick scan was started by the UIA probe; the golden vector covers start/cancel status and history |
| Pop-up scan | C# enumerates visible top-level windows and stores a 30-day allow/history set | Rust enumerates visible windows in `fpm-win`, groups and sorts sources, and persists allow/history JSON under the isolated data folder | Golden and live UIA cover grouping, allow/revoke, clear history and the live 4-app scan |
| Hosts block | C# validates domains and applies/removes entries through an elevated helper | Rust validates exact domain and 100-item rules, but apply/remove report the elevated helper is unavailable | The UIA probe validates bad input and confirms the hosts file SHA-256 stays unchanged |
| Network and speed | C# offers network diagnostics and a download-based speed test | Rust reports network diagnostics unavailable under L26 and validates a saved endpoint but does not download it | Network and speed actions do not use the network in the Rust build |
| Quick scan timing | C# awaits the Defender script on a background task and shows `Initiating Windows Defender Quick Scan...` with the Cancel button enabled while running | The Tauri command runs the fixed `Start-MpScan`/`Stop-MpScan` PowerShell call synchronously and returns the final status, so the intermediate initiating/cancelling labels and live elapsed timer are not observable; the history line format (`HH:mm · message`, 5 entries) matches | The script is bounded to 10/30 s and the pure quick-scan state/history is covered by `protection-popups.json`; Cancel is present but disabled outside a run |
| Pop-up allow/revoke | C# re-enumerates visible windows after toggling an allow entry | The Rust page updates the allow list and the current rows immediately (`Allowed`/`Allow`); the next Scan pop-ups applies the new allow list | One fewer live window enumeration per toggle; grouping, allow labels, summaries and 30-day history match `protection-popups.json` |
| Local pop-up files | C# stores the allow list and 30-day history under `%LOCALAPPDATA%\FPM` with ISO timestamps | Rust stores `popup-allow.json` (compatible string array) and `popup-history.json` (Unix seconds per app) under the shell data folder (`FPM_DATA_DIR` in audits) | Existing allow-list JSON is compatible; a C# history file is not imported and starts a fresh 30-day count |
| Speed-test endpoint save | C# saves a valid endpoint on each text edit | The Rust page saves the validated endpoint when Run speed test is clicked (invalid input is kept in the textbox and reported in the result line) | The endpoint is still persisted in settings; a valid edit is not saved until the run button is used |
| Settings/repair actions | C# opens Windows Settings and restarts Explorer | Rust opens fixed `ms-settings:*` URIs and restarts Explorer through a fixed command | The UIA probe does not open real Settings or restart Explorer; taskbar repair is implemented as a fixed command |

## Not checked in V10-R3-06

- Live Defender quick scan start/cancel, real host-file apply/remove and taskbar/Explorer restart
  were not clicked by the UIA probe. Golden vectors cover the presentation logic and the hosts
  file hash remained unchanged.
- Live network diagnostics and the download-based speed test were not run under L26.
- Light/Dark screenshots at 360/460/640/1280 and native-language/RTL review were not checked.
- `cargo geiger`, GitHub CI and push were not checked.


## fpm-system / fpm-app-shell (card V10-R3-05)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Health page host | C# opens the health check in its own window from Home; Home hosts the health score tile | The Rust Home page hosts both the **Health score** card and the **Health check** card inline; there is no dedicated `health` page key in `fpm-nav` | Same feature id `protect.health-check` (cards hide when the feature is off). The card follows the same seven stages, verdict, cards, report and Markdown export carried by the nine golden vectors |
| Network stage | `NetworkDiagnosticsService` probes the adapter, gateway, DNS and internet reachability | The stage answers `Unavailable` with `Unavailable: Network diagnostics are not available in this build because the network allow-list allows no network probe.` | Law L26: network is allowed only for the Downloads engine, manual updates and the loopback AI helper; no owner approval exists for a network probe |
| Default settings stage | Compares current defaults against FPM's recorded baseline | The stage answers `Unavailable` with `The default-settings drift check could not run: the Restore page is not built in the Rust app yet.` | The Restore page belongs to a later card; no fake baseline is recorded |
| Temperature reading | Reads thermal sensor zones when available | PC information omits temperature and the score's Thermal zone factor is `Unavailable` (`No temperature sensor exposed a reading.`) unless a sensor wrapper exists | No thermal sensor wrapper in `fpm-win` yet; matches C# when sensors expose no reading |
| Health check run and cancel | Runs stages asynchronously with per-stage progress and a Cancel control | `health_run` runs the seven probes synchronously on the button press; there is no Cancel control and the card says so | The scan is bounded and read-only; a cancel press could not reach a synchronous command. The pure runner still supports cancellation and its golden vector covers the cancelled report |
| Markdown export | Opens a Save dialog and writes the report where the user chooses | `health_export_markdown` writes `fpm-health-check-<stamp>.md` under `<data_dir>/exports/` and shows the saved path | No native Save dialog in the Tauri shell yet; the file content matches `health-markdown.json` including Apps masking and CRLF |
| Install apps source | Registry Uninstall keys in 64-bit and 32-bit views plus HKCU, filtering SystemComponent, ParentKeyName and Update/Hotfix ReleaseType, deduped by name and version | `fpm-win` adds read-only `registry_subkeys` and `registry_dword`; the shell reads HKLM Uninstall, HKLM WOW6432Node Uninstall and HKCU Uninstall with the same filters and dedupe | The 32-bit view is covered by the WOW6432Node path; sizes are the `EstimatedSize` KB value times 1024 and largest is chosen by bytes |
| Usage traces source | Recent items, jump lists and Run dialog history | Counts files in `%APPDATA%\Microsoft\Windows\Recent` and `Recent\AutomaticDestinations`, plus RunMRU value names excluding `MRUList` | Only counts are reported; no file names or commands are exported |
| Score refresh and check run | Home score tile refreshes with live readings; check records last check title/status/time in settings | `health_score_refresh` reads PC readings, quarantine and cleanup history without running the Space/Apps/Usage probes; `health_run` saves `LastHealthCheckUtc`, `LastHealthCheckTitle` and `LastHealthCheckStatus` | Score inputs match `health-score*.json`; previous-check text uses the saved local timestamp and verdict badge |
| Optimize now handoff | Opens the Deep cleanup window with the ticked Space card selection | `health_optimize` returns a `HealthCleanupRequest`; the UI navigates to Storage, runs the read-only scan, and `cleanup_apply_health_request` ticks the rows that match the request before the normal approval gate | Cleanup still goes through approval and execution; the probe checks the handoff ticks real rows without deleting anything |
| Health card placement | C# has a secondary rail (Summary, stages, Report) and a ring of chips around the summary | The Rust card shows the seven stage rows and the result cards inline; the report summary and export live below them | The same stage outcomes, verdict title/badge, cards and report texts are shown; no extra visual ring is drawn in this build |

## fpm-system / fpm-app-shell (card V10-R3-07)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Default-settings drift rows | `RestoreViewModel.Defaults` reads current Windows associations/proxy/startup/hosts/debloat and compares them with the accepted baseline | The Restore page shows the eight default-setting rows with `Current: Unavailable · Baseline: Unavailable`, reason `Baseline unavailable` and disabled action/Keep current buttons; the summary reports no changed rows | Baseline capture and drift detection are not ported in this card; no fake baseline is recorded. `restore-troubleshoot.json` covers the summary/changed/recommendation texts and the UIA audit checks all eight rows and disabled actions |
| Restore points list and create | C# enumerates restore points and creates one through the elevated helper | The restore-point list is empty; status comes from the SystemRestore `DisableSR` registry value. Create opens an inline `Create a restore point?` confirm; Cancel reports `Cancelled before requesting a restore point.`; Confirm uses the existing `undo::restore_point_create` and reports `Restore point request failed: The elevated helper is not available.` | No Rust elevated helper and no restore-point enumeration; missing helper is reported honestly. Open System Protection/Restore start `SystemPropertiesProtection.exe`/`rstrui.exe`; the UIA probe does not click them |
| Undo timeline filters | C# filters the activity timeline by type and date | Filtering and timeline rows are in the Rust Restore page (`timelineTypes`, `timelineDates`, `occurredUnix`); the isolated UIA audit has an empty timeline and checks the empty-filter text | Filtering matches the C# values and `filter_timeline`; a populated timeline is not populated by the isolated audit data folder |
| Troubleshoot categories and device fixes | C# shows category buttons including a Devices group with Audio/Bluetooth/Printer | The Rust page shows Internet, Windows Update, Taskbar, System files, Devices (opens the Audio category), Disk and FPM; Bluetooth/Printer catalogs exist in `troubleshoot.rs` but have no separate header button | The seven visible buttons follow the C# XAML header; all 13 fixes and validators replay the C# golden vector |
| Network diagnose and DNS/taskbar actions | C# runs diagnostics and helper commands; network checks are allowed for the oracle | Diagnose network returns `Failed · Unavailable: Network diagnostics are not available in this build because the network allow-list allows no network probe.`; Flush DNS and Restart taskbar use fixed local commands (`ipconfig /flushdns`, Explorer restart) through `protection_win`; results use `Verified · ` / `Failed · ` prefixes | Law L26 forbids network probes without owner approval; the UIA probe does not invoke DNS flush, taskbar restart or network diagnose |
| Elevated Troubleshoot fixes | C# runs typed elevated helper commands for SFC/DISM/service/chkdsk fixes | Every `requiresElevation` fix returns `SKIPPED_ELEVATION — The typed elevated helper is not built in the Rust app yet.` | No elevated helper in Rust yet; the refusal is typed and never silently runs an elevated command |
| FPM readiness | C# checks app readiness with its helper/history | Rust reports `Verified · Readiness check: local app data and cleanup history are readable; the elevated helper is not built in the Rust app yet.` | Local read-only check only; helper gap is stated in the result. UIA audit selects, previews, cancels and runs this one fix |
| Run timing | C# Troubleshoot runs fixes asynchronously and shows running/cancel progress | `troubleshoot_run` runs synchronously; the Rust UI shows `Running <title>...` until the command returns, and keeps the result line | No async cancellation bridge in this build; golden constants cover the C# running/cancel texts |

## Not checked in V10-R3-07

- Live opening of System Protection and System Restore, live DNS flush and taskbar/Explorer restart,
  network diagnostics (L26), and elevated-helper fixes were not clicked by the UIA probe.
- Restore-point creation succeeded/failed only through the honest missing-helper path.
- Full C# test suite was not rerun (the exporter test passed export 1/1 and normal compare 1/1).
- Light/Dark screenshots at 360/460/640/1280, native-language/RTL review, `cargo geiger`, GitHub CI
  and push were not checked.

## fpm-system / fpm-app-shell (card V10-R3-08)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Sandbox feature enable | C# confirms through the dialog service and runs `EnableSandboxFeature` through the typed elevated helper | The Rust page shows an inline `Enable Windows Sandbox?` confirm; Confirm calls `agents_enable_sandbox`, which returns `Windows Sandbox could not be enabled: The elevated helper is not built in the Rust app yet.`; Cancel reports `Cancelled before enabling Windows Sandbox.` | No Rust elevated helper yet; the gap is stated honestly. On this Windows Home PC `Enable Windows Sandbox` is hidden because the state is `HomeEdition` |
| Sandbox create/run | C# writes a `.wsb` under the app data sandboxes folder and starts `WindowsSandbox.exe` after confirmation | The Rust page shows the same confirmation text inline; `agents_create_sandbox`/`agents_run_in_sandbox` return the Sandbox reason plus guidance when unavailable (Home), otherwise write the .wsb with the C# options and start `WindowsSandbox.exe`; buttons are disabled when the sandbox is unavailable | This PC is Windows Home, so the available-edition path was not clicked by the UIA audit; the `.wsb` XML builder matches the C# golden vector exactly |
| Cache clean handoff | C# opens Deep cleanup filtered to the agent cache rule/path via the window service | `agents_clean_cache` returns a Storage navigation request; `cleanup.js` scans and `cleanup_apply_agent_request` clears other ticks and ticks rows whose rule id matches; normal review, approval and execution gates still apply | The Rust Storage page has no filter text box; rule-row ticking is the closest safe equivalent. Not clicked by the UIA audit |
| Footprint export | C# shows a `SaveFileDialog` and writes the redacted Markdown to the chosen path | Rust writes `agent-footprint-{local timestamp}.md` under `FPM_DATA_DIR` (or `%LOCALAPPDATA%\FarmanullahPCManager`) and reports the full path in the status line | No Tauri dialog plugin is installed; the UIA audit verified the exported file title, table and privacy line inside the isolated data folder |
| Folder size measurement | C# enumerates recursively with `AttributesToSkip = ReparsePoint` and caps at 250,000 files per root | Rust walks the fixed roots, skips symlink entries and caps at 250,000 files per root | A junction that Rust does not classify as a symlink could be followed; catalog roots are fixed app locations and no junction was present in the audit |
| Sandbox folder/features buttons | C# launches `optionalfeatures.exe` and opens the sandboxes folder through the launcher | Rust starts fixed `optionalfeatures.exe` and `explorer.exe <data folder>\sandboxes` and returns the C# status texts | The UIA audit checks the buttons exist but does not click them, to avoid opening external windows |

## Not checked in V10-R3-08

- Live Sandbox enable/create/run, Open Windows Features, Sandbox folder and Clean temporary files
  were not clicked by the UIA probe. This PC is Windows Home, so the sandbox action is disabled and
  the elevated helper is absent.
- The export save-location difference (app data folder instead of a Save dialog) was checked only
  in the isolated data folder.
- Light/Dark screenshots at 360/460/640/1280, native-language/RTL review, `cargo geiger`, GitHub CI
  and push were not checked.

## fpm-sensors / fpm-app-shell (card V10-R3-09)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Sensor sampling timer | One `SensorService` timer for the app: 5 s while any surface is visible, 30 s in the background | `sensors_state` samples once and caches; `sensors_refresh` samples again; `ui/sensors.js` polls every 5 s while Home is visible and stops when Home is hidden | No floating-toolbar/settings sensor surfaces are built in this shell yet; no background polling was added. The 5 s cadence was not timed |
| NVIDIA GPU temperature | `WindowsTemperatureProbe` loads `nvml.dll` and calls `nvmlDeviceGetTemperature` | `sensors_data` runs fixed-argument `nvidia-smi.exe --query-gpu=temperature.gpu --format=csv,noheader,nounits`; absence returns no GPU reading | No unsafe FFI for NVML; the driver tool uses NVML. Not exercised live (no NVIDIA reading observed; feature off) |
| Hardware sensor switch | C# probes NVML unconditionally | The NVIDIA probe runs only when feature `speed.sensors` is on (default off in `data/features/registry.json`, D-043); ACPI system-zone probing always runs; the Home card notes when the GPU probe is off | Keeps the feature switch effective and hardware sensors off by default. The UIA audit saw the hardware-off note and ACPI NeedsPermission reason |
| WMI battery and thermal zones | `System.Management` `ManagementObjectSearcher` queries on `root\WMI` | Fixed PowerShell `Get-CimInstance` scripts with an 8 s timeout; AccessDenied text maps to `NeedsPermission` + the C# reason; other failures map to `Unavailable` + the C# no-zone reason; capacities are cached once per process like C# | Same query classes and fields without adding a COM/WMI binding dependency. This PC returned AccessDenied for the thermal zone and matched the reason; live temperature reading was not observed |
| Sensor page placement | C# shows `BatteryTile` and `TemperatureTile` on Home and full Battery/Temperature cards in Settings Appearance with a Fahrenheit toggle | Rust adds one Home card `Battery and temperature` with both tiles and puts the `Show Fahrenheit (°F)` checkbox in the Settings Appearance card | The C# app has no dedicated Sensors page key; the feature id `speed.sensors` and Home page key are unchanged. The UIA audit checked the Home tiles and the Fahrenheit round trip |
| Battery WMI failures | `WindowsBatteryProbe` swallows `ManagementException` and leaves capacity/rate fields null, so the tile shows the kernel32 data and `Health Unavailable` | Fixed-script failures or timeouts return null fields; the same honest texts are produced | Timeout path not exercised |

## Not checked in V10-R3-09

- Real NVIDIA GPU temperature and the `speed.sensors` enable flow.
- A live temperature value: this PC denies ACPI thermal-zone access to standard users, so the
  NeedsPermission reason was checked instead.
- The no-battery hidden tile on a machine without a battery (this PC reports a battery); golden and
  unit tests cover the no-battery branch.
- 5 s polling timing, the missing 30 s background cadence, Light/Dark screenshots at
  360/460/640/1280, other locales, `cargo geiger`, CI and push.

## fpm-system / fpm-app-shell (card V10-R3-10)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Leftover clean | Deep uninstall removes checked leftover folders (Recycle Bin) and deletes leftover registry keys | Read-only scan with safe-to-remove flags, toggle selection and Export of registry keys as a `.reg` backup (typed `reg.exe export`); no Clean button and no folder recycle | Registry delete needs helper/FFI and the C# clean flow was not ported in this card. The UIA audit checked the scan-none and export-none messages |
| Desktop uninstall | Starts the uninstaller string with typed arguments after confirmation | `uninstall_request` builds the typed uninstaller args and opens the Confirm bar; `uninstall_confirm` launches them; `uninstall_cancel` closes the bar | The UIA audit opened the Confirm gate for Microsoft Edge and cancelled; the real launch was not run |
| Store/MSIX removal | `PackageManager.RemovePackageAsync` | Fixed PowerShell `Remove-AppxPackage` after Confirm; protected packages are refused with the C# text | Not run destructively in the audit |
| Winget updates | Runs `winget list` and `winget upgrade` | Fixed-argument `winget list --upgrade-available` and `winget upgrade` after Confirm; missing winget shows the honest Unavailable text | Live scan reported `2 upgradable package(s) reported by winget.`; upgrade was not run |
| App usage tracker | C# `AppUsageTracker` stores last-used times | `app_usage.rs` stores ISO UTC last-used timestamps in the shell data folder; running processes are matched to apps by `DisplayIcon` stem | First-use tracking only; long-term tracking was not observed |

## Not checked in V10-R3-10

- Real desktop uninstall launch, real Store/MSIX package removal and real winget upgrade (all
  confirmation-gated; not run destructively).
- Leftover Clean (registry key delete and folder recycle), not built.
- Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, GitHub CI and push.

## fpm-system / fpm-app-shell (card V10-R3-11)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Start with Windows | General toggle writes the HKCU Run value | Read-only disabled checkbox that shows the saved value; the note says the Run key write is not ported | `fpm-win` registry helpers are read-only; a typed writer needs the plan executor card |
| Notifications and quiet mode | Quiet mode, quiet hours, full-screen preference and per-type switches | The Notifications section says quiet mode and notification switches are not in the Rust settings file yet and that the shell shows no tray notifications | The Rust settings model has no quiet-mode fields yet |
| Desktop toolbar | Floating toolbar window with follow-desktops and a global hotkey | The four preferences are saved; Toolbox `Show floating toolbar` opens a live borderless always-on-top window. Follow-desktops, edge snapping and the global hotkey are not built | Window exists; desktop-follow, snapping and hotkey are deferred |
| Features reset | Reset section turns off debloat, downloads features and the text selection toolbar | Reset for Features is refused with a message that points to the Features card | Feature choices live in the Features card and need dependency handling |
| Feedback page | Native screenshot picker; Open GitHub issue saves the bundle then opens the browser URL | Typed screenshot path is validated and copied into the same folder; Open GitHub issue saves the bundle then opens the URL through `explorer.exe` | No native picker binding; the audit checked Save bundle and the file contents but did not click Open GitHub issue |
| Diagnostic preview | Real .NET counters, runtime and Windows description | Preview reports FPM process counters Unavailable with the reason "FPM process counters are not measured in the Rust build.", the runtime as Rust, and Windows description Unavailable | No Rust counter sampler yet; the privacy line and structure match the oracle |
| Help section | Guided tour, readiness check, data and log folder open, links | Help sheet (F1), shortcut map (Ctrl+/), open data folder and open log folder with fixed targets | Tour and readiness services not ported |
| Privacy & data | Real path list with sizes plus clear logs/growth/history and settings export/import | Same eight C# location descriptors with real sizes and file counts, network and never-stored texts; clear and export/import actions not built | The clear/export flows were not in this card |
| About | Real assembly version, commit, build date, channel and links | Real app-shell version, executable build date, Debug/Release channel, commit "Unavailable", email and fixed links | No commit stamp in the Rust build |

## Not checked in V10-R3-11

- Start with Windows write, quiet mode, floating toolbar, guided tour, readiness check and Features reset
  (not built).
- The Open GitHub issue browser launch and the Open data folder / Open log folder buttons (the audit
  checked the buttons exist but did not click them).
- Screenshot attach with a real image file (path validation and copy code exist; the audit did not set a
  screenshot path).
- Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, GitHub CI and push.

## fpm-system / fpm-app-shell (card V10-R3-12)

| Area | C# oracle | Rust port | Difference |
|---|---|---|---|
| Capture & Act surface | Separate `AiToolWindow` with region capture, text cleaner, units, colors, hash, resize, focus and OCR tabs | `capture` page with the same tool tabs; Home Capture & Act card opens it | Rust uses a normal page instead of a separate tool window; layout is a single page |
| Region capture | Floating region window reads OCR text after the drag | Overlay draws the captured screen, crops the dragged rectangle to `<data>/captures/capture-*.png` | No OCR text after the crop; OCR tab says Unavailable because Windows OCR is not bound |
| Text selection toolbar | Global selection surface | Preference is saved by `toolbox_set_text_selection` | The selection surface is not built |
| Floating toolbar | Desktop toolbar window with the saved layout | Layout editor and `toolbox.layout.json` in the C# shape; Toolbox `Show floating toolbar` opens a live borderless window at the top-right of the monitor | Window opens live; follow-desktops, edge snapping and the global hotkey remain deferred |
| Notifications | Windows tray balloon plus an in-app centre | Header bell opens the in-page centre with the persisted newest-50 history; deep cleanup pushes a cleanup entry; Organizer uses the in-app toast stack | No Windows tray balloon; in-app toasts are wired for Organizer actions only |
| Image resize | PNG/JPG/BMP with a quality setting | PNG/JPG/BMP output; the quality value is validated but GDI+ ignores it | JPG quality has no effect |
| Focus timer | Lives in the tool window | Lives on the Capture & Act page and stops when the app closes | No global or background timer |
| Cleanup center | Home cleanup hub | Already ported by the storage cleanup card (R2-05); the deep-cleanup report and undo remain there | No new Cleanup center surface in this card |
| PowerShell helper | C# process helpers | Fixed scripts are written to a temp `.ps1`, run with `-File`, output to temp files, then removed; values arrive as `$args` | No user text is pasted into a command line |

## Not checked in V10-R3-12

- Text selection toolbar surface, tray/Windows toast notifications and OCR (not built).
- Floating toolbar desktop-follow, edge snapping and global hotkey (not built).
- A cleanup-complete notification from a real deep cleanup (the hook exists; the audit did not run
  cleanup).
- Image resize with a real image file, and the color pick by a real mouse click on the overlay.
- Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, GitHub CI and push.

## fpm-audio / fpm-win / fpm-app-shell (card V10-R4-01)

| Area | C# oracle | Rust port | Difference |
|---|---|---|---|
| Core controller and journal | `AudioGuardController` (lifecycle, mute/cap/restore, meeting guard, coexistence, crash recovery), `AudioGuardJournal`, `VersionedList`, `AudioConnectionDebouncer`, `AudioGuardianProbe.IsGuardianName` | `fpm-audio` pure core with `Arc<Mutex<…>>` state and injected traits; C#-exported golden vectors replay with fake backends; ownership journal keeps PascalCase JSON and accepts any field casing | Rust adds explicit `subscribe`/`unsubscribe` on `DeviceWatcher` and an `AudioGuardObserver` trait in place of C# events; pure logic is otherwise parity-tested |
| WASAPI endpoints | `ComAudioEndpointController` and `ComAudioHelpers` via `IMMDeviceEnumerator`, `IMMDevice`, `IAudioEndpointVolume`, property store | `fpm-win/src/audio/endpoints.rs` returns plain data; `fpm-audio::WindowsEndpointController` implements the trait; every call uses a per-thread MTA COM scope and no COM object is held while Off | Uses `windows` crate generated bindings (no hand-typed IID/vtable); property metadata Unavailable stays `None` rather than invented |
| WASAPI sessions | `ComAudioSessionController` via `IAudioSessionManager2`, `IAudioSessionControl2`, `ISimpleAudioVolume`; process names from `Process.ProcessName` | `fpm-win/src/audio/sessions.rs` enumerates default render/capture sessions, reads system-sounds flags, mutes/restores/volumes by session instance id; process names come from the ToolHelp snapshot | Process names are unavailable for protected processes the snapshot cannot list; session volume/mute tokens match the C# model |
| Device events | `AudioDeviceWatcher` registers `IMMNotificationClient`, debounces 3 s with `TimerDebounceScheduler` | `fpm-win/src/audio/notifications.rs` registers a Rust `IMMNotificationClient` on a dedicated MTA thread; `fpm-audio::WindowsDeviceWatcher` debounces 3 s with `SystemTimerScheduler` and reports "Earphones disconnected"/"Earphones reconnected" | Events arrive on a COM callback thread instead of the C# UI dispatcher; the debouncer has one observer instead of a multicast event |
| Coexistence probe | `AudioGuardianProbe` checks process names against the `audioguardian` spelling | `WindowsGuardianProbe` reads the safe process snapshot and uses the ported name matcher | Read-only; an unreadable snapshot means "not detected", matching C# |
| Page and feature gate | `AudioGuardView` plus `AudioGuardViewModel` (status, battery, rules, mode, restore options, history, settings, hotkey) | Core page only: status, default device, connection, last event, journal, endpoints, active audio apps, owned changes, Pause until restart, Resume, Mute now, Unmute all, Undo last; feature id `protect.audio-guard`, page key `audio-guard`; hidden/off until enabled in Settings → Features | Battery, rules catalog, whole-system/per-app mode, restore options, quiet hours, hotkey, auto-start, tray/notifications, timed pause (15 min/1 h) and full history are not in this card; they belong to V10-R4-02 and V10-R4-03. The page has no on-page enable toggle, matching the C# page; enabling happens in Settings → Features |
| Device/session readings | C# `RefreshDevice` reads the watcher while on; Unavailable when off | Shell reads the same audited snapshot from `fpm-win` only while the controller is not Off; Off returns empty lists and the exact off reason with no COM calls | The page uses `fpm-win` directly for read-only snapshot rows; controller actions still go through the trait backends |
| Timed pause and auto-start | `PauseFor` schedules resume; `AudioGuardAutoStart` syncs an HKCU Run entry | Pause is until Resume or FPM restart; auto-start is not built | Deferred to V10-R4-03 |

## Not checked in V10-R4-01

- Real hardware mute/restore, per-app mute and safe cap (implemented behind the audited wrappers; the
  UIA audit did not click Mute now and did not modify audio hardware).
- A physical Bluetooth earphone disconnect/reconnect and the 3 s debounce timing (unit/golden tests
  cover the debouncer with fake timers).
- Real crash-journal recovery against audio hardware (golden vectors cover recovery with fakes).
- Coexistence with the owner's Audio Guardian running (only the process-name probe is tested).
- Battery, rules, modes, restore options, quiet hours, hotkey, auto-start, tray/notifications and
  timed pause (not built; V10-R4-02/V10-R4-03).
- Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, GitHub CI and push.


## Audio Guard power and rules (card V10-R4-02)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Rule engine scope | `AudioRuleCoordinator` receives the whole rule document from the catalog | Shell coordinator receives Audio-scope rules only; the shared `rules/overrides.json` file and toggle validation still use the shipped catalog | Non-audio rules have no supplied facts and never act; audio golden vectors cover every audio rule action |
| Rule Test now result | Row result is shown on the C# page | Shell keeps per-rule test text for the session; it is cleared on restart | Same transient display; no action and no cooldown change |
| Quiet hours UI | C# page uses its own time controls and saves on change | Page uses HTML time inputs, weekday checkboxes and a `Save quiet hours` button that calls `audio_guard_set_quiet_hours`; the checkbox alone toggles `AudioGuardQuietHoursEnabled` | Same settings keys, minute clamps `0..=1439` and weekday range `0..=6` |
| Notifications option | C# `AudioGuardNotificationsEnabled` is wired to tray notifications | Settings field exists and is saved, but no notification UI is built yet | Tray and notifications are card V10-R4-03 |
| Hotkey, auto-start, timed pause, `--background` | C# runtime registers the hotkey, HKCU Run entry, 15 min/1 h pause timer and background start | Not built in this card | Card V10-R4-03 |

Not checked on real hardware: cfgmgr32 earphone battery values, physical lid/battery-saver/session-lock
notifications, the media play/pause key on a real disconnect, volume memory across a real reconnect and
live rule actions. Golden replay and UIA cover only deterministic logic and page controls in an isolated
data folder.

## Audio Guard UI, tray and --background (card V10-R4-03)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Notifications delivery | C# tray service sends a balloon/toast when enabled and adds to the notification centre | Rust pushes to the persisted in-app notification centre only (`notifications` store, cap 50, unread badge); no Windows tray balloon or toast and no sound | No tray-balloon dependency is present in the shell yet; the in-app centre and history entry are covered by UIA, the document says only "notifications" and the C# `AudioGuardNotificationsEnabled` setting still gates pushes |
| Notification policy | C# notification service applies per-type settings, quiet mode and 60 s per-key throttle | Rust sends only when notifications are enabled and uses the same 60 s per-event-key throttle; quiet mode and per-type toggles are not implemented | The notification kinds in Rust are `audio-guard-muted`, `audio-guard-restored`, `audio-guard-cap`, `audio-guard-warning`; the vector/golden does not claim policy parity |
| Auto-start startup sync | C# `AudioGuardAutoStart.Sync` writes or removes the HKCU Run value at startup even when off | Normal startup skips the registry when both the feature and the auto-start option are off; a stale `FPM-AudioGuard` value is removed when auto-start or the feature is toggled off/changed | Avoids a registry write on every launch of an off feature. The sync function itself has the same value name/command and portable refusal (`audio-guard-autostart.json`) |
| Portable refusal | C# portable detection covers the marker file and running location | Rust treats `--portable` or a `portable.flag` beside the executable as portable and refuses auto-start with the same option message; other portable modes are not modelled yet | Same user-facing result for the portable copy; unit vectors cover the refusal message |
| Hotkey conflict validation | C# checks Health check and Capture & Act shortcut conflicts | Rust validates against Health check and the default Capture & Act shortcuts as constants; there is no saved Capture & Act shortcut setting in Rust yet | `audio-guard-hotkey.json` proves the parser, modifiers, allowed keys and conflict results |
| Tray icon drawing | C# draws a 16x16 anti-aliased GDI+ circle with state colours | Rust builds a 16x16 RGBA circle with alpha coverage at the edge and the same state colours, loaded once; tooltip capped at 63 chars | Visual pixel edges may differ slightly; colours, tooltip and state text follow `audio-guard-tray.json` |
| Tray menu actions | C# NotifyIcon context menu opens from the tray and double-click opens the page | Tauri tray icon has the same Open/Pause 15 min/Pause 1 h/Pause until restart/Resume/Mute now/Unmute now/Quit items, right-click menu and double-click opens the page; item enable flags follow the same state | Tauri `tray-icon` feature; worker runs on a dedicated thread so blocking menu/tooltip calls stay off the event loop. Menu clicks were not live-tested |
| Timed pause text and options | C# timer pauses and resumes at the deadline and shows the remaining time in status | Rust uses a generation counter and a worker timer; pause status shows the resumed text/time bucket; page has option buttons for restore delay and safe cap plus typed fields | Same history/status model; the 15-minute auto-resume itself was not waited on in UIA |
| Background launch | C# `--background` starts hidden when Audio Guard is enabled and exits when disabled | Same: `--background` exits code 0 before Tauri when Audio Guard is off; when on, a hidden window and tray stay alive; normal launch shows the window from setup | `tauri.conf.json` main window is `visible: false`; setup shows it for normal launches. Covered by UIA checks for off (exits) and on (hidden window) |
| Shell commands and events | C# view model commands and messages | `audio_guard_pause_for`, `audio_guard_apply_hotkey`, `audio_guard_set_auto_start`; tray open emits `fpm-open-page` and observer pushes `audio-guard-changed`; the page refreshes live | Same payload fields plus history and pause/hotkey/auto-start/option data |

Not checked on real hardware: tray icon/menu/double-click on the taskbar, live global hotkey press and conflict
with another app, real HKCU Run write/delete and sign-in launch, timed auto-resume after 15 minutes, and any real
audio mute/restore from tray or hotkey.

## Elevated helper (card V10-R4-04)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Client image check | `HELPER_THREAT_MODEL.md` records no client image or signature check (same-user process may connect first, AR-43) | The helper reads the client PID with `GetNamedPipeClientProcessId`, resolves its image with `QueryFullProcessImageNameW`, and accepts only `FPM.exe` or `fpm-app-shell.exe` in the helper's own folder. Any other image gets no response and exit code 1 | Closes the connection race as the plan's R4-04 row requires (`fpm-helper` policy tests and `pipe_acl` wrapper tests). No Authenticode check (FPM is unsigned); the per-launch nonce is not added |
| Debloat commands | `ApplyTweak`/`RevertTweak`/`DetectTweak` run the C# debloat engine | Commands parse and dispatch, but return `success:false` with `"The Windows debloat engine is not available in this helper yet."` | The Rust debloat engine is card V10-R4-05; no fake data or partial registry writes. Deferred, not stubbed as success |
| Pipe ACL label | `PipeEndpoint` always builds `D:P(A;;FA;;;<sid>)S:(ML;;NW;;;ME)` | Adds the medium integrity label when `SeSecurityPrivilege` can be enabled (the elevated helper holds it); otherwise binds the protected user DACL without a label | Unelevated test processes cannot set a mandatory label, so the DACL-only fallback keeps `pipe_acl` tests real; the production elevated helper gets the same label shape as C# |
| Pipe-name argument | `ResolvePipeName` accepts a prefixed first argument without `\ / : NUL`, otherwise `FPM.Helper.<sid-or-user>` | Same acceptance and fallback; the server prepends `\\.\pipe\` for `CreateNamedPipeW`` | Golden policy tests cover prefixes, forbidden path characters and the no-SID fallback |
| Helper binary name | `FPM.Helper.exe` | `fpm-helper.exe` (workspace binary, embedded `requireAdministrator` manifest) | Plan §5.1 crate name; the client allow-list checks `FPM.exe` and `fpm-app-shell.exe`, not the helper's own file name |
| Fixed process output | `ReadFixedProcess` reads stdout/stderr as strings; timeouts kill the process | Same fixed executable and argument list, timeout kill, and first-line failure detail; each stream is capped at 1 MiB so a noisy tool cannot exhaust helper memory | Fixed commands only; error text uses the same command/timeout wording where practical |
| Service restart | `ServiceController.Stop`/`Start` with 30 s waits | Audited `fpm-win` `stop_service_if_running`/`start_service` using SCM `ControlService`/`StartServiceW` and status polling with 30 s waits | FFI stays in `fpm-win` (L30); refused service names are rejected before any SCM call |
| Logging folder | `%LOCALAPPDATA%\FarmanullahPCManager\logs\helper-YYYYMMDD.log` | Same legacy folder and line shape; no secrets, user-file paths or user name | Matches the C# threat-model note; the v9 folder-name inconsistency is recorded, not changed here |
| Hosts backup retention | Keeps newest 20 `hosts-YYYYMMDD-HHMMSS.hosts` files under `%LOCALAPPDATA%\FPMackups` | Same pattern, case-insensitive validation, descending name sort and minimum keep of 1; written files are pruned after each backup | `helper-hosts-backup.json` golden vectors and temp-folder behaviour tests |

## Not checked in V10-R4-04

- A live elevated launch through `runas`/UAC and a real pipe exchange from `FPM.exe` to the elevated helper (needs elevation and the client launch path; not wired in the shell yet).
- Live service stop/start, real SFC/DISM/CHKDSK runs, a real System Restore point, and writes to the real Windows hosts file.
- Debloat commands (`ApplyTweak`, `RevertTweak`, `DetectTweak`) and the registry engine, deferred to V10-R4-05.
- UIA page audit: this card has no page (the helper is a windowless one-shot server); verification is by Rust golden/behaviour tests and the `pipe_acl` integration test.
- Light/Dark screenshots, other locales, `cargo geiger`, GitHub CI and push.

## Windows debloat engine (card V10-R4-05)

| Area | C# oracle | Rust port | Evidence / notes |
|---|---|---|---|
| Run id and timestamps | `DebloatEngine` builds `RunId` as local `yyyyMMdd-HHmmss-` plus 6 hex characters of a new GUID; timestamps use `DateTime.UtcNow` | `new_run_id` uses UTC `YYYYMMDD-HHMMSS-` plus a process-local 6-hex-digit counter; engine records timestamps as UTC `YYYY-MM-DDTHH:MM:SSZ`, and backup headers use UTC `YYYY-MM-DD HH:MM:SS` | Dynamic values are normalized (`<runId>`) in golden replay; all deterministic fields match the oracle |
| Registry and hive access | `Registry`/`RegistryKey` and P/Invoke `RegLoadKey`/`RegUnLoadKey` in the helper | All registry reads/writes/deletes, key-existence checks, hive load/unload and OS build reads go through audited `fpm-win` wrappers in `registry_ops.rs`; `unsafe` stays in `fpm-win` | Golden/helper behaviour tests use in-memory fakes; real registry/hive writes were not run in this session |
| Helper debloat commands | `DebloatCommands` calls the C# debloat engine and C# registry/DISM helpers | `fpm-helper/src/debloat.rs` maps `ApplyTweak`/`RevertTweak`/`DetectTweak` to the shared `fpm-debloat-win` engine; unsupported actions are refused before capture; DISM feature operations use audited fixed-argument `run_fixed` (`dism.exe`, 120 s timeout); non-Windows builds return unavailable | Parity messages/flow covered by 9 helper behaviour tests; live elevated run and real DISM not tested |

## Not checked in V10-R4-05

- Real registry writes/deletes and `RegLoadKey`/`RegUnLoadKey` on another user's loaded or unloaded hive through the helper.
- Real DISM feature enable/disable and live elevated/UAC launch of `fpm-helper` with a real `FPM.exe` pipe exchange.
- Real System Restore point, SFC, DISM, CHKDSK and hosts operations from the debloat engine.
- UIA page audit: this card has no page (the Windows debloat UI and CLI are card V10-R4-06); verification is by golden, helper behaviour and C#/Rust tests.
- Light/Dark screenshots, other locales, `cargo geiger`, GitHub CI and push.

## Windows debloat UI and CLI (card V10-R4-06)

| Area | C# oracle | Rust port | Difference |
|---|---|---|---|
| Page and feature gate | `DebloatView` + `DebloatViewModel` with Windows/Apps/Android tabs, WPF cards and `Icon3D` artwork | `debloat-card` in `ui/index.html` with `debloat.js` + `debloat_apps.js`; feature id `advanced.debloat-windows`, page key `debloat`; hidden from navigation until enabled | Plain HTML cards without `Icon3D` artwork; the rail label stays the registry page title "Windows extras"; controls are HTML elements with ARIA names |
| Preset export and import | `SaveFileDialog`/`OpenFileDialog` around `DebloatPresetFile` | Path text field `debloat-preset-path` (default `<data>/debloat/fpm-debloat-preset.json`); Export and Import call `debloat_export_preset`/`debloat_import_preset` | No native file dialog; export creates missing parent folders for the typed path |
| Apps tab | Server-side app search/filter plus checkboxes; removal refused | Catalog rows and selection come from the backend; search and filter run client-side over the loaded catalog; toggles call `debloat_toggle_app` | Filtering is client-side; selection is saved only in preset files and nothing is queued for removal, matching the refusal note |
| Android tab | Full Android onboarding, device and package UI | Tab shown when `advanced.debloat-android` is enabled with an honest unavailable note only; no ADB command or package change is made | Android flows are deferred to R4-07 and R4-08 |
| Running and progress card | `IsRunning` card with indeterminate progress bar while async work runs | Commands are synchronous while waiting for UAC/helper; the status line names the action and the report card appears when it finishes | No separate in-progress progress card or cancellation |
| History timestamps and journal note | Local-time labels; note names `%LOCALAPPDATA%\FPM\debloat` | History rows show the stored UTC text from `view::history_row`; the journal lives under `<data>/debloat/journal` and the note names the app data folder | Timestamps are not converted to local time; the folder wording differs from the C# path text |
| CLI | `DebloatCli` + `DebloatCliFormat` with live engine, prompt, `--silent --accept-risk` and exit codes 0/1/2/3/4 | `debloat_cli_core::run_core` (pure; tests inject fake executor and profile resolver) plus `debloat_cli::run_live`; `--debloat` is dispatched before the GUI/background path; text mirrors `DebloatCliFormat` | `--debloat` runs before Tauri/background startup; it attaches to the parent console on Windows; the live helper launch and pipe exchange were not exercised in this session |
| Live helper backend | `ElevationService` launches the C# helper with `runas` and a named pipe | `fpm-win/helper_client.rs` + `app-shell/debloat_helper.rs` launch `fpm-helper.exe` beside the exe with `runas`, a per-launch pipe name, request-id check and timeouts | Same protocol/flow shape with audited Win32 wrappers; tested with a fake exchange only, not a live elevated helper |

## Not checked in V10-R4-06

- A live elevated/UAC `fpm-helper.exe` launch and real pipe exchange from the UI or CLI (the audit never clicked Apply, Detect or Undo; CLI tests use a fake executor; real registry writes, undo, restore point and DISM were not run).
- Android debloat UI, ADB and package operations (R4-07/R4-08).
- Light/Dark screenshots at 360/460/640/1280 and human visual review (UIA only); other locales.
- `tools/registry-check.py` (Python `jsonschema` is not installed on this PC and the feature registry did not change).
- `cargo deny`/`cargo audit` advisories: current advisory data reports `rquickjs-sys 0.14.0` in the existing `mdm-engine`/`fpm-dl-sidecar` chain (present at HEAD; no new external crate was added by this card) and one unmaintained `chrono` warning; not fixed here.
- `cargo geiger`, GitHub CI and push.

## ADB engine (card V10-R4-07)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Card boundary / page | `AndroidDebloatView` and package pages live in Debloat → Android | `fpm-adb` delivers the engine only; the R4-06 Android tab keeps its honest unavailable note and the Android page/UIA audit is card V10-R4-08 | The v10.3 plan separates R4-07 (`fpm-adb`) from R4-08 (Android UI, snapshots, multi-device); no fake page or ADB action is shown |
| Platform-tools download | `HttpAdbPackageSource` downloads the pinned Google archive, extracts only `platform-tools/`, and `AdbProvisioner` checks SHA-256 plus Google Authenticode | `PlatformToolsProvisioner` keeps consent, SHA-256 and signature checks, but `AdbPackageSource` is an injected trait; no HTTP client is added | Law L26/L35 allow no network use outside the allow-list and no Android download entry exists; a production source needs owner approval. `normalize_platform_tools_entry` covers the entry path filter/traversal check only; ZIP extraction itself is behind the injected source |
| Production ADB process and signature adapters | `ProcessAdbRunner` starts `adb.exe` with `ArgumentList`; `AdbSignatureVerifier` checks Google Authenticode | Traits `AdbRunner` and `AdbSignatureVerifier` are implemented by test fakes only; no Windows process/verify wrapper was added in this card | The Rust shell wiring and production adapters belong with the Android UI card; tests prove the service logic with fakes and no live `adb.exe` was run |
| JSON parse error text | `System.Text.Json` messages, e.g. `JSON parse error: ...` | Rust accepts case-insensitive keys, comments and trailing commas like the oracle, but malformed JSON returns serde_json's wording | Golden vectors cover the deterministic validation messages and catalog content; malformed-JSON exception wording is implementation-specific and not compared |
| Snapshot and log timestamps | `DateTimeOffset.Now` local time (`yyyyMMddHHmmssfff` id and ISO offset in JSON/log) | UTC time with `+00:00` offset and UTC stamp; JSON keeps PascalCase fields and C# numeric `PackageState` values | No local-time conversion crate is in the workspace; the snapshot file remains readable by the C# model and the id/time ordering stays stable. UTC IDs can differ from local-time C# IDs on the same instant |
| Selection export formatting | `File.WriteAllLines` (CRLF lines) or `JsonSerializer` pretty output without an added trailing newline | Upstream text uses CRLF; JSON uses serde_json pretty output plus a trailing newline | Both formats re-parse to the same id set; C# `HashSet` input order in import results is not deterministic, while Rust keeps first-seen order |
| Path resolution | `Environment.ExpandEnvironmentVariables`, `Path.GetFullPath`, case-insensitive seen set | `%VAR%` expansion from the current environment, `std::path::absolute`, lower-case seen set, same candidate order and source labels | Relative and missing paths fail closed the same way; live `adb.exe` discovery was not exercised |
| Provisioner cancellation | `OperationCanceledException` maps to `The platform-tools download was cancelled.` | Injected source signals cancellation with the error text `cancelled` (case-insensitive) | Keeps the trait sync and dependency-free; behaviour test covers the cancelled result |

## Not checked in V10-R4-07

- No live `adb.exe` locate/start-server/device flow, no real Android device or OEM driver, and no real package install/uninstall/disable/enable action.
- No real Google Authenticode verification, no real download or ZIP extraction for platform-tools (L26 network allow-list has no Android entry; the source/verifier are test fakes), and no UAC/elevated path.
- No UIA page audit: this card has no Android page; the Android UI, snapshots and multi-device page audit are card V10-R4-08.
- Light/Dark screenshots at 360/460/640/1280, other locales, `registry-check.py` (`jsonschema` missing), advisory fixes in the pre-existing `rquickjs-sys` chain, `cargo geiger`, GitHub CI and push.

## Android UI, snapshots, multi-device (card V10-R4-08)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Pure view logic | `AndroidDebloatViewModel`, `AndroidPackageViewModel`, `PackageListViewModel` | `fpm-adb/src/view.rs` + `view_actions.rs` hold status/device/profile/health/catalog/filter/review/selection/snapshot texts and rules | Kept pure and unit-tested (`android_tests.rs`, `fpm-adb`); UI holds no business logic |
| Platform-tools download | `HttpAdbPackageSource` downloads the pinned Google archive | Honest `NO_DOWNLOAD_NOTE`: users install Google platform-tools themselves and set `adb.exe` path | Law L26/L35 forbid adding an unapproved network download path |
| Wireless ADB | Wireless connect UI in the C# view model | Honest `WIRELESS_NOT_OFFERED_NOTE`: USB cable only | Network use outside `docs/legal/NETWORK_ALLOWLIST.md` is forbidden |
| File pickers | WPF open/save file dialogs for `adb.exe`, UAD list and selection export/import | Text path inputs with explicit buttons | Matches V10-R4-06 debloat pattern; no modal dialog needed |
| Package filters / options | View model binds filters, Expert mode, Disable instead of uninstall, safety acknowledgement | `android_set_options` persists `AdbPath` and `AndroidSafetyAcknowledged` in `fpm-settings` and applies filters on the payload only | No device command runs when changing filters or options |
| Confirmations | Modal confirmation dialogs | Inline confirmation cards for Apply, Undo and Snapshot restore | Matches the Tauri shell convention |
| Feature gate | Hidden when Android debloat is off | Android tab button and section stay hidden unless `advanced.debloat-android` / `AndroidDebloatEnabled` is on; commands reject when off | Verified by `audit-shell-android-uia.ps1` (both enabled and disabled runs) |

## Not checked in V10-R4-08

- No live Android device, OEM driver, or real `adb.exe` locate/scan/apply/undo/snapshot restore run.
- No live UAD list file import, selection text/JSON export/import, or Explorer action-log launch.
- No `rust-anything` CLI run (`rust-anything` is not installed on PATH in this environment).
- No Light/Dark screenshots at 360/460/640/1280 or human visual review (UIA only); other locales.
- Pre-existing `cargo deny`/`cargo audit` `rquickjs-sys 0.14.0` advisory chain and `chrono` warning not fixed here.
- `registry-check.py` (`jsonschema` missing), `cargo geiger`, GitHub CI and push.

## Downloads page (card V10-R5-01)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Sidecar IPC supervision | `DownloadsSidecarSupervisor` starts `fpm-downloads.exe` and runs `list`/`add`/`pause`/`resume`/`cancel` over the named pipe | `downloads_runtime.rs` checks `fpm-downloads.exe` and `ipc.json` discovery honestly; missing sidecar reports the exact oracle message, and live IPC supervision/restart policy is deferred to **V10-R5-02** | Keeps V10-R5-01 focused on the pure logic, golden vectors and UI surface; zero network crates added to `fpm-app-shell` (L35) |
| Browser integration registry writes | `BrowserIntegrationService` writes/reads/deletes the 6 HKCU keys and 2 manifests | `downloads_browser.rs` matches all 6 browsers, key paths, extension ID validation and manifest builders (golden-verified); live HKCU install/remove parity is deferred to **V10-R5-03** | Honest deferral message shown; Install button disabled when `fpm-nmhost.exe` is absent |
| Add panel validation | `DownloadsRequest.Check` validates URL scheme (`http`/`https`/`magnet`), control chars and fully qualified save path | `downloads_view::check_request` matches every oracle message (golden-verified); Add panel shows inline status | Verified live via UIA (`add-empty-url-validation` PASS) |
| Optional sub-features | `DownloadsFeatureGate` defaults Videos, Torrents, Local API and MCP to Off | `FeatureGateStatus` reads `AppSettings` defaults and displays honest Off summary and oracle disabled message | Matches L26/L29 and V9-84 |

## Not checked in V10-R5-01

- Live `fpm-downloads.exe` launch, named-pipe handshake, queue polling, Pause/Resume/Cancel, and real downloads (V10-R5-02).
- Live `fpm-nmhost.exe` HKCU registry install/remove and browser extension testing (V10-R5-03).
- Light/Dark screenshots at 360/460/640/1280 and other locales.
- Pre-existing `cargo deny`/`cargo audit` `rquickjs-sys 0.14.0` advisory chain and `chrono` warning.
- `registry-check.py` (`jsonschema` missing), `cargo geiger`, GitHub CI and push.

## Sidecar supervisor parity (card V10-R5-02)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Restart backoff policy | `SidecarRestartPolicy` (1 s–30 s doubling, healthy uptime 60 s, max 5 attempts) | `fpm-app-shell/src/downloads_supervisor.rs` (`SidecarRestartPolicy`) mirrors every delay, cap, health threshold and reset rule | Verified against `contracts/golden/fpm-dl-ui/sidecar-supervisor.json`; summary displayed on the Downloads page |
| IPC handshake | `SidecarHandshake.RunAsync` (`hello` -> `init` -> `ready`, protocol check, token never logged, 1 MiB line cap) | `downloads_supervisor::run_handshake` mirrors all 10 oracle cases (ready, empty token, EOF, bad type, protocol mismatch, error codes) | Verified against `contracts/golden/fpm-dl-ui/sidecar-supervisor.json` |
| Live process launch & pipe loop | `DownloadsSidecarSupervisor` launches `fpm-downloads.exe` and opens the named pipe | Deferred until `fpm-downloads.exe` is packaged beside `fpm-app-shell.exe`; honest status message shown | Zero network crates added to `fpm-app-shell` (L35) |

## Not checked in V10-R5-02

- Live `fpm-downloads.exe` spawn, PID-liveness polling on real `ipc.json`, live named-pipe I/O, and crash-restart loops.
- Live `fpm-nmhost.exe` HKCU registry install/remove and browser extension testing (**V10-R5-03**).
- Light/Dark screenshots at 360/460/640/1280 and other locales.
- Pre-existing `cargo deny`/`cargo audit` `rquickjs-sys 0.14.0` advisory chain, `registry-check.py` (`jsonschema` missing), `cargo geiger`, GitHub CI and push.

## Native messaging and extensions parity (card V10-R5-03)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| HKCU registry writes | `HkcuNativeMessagingRegistry` (`HKCU\` only, default string value, delete key tree) | `fpm-win/src/native_messaging.rs` (`hkcu_default_get`, `hkcu_default_set`, `hkcu_delete_key_tree`) | Refuses any non-`HKCU\` key; all `unsafe` stays inside `fpm-win` with `// SAFETY:` comments (L30) |
| Browser integration service | `BrowserIntegrationService` (missing host check, Chromium id validation, write manifests, write+read-back verify 6 keys, remove keys/manifests/empty folder) | `fpm-app-shell/src/downloads_browser_service.rs` wired into `downloads_runtime.rs` | Verified against `contracts/golden/fpm-dl-ui/browser-integration-service.json` with fake registry; UI never writes when `fpm-nmhost.exe` is absent |
| Browser extensions & `fpm-nmhost` | `extensions/chromium`, `extensions/firefox`, `rust/crates/nmhost` | `fpm-dl-nmhost` unit tests (3/3) + `extension_manifests_match_native_messaging_contract` check MV3, `nativeMessaging`, and Gecko id | No extension code duplicated; `fpm-nmhost.exe` framing and request validation verified |

## Not checked in V10-R5-03

- Live `HKCU` registry install/remove against a real packaged `fpm-nmhost.exe` binary.
- Loading the unpacked extensions in Chrome, Edge, Brave, Opera, Vivaldi, or Firefox and sending a live link.
- Light/Dark screenshots at 360/460/640/1280 and other locales.
- Pre-existing `cargo deny`/`cargo audit` `rquickjs-sys 0.14.0` advisory chain, `registry-check.py` (`jsonschema` missing), `cargo geiger`, GitHub CI and push.

## Tray, notifications, Jump List, hotkey (card V10-R6-01)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Pure catalogs & policy | `JumpListCatalog`, `TrayRoutes.Pages`, `GlobalHotkeys.HealthCheck`, `NotificationCatalog`, `NotificationPolicy`, `NotificationBalloonRoute` | `fpm-app-shell/src/shell_surfaces.rs` | Verified against `contracts/golden/fpm-shell-surfaces/shell-surfaces.json` (48/48 unit/golden tests) |
| Live Windows taskbar Jump List / `SHOW:` pipe / shell tray & global `Ctrl+Alt+Shift+H` | `AppJumpList`, `GlobalHotkeyService`, `TrayNotificationService` | Pure logic and CLI flag mapping ported; live shell-wide tray/Jump List COM registration and global hotkey binding remain for follow-up shell wiring | Keeps existing Audio Guard tray & hotkey (`V10-R4-03`) untouched; never closes an owner-started `FPM.exe --toolbar-only` |

## Not checked in V10-R6-01

- Live Windows taskbar Jump List registration, live `SHOW:` single-instance pipe relay, live `Ctrl+Alt+Shift+H` system-wide hotkey trigger, and live tray balloon toast display.
- Light/Dark screenshots at 360/460/640/1280 and other locales.
- Pre-existing `cargo deny`/`cargo audit` `rquickjs-sys 0.14.0` advisory chain, `registry-check.py` (`jsonschema` missing), `cargo geiger`, GitHub CI and push.

## Floating toolbar (card V10-R6-02)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Pure docking & ring geometry | `DockMath`, `WindowBoundsTable.Clamp`, `ToolbarRingGeometry` | `fpm-app-shell/src/toolbar_dock.rs` | Verified against `contracts/golden/fpm-toolbar/toolbar-dock.json` (49/49 unit/golden tests) |
| Live floating desktop window | `FloatingToolbarWindow`, `FloatingToolbarHost`, `FloatingToolbarViewModel` | Pure docking, snap, strip, drawer bounds and ring arc math ported; live always-on-top Tauri secondary window remains for follow-up UI wiring | Never closes an owner-started `FPM.exe --toolbar-only` |

## Not checked in V10-R6-02

- Live always-on-top floating toolbar window, edge snapping, drawer expand/collapse, tuck behavior, DPI moves, and `--toolbar-only` startup mode.
- Light/Dark screenshots at 360/460/640/1280 and other locales.
- Pre-existing `cargo deny`/`cargo audit` `rquickjs-sys 0.14.0` advisory chain, `registry-check.py` (`jsonschema` missing), `cargo geiger`, GitHub CI and push.

## Popups, toasts, dialogs (card V10-R6-04)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Pure lifetime policy, toast lifetime, crash dialog text, popup seen label | `AppLifetimePolicy`, `UndoToastViewModel.Lifetime`, `CrashDialogWindow`, `PopupSourceInfo.SeenLabel` | `fpm-app-shell/src/dialogs_toasts.rs` | Verified against `contracts/golden/fpm-dialogs/dialogs-toasts.json` (50/50 unit/golden tests) |
| Live modal windows & toast UI | `ExitDialog`, `CrashDialogWindow`, `UndoToast` | Pure rules ported; live Tauri modal/toast presentation remains for follow-up UI wiring | Never closes an owner-started `FPM.exe --toolbar-only` |

## Not checked in V10-R6-04

- Live ExitDialog three-way prompt, CrashDialogWindow Restart/Close flow, and 6-second UndoToast auto-dismiss animation.
- Light/Dark screenshots at 360/460/640/1280 and other locales.
- Pre-existing `cargo deny`/`cargo audit` `rquickjs-sys 0.14.0` advisory chain, `registry-check.py` (`jsonschema` missing), `cargo geiger`, GitHub CI and push.

## Onboarding, tour, help (card V10-R6-05)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Pure coach-mark tour catalog, move & state rules | `TourCatalog.Steps`, `TourPlan.Move`, `TourViewModel` | `fpm-app-shell/src/onboarding_tour.rs` | Verified against `contracts/golden/fpm-onboarding/onboarding-tour.json` (51/51 unit/golden tests) |
| Live onboarding window, coach-mark overlay & splash | `OnboardingWindow`, `TourOverlay`, `SplashWindow` | Pure logic ported; live overlay and first-run onboarding UI remain for follow-up UI wiring | Never closes an owner-started `FPM.exe --toolbar-only` |

## Smart Folder Organizer, floating toolbar, toasts (docs update 2026-12-31)

| Area | Behaviour | Why / proof |
|---|---|---|
| Smart Folder Organizer | Rust page card: choose a folder, preview top-level loose files grouped by extension, approve the move, then undo from a saved manifest. Refuses system roots and skips hidden, dot and symlink entries. | New first-party Rust feature (no C# oracle in `app/src`); unit tests cover safe move and undo; not in the owner matrix yet until row 15 is run. |
| Floating toolbar | Live Tauri borderless always-on-top window (`toolbar_window.rs`, `ui/toolbar.html`), opened from Toolbox. Fixed top-right position. | Live window only; follow-desktops, edge snapping, tuck and global hotkey are not built. |
| Toasts | Reusable in-app toast stack with 6 s auto-dismiss, hover pause, close and optional Undo (`ui/toasts.js`). Wired to Organizer preview/apply/undo. | In-app only; no Windows tray balloon. The UI was not viewed in Light/Dark screenshots in this docs update. |

## Not checked in this docs update

- Live Organizer move/undo against real user folders (unit tests use temp folders).
- Floating toolbar window placement on mixed-DPI monitors and multiple desktops.
- Toast behavior with a screen reader and in Light/Dark themes.

## Not checked in V10-R6-05

- Live coach-mark tour overlay, first-run onboarding window, and splash screen.
- Light/Dark screenshots at 360/460/640/1280 and other locales.
- Pre-existing `cargo deny`/`cargo audit` `rquickjs-sys 0.14.0` advisory chain, `registry-check.py` (`jsonschema` missing), `cargo geiger`, GitHub CI and push.
