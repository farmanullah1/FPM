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
- **Post-R7 additions**: Smart Folder Organizer (preview → approve → move → undo manifest), a live borderless always-on-top floating toolbar window, and a reusable 6 s undo-capable in-app toast stack (wired to Organizer actions).
- **Known deferred items**: Documents suite (`tools.documents`, Phase R9), full MDM Downloads sub-features (Phase R8), guided tour overlay/onboarding, ExitDialog/CrashDialog, tray balloon notifications, and toolbar follow-desktops/snapping/hotkey.

## Assets & Checksums

| Asset | Size | SHA-256 | Notes |
|---|---|---|---|
| `FPM-Alpha-Setup-2.0.0-alpha.1.exe` | `6,147,646` B | `225620a1f0e18c9459bacb59860451effea2f7173d0ecd877bb6a8779eba5fdb` | Release Inno Setup 6.7.3 installer (`fpm-app-shell`, `fpm-helper`, `fpm-nmhost`, docs) |
| `FPM-Alpha-2.0.0-alpha.1-portable-win-x64.zip` | `6,563,281` B | `923f30053abcfd5840bb5f060eaf168bdb77151e82fc6888de7904a570f530a8` | Release portable bundle built from the same staged binaries |

## Known Limitations

- Not code-signed (Windows SmartScreen will warn on first run).
- Pre-existing `rquickjs-sys 0.14.0` advisory in the vendored `mdm-engine` dependency chain has not yet been updated upstream.
- See `docs/readiness/V10_R7_04_OWNER_HARDWARE_MATRIX.md` for the hardware checks required before `v2.0.0`.
