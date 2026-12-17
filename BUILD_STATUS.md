# Build status snapshot

Snapshot date: **2026-11-30**. Commit: **`e307b89`** (`main`, local; nothing pushed). This file
records only what was executed on the development machine. The previous 2026-11-23 snapshot,
including the 2026-11-28 installer and README work, is archived at
`docs/archive/BUILD_STATUS_2026-11-23.md`; runtime items still not run are tracked in
`docs/readiness/ACCEPTANCE_RUNS.md`.

## Gates (fresh run for this snapshot)

| Gate | Command | Result |
|---|---|---|
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings, 0 errors** |
| Tests | `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **523 passed**, 0 failed, net8.0 |
| XAML lint | `powershell -File tools/lint-xaml.ps1` | 360 literal spacing/colour values across 10 files, none above baseline |
| Contrast | `powershell -File tools/contrast-check.ps1` | every documented pair passes in Light and Dark |
| Icons | `dotnet run --project tools/IconGen -- --check` | 113 icons, 213 geometries, up to date |

Toolchain used: .NET SDK 8.0.428 (SDK 10.0.404 also installed), Windows PowerShell 5.1, Git
2.56.0.windows.2. Solution: six projects (`Core`, `Services`, `ViewModels`, `PCManager`, `Helper`,
`Tests`); 509 tracked files.

## Identity in this build

- Assembly `FPM`; version `3.23.3` (Microsoft's number — FPM SemVer lands with V8-02).
- Data root `%LOCALAPPDATA%\FPM`; portable `.\Data`; dev instance `%LOCALAPPDATA%\FPM-dev`.
- `FPM.exe --dev` verified beside a live normal instance: production pid and window handle stayed
  the same and `settings.json` kept SHA-256 `619C0E9E…295D8F` while dev ran; dev exited on
  `--dev --exit` without affecting it (2026-11-30, V8-00b).

## Captures and probes

`tools/capture-matrix.ps1` wrote 8 real PNGs (Home, 360/460/640/1280 × Light/Dark, 75–160 KB) from
the dev instance, and `tools/uia-probe.ps1` wrote 182 UIA rows (154 named) for Home. Both select
the window by the `FPM DEV` title and the process they started. Generated files stay under
`artifacts/` and are not committed.

## Installer (last real attempt 2026-11-28, archived)

Self-contained `win-x64` publish produced a 379.9 MB setup and a 360.4 MB portable zip, compiled
with Inno Setup 6.7.3 from `installer/FPM.iss`. Two silent installs exited 0 but left no visible
install directory or Add/Remove entry, so **silent install is not a pass**. The v8.2 pipeline
(`installer.iss` at the repo root, `build-installer.ps1`, FPM version, smaller payload) does not
exist yet; V8-02 builds and verifies it.

## Not executed in this snapshot

Nothing below is claimed: installer matrix (per-user install/upgrade/uninstall, all-users), README
screenshot matrix, virtual-desktop run, live Android device flow, UAC-approved debloat/helper run,
hardware-sensor decision (D-043), Narrator/high-contrast/RTL review, CI status from this machine
(no push), and any GitHub Release. Performance was measured on 2026-12-07 (V8-21a): the full
results are in `docs/dev/PERFORMANCE_v8.md`; true storage-cold, 60 Hz and the owner's splash remain
not checked. See `docs/readiness/ACCEPTANCE_RUNS.md`.
