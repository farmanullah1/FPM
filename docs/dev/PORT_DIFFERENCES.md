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
