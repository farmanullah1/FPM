# 04 — ANDROID DEBLOAT (port of Universal Android Debloater, GPL-3.0) — cards A1–A7
Reference: owner's reference folder (Rust: `Cargo.toml`, `src/`, `resources/`, lists JSON such as `uad_lists.json`) + upstream README. **First read the reference and write `docs/dev/uad-feature-map.md`** (feature → reference file → FPM component). Copy **all** features; add the improvements listed here. FPM is GPL-3.0-or-later (decision in 00), so the lists/logic may be reused; keep the upstream copyright/license notice.

**Do not add Rust or a second GUI.** Re-implement natively in C#/WPF as the **Debloat → Android** tab. Non-rooted devices only. System apps are not truly uninstalled without root — they are removed **for the user** (`--user N`) and can be restored.

## Safety rules (FPM style)
- Scan (read-only) → review → explicit approval → apply → verify → log → undo. Nothing changes the phone during scanning.
- Only these `adb shell` operations are allowed (typed `AdbCommand` enum, not free text): `getprop`, `pm list packages`, `pm list users`, `pm uninstall -k --user N <pkg>`, `pm disable-user --user N <pkg>`, `pm enable --user N <pkg>`, `cmd package install-existing --user N <pkg>`, `dumpsys package <pkg>` (read-only, optional), `adb devices/pair/connect/disconnect/kill-server/start-server`. **No** `rm`, `su`, `wipe`, `recovery`, factory reset, flashing, `settings put`, arbitrary shell.
- Use `ProcessStartInfo.ArgumentList`; validate package IDs with `^[A-Za-z][A-Za-z0-9_]*(\.[A-Za-z0-9_]+)+$` and user IDs as integers; timeouts + cancellation; capture stdout/stderr/exit code.
- Hard **denylist** of critical packages (from the reference "Unsafe" entries + your own review, e.g. system UI, telephony, launcher/home, setup wizard, package installer, `android`, vendor accounts) — shown but **cannot be selected** unless Expert mode + typed confirmation of the package name, and even then warns about bootloop/factory reset.
- Mandatory warnings at first use and in the apply dialog: back up your data; read the FAQ; disconnect OEM accounts first; risk of bootloop → after ~5 failed boots the phone goes to recovery and needs a factory reset; OEM updates may reinstall removed packages (re-run after OTA).

## A1 — ADB service (`IAdbService`)
- Locate adb in this order: user-configured path → `%LOCALAPPDATA%\FPM\tools\platform-tools\adb.exe` → `PATH`. If missing: explain, then **offer to download** Google's official `platform-tools-latest-windows.zip` from `https://dl.google.com/android/repository/platform-tools-latest-windows.zip` **only after consent**; extract to `%LOCALAPPDATA%\FPM\tools\`; **verify `adb.exe` Authenticode signature is Google** before use; show the Android SDK license notice; never bundle it in the installer or repo.
- `adb start-server` lazily; track whether FPM started it and stop it on exit only then.
- `adb devices -l` parsing → states: `device`, `unauthorized` (show "accept the USB debugging prompt on the phone"), `offline`, `no permissions`, none → onboarding helper (enable Developer options, USB debugging, USB drivers link `developer.android.com/studio/run/oem-usb#Drivers`, try another cable/port).
- Device info via `getprop`: brand, manufacturer, model, device, Android version, SDK level, build fingerprint, security patch, `ro.build.version.incremental`, user-visible name; detect Android profile/work profile users with `pm list users` (id, name, flags).
- Live device list polling (2 s, only while the tab is visible) → multi-device selector.

## A2 — Package lists (`IPackageListProvider`)
- Embedded `Assets/android/uad_lists.json` (copied from the reference; keep schema: package id, list [`Aosp`, `Oem`, `Carrier`, `Google`, `Misc`, `Pending`, `Unlisted`], description, dependencies, needed-by, labels, removal tier [`Recommended`, `Advanced`, `Expert`, `Unsafe`]). **Confirm the exact schema in the reference JSON** and write a typed model + JSON schema validator.
- Lists to support (as upstream): GFAM (Google/Facebook/Amazon/Microsoft), AOSP, Manufacturers/OEM (Asus, Fairphone, Google, Huawei, LG, Motorola, Nokia, OnePlus, Oppo, Realme, Samsung, Sony, Tecno, Unihertz, Vivo/iQOO, Xiaomi, ZTE …), Mobile carriers (e.g. Orange, SFR, Free, Bouygues, T-Mobile, Verizon, Sprint, AT&T, Telekom, EE), Qualcomm/MediaTek/Misc.
- **Update lists:** "Check for list updates" (user-initiated) fetches the upstream JSON over HTTPS from the project's official raw URL (found in the reference code), validates the schema, shows a diff summary, stores the new file under `%LOCALAPPDATA%\FPM\android\lists\` with the SHA-256 and keeps the embedded copy as fallback. Never execute anything from the list.
- Note for Chinese OEM devices: AOSP names are sometimes reused for modified apps — show the upstream note in the UI.

## A3 — Package engine (`IPackageEngine`)
- Enumerate packages for a device+user: `pm list packages -s -u --user N` (system incl. uninstalled), `-d` (disabled), `-e`/`-3` as needed → compute **state**: `Enabled`, `Disabled`, `Uninstalled` (removed for user), plus `IsSystem`. Join with list metadata (unlisted packages = "Unlisted", selectable only in Expert mode).
- Actions per package: **Uninstall** (`pm uninstall -k --user N`), **Disable** (`pm disable-user --user N`), **Restore** (`cmd package install-existing --user N`), **Enable** (`pm enable --user N`). Setting **"Disable instead of uninstall"** for devices that refuse uninstall (mirrors upstream).
- Apply a batch sequentially with per-package result (`OK | ALREADY | FAILED:<adb message> | BLOCKED_DENYLIST`), continue on failure, stop on device disconnect with a clear message. Re-query the state after apply to **verify**.
- Dependency awareness: if a selected package is `needed-by`/depends on others (from list data), warn in the review step.

## A4 — UI (Debloat → Android tab) — minimal, animated, 3D icons
- **Top:** device selector (model, Android version, connection type), user selector (Owner/work profile), refresh, ADB status chip, settings gear.
- **Filter bar:** search (id/description), List dropdown, Removal tier chips (Recommended / Advanced / Expert / Unsafe with colors **and** text), State chips (Enabled / Disabled / Uninstalled / All), "Selected only".
- **Package list** (virtualized): checkbox, package id + friendly name if known, list badge, tier badge, state chip, expandable description with "why remove / what breaks / dependencies". Select all (visible), clear, invert.
- **Right/bottom panel:** description of the focused package, action buttons by state (Uninstall / Disable / Restore / Enable), **Review & apply** with summary (counts per action, risk tiers, denylist blocks), final Confirm (typed-name confirmation for Unsafe).
- **Safety first-run dialog** (the warnings above) with "I understand" required once; permanently available "Read the FAQ" link (upstream wiki).
- Result report: applied / already / failed (with reasons), **Undo this batch** (applies inverse actions), **Open log**.
- Empty states: no device, unauthorized, ADB missing (guided setup with the download button), device offline.

## A5 — Backup, restore, log, export/import
- **Pre-apply snapshot (automatic):** save the current per-package state of the selected device/user to `%LOCALAPPDATA%\FPM\android\backups\<serial>_<user>_<timestamp>.json` before any batch. **"Restore from snapshot"** re-applies states (install-existing/enable) and reports what could not be restored. Recommend the user also back up their data (cannot be done by FPM).
- **Action log** (`android_actions.log`, append-only, rotated): time, device serial hash/model, user, package, action, result — never personal data beyond that.
- **Export/Import selection** in the upstream format `uad_exported_selection.txt` (compat) plus FPM JSON; import validates package IDs and ignores unknown ones with a notice.
- "Recommended preset" button selects only **Recommended**-tier packages for the detected manufacturer (still goes through review).

## A6 — Multi-user, multi-device, wireless
- Multi-user: manage each user/profile separately (work profile apps).
- Multi-device: several phones connected at once; per-device state and history; no cross-device actions.
- **Wireless debugging (improvement):** Android 11+ `adb pair <ip:port> <code>` and `adb connect <ip:port>` helper UI with validation (private IP ranges only, numeric ports), disconnect button.
- Device health pre-check before apply: battery ≥ 30 % (warn), device unlocked and USB debugging authorized, connection stable.

## A7 — Tests
Command builder rejects invalid package IDs/user IDs/injection (`com.a; rm -rf`); only allowed `AdbCommand`s can be built; parser tests with recorded `adb devices -l`, `pm list packages`, `pm list users`, `getprop` outputs (fake `IAdbRunner`; **no real device in unit tests**); state computation; denylist enforcement (incl. Expert mode confirmation); batch continue-on-failure; undo inverse mapping; snapshot create/restore; list schema validation + update diff; export/import round-trip incl. upstream `uad_exported_selection.txt`; Authenticode check rejects an unsigned adb; download requires consent; reference-parity test: every upstream feature in the feature map is implemented or marked `intentionally-excluded` with reason.
