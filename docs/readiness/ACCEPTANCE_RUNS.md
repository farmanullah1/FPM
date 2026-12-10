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
| AR-09 | Tools at 125 % / 200 % DPI | Repeat AR-07/08 after changing display scaling | **PARTIAL 2026-12-09** — **100 %** (96 DPI via Windows DPI virtualization) and **125 %** (120 DPI host) captured for all 15 pages at 460/1280; **150 / 200 % BLOCKED** on the owner changing Windows display scale. `WM_DPICHANGED` did not change `GetDpiForWindow`, so it was not used. Evidence: `artifacts/v8-21b/dpi-100/`, `docs/dev/UI_QA_v8.md` addendum. |
| AR-10 | Virtual desktops (3 desktops, 2 monitors) | Follow `docs/dev/VIRTUAL_DESKTOP_TEST.md`; run all four settings phases for the main window, toolbar and feature windows on two monitors | **BLOCKED** — runbook prepared by V8-13d; owner run required |
| AR-11 | Toolbar-only restart keeps layout | Set a toolbar layout, close the main window, relaunch `--toolbar-only` | **OPEN** |
| AR-12 | Hardware sensors (CPU/GPU temperature) | Owner decision D-043 on the LibreHardwareMonitor/helper approach, then a live reading | **BLOCKED** — kernel driver needs owner approval |
| AR-13 | Android on a real device | Enable developer options, authorize adb, run a listed action and its undo | **BLOCKED** — no device attached |
| AR-14 | Windows debloat with a real UAC approval | Run one Medium tweak through the helper, verify the diff and undo | **BLOCKED** — owner UAC action |
| AR-15 | Real quarantine restore | Quarantine a real cache file, restore it, confirm the original path and bytes | **OPEN** |
| AR-16 | Recycle Bin move from the UI | Recycle one real duplicate group (never the last copy) | **OPEN** |
| AR-17 | Health Score live readings | Open Home on a machine with degraded disk/memory state and compare deductions with the shown source values | **OPEN** |
| AR-18 | Growth Watch multi-day accrual | Leave the app running across ≥3 days and confirm a forecast appears with confidence | **OPEN** |
| AR-19 | FPM diagnostics live numbers | Settings → FPM diagnostics; compare CPU/RAM/threads with Task Manager | **OPEN** |
| AR-20 | Performance: cold/warm start, idle RAM, scan rate, 1 h soak | Measure p50/p95 with conditions recorded; never fake a pass | **PARTIAL 2026-12-07** — Release on this laptop at **40 Hz/125 %**: startup p50 **1.72 s**/p95 **1.78 s**; idle full-shell private **83.5–94.6 MB**, `--toolbar-only` **54.9–67.8 MB** (50 MB target missed); warm Deep cleanup scan p50 **1.38 s**/p95 **1.44 s** at **90–94k files/s** after a **9.7 s** cold-data first pass; scan frames p50 **23.0–29.7 ms**/p95 **45.7–67.9 ms** with **10.7–16.9 %** slow at 40 Hz; **60-minute soak** completed with WS 249.0→241.9 MB, private 162.2→140.2 MB, handles 910→942 (transient max 958), threads 30→24 and no crash/restart. True storage-cold, 60 Hz and owner splash remain open. |
| AR-21 | Accessibility: Narrator smoke test, high contrast, keyboard-only cleanup | Run on Home, Deep cleanup and Settings once the V8 surfaces exist | **PARTIAL 2026-12-08** — Home **0 unnamed / 38 focusable**, Settings **0 / 69**, Deep cleanup **0 / 80**; a guarded 100-Tab run on each surface (**300 total**) never left the FPM window. High contrast inspected at Home/Settings 460+1280 and the Deep cleanup window. A real Narrator/NVDA speech session was **not run**, so the Narrator half remains open. Evidence: `docs/dev/UI_QA_v8.md`, `artifacts/v8-21b/`. |
| AR-22 | Urdu RTL review per page | Switch language, review every page for mirroring and clipping | **PASS 2026-12-09 (automation)** — all 15 visible pages at 460/1280, all 11 feature windows, palette/help/tour and the raw toolbar were captured in Urdu; the tour spotlight, Protection subtitle, compact Storage header, duplicate Start label and rail labels were fixed. **Narrator/NVDA speech and subjective visual taste remain human-blocked.** Evidence: `artifacts/v8-21b/rtl-final3/`, `rtl-final4/`, `rtl-final5/`, `rtl-windows-clean/`, `rtl-flyouts/`, `docs/dev/UI_QA_v8.md`. |
| AR-23 | CI status of the pushed commit | `gh run list` after a push | **BLOCKED** — nothing is pushed; the 2026-11-29 CI line is historical |
| AR-24 | REA v2 audit and screenshot comparison | Owner's screenshots plus (for the app itself) a VM | **PASS (screenshots) / BLOCKED (VM)** — the 17 owner images were compared on 2026-11-30 (`docs/dev/POPUP_SPECS.md` §14); observing the reference app is AR-33 |
| AR-25 | GitHub Release download and install | Publish v1.0.0 after owner confirmation, then install from the Release page | **BLOCKED** — owner confirmation |
| AR-26 | Taskbar pin flow | Tour/Settings button plus finish-page how-to | **OPEN** — surface is V8-19 |

| AR-27 | gitleaks history scan | `powershell -File tools/secret-scan.ps1` on a machine allowed to fetch the pinned gitleaks 8.30.1 binary, or run the CI secret-scan job | **BLOCKED** — tool absent here and the project forbids running downloaded third-party binaries; the tracked-tree `git grep`/`git log -S` fallback found no key or token pattern |
| AR-28 | Microsoft PC Manager installer blob in history | Owner decision needed before any rewrite: `git filter-repo --path "Microsoft PC Manager Installer.exe" --invert-paths` (destructive; changes every hash) | **BLOCKED** — blob `b2b6cc9…` in commits `91c5f14`, `6d211f3`; not in the working tree; history rewrite needs explicit owner approval and was not attempted |
| AR-29 | FPM `Directory.Build.props` with FPM SemVer | `app/Directory.Build.props` sets `1.0.0`; the app reads it from its assembly | **PASS 2026-11-30** — installed `FPM.exe` FileVersion `1.0.0.0`, ProductVersion `1.0.0+<commit>`, About text `Version 1.0.0`; no `3.23.3` remains in source |
| AR-30 | Installer pipeline files and real runs | `installer.iss` at the root, `build-installer.ps1`, no tracked reference to the old per-folder script name | **PASS 2026-11-30** — root script and pipeline committed; per-user silent install, launch, upgrade 1.0.0→1.0.1 and silent uninstall all ran with exit 0; sizes recorded in `PROGRESS_LOG.md` |
| AR-31 | Fresh-clone build | `git clone . <tmp>`, `dotnet restore app/PCManager.sln`, build, test on the clone | **OPEN** — needs the NuGet cache/network; the tracked asset list was verified instead (see `docs/dev/REPO_AUDIT.md` §4) |

| AR-32 | Reference screenshots for the REA comparison | Images in `reference/screenshots/` (§6.1) or the owner's `Screenshots/` folder | **PASS 2026-11-30** — 17 PNGs (12 distinct, 5 duplicates) found in `Screenshots/`, ignored by Git, compared against six FPM captures; results in `docs/dev/POPUP_SPECS.md` §14 |
| AR-33 | REA observation of the reference app in a disposable VM | Install the reference app only in a VM, run `rea-agents` per its README, record rows in `REA_REFERENCE_AUDIT.md` | **BLOCKED** — this PC is Windows Home with no Sandbox/Hyper-V, and the installer must never run on the daily session |
| AR-34 | Confirm the §6.3 "REA to confirm" rows | Deep cleanup, Disk analysis, Files, Deep uninstall/App updates surfaces | **BLOCKED** — depends on AR-33; rows unchanged, no code built against a guess (screenshots do not show these surfaces) |
| AR-35 | Authenticode signing of `FPM.exe` and the setup | A code-signing certificate (EV/OV) and `signtool`; then `build-installer.ps1 -Sign -CertificateThumbprint <thumb>` | **BLOCKED** — no certificate on this machine and none ships with the repo; the pipeline supports signing as an optional documented step and otherwise builds unsigned (SmartScreen "More info → Run anyway") |
| AR-36 | All-users install and shortcuts | Owner runs `FPM-Setup-<v>.exe /ALLUSERS` from an elevated terminal; check `C:\Program Files\FPM`, HKLM key, Start-menu/desktop shortcuts with the AUMID | **OPEN** — needs an elevated terminal (UAC), which the agent cannot drive |
| AR-37 | Upgrade from the old `3.23.3.0` build | Install the old setup per-user, change a setting, install 1.0.0 the same way | **OPEN** — the old 380 MB setup is not on this machine; the 1.0.0→1.0.1 upgrade was verified instead |
| AR-38 | Coexistence with Microsoft PC Manager, Windows 10/11 | Owner runs both apps side by side after an install | **OPEN** — owner-run |
| AR-39 | Notification centre and 6 s undo toast | Run a real health check and open the title-bar bell; toggle one Startup app, press Undo; repeat for auto-dismiss, Escape and outside click; restart between unread/read/clear states | **PASS 2026-12-09** — `artifacts/v8-21c1/live-undo-persistence.ps1` and CSV: a real OneDrive Off → On toggle + live toast **Undo** put the UI and StartupApproved state back to Off and marked the journal entry `Undone=True`; auto-dismiss logged **6000 ms** (visible 6529 ms); real **Esc** and an outside title-bar click closed the toast without Undo; unread badge survived restart, read state stayed read with no badge, and **Clear notifications** stayed empty after restart. Final machine state: OneDrive Off (`03`), Run value present, all OneDrive journal entries undone, notification history empty, no FPM process. Captures under `artifacts/v8-21c1/`. **Not checked:** notification-centre Escape/outside close, RTL/screen-reader for the new surfaces. Evidence: `docs/dev/UI_QA_v8.md` §V8-21c1. |

| AR-40 | Vulnerable-package check | `dotnet list app/PCManager.sln package --vulnerable --include-transitive` | **PASS 2026-12-10** — all six projects (Core, Services, ViewModels, PCManager, Helper, Tests) report *no vulnerable packages given the current sources* against nuget.org |
| AR-41 | CodeQL analysis of the solution | `.github/workflows/codeql.yml` (csharp, `security-extended`, weekly + push/PR) runs on GitHub after a push | **BLOCKED** — the workflow file is committed, but nothing is pushed, so no analysis run exists yet (see AR-23) |
| AR-42 | SBOM artefact | Decide the generator and pin its version, then publish the SBOM with the release | **OPEN** — no generator is vendored and the project forbids unpinned tool downloads; `THIRD_PARTY_NOTICES.md` is the current dependency inventory |
| AR-43 | gitleaks / helper replay tests | `tools/secret-scan.ps1` history scan; second-request replay against the one-shot helper pipe | **BLOCKED** — gitleaks stays blocked as AR-27; the helper already accepts exactly one request per elevated process and exits, so replay coverage needs a live elevated pipe session the agent cannot drive |

## Rules

1. Never mark a row PASS from a unit test, a build or an assumption.
2. Quote the command and the relevant output line when a row moves to PASS or FAIL.
3. Owner-gated rows stay BLOCKED until the owner acts; they do not stop non-runtime cards.
4. A FAIL row names the defect and the card that fixes it, and is never silently dropped.
