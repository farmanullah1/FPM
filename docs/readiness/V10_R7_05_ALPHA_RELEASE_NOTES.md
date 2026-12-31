# FPM `v2.0.0-alpha.1` — Pre-release Notes (DRAFT)

> **Status:** DRAFT prepared for **V10-R7-05**. Inno Setup 6.7.3 (`ISCC.exe`) and both `--release` artifacts are built and verified locally. **Do not tag or publish until the owner completes V10-R7-04.**

## Summary

First side-by-side alpha build of the **Rust + Tauri 2 + WebView2** port of Farmanullah PC Manager (`rust-port` branch). It uses a distinct `AppId` (`{B7E4D2A9-3C61-4F58-A1D0-6E2F9C4B7A83}`), install folder (`FPM Alpha`), and data directory (`%LOCALAPPDATA%\FPM Alpha`) so it coexists safely alongside the stable C# `v1.0.x` release.

## Highlights

- **19/19 navigation pages** ported with **0 MISSING** (see `docs/dev/PARITY.md`).
- **139 golden vector files** across **15 components** verified against the C# oracle.
- **22 shell UIA audit scripts** passing for core pages, Cleanup, Storage, Process, Startup, Health, Protection, Restore/Troubleshoot, Agents, Sensors, Apps, Settings, Toolbox/Capture, Audio Guard, Debloat, Android, and Downloads.
- **Debloat catalog validated (`V10-DB-01` / `V10-DB-02`)**: **94** Windows tweaks, **160** apps, `Microsoft.PCManager` explicitly excluded as protected, **0** validator errors.
- **Safety laws intact**: `unsafe` isolated to `fpm-win` (L30), zero unapproved network dependencies in 20 guarded crates (L35), debloat & optional Downloads sub-features off by default.
- **Known deferred items**: Documents suite (`tools.documents`, Phase R9), full MDM Downloads sub-features (Phase R8), and live secondary floating toolbar/tour/dialog windows.

## Assets & Checksums

| Asset | Size | SHA-256 | Notes |
|---|---|---|---|
| `FPM-Alpha-Setup-2.0.0-alpha.1.exe` | `6,130,733` B | `fbd51bd17232c0b233ef3df4c56c4ec7a0551ee7ffd59548175452aee84c31d8` | Release Inno Setup 6.7.3 installer (`fpm-app-shell`, `fpm-helper`, `fpm-nmhost`, docs) |
| `FPM-Alpha-2.0.0-alpha.1-portable-win-x64.zip` | `6,524,286` B | `a1b8b3160e5dd361f61f2c27705cfd3776f83b9b621c1a2425c024354c0e3638` | Release portable bundle built from the same staged binaries |

## Known Limitations

- Not code-signed (Windows SmartScreen will warn on first run).
- Pre-existing `rquickjs-sys 0.14.0` advisory in the vendored `mdm-engine` dependency chain has not yet been updated upstream.
- See `docs/readiness/V10_R7_04_OWNER_HARDWARE_MATRIX.md` for the hardware checks required before `v2.0.0`.
