# Performance measurement — v8.2 V8-21a

Date: 2026-12-07 · Code under test: `d10af36` · Release build · Windows 11 Home · .NET 8.0.34
· display **1920×1080 at 40 Hz**, **120 DPI (125 %)**.

This is the evidence for the performance card carried from v8_03 Z6. It records real p50/p95
values with their conditions; it does not turn a missed budget into a pass.

## Conditions

- HP Laptop 15-ef2xxx, AMD Ryzen 5 5500U (6 cores / 12 logical processors), 32 GB RAM,
  AMD Radeon integrated graphics.
- The panel runs at **40 Hz** (GDI `VREFRESH=40`; the same signal recorded by W1). One refresh is
  approximately **25 ms**, so the old fixed 16 ms “60 fps” check cannot be met on this hardware.
  Frame results are therefore reported against 40 Hz, with a frame counted as slow when its
  interval exceeds **1.5 × 25 ms = 37.5 ms**.
- Release build (`dotnet build -c Release`), dev data (`--dev`), `--no-splash` and the Light theme.
  The dev settings were backed up before the run and restored afterwards; no owner setting was kept.
- **Cold** means process-cold: no FPM process was running and the executable had not been started in
  that run. The OS file cache was warm after the build, so this is not a storage-cold/reboot run.
  **Warm** is an immediate relaunch of the same binary. A true cold-storage run was not possible
  without rebooting or clearing the system cache, which this machine does not authorize.
- Start-to-shell was measured externally with UI Automation waiting for a visible `FPM DEV` window,
  and cross-checked with the app's own `Shell shown after … from process start` log line.
- Scans are the real **read-only Deep cleanup** scan. No cleanup, uninstall, update or debloat action
  was executed.
- Idle samples were taken 15 s after the shell appeared (full window) or 10 s after the toolbar-only
  process started. Working set and private bytes are both reported because Windows trims working
  set independently.
- The one-hour soak uses the dev cleanup route, which hides the shell and opens Deep cleanup for
  the initial read-only scan. The window was closed after ~5 minutes (log **13:24:50**); the
  remaining ~55 minutes is the hidden full shell with all prewarmed page visuals resident. It is an
  idle soak, not a page-cycling soak.

## Startup

Six consecutive runs; the first three are process-cold and the last three are immediate warm
relaunches. All times are milliseconds.

| Run | Kind | Start → visible shell (UIA) | Process start → shell (app log) |
|---:|---|---:|---:|
| 1 | process-cold | 1782.2 | 1629 |
| 2 | process-cold | 1768.5 | 1601 |
| 3 | process-cold | 1743.4 | 1549 |
| 4 | warm relaunch | 1720.4 | 1567 |
| 5 | warm relaunch | 1714.9 | 1556 |
| 6 | warm relaunch | 1667.4 | 1509 |

- External, all six: **p50 1720.4 ms, p95 1782.2 ms** (range 1667.4–1782.2).
- External, process-cold: **p50 1768.5 ms, p95 1782.2 ms**; warm relaunch: **p50 1714.9 ms,
  p95 1720.4 ms**.
- App-log, all six: **p50 1556 ms, p95 1629 ms** (process-cold p50 1601/p95 1629; warm p50
  1556/p95 1567).
- Both are below the **≤ 2.5 s** interactive-shell budget. This is a development launch of the
  Release build without the splash; the owner's normal splash is intentionally not included here.

## Idle memory

| State | Working set | Private bytes | Handles | Threads |
|---|---:|---:|---:|---:|
| Full shell, run 1 | 169.9 MB | 94.6 MB | 927 | 37 |
| Full shell, run 2 | 160.4 MB | 86.9 MB | 918 | 36 |
| Full shell, run 3 | 35.9 MB (trimmed) | 83.5 MB | 891 | 36 |
| Toolbar-only, run 1 | 150.0 MB | 67.8 MB | 805 | 32 |
| Toolbar-only, run 2 | 126.9 MB | 54.9 MB | 776 | 30 |
| Toolbar-only, run 3 | 128.3 MB | 55.8 MB | 777 | 30 |

- Full shell private bytes: **83.5–94.6 MB**. The third working-set sample was trimmed by Windows;
  private bytes stayed consistent.
- Tray + floating toolbar private bytes: **54.9–67.8 MB** (working set 126.9–150.0 MB).
- The v7 target of **< 50 MB idle tray RAM is missed** on this WPF build. The toolbar-only process
  still carries the WPF runtime, services and tray; the full shell additionally keeps the shell and
  its prewarmed page visuals. This is reported as a real miss, not rounded down.

## Cleanup scan

The same 129,780 files and 3,521,819,357 bytes were found on every run.

| Run | Cache condition | Elapsed | Files/s |
|---:|---|---:|---:|
| 1 | first scan after launch (cold data) | 9706 ms | 13,370 |
| 2 | warm | 1378 ms | 94,131 |
| 3 | warm | 1375 ms | 94,366 |
| 4 | warm | 1381 ms | 93,926 |
| 5 | warm | 1436 ms | 90,320 |

- Warm **p50 1378 ms, p95 1436 ms**, **90,320–94,366 files/s**.
- The first scan took **9.7 s / 13,370 files/s**; the next four were 6.4–7.1× faster. The slow
  first pass is recorded as a cache/antivirus-warmup finding, not folded into the warm p95.
- The scanner is read-only and bounded (four parallel workers); no file was removed.

## Frame pacing during the scan

Five runs, measured with `PCMANAGER_FRAME_TRACE=1` from scan start until the view model left the
scanning state. Refresh was **40 Hz** in every run.

| Run | Frames | p50 | p95 | Worst | Slow frames > 37.5 ms |
|---:|---:|---:|---:|---:|---:|
| 1 | 57 | 23.0 ms | 67.9 ms | 82.0 ms | 6 (10.7 %) |
| 2 | 66 | 24.3 ms | 55.8 ms | 91.1 ms | 7 (10.8 %) |
| 3 | 66 | 29.7 ms | 45.7 ms | 76.5 ms | 11 (16.9 %) |
| 4 | 87 | 25.0 ms | 58.8 ms | 127.7 ms | 14 (16.3 %) |
| 5 | 88 | 25.1 ms | 55.3 ms | 115.6 ms | 11 (12.6 %) |

- p50 **23.0–29.7 ms** (median 25.0 ms), p95 **45.7–67.9 ms** (median 55.8 ms).
- **10.7–16.9 %** of frames were slower than 1.5 refreshes. The UI is usable but does **not** hold
  the 40 Hz refresh during the scan; the old 16 ms check was not a meaningful target here.
- The probe now reports p50/p95 and slow frames against the real refresh instead of the fixed 16 ms
  verdict. This is the instrumentation change in V8-21a.

## One-hour soak

60 minutes, 60 one-minute samples in `artifacts/v8-21a/soak.csv`.

| Point | Working set | Private bytes | Handles | Threads |
|---|---:|---:|---:|---:|
| Baseline (20 s) | 249.0 MB | 162.2 MB | 910 | 30 |
| Minute 59 sample | 242.6 MB | 140.9 MB | 925 | 26 |
| Final summary | 241.9 MB | 140.2 MB | 942 | 24 |
| Range during run | 241.1–259.8 MB | 139.4–162.2 MB | 898–958 | 24–27 |

- No crash, restart or unhandled exception. The app ended **7.1 MB lower** in working set and
  **22.0 MB lower** in private bytes than the baseline.
- Handles rose from 910 to a transient **958**, then fell to 898 and ended at 942; this is not an
  unbounded monotonic increase. Threads ended lower (30 → 24).
- The Deep cleanup window was closed at minute ~5, which explains the step down from the
  ~259 MB window-open samples to the ~242 MB hidden-shell steady state.
- The only recurring log line is the admin-gated **“Restore-point list could not be read.”** every
  15 minutes from the background Restore view; it is the known permission state, not a new crash.
- This is a no-leak result for the hidden full shell over one hour. It is not an interactive
  60-minute page-cycling run.

## Gates

- Build: **0 warnings / 0 errors** (Debug and Release).
- Tests: **780 passed, 0 failed**.
- XAML lint: **265 literals / 10 files**, unchanged.
- Contrast: **OK both themes**. IconGen: **113 icons / 213 geometries**.
- Release output contains **no `hostfxr.dll`/`coreclr.dll`** beside `FPM.exe`; the app starts against
  the installed .NET 8 runtime. The mixed-output cause and fix are in `c1c410a`.

## Findings

1. **Fixed (runtime blocker):** the helper-copy target copied a stale self-contained helper runtime
   into the app root, so `FPM.exe` showed “install or update .NET” even with .NET 8 installed.
   `c1c410a` copies only the helper's direct output.
2. **Logged:** idle tray private bytes are 54.9–67.8 MB, above the 50 MB target; the full shell is
   83.5–94.6 MB private. Reducing prewarmed page visuals is a separate architecture change.
3. **Logged:** the first Deep cleanup scan is 9.7 s (13.4k files/s) cold-data versus 1.38 s
   (94k files/s) warm.
4. **Logged:** 10.7–16.9 % of frames miss the 40 Hz interval during a scan; p95 is 45.7–67.9 ms.
   No claim of 60 fps is made on this 40 Hz panel.

## Not checked

- True storage-cold startup/scan after a reboot or cache purge; only process-cold with a warm OS
  cache was possible.
- 60 Hz or 120 Hz hardware; the panel is fixed at 40 Hz.
- The owner's real splash path; timing used `--no-splash` to isolate the shell.
- A real tray click and an owner-started `--toolbar-only` window; the toolbar-only measurement used
  a fresh dev process.
- Soak under real owner settings or with cleanup/apply actions; the soak only navigates pages and
  opens/closes the read-only Deep cleanup window.

## Reproduce

```powershell
# Release build first; artifacts/v8-21a is git-ignored
dotnet build app/PCManager.sln -c Release -nodeReuse:false -m:1 --no-restore -p:NoWarn=NU1900
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21a/perf-suite.ps1 -Mode startup -StartupRuns 6
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21a/perf-suite.ps1 -Mode idle -IdleRuns 3
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21a/perf-suite.ps1 -Mode toolbar -IdleRuns 3
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21a/perf-suite.ps1 -Mode scan -ScanRuns 5
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21a/perf-suite.ps1 -Mode frame -FrameRuns 5
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21a/perf-suite.ps1 -Mode soak -SoakMinutes 60
```

The harness starts only its own `--dev` instance, waits for a visible `FPM DEV` window, closes it
with `--exit`, backs up/restores `%LOCALAPPDATA%\FPM-dev\settings.json`, and writes `results.csv`
and `soak.csv` under `artifacts/v8-21a/`.
