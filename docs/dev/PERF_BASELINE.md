# Performance baseline — v10.1 V10-R0-04

Date: 2026-12-21 · Code under test: `b43b6d6` + the V10-R0-04 harness (no product C# or Rust
behaviour changed) · Release build · Windows 10 Home 22H2 (build 19045) · .NET 10.0.405
· display **1920×1080 at 60 Hz**, **120 DPI (125 %)**.

This is the C# baseline and Rust harness for the v10.1 performance gate (§15.4). It records
measured values with their conditions and does not turn a missed target into a pass. The old
`docs/dev/PERFORMANCE_v8.md` (2026-12-07, .NET 8, 40 Hz) stays as history; this file supersedes it
for the Rust parity work.

## Conditions

- HP Laptop 15-ef2xxx, AMD Ryzen 5 5500U (6 cores / 12 logical processors), 32 GB RAM,
  AMD Radeon integrated graphics.
- The display now reports **60 Hz** (GDI `VREFRESH=60`, also logged by the frame probe). V8 was
  measured at 40 Hz. This is a hardware/display change since V8; the plan's "40 Hz" wording is not
  true for the current panel. The 10,000-row budget threshold (**no frame > 33 ms**) is unchanged.
- Release build (`dotnet build -c Release ... -warnaserror`), dev data (`--dev`), `--no-splash`
  and the Light theme. Dev settings were backed up and restored by the harness; no owner setting
  was kept. The harness only stops `--dev` FPM processes it can identify by command line.
- **Cold** means process-cold: no FPM process was running. The first startup run is also the first
  launch after the Release rebuild; the OS file cache was warm for runs 2–6. This is not a
  storage-cold/reboot test.
- Start-to-shell was measured externally with UI Automation waiting for a visible `FPM DEV` window,
  and cross-checked with the app log line `Shell shown after … from process start`.
- Scans are the real **read-only Deep cleanup** scan. No cleanup, uninstall, update or debloat
  action was run.
- Idle samples: 15 s after the shell appeared; toolbar-only 10 s after process start.
- The 10,000-row C# scroll number comes from a **synthetic WPF virtualized `ListBox`** harness
  (`tools/perf-scroll.ps1`) with 10,000 generated rows, `VirtualizingPanel.IsVirtualizing=True`,
  `VirtualizationMode=Recycling`, pixel scroll (`ScrollUnit=Pixel`, `CanContentScroll=True`), and
  360 px per rendered frame. It is not the real Downloads page and uses no real download data.
- The Rust harness (`rust/crates/bench`, crate `fpm-bench`) is a benchmark-only crate. It measures
  reference hot paths on a temporary fixture; it is not the product `fpm-cleanup` crate (which does
  not exist yet).

## C# baseline

### Startup (6 runs, ms)

| Run | Kind | Start → visible shell (UIA) | Process start → shell (app log) |
|---:|---|---:|---:|
| 1 | process-cold, first launch after rebuild | 3043.6 | 2925 |
| 2 | process-cold | 1682.0 | 1576 |
| 3 | process-cold | 1717.0 | 1631 |
| 4 | warm relaunch | 1686.3 | 1599 |
| 5 | warm relaunch | 1721.3 | 1614 |
| 6 | warm relaunch | 1696.4 | 1592 |

- Runs 2–6: external **p50 1696.4 ms, p95 1721.3 ms** (range 1682.0–1721.3); app log
  **p50 1599 ms, p95 1631 ms** (range 1576–1631).
- All six including the first-launch outlier: external p50 1696.4 ms, p95 3043.6 ms; app log
  p50 1599 ms, p95 2925 ms.
- Runs 2–6 are below the **≤ 2.5 s** interactive-shell budget. Run 1 (3.04 s) is a real miss after
  the rebuild and is kept in the table, not dropped. Splash was off; the owner's normal splash path
  was not measured.

### Idle memory

| State | Working set | Private bytes | Handles | Threads |
|---|---:|---:|---:|---:|
| Full shell, run 1 | 150.0 MB | 86.1 MB | 918 | 36 |
| Full shell, run 2 | 149.8 MB | 85.8 MB | 925 | 37 |
| Full shell, run 3 | 152.6 MB | 88.8 MB | 916 | 37 |
| Toolbar-only, run 1 | 139.3 MB | 65.4 MB | 806 | 31 |
| Toolbar-only, run 2 | 129.9 MB | 58.8 MB | 807 | 31 |
| Toolbar-only, run 3 | 128.2 MB | 57.3 MB | 807 | 31 |

- Full shell private bytes: **85.8–88.8 MB** (working set 149.8–152.6 MB).
- Tray + floating toolbar private bytes: **57.3–65.4 MB** (working set 128.2–139.3 MB).
- The v7 **< 50 MB idle tray target is still missed** on the WPF build. This is logged as a miss,
  not rounded down, and is a target the Rust port should beat (plan §4.3).

### Cleanup scan (5 runs, same data)

All five runs found **12,280 files and 3,332,078,253 bytes in 12 rows**.

| Run | Cache condition | Elapsed | Files/s |
|---:|---|---:|---:|
| 1 | first scan after launch (cold data) | 205 ms | 59,664 |
| 2 | warm | 95 ms | 128,939 |
| 3 | warm | 96 ms | 126,986 |
| 4 | warm | 99 ms | 123,998 |
| 5 | warm | 101 ms | 121,296 |

- Warm (runs 2–5): **p50 96 ms, p95 101 ms**, **121,296–128,939 files/s**.
- First pass was **205 ms / 59,664 files/s** (2.0–2.2× slower); recorded separately, not folded
  into the warm p95. The cache is smaller than the V8 data set (12,280 vs 129,780 files), so these
  numbers replace V8 only for the current machine state, not as a faster app claim.

### Frame trace during the scan (5 runs, 60 Hz)

The probe counts a frame as slow above 1.5 × refresh = **25 ms** at 60 Hz. Scans now finish in
about 0.1 s, so each run has only 6–7 frames.

| Run | Frames | p50 | p95 | Worst | Slow frames > 25 ms |
|---:|---:|---:|---:|---:|---:|
| 1 | 6 | 12.3 ms | 33.2 ms | 33.2 ms | 1 (20.0 %) |
| 2 | 6 | 10.2 ms | 42.7 ms | 42.7 ms | 2 (40.0 %) |
| 3 | 7 | 6.4 ms | 42.2 ms | 42.2 ms | 2 (33.3 %) |
| 4 | 6 | 22.6 ms | 58.9 ms | 58.9 ms | 2 (40.0 %) |
| 5 | 7 | 11.4 ms | 29.9 ms | 29.9 ms | 2 (33.3 %) |

- p50 **6.4–22.6 ms**, p95 **29.9–58.9 ms**, worst **29.9–58.9 ms**.
- The scan is too short now for a strong frame-pacing judgment; the V8 1.38 s scan had 57–88
  frames. No 60 fps claim is made for this 100 ms window, and this is not the 10,000-row scroll.

### 10,000-row scroll (3 runs, synthetic WPF list)

Each run scrolled the full 10,000-row list from top to bottom in pixel steps of 360 px per
rendered frame (`ScrollableHeight=465,239.6` px).

| Run | Frames | Elapsed | p50 | p95 | Worst | Frames > 33 ms |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1297 | 4177.7 ms | 3.03 ms | 4.12 ms | 25.03 ms | 0 (0 %) |
| 2 | 1297 | 4186.6 ms | 3.03 ms | 4.15 ms | 32.99 ms | 0 (0 %) |
| 3 | 1297 | 4183.3 ms | 3.09 ms | 4.18 ms | 18.84 ms | 0 (0 %) |

- All three synthetic runs had **0 frames over 33 ms**; worst was 32.99 ms in run 2.
- The rendering callback ran at about **310 frames/s** in this harness (not vsync-limited), so the
  p50 is the work between rendered frames, not a 16.7 ms display interval. The **real Downloads
  page** was not loaded with 10,000 rows (the dev queue is empty and there is no fake data path);
  its 10,000-row trace remains **not checked**.

## Rust harness

`rust/crates/bench` (`fpm-bench`) uses Criterion 0.5.1. Fixture: 5,000 files of 256 B
(`.tmp`) in 50 directories plus one 1 MiB `payload.bin` file, created in a temporary directory and
removed afterwards. All runs are on the same machine and 60 Hz display as above.

| Benchmark | Input | Time (median, 95 % CI) | Throughput |
|---|---|---:|---:|
| `walk/walk_fixture` | 5,001 files, 5 MB + 1 MiB | 3.6377 ms (3.5985–3.6855) | 1.3748 Melem/s (1.3569–1.3897) |
| `scan/scan_fixture` | 5,001 files, metadata + extension filter | 6.1465 ms (6.1225–6.1819) | 813.64 Kelem/s (808.97–816.83) |
| `hash/sha256/1MiB` | 1 MiB file | 620.01 µs (617.96–622.73) | 1.5751 GiB/s (1.5682–1.5803) |
| `scroll_model/rows_10000_px/360` | 10,000 rows, 900 px viewport, 360 px step | 4.0531 µs (4.0258–4.0910) per pass | — |

- The fixture `scan` (813.6k files/s) is **not directly comparable** to the C# Deep cleanup scan
  (121–129k files/s): the Rust run uses 5,001 small warm temp files in a flat temp tree and only
  counts metadata + extension, while C# measures the real cache roots, age/extension rules,
  recycle bin and four parallel rule workers over 12,280 files. The first real comparison belongs
  to `fpm-cleanup` (V10-R2-02).
- `scroll_model` is a pure arithmetic model of visible range and recycled rows; it is **not** a UI
  benchmark. Rust UI startup, idle RAM, scan frames and a real 10,000-row UI scroll cannot be
  measured until the UI framework and app shell exist (V10-R0-06 / R1).
- Criterion added 22 registry packages to `rust/Cargo.lock` for the benchmark graph only; see
  `docs/legal/RUST_DEPENDENCIES.md`. No new package is linked into `fpm-downloads.exe` or `nmhost`.

## Budget summary

| Item | Target source | Current C# result | Status |
|---|---|---|---|
| Startup to shell | ≤ 2.5 s interactive shell (V8) | runs 2–6 p50 1696 ms / p95 1721 ms; run 1 3044 ms | Pass except first launch after rebuild |
| Idle tray RAM | < 50 MB private (v7) | 57.3–65.4 MB toolbar-only; 85.8–88.8 MB full shell | **Miss** (logged) |
| Cleanup scan | parity baseline; no fixed rate in v10 | warm 121–129k files/s, p50 96 ms | Baseline recorded |
| 10,000-row scroll | no frame > 33 ms | synthetic WPF: 0 slow frames of 1297 per run; real page **not checked** | Partial; UI baseline only |
| Rust harness | Criterion for walk/hash/scan/scroll-model | recorded above | Baseline recorded |

## Reproduce

```powershell
# Release build first; artifacts/v10-r0-04 is git-ignored
dotnet build app/PCManager.sln -c Release --no-restore -nodeReuse:false -m:1 -warnaserror
powershell -NoProfile -ExecutionPolicy Bypass -File tools/perf-baseline.ps1 -Mode startup -StartupRuns 6
powershell -NoProfile -ExecutionPolicy Bypass -File tools/perf-baseline.ps1 -Mode idle -IdleRuns 3
powershell -NoProfile -ExecutionPolicy Bypass -File tools/perf-baseline.ps1 -Mode toolbar -IdleRuns 3
powershell -NoProfile -ExecutionPolicy Bypass -File tools/perf-baseline.ps1 -Mode scan -ScanRuns 5
powershell -NoProfile -ExecutionPolicy Bypass -File tools/perf-baseline.ps1 -Mode frame -FrameRuns 5
powershell -NoProfile -ExecutionPolicy Bypass -STA -File tools/perf-scroll.ps1 -Runs 3
cd rust
RUSTUP_TOOLCHAIN=stable cargo test -p fpm-bench --locked
RUSTUP_TOOLCHAIN=stable cargo bench -p fpm-bench --bench hot_paths --locked -- --sample-size 30 --measurement-time 3 --warm-up-time 1
```

`tools/perf-baseline.ps1` starts only its own `--dev` instance, waits for a visible `FPM DEV`
window, closes it with `--exit`, backs up/restores `%LOCALAPPDATA%\FPM-dev\settings.json`, and
writes `results.csv` under `artifacts/v10-r0-04/` (rename it per mode, because each invocation
overwrites `results.csv`). `tools/perf-scroll.ps1` writes `scroll.csv` in the same folder.

## Not checked

- True storage-cold/reboot startup or scan; only process-cold with a warm OS file cache.
- The owner's normal splash path; timing used `--no-splash`.
- The real Downloads page (or any real page) with 10,000 rows; only the synthetic WPF list was
  measured.
- Rust startup, idle RAM, real scan against the C# cache roots, scan frame pacing and a real
  10,000-row UI scroll; the Rust UI does not exist yet.
- 40 Hz display behavior; the current panel is 60 Hz (V8 measured 40 Hz).
- A new 60-minute soak; V8's soak remains the last one.
- C# and Rust on identical inputs; the fixture and cache roots differ.

---

## V10-R7-02 re-measurement (2026-12-31)

Re-ran `fpm-bench` (`cargo test -p fpm-bench --locked` **4/4 PASS**; Criterion `hot_paths` with `--sample-size 20 --measurement-time 2 --warm-up-time 1`) and measured debug `fpm-app-shell.exe` startup and idle memory (3 runs, isolated `FPM_DATA_DIR`).

### `fpm-bench` Criterion comparison vs V10-R0-04 baseline

| Benchmark | V10-R0-04 median | V10-R7-02 median (95 % CI) | Throughput | Notes |
|---|---:|---:|---:|---|
| `walk/walk_fixture` | 3.6377 ms | 4.0895 ms (4.0004–4.1685) | 1.2229 Melem/s | Minor variance (+12 %; smaller sample/warm-up window, concurrent desktop load) |
| `scan/scan_fixture` | 6.1465 ms | 6.6658 ms (6.5634–6.7856) | 750.25 Kelem/s | Minor variance (+8 %) |
| `hash/sha256/1MiB` | 620.01 µs | 629.24 µs (625.91–633.51) | 1.5520 GiB/s | Flat (+1.5 %) |
| `scroll_model/rows_10000_px/360` | 4.0531 µs | 4.4155 µs (4.1899–4.8029) | — | Flat (+9 %) |

### `fpm-app-shell.exe` (debug build, 3 runs, isolated `FPM_DATA_DIR`)

| Run | Start → visible `FPM` window | Working set (3 s idle) | Private bytes (3 s idle) | Handles | Threads |
|---:|---:|---:|---:|---:|---:|
| 1 | 1388 ms | 31.6 MB | 6.9 MB | 348 | 24 |
| 2 | 1409 ms | 31.3 MB | 6.5 MB | 342 | 24 |
| 3 | 1851 ms | 30.3 MB | 6.3 MB | 322 | 23 |

- Startup is **≤ 2.5 s** on all 3 debug runs (1388–1851 ms; vs C# Release p50 1696 ms).
- Host process private bytes are **6.3–6.9 MB** (working set 30.3–31.6 MB). **Honest caveat:** WebView2 child processes are separate and were **not** summed into these numbers.

### Not checked in V10-R7-02

- Release build (`--release`) `fpm-app-shell.exe` startup/idle numbers and total memory including all WebView2 child processes.
- Real 10,000-row UI scroll frame pacing in WebView2.
- Identical C# vs Rust Deep cleanup scan on the same cache roots.
- 60-minute soak run.
