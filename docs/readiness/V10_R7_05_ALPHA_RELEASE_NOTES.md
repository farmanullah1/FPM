# FPM `v2.0.0-alpha.1` — Pre-release Notes (DRAFT)

> **Status:** DRAFT prepared for **V10-R7-05**. **Do not tag or publish until the owner completes V10-R7-04 and installs Inno Setup 6 (`ISCC.exe`) for the Setup installer.**

## Summary

First side-by-side alpha build of the **Rust + Tauri 2 + WebView2** port of Farmanullah PC Manager (`rust-port` branch). It uses a distinct `AppId` (`{B7E4D2A9-3C61-4F58-A1D0-6E2F9C4B7A83}`), install folder (`FPM Alpha`), and data directory (`%LOCALAPPDATA%\FPM Alpha`) so it coexists safely alongside the stable C# `v1.0.x` release.

## Highlights

- **19/19 navigation pages** ported with **0 MISSING** (see `docs/dev/PARITY.md`).
- **139 golden vector files** across **15 components** verified against the C# oracle.
- **22 shell UIA audit scripts** passing for core pages, Cleanup, Storage, Process, Startup, Health, Protection, Restore/Troubleshoot, Agents, Sensors, Apps, Settings, Toolbox/Capture, Audio Guard, Debloat, Android, and Downloads.
- **Safety laws intact**: `unsafe` isolated to `fpm-win` (L30), zero unapproved network dependencies in 20 guarded crates (L35), debloat & optional Downloads sub-features off by default.
- **Known deferred items**: Documents suite (`tools.documents`, Phase R9), full MDM Downloads sub-features (Phase R8), live secondary floating toolbar/tour/dialog windows, and live `ISCC.exe` installer compile.

## Assets & Checksums

| Asset | SHA-256 | Notes |
|---|---|---|
| `FPM-Alpha-2.0.0-alpha.1-portable-win-x64.zip` | `75da18ea7f9e7f3f4186a672631b732680a5a84cc8b5f664ffd5a9f0a766bd32` | Debug smoke-test bundle built in V10-R7-03 (`fpm-app-shell.exe` + docs; rebuild with `--release` before publishing!) |
| `FPM-Alpha-Setup-2.0.0-alpha.1.exe` | *(pending `ISCC.exe`)* | Build via `tools/build-rust-installer.ps1` after installing Inno Setup 6 |

## Known Limitations

- Not code-signed (Windows SmartScreen will warn on first run).
- Pre-existing `rquickjs-sys 0.14.0` advisory in the vendored `mdm-engine` dependency chain has not yet been updated upstream.
- See `docs/readiness/V10_R7_04_OWNER_HARDWARE_MATRIX.md` for the hardware checks required before `v2.0.0`.
