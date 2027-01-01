# V10-R7-04 — Owner Hardware Matrix Checklist (`v2.0.0-alpha.1`)

Branch: `rust-port` · Status: **Waiting for owner run** · Related: `docs/dev/PARITY.md`, `docs/dev/PORT_DIFFERENCES.md`, `docs/dev/PERF_BASELINE.md`.

Current artifacts (built 2026-12-31): `installer-output/FPM-Alpha-Setup-2.0.0-alpha.1.exe` (6,147,646 B, `sha256=225620a1f0e18c9459bacb59860451effea2f7173d0ecd877bb6a8779eba5fdb`) and `installer-output/FPM-Alpha-2.0.0-alpha.1-portable-win-x64.zip` (6,563,281 B).

Run each row on real hardware or a disposable VM, record **PASS / FAIL / SKIP**, and file a fix card for any failure. The agent did not run these rows: no real Bluetooth/audio hardware, USB phone/ADB device, or disposable VM was used in this session.

| # | Area | Steps to verify | Expected result | Result | Notes |
|---:|---|---|---|---|---|
| 1 | Side-by-side Alpha install | Install `installer-output/FPM-Alpha-Setup-2.0.0-alpha.1.exe` (or extract `FPM-Alpha-2.0.0-alpha.1-portable-win-x64.zip`) alongside C# `v1.0.x` | Separate `FPM Alpha` folder and `%LOCALAPPDATA%\FPM Alpha` data dir; C# v1 settings untouched | Pending | Setup exe was built with Inno Setup 6.7.3 |
| 2 | First-run Feature Chooser | Launch with empty `%LOCALAPPDATA%\FPM Alpha` | All debloat/optional features default off; chooser saves cleanly | Pending | |
| 3 | Themes & DPI | Toggle Light/Dark, resize 360/460/640/1280, test 100 % and 125 % DPI | Readable contrast, no clipping, no horizontal overflow | Pending | |
| 4 | Languages & RTL | Switch English ↔ Urdu ↔ Hindi ↔ Sindhi | Urdu mirrors RTL cleanly; live switch updates UI | Pending | |
| 5 | Boost & Memory | Click Boost (Skip/Allow temp consent) and open Process → Memory | Working sets trimmed, real delta shown, no critical process touched | Pending | |
| 6 | Cleanup & Quarantine | Run Storage cleanup scan, review, dry run, and optional temp delete | SafetyGuard blocks protected paths; Undo restores quarantined item | Pending | |
| 7 | Sensors | Check Home battery & temperature card | Real battery reading; honest `Unavailable` reason if ACPI is blocked | Pending | |
| 8 | Audio Guard | Enable in Features; test Bluetooth disconnect/reconnect, mute/restore, tray icon, global hotkey, `--background` | No unexpected audio blasts; coexistence with Audio Guardian intact | Pending | |
| 9 | Windows Debloat (VM only) | Enable in Features; run Detect, Apply, and Undo for a safe Low-risk tweak via `fpm-helper.exe` | UAC prompt succeeds, registry read-back matches, Undo reverts cleanly | Pending | Use a disposable VM |
| 10 | Android / ADB | Enable in Features; point at local `adb.exe`, plug in a USB phone, scan packages, create snapshot | Honest no-download/no-wireless notes; protected packages refused | Pending | |
| 11 | Downloads & sidecar | Run with packaged `fpm-downloads.exe`; add/pause/resume/cancel a loopback test download | Mark of the Web applied; restart policy honors max 5 attempts | Pending | Never download real videos/torrents |
| 12 | Browser integration | Run with packaged `fpm-nmhost.exe`; install & remove HKCU keys; load unpacked Chrome/Firefox extension | All 6 HKCU keys read back verified; Remove leaves zero keys | Pending | |
| 13 | Installer uninstall residue | Uninstall FPM Alpha from Settings → Apps or the Start menu entry | App folder, shortcuts, and Add/Remove entry removed; v1.x untouched | Pending | Uses the built Setup exe |
| 14 | Release perf & WebView2 RAM | Use the built release shell; measure startup and total WS/private RAM including WebView2 child processes | Record in `docs/dev/PERF_BASELINE.md` | Pending | |
| 15 | Smart Folder Organizer, floating toolbar, toasts | Open Organizer; preview → approve a move in a temp folder → undo manifest. Open Toolbox → `Show floating toolbar`. Trigger an undo toast and let it expire. | Files move only after approval; undo restores them; toolbar is borderless and follows the active desktop; toast expires after 6 s and does not block input | Pending | Use a disposable temp folder only |
