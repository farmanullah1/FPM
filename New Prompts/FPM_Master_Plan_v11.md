# FPM Master Plan v11: make the Rust app look like .NET FPM and do everything it did

Written 2027-01-01 against `rust-port` @ `e398233`. This replaces v10.x for all remaining work.
The safety laws of v9/v10 stay in force. Where this file and an older plan disagree, this file wins.

## 0. Paste this into FreeBuff

```text
Read docs/readiness/FPM_Master_Plan_v11.md sections 1, 2, 3 and 4 only, then docs/freebuff/STATE.md.
Do the first unticked batch in section 6. Read docs/readiness/skills/fpm-look-parity.md before UI work.
For each item: open the .NET XAML and ViewModel first, reuse the existing Rust module, write only what is missing.
Finish the whole batch, run the light gate, commit, update STATE.md, then start the next batch.
Do not stop to write reports. Ask me only if a choice cannot be undone.
Push only to the branch named in STATE.md with a normal push. Never main, tags, releases, force or settings.
```

## 1. Why the Rust build looks and feels worse (measured, not guessed)

| # | Cause | Evidence | Fix |
|---|---|---|---|
| 1 | Different colours | 31 colour values in `data/design/tokens.json` differ from the .NET XAML themes (accent `#F5A300` vs `#F59E0B`, background `#FAFAFA` vs `#F7F6F2`) | `tools/xaml-theme-to-tokens.py` |
| 2 | Tiny one-colour line icons, several pages with a plain circle | `ui/icons.js` | 113 3D icons exported from .NET by `tools/xaml-icons-to-svg.py` |
| 3 | One narrow column, checkboxes, flat 19-item rail | `--card-max-width: 560px`; `ui/index.html` is one 1,817-line file | kit + per-page layouts |
| 4 | Many .NET controls absent | `tools/ui-parity.py`: 264 of 542 .NET controls have no text match in the Rust UI (an upper estimate: renamed labels count as missing) | section 5 |
| 5 | Actions that only read | Startup toggles, recycle files, restore points, elevated fixes, sandbox enable, hosts block report "unavailable" although `fpm-helper` exists | batch B3 |
| 6 | "PORTED" did not mean working | `tools/generate-parity.py` hard-codes the status; `VERIFY_V2.md` lists the visual and per-feature audit as not done | section 7 |

**Mistakes in my earlier plans (v10.x), corrected here:** they measured parity by backend test vectors and control names, never by screenshots; the registry I wrote lists features that were never built, so the chooser shows switches that do nothing; and my default theme used the wrong amber.

`preview/before-home.png` and `preview/after-home.png` show the current Rust UI and the same UI with only `drop-in/` applied (colours, 3D icons, two columns, toggles). Both use a mock backend, so values read "Unavailable". The preview is a first step, not the finished look.

## 2. How to go faster

1. **Reuse.** Keep every Rust crate, its tests and Tauri. Rewrite only page layout, and wire missing actions.
2. **No new golden vectors** and no new C# exporters for UI or wiring work.
3. **Batch by page**, not one tiny card per session.
4. **Light gate per batch:** `cargo fmt --check`, `cargo clippy` and `cargo test` for touched crates, `node --check` for touched JS. **Full gate** only at the end of a wave.
5. **Small state file.** Create `docs/freebuff/STATE.md` (60 lines at most: branch, current batch, blockers). Stop loading `AGENT_STATE.md` (139 KB) and `CHANGELOG.md` (about 100 KB) each session; append to the changelog once per wave.
6. **Code first, verify after** (your instruction): waves B0 to B7 are coding; wave V checks every feature.

## 3. Rules that still apply

- No Microsoft code, art, icons, text or trademarks. Do not bundle Segoe UI or Google platform-tools.
- Never touch Microsoft PC Manager, critical Windows processes or protected Android packages. Never run downloaded or `reference/` scripts.
- No stubs or fake data. Unknown values read "Unavailable" with the reason.
- Files under 400 lines. CSP stays `'self'`: no inline styles or scripts.
- Every destructive action: preview, confirm, quarantine or undo, log.
- Debloat off and hidden by default. Never close an owner-started toolbar process.
- Keys and tokens never in the repo or the log.

## 4. Look and feel specification

- **Source of truth:** `app/src/PCManager/Styles/Themes/*.xaml`, `Styles/Spacing.xaml`, each View's XAML, `docs/images/*.png`.
- **Rail:** 7 items with 3D icon and two lines: Home "Boost and health", Memory, Protection, Storage, Apps, Toolbox, Debloat (only when enabled); Settings and Feedback pinned at the bottom. Process, Startup, Deep uninstall and App updates live under Apps; Files and Downloads under Storage (Downloads may stay pinned if enabled); Troubleshoot and Restore under Protection; Agents, Sensors, Audio Guard, Capture under Toolbox. Ctrl+K still reaches every page.
- **Top bar:** logo, back, forward, Ctrl+K search pill, notifications, pin, window buttons. Maximize hover offers several sizes.
- **Home:** dismissible tips card; two-column grid: PC boost card (Smart boost toggle, battery and temperature tiles, memory percent and temp size, **Boost** and **Clean Everything**); tiles Health check, Process, Deep cleanup, Startup; One-Click Cleanup card; Quick capture card.
- **Kit (one place, used everywhere):** card, tile, toggle, segmented tabs, list row with icon, table, progress ring, empty/error/loading state, confirm bar, dialog, toast with Undo.
- **Motion:** splash, page fade, Boost ring animation, hover lift; all off with Reduce motion.
- **Structure:** replace the single `index.html` with `ui/pages/<page>.js` that builds its own DOM from the kit (textContent only). Move one page at a time; the app keeps running.
- **Better than .NET:** density choice, accent picker, wallpaper-free subtle gradient, skeleton loading, every list searchable.

## 5. Complete feature list

Status: **W** Rust code exists (still verify), **P** partial or read-only, **M** not found in Rust, **N** planned earlier but never finished in .NET. "Not found" means a code search found nothing; check before writing it. The control-by-control list is `docs/NET_CONTROL_INVENTORY.md`; every line there is also in scope.

### 5.1 Had in .NET: must return

| Area | Features | Rust | Batch |
|---|---|---|---|
| Shell | 7-item rail, command palette, back/forward, shortcuts, help sheet (F1), page pop-out windows, tray, single instance, window placement, remember last page | P | B1, B4 |
| Start-up | splash, onboarding, guided tour, readiness check, pin-to-taskbar help, Start with Windows, restore toolbar at sign-in | M/P | B4 |
| Dialogs | exit dialog, crash dialog, undo toast | M | B4 |
| Home | tips, PC boost, Smart boost, temp-file consent, Clean Everything, memory and temp tiles, sensor tiles, Health/Process/Deep cleanup/Startup tiles, One-Click Cleanup, quick capture | P | B2 |
| Memory & process | Apps, Background, Memory tabs; search; end task with confirm; memory relief; memory snapshot | W/P | B2 |
| Health | health check window with cancel, result view, health score, boot time, growth watch | P | B2, B4 |
| Protection | Defender status and quick scan with cancel, DNS flush, network diagnostics, speed test, Windows Update, pop-up scan/ignore/allow-list/history, hosts block and remove, default apps and default browser, taskbar repair, adapter details | P | B3 |
| Troubleshoot (all fixes) | network diagnosis, flush DNS, Windows Update services, Explorer, SFC verify, SFC repair, DISM scan, DISM restore, audio, Bluetooth, print spooler, FPM readiness; category filter, preview, cancel | P | B3 |
| Storage | One-Click Cleanup, Storage Sense, TRIM, component store analyze/clean, disk analysis, storage map, growth forecast, large files, duplicates, downloaded files, Recycle Bin, quarantine | P | B3 |
| Deep cleanup window | scan, tick rows, plan review, approval words (`proceed`, `only 1, 2`, `keep 1, 2`), confirm, history, reports (Markdown/CSV), schedule (cadence, day, time, scan-only, pause, skip), log folder | P | B3, B4 |
| Apps | hub, winget app updates, deep uninstall with leftover scan **and clean**, startup enable/disable, usage tracking, Store link | P | B3 |
| Files | downloads, large files, duplicates; recycle with confirm and undo | P | B3 |
| Downloads | queue; add, pause, resume, cancel; limits and categories; checksum; browser extension and native host registration; Mark-of-the-Web; video and torrent options that the engine already exposes | P | B3 |
| Restore | default settings with drift and manual reset, undo and recovery timeline with filters, restore points (create, open System Restore) | P | B3 |
| Agents | detected agents/IDEs, footprint report, redacted export, cache budget and clean, startup and task ownership, Windows Sandbox enable/create/run | P | B3 |
| Audio Guard | device keep-alive and restore rules, battery/power rules, test now, tray | W (verify) | V |
| Toolbox, capture (5) | Capture & Act, screenshot, screenshot folder, color picker, screen recorder | P | B5 |
| Toolbox, text (6) | translate, OCR text and table, live captions, Notepad, text cleaner, clipboard history | P | B5 |
| Toolbox, convert (2) + system (6) | file hash, image resize, unit converter, calculator, Task Manager, DNS flush, focus timer, battery report | P | B5 |
| Toolbox, web (6) | quick links, translator, currency, weather, image search, calendar | P | B5 |
| Toolbox page | search, pin, hide, restore hidden, Capture shortcut, text-selection toolbar | P/M | B5 |
| Floating toolbar | memory ring with Boost, metrics, quick tools, dock on 4 edges, undock, opacity, always on top, pin expanded, hide, reset position, virtual desktops follow, global shortcut, editor with preview, reorder, import/export layout | M | B4 |
| Debloat Windows | categories, app catalog, search, detect, expert mode, presets import/export, review, restore point, apply, undo, drift check, history, log | P | B6 |
| Debloat Android | device list and info, health pre-check, ADB path, wireless pair/connect, user profile, package list and filters, protected packages, disable-or-uninstall, batch review, snapshots, restore, undo, import/export selection | P | B6 |
| Settings (11 groups) | Appearance (theme, reduce motion, Fahrenheit, tile choices), General, Performance (Smart boost threshold, temp behaviour, usage), Notifications (types, quiet hours, full-screen quiet), Toolbar, Cleanup (quarantine, retention, size, protected paths), Rules (test, threshold, reset), Privacy and data (diagnostics, export/import, clear logs and history), Features, Help, About; "Reset this section" on each | P | B1, B5 |
| About, Feedback | logo, name, email, versions, licences; problem report with local bundle | W (verify) | V |

### 5.2 Asked for, never finished in .NET (after 5.1 works)

| Feature | Notes | Batch |
|---|---|---|
| First-run chooser, fixed | show only built features; add `available` to `registry.rs` (it rejects unknown JSON fields) and hide `false` from chooser, search and Settings | B0 |
| Theme studio (theme, accent, density, font scale and window size already exist) | theme, accent, font size, density, icon style (3D or line), custom SVG icon pack (sanitised), import/export | B5 |
| Languages | English default, Urdu, Hindi, Sindhi first; then Arabic, Persian, Pashto, Punjabi; then Spanish, French, German, Portuguese, Russian, Chinese, Turkish; right-to-left; plain wording; machine drafts labelled until reviewed | B5 |
| Cleaner v2 | leftovers of removed apps, developer leftovers, similar photos, right-click menu cleaner, smart wizard, browser cleanup detail | B7 |
| System | services, scheduled tasks, DNS presets, privacy dashboard, pause updates (all reversible) | B7 |
| Process v2 | icons, grouping, insights | B7 |
| Organizer | favourites, modes, timeline, file organising | B7 |
| FPM self-update | signed, user-approved; key is yours | B7 |
| Command line | read-only scan and report first | B7 |
| Documents suite, local AI | large; separate plan after v2.0.0; keep hidden | later |

### 5.3 Outside projects (`reference/`, git-ignored)

Learn from them; never run their scripts. MIT-licensed debloat data enters FPM as reviewed data through a pull request; the download engine updates only through a signed release; Android list features stay FPM's own. `git ls-remote` on 2027-01-01 showed Win11Debloat and MisterDownloadManager have moved since 2026-12-21, so review both in B6.

## 6. Batches (tick in STATE.md)

| Batch | Work | Done when |
|---|---|---|
| B0 Setup | branch; STATE.md; apply `drop-in/`; copy `tools/`; fix hard-coded `#F5A300` in `ui/src/tokens.rs`, `ui/src/appearance.rs`, `settings/src/model.rs` and their tests; add new token names (`rail`, `accent_soft`, `accent_text`, `link`, `track`) to `core.js`; `available` flag | app builds; token check shows 0 differences |
| B1 Shell | kit, 7-item rail, top bar, per-page modules, Settings layout | every old page still opens |
| B2 Home | Home, Memory, Process, Health | Home matches `home-light.png` side by side |
| B3 Actions | wire `fpm-helper` into cleanup, restore points, startup, fixes, hosts, sandbox; recycle; leftovers clean; remaining page rows | no "unavailable" for something .NET did |
| B4 Windows | floating toolbar, pop-outs, Health and Deep cleanup windows, splash, onboarding, tour, dialogs, toast, tray, start with Windows | each opens, closes and keeps state |
| B5 Personal | 25 tools, Settings gaps, theme studio, languages | every tool launches or says why not |
| B6 Debloat | Windows and Android screens, reference review | dry run, apply, undo all work in tests |
| B7 New | section 5.2 rows, one at a time, default off | each has preview, confirm, undo |
| V Verify | section 7 | all boxes ticked |
| R Release | section 8 | |

## 7. Verification (after all coding)

1. `python -I tools/ui-parity.py --repo .`: every remaining line is fixed or written in `PORT_DIFFERENCES.md` with a reason you accept.
2. Screenshot each page in .NET and Rust at 1100x720, light and dark; put them side by side; fix differences.
3. For every feature: happy path, empty, error, cancel, off-in-Settings (invisible everywhere), on again.
4. Keyboard only; 200% scale; narrow window; one right-to-left language; reduce motion.
5. Full gate: fmt, clippy `-D warnings`, all tests, installer build.
6. Clean Windows machine or VM: install, run, uninstall.
7. Replace the hard-coded statuses in `generate-parity.py` with results from this checklist.

## 8. Release and repository (your actions are marked)

- **Check first:** your agent state still lists card V9-01b (history rewrite) as open, although `rust-port` is public and `v1.0.0` is published. Read the card and `docs/readiness/RELEASE_RUNBOOK.md` and decide; a rewrite now would change hashes under the existing tag, so it needs your approval.
- README still says the Rust UI toolkit is undecided and that there is no Rust installer; its Android FAQ mentions a platform-tools download. Correct both, and add real screenshots after B2.
- Version `2.0.0-alpha.2` after B4. **You** create the GitHub release and upload the `.exe` with its SHA-256; unsigned builds must say so.
- **You** set the description ("Free, open-source Windows PC manager: cleanup, boost, protection, tools. No ads.") and topics (`windows`, `pc-manager`, `cleaner`, `debloat`, `rust`, `tauri`, `open-source`).
- Merge `rust-port` into `main` only after wave V, by your decision.

## 9. Disk space and the two folders (your PC; I cannot reach it)

Your agent state records that on 2026-12-22 most of the space was build output (`rust/target` alone 57.7 GB) and that a first cleanup freed about 2.2 GB. The repo already has a safe tool. In PowerShell, inside the project folder:

```powershell
python tools/size-audit.py --root .                 # report only
python tools/size-audit.py --root . --clean --keep artifacts,installer-output        # dry run
python tools/size-audit.py --root . --clean --keep artifacts,installer-output --yes  # delete
```

Close FreeBuff and any running build first, so files are not locked. The next build is slow once because it starts from nothing.

To merge the second folder, copy it aside first and compare; no Microsoft PC Manager file may enter the repo.

## 10. Questions for you (defaults apply if you say nothing)

1. Branch: default `rust-ui` from `rust-port`. Say yes to pushing it; until then the agent commits locally.
2. Should the rail be the .NET 7 items (default) or all pages?
3. What are the full paths of your two project folders, and does either contain Microsoft PC Manager files?
