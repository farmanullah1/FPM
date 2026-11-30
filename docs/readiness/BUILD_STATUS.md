# Build status and runtime footprint

Owner: Agent. Build/test gates re-verified 2026-11-30 (V8-02); runtime sections keep their measured dates.

## Build

| Gate | Command | Result |
|---|---|---|
| Build | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings, 0 errors** |
| Tests | `dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj -c Release -nodeReuse:false` | **527 passed**, 0 failed (2026-11-30) |
| XAML lint | `tools/lint-xaml.ps1` | 360 literals / 10 files, within baseline (2026-11-30) |
| Contrast | `tools/contrast-check.ps1` | all pairs pass in both themes (2026-11-30) |
| Icons | `dotnet run --project tools/IconGen -- --check` | 113 icons, 213 geometries, up to date (2026-11-30) |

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
