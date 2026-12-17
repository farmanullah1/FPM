# FPM — project specification

FPM is a local Windows PC manager written in WPF/.NET 8. It is an original application: it looks
and flows like a modern PC manager, but no Microsoft code, art, icons or marketing text is used
(plan law L12). This file describes what the repository **is today**; the target for the current
wave is `FPM_Master_Plan_v8.2.md`, and anything not built yet is listed in
`docs/readiness/ACCEPTANCE_RUNS.md` rather than described as done.

Status date: **2026-11-30** · commit `e307b89` · version `3.23.3` (FPM's own SemVer is a V8-02 task).

## 1. Identity

| Item | Value |
|---|---|
| Product name | `FPM` (window title, tray tooltip, About) |
| Executables | `FPM.exe`, `FPM.Helper.exe` (elevated helper, typed commands only) |
| AppUserModelID | `FPM.Desktop.8A4F2C1E` (dev: `FPM.Dev.Desktop.8A4F2C1E`) |
| Single instance | `Global\FPM_SingleInstance_8A4F2C1E` (dev: session mutex `FPM_SingleInstance_DEV_8A4F2C1E`) |
| Data root | `%LOCALAPPDATA%\FPM` (dev: `%LOCALAPPDATA%\FPM-dev`; portable: `.\Data`) |
| Run value | `HKCU\…\Run` value `FPM` (refused in portable mode) |
| Licence | GPL-3.0-or-later; third-party notices in `THIRD_PARTY_NOTICES.md` |

## 2. Stack and projects

- .NET 8 (`net8.0`, `net8.0-windows`), C# 12, nullable enabled, WPF with hand-written Fluent XAML.
- `app/PCManager.sln`:
  - `src/Core` — models, rules, formatting, plan/forecast math. No WPF.
  - `src/Services` — Windows I/O, scanners, cleaners, helper client, settings, storage. No ViewModels.
  - `src/ViewModels` — CommunityToolkit.Mvvm view models. No WPF windows.
  - `src/PCManager` — shell, views, controls, theme, DI composition, CLIs.
  - `src/Helper` — elevated helper process with a closed command enum.
  - `tests/PCManager.Tests` — xUnit, hand-written fakes, no mocking library.
- Dependency injection through `Microsoft.Extensions.DependencyInjection`; every service is an
  interface in `src/Services/Abstractions`.
- Theme: `Styles/Themes/{Light,Dark}.xaml` with identical brush keys; `ThemeOption.System` follows
  `AppsUseLightTheme` live. Spacing, colour and motion come from tokens, never literals.

## 3. Shipped features

**Home** — health score (0–100, explained deductions), Smart Boost with rocket animation, live
memory/temp metrics, one-click cleanup card, first-run tips, onboarding (settings-only),
reduced-motion support.

**Protection** — Defender status and scan entry points, Windows Update status, default-browser
check, hosts-file blocking, network diagnostics and speed test, pop-up monitoring.

**Storage** — storage map (bounded scan), growth watch with forecasts, drive health, large files,
duplicates (Recycle Bin only), leftover scanning, cleanup schedule preview, Recycle Bin card.

**Cleanup engine** — read-only scan → numbered review → typed approval → execute → measured report;
quarantine with manifest and restore; whitelist; one-click coordinator; cleanup history and
Markdown/CSV export; dry-run CLI (`--scan`, `--clean --ids`).

**Apps** — installed/Store apps, Win32 and MSIX uninstall with measured leftovers, startup manager
with boot-time tracking (diagnostics event 100).

**Toolbox** — typed tool launcher, editable layout, battery/temperature tiles (hardware sensors
need the D-043 owner decision).

**Debloat** — Windows and Android debloat, both opt-in in the shipped UI flow, with journal,
backups and undo; Android uses adb only after an explicit user download.

**Cross-cutting** — command palette (`Ctrl+K`), quiet/focus mode, Undo Center, portable mode,
settings export/import, Settings privacy & data card, FPM diagnostics card, floating toolbar
(pill, edge docking, survives main-window close), virtual-desktop following, tray menu.

## 4. Surfaces today

The main window is 560×780 DIP (min 360×520) with a 68 DIP icon rail; pages: Home, Memory,
Protection, Storage, Apps, Toolbox, Debloat, Settings. Health score, storage map, growth watch and
diagnostics are cards inside those pages. v8.2 moves to 460×680 with a 64 DIP rail, adds Health
check and Deep cleanup windows, in-app sub-pages with a back arrow and a Pop-out, and merges
sections (M1–M9). **None of that restructure exists yet**; the V8 cards build it.

## 5. Safety contract

- Scans are read-only. Nothing is deleted without explicit, typed approval.
- Every destructive action states the exact operation, count and size; filesystem changes go to the
  Recycle Bin or the quarantine when eligible, and are logged with an undo path.
- Whitelisted paths are excluded from scans and refused by the safety guard.
- Microsoft PC Manager, Windows critical processes and protected Android packages are never touched.
- Every failure (locked file, denied permission, disconnected drive, WMI/WUA failure) is reported
  with its reason; the app does not crash on it.
- No telemetry, accounts, clipboard history or file-content logging. Network calls happen only when
  the user starts one (speed test, Android list update, optional ADB download).

## 6. Quality gates

| Gate | Command | Current |
|---|---|---|
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | 0 warnings, 0 errors |
| Tests | `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | 523 passed, 0 failed |
| XAML lint | `powershell -File tools/lint-xaml.ps1` | 360 literals / 10 files (baseline; never raised) |
| Contrast | `powershell -File tools/contrast-check.ps1` | every documented pair passes, both themes |
| Icons | `dotnet run --project tools/IconGen -- --check` | 113 icons, 213 geometries, up to date |

Development and capture use `FPM.exe --dev` (separate data root, mutex, pipe, AUMID and a `FPM DEV`
title), so `tools/capture-matrix.ps1` and `tools/uia-probe.ps1` never touch a production instance.

## 7. What is not built yet

Tracked, not claimed: v8.2 look/flow restructure (V8-03…V8-20), installer pipeline
(`installer.iss`, `build-installer.ps1`), FPM SemVer, README screenshot matrix, REA v2 audit,
runtime acceptance rows (installer matrix, virtual desktops, live Android/UAC runs, sensors),
performance measurements, localization, Narrator/high-contrast verification, and the release.
See `docs/readiness/ACCEPTANCE_RUNS.md` for the ledger and `docs/readiness/PHASE2_PLAN.md` for order.
