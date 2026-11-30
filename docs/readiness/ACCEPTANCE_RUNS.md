# Acceptance runs — runtime ledger

Everything here needs a running build, a real machine state or the owner's decision. A row is only
marked **PASS** with the output that proves it; nothing is inferred from a green unit test. Written
for card V8-00c (2026-11-30), commit `e307b89`.

State values: **OPEN** (not run), **BLOCKED** (needs owner/decision/hardware), **PASS** (evidence
quoted), **FAIL** (with the defect that must be fixed).

| ID | Item | How to run | State |
|---|---|---|---|
| AR-01 | Installer: per-user silent install | Build with `build-installer.ps1` once V8-02 lands, then `FPM-Setup-*.exe /SILENT /CURRENTUSER`, check the install folder and Add/Remove entry | **OPEN** — last attempt (2026-11-28) exited 0 with nothing installed |
| AR-02 | Installer: upgrade over an older install | Install N, then N+1 with the same AppId; confirm files, Run value and settings survive | **OPEN** |
| AR-03 | Installer: uninstall keeps or removes data per prompt | Uninstall both ways; confirm the prompt matched the action | **OPEN** |
| AR-04 | Installer: all-users install | Owner runs an elevated install into `C:\Program Files\FPM` | **BLOCKED** — owner action; installer does not exist yet |
| AR-05 | Portable zip | Extract on a clean profile, run with `portable.flag`, confirm `.\Data` and no `%LOCALAPPDATA%\FPM` writes | **OPEN** — packaging is V8-02 |
| AR-06 | Real production instance coexistence | Launch the installed `FPM.exe` and `FPM.exe --dev` together, confirm separate windows/data | **PASS 2026-11-30** — normal pid 29288 and dev pid 61292 ran together; production handle and settings SHA-256 unchanged; dev exit left it alive |
| AR-07 | Capture matrix at 360/460/640/1280, Light and Dark | `tools/capture-matrix.ps1` on the dev instance | **PASS 2026-11-30** — 8 PNGs, 75–160 KB; visually checked Light 460 and Dark 640 |
| AR-08 | UIA probe of a named view | `tools/uia-probe.ps1 -View Home` | **PASS 2026-11-30** — 182 rows, 154 named, window `FPM DEV` |
| AR-09 | Tools at 125 % / 200 % DPI | Repeat AR-07/08 after changing display scaling | **OPEN** — only this machine's scale was used |
| AR-10 | Virtual desktops (3 desktops, 2 monitors) | Runbook `docs/dev/VIRTUAL_DESKTOP_TEST.md` once V8-13d writes it | **BLOCKED** — owner run required |
| AR-11 | Toolbar-only restart keeps layout | Set a toolbar layout, close the main window, relaunch `--toolbar-only` | **OPEN** |
| AR-12 | Hardware sensors (CPU/GPU temperature) | Owner decision D-043 on the LibreHardwareMonitor/helper approach, then a live reading | **BLOCKED** — kernel driver needs owner approval |
| AR-13 | Android on a real device | Enable developer options, authorize adb, run a listed action and its undo | **BLOCKED** — no device attached |
| AR-14 | Windows debloat with a real UAC approval | Run one Medium tweak through the helper, verify the diff and undo | **BLOCKED** — owner UAC action |
| AR-15 | Real quarantine restore | Quarantine a real cache file, restore it, confirm the original path and bytes | **OPEN** |
| AR-16 | Recycle Bin move from the UI | Recycle one real duplicate group (never the last copy) | **OPEN** |
| AR-17 | Health Score live readings | Open Home on a machine with degraded disk/memory state and compare deductions with the shown source values | **OPEN** |
| AR-18 | Growth Watch multi-day accrual | Leave the app running across ≥3 days and confirm a forecast appears with confidence | **OPEN** |
| AR-19 | FPM diagnostics live numbers | Settings → FPM diagnostics; compare CPU/RAM/threads with Task Manager | **OPEN** |
| AR-20 | Performance: cold/warm start, idle RAM, scan rate, 1 h soak | Measure p50/p95 with conditions recorded; never fake a pass | **OPEN** — needs the owner's laptop |
| AR-21 | Accessibility: Narrator smoke test, high contrast, keyboard-only cleanup | Run on Home, Deep cleanup and Settings once the V8 surfaces exist | **OPEN** |
| AR-22 | Urdu RTL review per page | Switch language, review every page for mirroring and clipping | **OPEN** — localization is V8-21b |
| AR-23 | CI status of the pushed commit | `gh run list` after a push | **BLOCKED** — nothing is pushed; the 2026-11-29 CI line is historical |
| AR-24 | REA v2 audit and screenshot comparison | Owner provides `reference/screenshots/`; run in a VM | **BLOCKED** — inputs and VM required |
| AR-25 | GitHub Release download and install | Publish v1.0.0 after owner confirmation, then install from the Release page | **BLOCKED** — owner confirmation |
| AR-26 | Taskbar pin flow | Tour/Settings button plus finish-page how-to | **OPEN** — surface is V8-19 |

| AR-27 | gitleaks history scan | `powershell -File tools/secret-scan.ps1` on a machine allowed to fetch the pinned gitleaks 8.30.1 binary, or run the CI secret-scan job | **BLOCKED** — tool absent here and the project forbids running downloaded third-party binaries; the tracked-tree `git grep`/`git log -S` fallback found no key or token pattern |
| AR-28 | Microsoft PC Manager installer blob in history | Owner decision needed before any rewrite: `git filter-repo --path "Microsoft PC Manager Installer.exe" --invert-paths` (destructive; changes every hash) | **BLOCKED** — blob `b2b6cc9…` in commits `91c5f14`, `6d211f3`; not in the working tree; history rewrite needs explicit owner approval and was not attempted |
| AR-29 | FPM `Directory.Build.props` with FPM SemVer | Add the props file and set `1.0.0`; verify `FPM.exe` file version and About page | **OPEN** — file does not exist; version still `3.23.3` in `AppInfo` (V8-02) |
| AR-30 | Installer pipeline files | `installer.iss` at the repo root and `build-installer.ps1`; `git grep -n "FPM.iss"` must return nothing | **OPEN** — only `installer/FPM.iss` exists; V8-02 owns the move and was not touched |
| AR-31 | Fresh-clone build | `git clone . <tmp>`, `dotnet restore app/PCManager.sln`, build, test on the clone | **OPEN** — needs the NuGet cache/network; the tracked asset list was verified instead (see `docs/dev/REPO_AUDIT.md` §4) |

| AR-32 | Reference screenshots for the REA comparison | Images in `reference/screenshots/` (§6.1) or the owner's `Screenshots/` folder | **PASS 2026-11-30** — 17 PNGs (12 distinct, 5 duplicates) found in `Screenshots/`, ignored by Git, compared against six FPM captures; results in `docs/dev/POPUP_SPECS.md` §14 |
| AR-33 | REA observation of the reference app in a disposable VM | Install the reference app only in a VM, run `rea-agents` per its README, record rows in `REA_REFERENCE_AUDIT.md` | **BLOCKED** — this PC is Windows Home with no Sandbox/Hyper-V, and the installer must never run on the daily session |
| AR-34 | Confirm the §6.3 "REA to confirm" rows | Deep cleanup, Disk analysis, Files, Deep uninstall/App updates surfaces | **BLOCKED** — depends on AR-33; rows unchanged, no code built against a guess (screenshots do not show these surfaces) |

## Rules

1. Never mark a row PASS from a unit test, a build or an assumption.
2. Quote the command and the relevant output line when a row moves to PASS or FAIL.
3. Owner-gated rows stay BLOCKED until the owner acts; they do not stop non-runtime cards.
4. A FAIL row names the defect and the card that fixes it, and is never silently dropped.
