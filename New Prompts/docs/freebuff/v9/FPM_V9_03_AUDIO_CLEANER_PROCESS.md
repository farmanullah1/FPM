# FPM v9 — Audio Cleaner Process

> Agent file `FPM_V9_03_AUDIO_CLEANER_PROCESS.md` (git-ignored). Slice of `FPM_Master_Plan_v9.md`, which holds the full text. Start at `FPM_V9_00_START_HERE.md`. Laws, decisions and card order live there. Section numbers (§) refer to the full plan.

### Phase 2 — Audio Guard (new feature, **Off by default**)

**What your own Rust app already does** (read from its public page; treat as the spec baseline, **[VERIFY]** against the code in V9-10): ownership-tracked mute on `IAudioEndpointVolume` that restores only what it muted and never overwrites a newer manual change; disconnect debounce for brief Bluetooth flaps; earphone battery (overall/left/right/case + charging) via `cfgmgr32`, unknown never shown as 0 %; low-battery notifications with hysteresis; per-app mute via `IAudioSessionManager2`; `Ctrl+Alt+M` toggle; pause 15 min / 1 h / indefinitely; History with filters; multi-device priority fallback; tray icon that changes colour; single-instance guard; first-run wizard; JSON import/export; support bundle that redacts paths and device IDs. The Python app is **unread**; the owner's profile describes it as muting on low battery/battery power.

**Decision:** port the *design and logic* to C# (your code, MIT → GPL-compatible, credit in THIRD_PARTY_NOTICES). Do not embed the Rust binary.

**UI (Feature page "Audio Guard", in-app page with back arrow + Pop-out; reachable from palette, Toolbox and Settings → Features)**
1. **Status screen:** big state chip (Off · Watching · Muted by FPM · Paused), current default playback device, connection state, last event ("Earphones disconnected 14:02 — speakers muted").
2. **Battery card:** earphone battery % per part when Windows exposes it, "Unavailable — this headset does not report battery to Windows" otherwise; PC battery % + battery-saver state.
3. **Rules card** (§ rules below) with per-rule toggle and "Test now".
4. **Mode:** Whole system · Per app (pick from live audio sessions, remembered by exe path).
5. **Restore:** "Restore sound when earphones reconnect" (default on once the feature is enabled), "Restore after X seconds" optional.
6. **History:** every automatic action with reason, undo button for the last one.
7. **Settings:** auto-start at login, notifications on/off, pause options, hotkey (default `Ctrl+Alt+M`, rebindable, conflicts detected), safe-volume cap.
8. **Tray icon** (own `NotifyIcon` or toolbar-host tray): colour = state; menu: Open, Pause 15 min / 1 h / until restart, Mute/Unmute now, Quit. Tooltip ≤ 63 chars.

**Rules (declarative, in the central rule engine of Phase 7)**
| Rule | Default | Behaviour |
|---|---|---|
| Wireless earphones disconnected | On (once feature enabled) | After debounce (default 3 s) mute the *speaker* endpoint FPM would otherwise play through |
| Earphone battery ≤ N % (default 15) | Off | Notify; optional mute with hysteresis (+5 %) |
| PC on battery-saver | Off | Mute/limit volume; restore when saver ends |
| PC on battery ≤ N % | Off | Notify or mute |
| Schedule / quiet hours | Off | Time ranges + weekdays; overnight ranges supported |
| Lid closed / session locked | Off | Mute speakers while locked |
| Safe speaker cap | Off | Cap speaker volume when earphones leave (ownership-tracked; restores original) |
| Pause media on disconnect | Off | Send media-pause key; clearly labelled |
| Per-device volume memory | Off | Remember and re-apply volume per endpoint on reconnect |
| Meeting guard | Off | While a call app has an active capture session, never mute that app |

**Reliability and safety**
- **Ownership journal** (`%LOCALAPPDATA%\FPM\audio-guard\journal.json`): before FPM mutes, it records endpoint id, previous mute/volume, time, reason. Restore uses it; if the user changed it since, do nothing (L19).
- **Clean exit:** on app exit, `SessionEnding`, `ProcessExit`, helper unload and next-start crash recovery, restore everything in the journal that is still FPM-owned.
- **Auto-start:** HKCU Run value `FPM-AudioGuard` launching `FPM.exe --background`; created only when the user ticks it; removed on uninstall by the installer (verify `installer.iss` `[UninstallDelete]`/registry entries).
- **Notifications:** toast via the existing AUMID; no sound of its own; rate-limited.
- **Privacy:** no network, no telemetry; the IL-level no-network test (C10) covers the Audio assemblies.
- **Coexistence:** detect `Audio Guardian` / `audio-guardian.exe` running; show a one-line warning "Another audio guard is running" and do not double-act (Q-C).
- **Bluetooth battery:** only if Windows exposes it. If the agent cannot read it, ship "Unavailable" with the reason — no fake numbers.

**Files (verify names):** `PCManager.Core/Audio/*` (models, journal, rule facts) · `PCManager.Services/Audio/*` (device watcher with `IMMNotificationClient`, endpoint controller, session controller, battery reader, power watcher with `RegisterPowerSettingNotification`) · `PCManager.ViewModels/AudioGuard/*` · `PCManager/Views/AudioGuard*.xaml` · tests under `PCManager.Tests/AudioGuard/*` with fakes for every COM interface (no real audio device needed in CI).

**Tests:** debounce; ownership restore; "user changed it meanwhile → no restore"; schedule overnight range; per-app vs system; crash recovery from a journal fixture; rule hysteresis; no-network test; battery "Unavailable" path.

**Done when:** feature off by default and invisible-effect when off (no timers, no COM); on a real pair of wireless earphones the owner's matrix in §10 passes.

**Additional ideas included above and worth keeping:** meeting guard, safe volume cap, lock-screen mute, per-device volume memory, history with undo, hotkey, coexistence check.

---

### Phase 3 — Deep Cleaner v2 (orphans, wider scope, rule/score engine)

**Before → Now:** scanner covers known caches/temp/logs and tool leftovers (Antigravity, FreeBuff, Omnirush…) with SafetyGuard, quarantine, restore point and approved plans. No orphan detection exists. Windows/Program Files/ProgramData/app-data/package folders are **refused** by design (CHANGELOG).

**New scope tiers (L20)**
| Tier | Scope | Mechanism | Approval |
|---|---|---|---|
| 1 | Caches, temp, logs, crash dumps (existing) | existing typed actions | review + approve |
| 2 | **Orphaned user data** in `%APPDATA%`, `%LOCALAPPDATA%`, `%PROGRAMDATA%`, `Documents` dot-folders, user profile dot-folders | quarantine, not delete | review + approve; Keep-forever list |
| 3 | **Orphaned `Program Files` / `Program Files (x86)` folders** | elevated helper, typed `RemoveOrphanFolder`, quarantine move, typed confirmation phrase | review + approve + type the folder name |
| 4 | Windows components: Windows.old, update cache, dumps, component store | **sanctioned tools only**: DISM `/StartComponentCleanup`, `cleanmgr` profile, Storage Sense APIs; never raw delete | review + approve + restore point |
| R | Whole-drive scan ("show me where space went") | **read-only** analyser, no delete button on system paths | n/a |

**Orphan detection (deterministic, explainable)**
1. **Installed-app inventory** (cached for the scan): Uninstall keys (HKLM, HKLM WOW6432Node, HKCU), MSIX/Appx packages, App Paths, Start-menu shortcuts and their targets, services' image paths, scheduled tasks' actions, running processes, portable-app registry in FPM Settings ("I run this portable").
2. **Candidate folders:** each direct child of the scan roots above.
3. **Matching:** normalise names (lower-case, strip version/arch/`Inc`/`Ltd`), compare to publisher, display name, install location, exe name and known aliases (data file `Assets/rules/app-aliases.json`). Match = installed. No match = candidate orphan.
4. **Score** (0–100 "likely orphan"): +no inventory match, +no process/service/task referencing it, +last write older than N days, +no recent file access, +contents only cache/log/temp-like, −contains documents/saves/keys/databases/profiles, −recently modified, −signed by a vendor present in inventory, −matches the Keep-forever list. Output a **confidence band**: High / Medium / Low plus a plain-English evidence list ("No installed app named 'Foo'; no service or task refers to it; last modified 412 days ago; 38 MB, all `.log` and `.tmp`").
5. **Pre-selection policy (L17):** only High-confidence **and** low-risk content is pre-ticked. Medium/Low are listed unticked. User-data-like folders (saves, profiles, `.ssh`, `.aws`, `.gnupg`, browser profiles, password-manager data, game saves, `Documents`) are never pre-ticked and are excluded from Tier 2 unless the user opts in per folder.
6. **"AI" meaning:** rule/score engine from Phase 7. Optional local explainer (owner said yes, §21.3) is off by default, loopback only, metadata only.

**Safety additions**
- **Dry run** button: shows exactly what the plan would do, writes nothing.
- **Quarantine first** for Tiers 2–3, with retention (default 30 days, configurable) and one-click restore; permanent delete only from the quarantine screen.
- **Restore point** before Tier 3/4 (already in engine; verify it triggers).
- **Authenticode check:** for any executable inside a candidate folder, show signature and publisher; a signed executable of a *currently installed* publisher blocks pre-selection.
- Skip: reparse points, hard links to outside the root, cloud placeholders (OneDrive online-only), files in use, protected folders, FPM's own data, Microsoft PC Manager.
- **Keep forever** list and a **Rule editor** (view/disable rules, edit thresholds, "test run" shows which items the rule would match; cannot add a rule that targets protected paths).
- **Command parser** keeps `proceed` / `only 1,2` / `keep 1,2`; "Delete selected" stays the primary path.
- **Undo:** every quarantine move is reversible until retention expires; log entries carry bytes, path hash, rule id, score.

**UX (Deep cleanup window)**
- Header: "Scan scope" segmented control (Quick · Apps & leftovers · Deep (Program Files) · Windows components · Disk map). Tier 3/4 are hidden until enabled in Settings → Features → "Advanced cleanup" (default Off, L13 style).
- Results grouped by **Reason** (Caches · Leftovers of uninstalled apps · Old logs · Large unused files · Windows components) with size, confidence chip, a "Why?" evidence drawer, and a risk dot.
- Sticky summary bar: selected size, items, "Review plan", "Dry run".
- Empty/Unavailable states explain why (e.g. "Program Files scan needs administrator — open Helper").
- Sort by size / confidence / age; search; filter by confidence.
- Progress is streamed; cancel is instant and safe.

**Files:** `PCManager.Services/Cleanup/Orphans/*` (`InstalledAppInventory`, `OrphanCandidateFinder`, `OrphanScorer`, `AliasCatalog`) · rule JSON · helper typed command `RemoveOrphanFolder` (closed set, path allow-list under Program Files, validator refuses anything else) · view-models and XAML for the new scope control and evidence drawer.

**Tests:** inventory from fixtures; Uninstall WOW6432/HKCU; MSIX match; false-positive guards (folder named like an installed app's publisher); user-data exclusions; reparse/hard-link skip; helper validator refusing `C:\Windows\System32`, drive roots, `..` traversal; quarantine + restore round trip; dry-run writes nothing.

**Done when:** a seeded test profile with 5 fake orphans, 3 live apps' folders and 2 user-data folders yields exactly the 5 orphans as High, none of the others pre-ticked, and the whole flow (scan → review → approve → quarantine → verify → log → undo) passes.

---

### Phase 4 — Process page v2

**Before → Now:** in-app page with "End these apps if needed", rows of name + memory + End (per the reference structure). Duplicate names disambiguated by PID. No icons, little detail.

**Design**
1. **Icons everywhere:** resolve by `SHGetFileInfo`/`ExtractIconEx` from the executable path, MSIX package logo for Store apps, in a small LRU cache (disk cache in `%LOCALAPPDATA%\FPM\cache\icons`), Icon3D fallback for system/protected processes. Never block the UI thread; load off-thread and swap in.
2. **Group by app** (Chrome's 30 processes → one row "Chrome · 31 processes · 1.8 GB"), expandable to child processes; "Group by" toggle (App · Publisher · Flat).
3. **Detail drawer** per process/app: path, publisher + signature status (verified/unsigned/invalid), command line (redacted option), start time and uptime, user, parent process, CPU %, working set, private bytes, peak working set, threads, handles, I/O read/write rate, per-process GPU engine counters if available (else "Unavailable — GPU counters not exposed"), network connections count (read-only, local), 60-second memory/CPU sparkline.
4. **Insights (rule-based, from Phase 7):** "Memory grew 400 MB in 10 min (possible leak)", "Runs from Temp/AppData", "Unsigned and starts with Windows", "Duplicate instances", "Idle for hours but using 800 MB", "Background app also in Startup". Each insight has a reason and an action that goes through approval (End, Open location, Disable startup, Eco mode).
5. **Actions:** End (with unsaved-work warning and a protected-process block), **End group**, **Eco mode** (EcoQoS via `SetProcessInformation` ProcessPowerThrottling; reversible; shown as a leaf badge), lower priority (typed, reversible), open file location, copy path, search the name online **only on user click and opening the browser — no in-app network**.
6. **Controls:** column chooser, sort, filter chips (High memory · High CPU · Not signed · Background · FPM), search, pause refresh, refresh rate (1/2/5 s), "Only mine" vs "All users (needs helper)".
7. **Export:** CSV/JSON with paths and command lines **redacted by default**; toggle to include.
8. Protected-process list unchanged and stronger: never offer End for Windows critical processes, Microsoft PC Manager, FPM, security software.

**Scrolling:** virtualised list; wheel events pass to the parent at the ends; keyboard Up/Down/PageUp/PageDown/Home/End; selection stays stable while refresh reorders (sort-lock while the pointer is over a row).

**Tests:** grouping; icon cache eviction; protected-process refusal; insight rules with synthetic series; EcoQoS call wrapped behind an interface with fake; redaction.

**Done when:** at 360 and 1280 widths the page shows real icons for ≥ 95 % of user processes on the owner's PC, grouping works, no UI stall (> 100 ms) during refresh in the perf trace.

---

## 16. More cleanup features (extends Phase 3; every item obeys L17/L20 and the approved-plan path)

| # | Feature | Notes |
|---|---|---|
| CL1 | **Browser caches** (Chrome, Edge, Firefox, Brave, Opera) | cache/code-cache/GPU-cache only; never cookies, passwords, history, extensions, sessions unless the user opts into a separate "Privacy" group |
| CL2 | **Electron app caches** (Discord, Slack, Teams, VS Code, Spotify, Steam web) | `Cache`, `Code Cache`, `GPUCache` folders; rule-based by structure, not by name list alone |
| CL3 | **Developer junk** | npm/pnpm/yarn, pip, NuGet, Gradle, Maven, cargo caches; stale `node_modules`, `bin`/`obj` of projects untouched for N days (shown per project with last-modified and "rebuildable: yes"); Docker is **read-only report** unless a typed `docker` command is added and approved |
| CL4 | **Game launcher caches** | shader caches, launcher web caches; never saves or game files |
| CL5 | **Installers left in Downloads** | `.exe/.msi/.zip` older than N days, review-only, grouped; never auto-ticked |
| CL6 | **Duplicate finder** | size → partial hash → full hash; keeps newest or user-chosen; moves to quarantine |
| CL7 | **Large and old files** | sorted treemap list; review-only; excluded folders list |
| CL8 | **Empty folders and broken shortcuts** | broken `.lnk` targets; empty-folder tree |
| CL9 | **Windows leftovers (Tier 4)** | Delivery Optimization cache, Windows Error Reporting, thumbnail cache, upgrade logs, `Windows.old` via sanctioned tools; read-only previews first |
| CL10 | **Recycle Bin** | official shell API with size preview |
| CL11 | **Uninstall + leftovers** | after the user uninstalls an app (watch Uninstall-key changes), FPM offers a leftovers scan scoped to that app's name/publisher |
| CL12 | **Cleanup profiles** | Quick · Developer · Gamer · Deep; each is just a set of enabled rules |
| CL13 | **Space timeline** | local history of free space per drive; rule "C: lost 8 GB in 24 h — see what grew" |
| CL14 | **Cleaning report** | per run: bytes freed, items, rules, undo link; exportable, no personal paths unless chosen |
| CL15 | **Privacy files (file-based only)** | Recent Items shortcut files, thumbnail cache. **Not** registry MRU/jump-list edits — that conflicts with law "no registry cleaners" |

**Local "learning" (AI-style, still L17):** a small per-user scoring layer that adjusts rule confidence from your own decisions (you restore from quarantine → the rule's confidence for that pattern drops; you always approve a pattern → it rises, capped). Weights are stored locally, visible in Settings → Rules, resettable, and can never override SafetyGuard or pre-select a user-data folder. An optional local-LLM explainer stays off unless Q-F is "yes": localhost only, file metadata only (never file contents), no write ability.

## 22. More cleanup features (new, beyond CL1–CL15)

| # | Feature | Notes and safety |
|---|---|---|
| CL16 | **Clean-as-you-go watcher** (opt-in) | When free space on a drive falls under a threshold, or an app is uninstalled, FPM shows one toast "N GB may be reclaimable — review". Never deletes alone (L16/L17). |
| CL17 | **Per-app storage view** | Total footprint per installed app (install folder + `AppData` + `ProgramData` + packages), sortable; "clean this app's caches only" button uses the same approved-plan path. |
| CL18 | **Large cache outliers** | Rule: any single cache folder > N GB or growing > X GB/week is surfaced with its owner app and a "Why?" drawer. |
| CL19 | **Old log and crash-dump sweeper** | `*.log`, `*.dmp`, WER archives older than N days in user-writable locations; keeps the newest M per app so debugging is still possible. |
| CL20 | **Temp-extract and installer-cache leftovers** | `%TEMP%` unpack folders (`7z*`, `IXP*`, `nsw*`, `_MEI*`) not in use; PyInstaller `_MEI*` only when no live process holds them. |
| CL21 | **Image/thumbnail/preview caches** | Explorer thumbnail DB, Photos/Gallery app cache via sanctioned paths; rebuildable. |
| CL22 | **Mail/chat attachment caches** (opt-in, per app) | Outlook/Teams/Discord/Telegram/WhatsApp-desktop media caches; shown **per app with a warning that re-download may need the network**; never mail stores (`.pst/.ost`) or message databases. |
| CL23 | **Similar-image and burst-photo finder** | Perceptual hash, review-only side-by-side, keeps best by size/date; everything to quarantine. Photos never leave the PC. |
| CL24 | **Old screenshots and screen recordings** | Age/size rules over `Pictures\Screenshots`, `Videos\Captures`; review-only. |
| CL25 | **Stale downloads by type** | Rule groups by type/age/size, e.g. "ISO files 4 GB, 120 days old". Never auto-ticked. |
| CL26 | **Package cache details** | winget/Chocolatey/Scoop caches listed with exact paths; Scoop/Choco removal only through their own commands, shown before running, never raw delete of installed apps. |
| CL27 | **Virtual-disk / WSL / Docker report (read-only)** | Sizes of `ext4.vhdx`, Docker data, VMs; FPM never touches them, only explains how to compact them with the owner's own tools. |
| CL28 | **System Restore / shadow-copy usage** | Read-only size report; reducing it is a typed, approved action through the OS tool with a restore-point warning. |
| CL29 | **Cleanup simulator** | "What if" view: tick rules and see projected space and risk before scanning deeply; fed from the last scan's stats. |
| CL30 | **Safety report after every run** | One page: what was removed (counts, bytes, rule ids), what was skipped and why, where the quarantine copy is, how to undo; exportable, paths redacted by default. |
| CL31 | **Allow/deny lists with expiry** | "Keep forever", "Ignore for 30 days", "Never scan this folder"; shown in one editor with the rule that matched. |
| CL32 | **Cleaner self-test** | A button that runs the engine against a built-in synthetic folder tree (created in a temp dir, deleted after) and shows pass/fail — real code, no fake results for the user's PC. |
