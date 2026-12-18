# FPM — project specification

FPM is a local Windows PC manager written in WPF on .NET 10 LTS. It is an original application:
it looks and flows like a modern PC manager, but no Microsoft code, art, icons or marketing text is
used (law L12). This file describes what the repository **is today**; planned future work is tracked
in `docs/readiness/FEATURE_AUDIT.md` and `docs/readiness/PHASE2_PLAN.md` rather than described as
done.

Status date: **2026-12-18** · branch `main` · base commit `2f8ed21` · version `1.0.0`.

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

- .NET 10 LTS (`net10.0`, `net10.0-windows`), C# latest, nullable enabled, WPF with hand-written
  Fluent XAML.
- `app/PCManager.sln`:
  - `src/Core` — models, rules, formatting, plan/forecast math. No WPF.
  - `src/Services` — Windows I/O, scanners, cleaners, helper client, settings, storage. No ViewModels.
  - `src/ViewModels` — CommunityToolkit.Mvvm view models. No WPF windows.
  - `src/PCManager` — shell, views, controls, theme, DI composition, CLIs.
  - `src/Helper` — elevated helper process with a closed command enum.
  - `tests/PCManager.Tests` — xUnit, hand-written fakes, no mocking library.
- Rust workspace under `rust/` with the download sidecar protocol/engine crates, a loopback lab
  server and pinned toolchain `1.100.0`.
- Dependency injection through `Microsoft.Extensions.DependencyInjection`; services are interfaces
  under `src/Services/Abstractions`.
- Theme: `Styles/Themes/{Light,Dark}.xaml` with identical brush keys; `ThemeOption.System` follows
  `AppsUseLightTheme` live. Spacing, colour and motion come from tokens, never literals.

## 3. Shipped surfaces (measured in `FEATURE_AUDIT.md`)

- **16 nav pages:** Home/Boost, Process (Apps/Background/Memory), Protection, Troubleshoot, Storage,
  Apps hub, Deep uninstall, Startup, Files, Downloads, App updates, Restore, Agents, Toolbox,
  Settings and Feedback; Windows/Android debloat stay opt-in and hidden until enabled.
- **Windows and pop-outs:** Health check window, Deep cleanup / One-Click Cleanup window, Floating
  desktop toolbar, Onboarding, Help sheet, About, Exit dialog, and the Command Palette with 11
  Pop-out windows.
- **Core features:** measured Home/Boost with temp-file consent, 25 Toolbox tools (including local
  panels such as Text cleaner, Unit converter, File hash, Image resize, Colour picker, Windows OCR
  and Focus timer), typed Rules engine, Restore/Undo timeline, Storage map/analysis/growth watch,
  Deep uninstall leftovers, Files large-file/duplicate scans, App updates, Restore points, Agents
  discovery, Settings sub-views with rules/preferences/transfer, and Feedback.
- **Debloat:** Windows typed catalog and Android ADB workflow stay off by default in Settings →
  Features; no UAD-derived data is shipped while the licence gate stays unresolved.
- **Cross-cutting:** command palette (`Ctrl+K`), quiet/focus mode, Undo Center, portable mode,
  settings export/import, diagnostics card, tray menu, automation names, reduced-motion support,
  Light and Dark themes and widths 360/460/640/1280.

## 4. Safety contract

- Scans are read-only. Nothing is deleted without explicit, typed approval.
- Every destructive action states the operation, count and size; filesystem changes go to the
  Recycle Bin or quarantine when eligible, and are logged with an undo path.
- Whitelisted paths are excluded from scans and refused by the safety guard.
- Microsoft PC Manager, Windows critical processes and protected Android packages are never touched.
- Every failure (locked file, denied permission, disconnected drive, WMI/WUA failure) is reported
  with its reason; the app does not crash on it.
- No telemetry, accounts or clipboard history. Network use is limited by
  `docs/legal/NETWORK_ALLOWLIST.md` (law L26): Downloads engine, manual update actions and the
  loopback AI helper only.

## 5. Quality gates

| Gate | Command | Current |
|---|---|---|
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` (and `-c Release -warnaserror`) | **0 warnings, 0 errors** both |
| Tests | `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **1123 passed, 0 failed** |
| XAML lint | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/lint-xaml.ps1 -Strict` | 0 literals above baseline |
| Internationalization | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/lint-i18n.ps1` | 82 XAML files / 1177 keys / 0 literals |
| Contrast | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/contrast-check.ps1` | every documented pair passes, both themes |
| Icons | `dotnet run --project tools/IconGen -- --check` | 113 icons, 213 geometries, up to date |
| Repo/ignore | `python tools/repo-audit.py`; `python tools/ignore-check.py` | 0 errors; 0 problems |
| Rust | `cargo fmt --check`; `cargo test --workspace`; `cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` | pass |
| UI audits | `smoke.ps1`; `a11y-smoke.ps1`; feature/reduced-motion/keyboard/dialog/popup UIA scripts | pass on this build (see `HANDOFF_VERIFICATION.md`) |

Development and capture use `FPM.exe --dev` (separate data root, mutex, pipe, AUMID and `FPM DEV`
title), so capture and UIA tools never touch a production instance.

## 6. Not built yet / open

- Audio Guard (V9-10…12); optional downloads videos/torrents/local API/MCP (V9-84); Downloads
  integrations (V9-85); Android debloat rebuild (V9-93); later Cleaner v2, Process v2, Organizer,
  Toolbox v2, Urdu/RTL and Documents waves from the canonical order.
- Owner-gated V9-01b history rewrite, V9-26 draft release assets, `net10` merge/tag v1.0.0, release
  workflow dry run, GitHub settings and signing decisions.
- Real browser extension hand-off, live Android device matrix, real UAC/elevated/destructive flows,
  hardware sensor (D-043), human visual review, and a fresh Inno Setup installer build on this PC
  (`ISCC.exe` not installed). `cargo deny` and `cargo audit` are not installed here.
- `docs/legal/DOC_LIBS.md` and `docs/readiness/HISTORY_REWRITE.md` remain templates for later cards.
