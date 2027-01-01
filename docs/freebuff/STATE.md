# FPM v11 state

Branch: `rust-ui` (from `rust-port`, local commits only, no push)
Plan: `FPM_Master_Plan_v11.md` (same text as `New Prompts/FPM_Master_Plan_v11.md`)
## Current batch: B3 Actions + B4 shell (in progress; B2 real Tauri visual check pending)
- [x] B2 Home bento: tips, PC boost with sensors inside it, 2Ã—2 quick tiles, One-Click Cleanup, Quick capture; live overview values from `storage_overview` and `process_refresh`.
- [x] Home preview checked at 1100Ã—720 light and dark with a mock Tauri bridge (not the real Tauri app).
- [x] Non-Home pages use full content width; Process header hides on the Memory tab; row checkboxes stay square; memory pressure pill.
- [x] Health check runs on a worker thread, shows a running state, supports Cancel between stages, polls `health_state`, and marks cancelled runs Incomplete. `health_run` command now starts the check; new `health_cancel` command.
- [x] Health Default settings stage now uses the live Restore drift measurement; Network still reports Unavailable because the network allow-list allows no probe.
- [ ] B2 real Tauri app check: Home quick tiles, Memory/Process rows, Health run/cancel/result.

## B3 Actions (first slice done)
- [x] Shared live `fpm-helper` bridge in `helper_bridge.rs`; uses the existing closed `HelperCommand` set.
- [x] Restore point creation uses `CreateRestorePoint`; restore-point availability reflects helper presence.
- [x] Protection hosts apply/remove use `ManageHostsBlock`; cleanup elevated rows use `CleanRule`.
- [x] Troubleshoot elevated fixes use `RunSfc`, `RunDism`, `RestartService`, `ChkdskScan`; UAC decline reports SKIPPED_ELEVATION, failures report Failed.
- [x] Agents Enable Windows Sandbox uses `EnableSandboxFeature`.
- [x] Startup enable/disable writes the StartupApproved registry blob or renames the Startup folder shortcut; HKLM access denied is reported.
- [x] Files recycle calls `SHFileOperationW` with undo and rescans the tab; leftovers clean backs up registry keys, recycles folders and deletes keys.
- [x] Restore default-settings drift: baseline in `DefaultSettingsBaseline` settings key (auto-captured on first measure), live rows for browser/PDF/image/mail prog IDs, proxy, startup, hosts and Explorer/taskbar journal changes; Keep current updates one baseline; proxy restore confirms before writing `ProxyEnable`/`ProxyServer`; other rows route to their Windows or FPM page.
- [x] Settings Start with Windows writes/removes the per-user `Run\FPM` value (quoted exe, `--toolbar-only` when the toolbar is on), reads the real registry state, and shows the portable-mode block note. About data moved to `about_info.rs`.
- [x] Startup page: `Set New baseline`, inline Undo after a toggle, and `Open Windows startup settings`. Undo Center: `Open Recycle Bin` and `Open reports folder`.
- [x] Deep uninstall details panel: per-app Details, Leftovers and Uninstall buttons; shows publisher, version, path, size, install date and last used; Open install folder checks the folder first.
- [x] Protection labels now match the .NET names (Quick Scan, Scan open windows, Notification settings, Clear sighting history, Block domains, Remove block, Test Network, Speed test, Default browser protection, Taskbar repair); Files row button reads Open folder and stale comments are fixed.
- [ ] Remaining B3: other page-row text gaps, real elevated checks and real Tauri visual check of Restore rows.
- [x] B4 shell: Settings Show desktop toolbar shows/hides the live floating toolbar; Reset section hides it; stale toolbar notes fixed; `--toolbar-only` starts with hidden main window plus floating toolbar.
- [x] B4 tour: Replay the guided tour in Settings opens the nine coach marks from Rust `tour_steps`, with spotlight, Back/Skip/Next, dots, arrow/Esc keys and start-page restore.
- [x] B4 readiness: Settings Run readiness check runs five live read-only checks (data folder, system drive, helper, cleanup rules, registry) and lists Passed or Needs attention rows.
- [x] B4 splash: launch overlay shows the brand mark, version and first-run welcome for at least 600 ms (max 3 s), skips on click or Esc, and obeys Show splash screen, `--no-splash`, `--background` and Reduce motion.
- [x] B4 onboarding: first-run overlay offers theme, toolbar and preview-only schedule choices with Skip or Show me around; Show me around applies the draft, opens the feature chooser if needed, then starts the tour.
- [x] B4 global hotkey: Ctrl+Alt+Shift+H registers system-wide when enabled, shows the main window, opens Home and runs the Health check; Settings shows live status (On, Off or Unavailable) and applies changes at once.
- [x] B4 tray and exit: tray has Open FPM, Boost now, Pages (filtered by Features), Windows (Health check, Deep cleanup), Hide toolbar in `--toolbar-only`, and Exit; close hides to tray only when Close to tray is on and the toolbar runs; Exit offers Exit everything, Exit but keep the toolbar or Cancel, with Remember my choice saved.
- [x] B4 pop-outs: a Pop out button on Process, Startup, Troubleshoot, Files, Downloads, Audio Guard, Deep uninstall, App updates and Storage opens that page in its own window, without the rail or custom title bar; a second click focuses the open window.
- [x] B4 follows-desktops: a 500 ms follower uses the documented Windows virtual desktop API to move the main window or floating toolbar to the desktop you are viewing when the matching setting is on; hidden and minimised windows are left alone.
- [x] B4 crash dialog: panics save a redacted local crash report and show a pending report dialog on the next launch; unhandled frontend errors show the dialog at once; Restart FPM or Close, nothing uploaded.
- [x] B4 feature windows: Health check (940×560) and Deep cleanup (560×760) open in dedicated windows with compact headers; buttons on the Home and Storage cards plus tray Windows menu; a second request focuses the open window.
## B0 Setup (done)
- [x] Drop-in tokens, kit CSS, 3D icons and `available` feature flag applied.
- [x] Token check `python tools/xaml-theme-to-tokens.py --repo . --check`: 0 colour diffs.
- [x] `registry-check.py` not run (`jsonschema` missing).

## B1 Shell (code done; real Tauri visual check pending)
- [x] 7-item grouped rail, section sub-nav, top-bar search pill, Settings jump nav.
- [x] All 35 remaining cards moved from `index.html` to `ui/pages/card-*.js` with `FpmPages` textContent builder; `index.html` is 251 lines.
- [x] Page modules load before `core.js`; all old 809 ids kept, no duplicates.
- [ ] Open every old page in the real app and confirm the shell looks right.
## Checks run
- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p fpm-app-shell --all-targets --locked -- -D warnings`: 0 warnings / 0 errors.
- `cargo test -p fpm-app-shell --locked`: 56/56 pass.
- `node --check` on changed JS files; DOM smoke test passes (879 ids).
- `repo-audit.py`: 0 errors / 762 warnings.
- `cargo test -p fpm-win --locked`: 3/3 pass.
## Next
- Real Tauri visual check (B1/B2 and Restore rows); finish remaining B3 page rows if needed.
- Continue B4 remaining shell surfaces, then B5â€“B7 per the v11 plan.
## Blockers

- None for coding. Owner hardware matrix (V10-R7-04) still owner-gated.
