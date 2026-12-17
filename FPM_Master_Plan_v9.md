# FPM Master Plan v9 — Hygiene, Audio Guard, Smarter Cleaner, Deeper Process, About, and Polish

> Supersedes `FPM_Master_Plan_v8.2.md` for **new work only**. Every V8 card already marked DONE in `AGENT_STATE.md`
> stays done. Where v9 and v8.2 disagree, **v9 wins**. Laws L1–L15 (v7/v8) stay in force; v9 adds L16–L20, v9.3 adds L21–L25, v9.4 adds L26–L29.
> Place this file at the repo root (git-ignored, like the other `FPM_Master_Plan_*.md`) and point `AGENTS.md` at it.
>
> **Status banner (2026-12-11 audit):** this file grew by addenda (v9.1–v9.4). **Execution order is §42 only.** Owner decisions are §21 and §41.
> Stale text in §0–§11 has been corrected in place; where an older table (§7, §19, §27, §35) lists a card, the per-card file in
> `docs/freebuff/v9/cards/` is the instruction the agent follows. For FreeBuff, prefer the split files in `docs/freebuff/v9/` (start at `FPM_V9_00_START_HERE.md`).

Author's note on grounding: this plan is built from `AGENT_STATE.md`, `PHASE2_PLAN.md`, `CHANGELOG.md`, `PROGRESS_LOG.md`,
`FPM_Master_Plan_v8.2.md`, `AGENTS.md`, the owner's GitHub profile `README.md`, the owner's logo image, and the public
page of `github.com/farmanullah1/audio-auto-mute-rust`. **Not read:** `github.com/farmanullah1/audio-auto-mute-Python`
(the page fetch was rate-limited twice; the limit is the fetch service's, not the site's) and the repository itself
(never seen). Items that depend on those are marked **[VERIFY]**. Card V9-00 makes the agent confirm them.

---

## 0. How to use this file

One card per session. Never start a card until the previous one is green and committed.

### 0.1 Order of work (read this first)

1. **The repo is already on GitHub (owner statement, 2026-12-10) and the first push probably included the Microsoft installer** (blob `b2b6cc9…`, commits `91c5f14`, `6d211f3`; AR-27/AR-28). First card: **V9-00a** (check the remote). The history rewrite is **approved** (§21), the agent never pushes; the owner force-pushes after verification.
2. Next: **.NET 10 retarget** (V9-49), hygiene, rule engine, helper threat model, then **v1.0.0** (owner tags; debloat labelled Experimental).
3. Then v1.1.0 → v1.6 in the order and release plan of **§42**. Phase numbers 1–10 below describe *what*; §42 says *when*.

### 0.2 Paste-ready session prompts

**A — Start a card**
```
Read AGENTS.md, then docs/freebuff/v9/FPM_V9_00_START_HERE.md and ONLY the card file docs/freebuff/v9/cards/<ID>.md plus the sections it names (full text: FPM_Master_Plan_v9.md).
Then AGENT_STATE.md and docs/readiness/skills/*.md. Work on this single card. Rules: never invent paths, APIs,
package versions or file contents — open the file first. 0 warnings / 0 errors, tests green, lint ratchet not raised,
Light and Dark, 360/460/640/1280, reduced motion, keyboard + automation names. No stubs, no TODO, no sample data:
unavailable data says "Unavailable" and why. Do not push, tag, sign, or rewrite git history without my explicit
confirmation. Finish with: evidence in PROGRESS_LOG (including what was NOT checked), CHANGELOG, AGENT_STATE, one
conventional commit. Start by telling me in one sentence what you are about to do.
```

**B — Resume** `Resume from AGENT_STATE.md. Re-run the last build and test, report the numbers, then continue the current card file in docs/freebuff/v9/cards/.`

**C — Evidence only** `Do not change code. Run the gates, capture the screenshots the card lists (Light and Dark, 360/460/640/1280), and write the evidence into PROGRESS_LOG. List what you could not check.`

**D — Screenshot comparison** `Compare FPM screenshots with reference/screenshots/ side by side for structure and spacing only. Never copy Microsoft text, icons or art. List differences as cards, do not fix in this session.`

### 0.3 Per-card template
Every card in §7 follows: **ID · Goal · Before → Now · Files (verify by opening) · Steps · Tests · Evidence · Done when.**
The agent must open each named file before editing it. A path in this plan that does not exist is a signal to search,
not to create a parallel structure.

---

## 1. Snapshot (from your state files, 2026-12-10)

| Area | Status |
|---|---|
| Build / tests | 0 warnings, 0 errors; 838/838 tests; strict XAML lint 0/0; i18n 79 / 1,049 / 0 |
| Release pipeline | `build-installer.ps1 -Portable` exit 0 → setup 52 MB, portable zip 73 MB, `sbom.cdx.json`, `SHA256SUMS.txt`; `release.yml` + `codeql.yml` exist; at the time of the state files **nothing was pushed**; the owner has since pushed to `github.com/farmanullah1/FPM` (live state unverified, V9-00a) |
| Framework | WPF on **.NET 8, which went out of support on 2026-11-10**; retarget to .NET 10 in V9-49 (§38) |
| V8 cards | all closed except V8-23 (owner-gated v1.0.0) |
| Open items | AR-27/28 history blob · AR-35 signing · AR-36 `/ALLUSERS` · AR-38 coexistence · AR-41 CodeQL · AR-43 helper replay · D-043 CPU temperature · live debloat apply never run · Android device actions never run · V8-21b human-blocked (Narrator/NVDA, DPI 150/200 %) · V8-06d optional illustration |
| Not present in the repo today | orphan-file detection · About/author section · process icons (no evidence in logs) · Audio Guard · a central rules engine |
| Window chrome | `FpmWindow` answers `WM_NCHITTEST → HTMAXBUTTON`; verified by UI Automation only. **Snap Layouts flyout never visually proven.** |
| Machine facts | Audio Guardian (your Rust app) is installed on your PC (its `_is1` key was seen in PROGRESS_LOG). FPM Audio Guard must coexist with it (§Phase 2). |

---

## 2. Laws

L1–L15 unchanged (see v8.2 §2 and `AGENTS.md` non-negotiables). New here: L16–L20. Later: L21–L25 (§31, documents), L26–L29 (§39.3, downloads/network). Full list in `FPM_V9_00_START_HERE.md`.

- **L16 Automation is opt-in and reversible.** Audio Guard, scheduled cleaning and any rule that acts (not just advises) default **Off**, show what they did in a history list, and can be undone or paused.
- **L17 Rules and "AI" advise; they never approve.** The scoring/rule engine may rank, explain and pre-select *low-risk* items. Deleting still requires the approved-plan path and `SafetyGuard` has the final veto. No model, local or cloud, can widen what SafetyGuard allows.
- **L18 No Microsoft or unlicensed third-party material in the repo or the app.** No Microsoft installer, screenshot, icon, string, sound or trademark; no copied code. Every non-original asset (icon glyph source, font, sound, image) is listed in `docs/legal/ASSET_PROVENANCE.md` with source, licence and attribution. Reference screenshots stay in git-ignored `reference/screenshots/`.
- **L19 FPM restores only what FPM changed.** Audio state is restored only for endpoints/sessions FPM muted itself, and never overwrites a newer manual change.
- **L20 Deletion scope tiers.** Cleaner reach is tiered (§Phase 3). Tier 4 (Windows) is done only through Windows' own sanctioned tools. **Never raw-delete** `System32`, `WinSxS`, `Windows\Installer`, `SoftwareDistribution` internals, the registry hives, or Microsoft PC Manager.

---

## 3. Corrections

| # | Item | Fix |
|---|---|---|
| C1 | v8.2 §17.4 `AppUrl` pointed at `…/Farmanullah-PC-Manager` | The real remote is **`github.com/farmanullah1/FPM`**. The agent already fixed the code; correct the plan text and check `README.md`, `installer.iss`, `release.yml`, `CHANGELOG.md` for stale URLs. |
| C2 | History blob | `Microsoft PC Manager Installer.exe` must be removed from **all** history (Phase 1 card V9-01). |
| C3 | Maximize hover | v8.2 W1 only proved `HTMAXBUTTON` via UIA. Phase 8 proves or replaces it. |
| C4 | Profile README | Your GitHub profile lists FPM as "memory boost, disk cleanup, process and startup manager". Update the line (V9-23). |
| C5 | "AI" in the cleaner | Delivered as an explainable rule/score engine (L17), not a cloud model. A local LLM explainer is optional, off by default, localhost only, metadata only. |
| C6 | "Delete from Windows / Program Files" | Delivered through scope tiers (L20), not raw deletion. |
| C7 | Label policy | Neutral names only. Rename Microsoft-flavoured labels found in V9-02 (e.g. "Circle to Act" → "Capture & Act" — **decided**, Q-H closed; "Edge Quick Links", "Bing translator"). |
| C9 | Maximize hover vs native Snap Layouts | **They cannot both own the button.** Returning `HTMAXBUTTON` makes Windows handle hover (native flyout) and WPF never sees the pointer; an FPM flyout needs WPF mouse events. So: *FPM-flyout mode* must **not** return `HTMAXBUTTON` (handle `WM_NCHITTEST → HTCLIENT` on the button, click via WPF); *native mode* returns `HTMAXBUTTON` and handles `WM_NCLBUTTONUP`. The setting switches both. Phase 8a card must implement exactly this. |
| C10 | No-network test was too weak | Scanning referenced *namespaces* misses `HttpClient` via other assemblies, raw sockets and P/Invoke (`ws2_32`, `wininet`, `winhttp`). The test must scan IL member references and `DllImport` names against a deny-list and the allow-list file `docs/legal/NETWORK_ALLOWLIST.md` (L26). |
| C11 | Stale v9 statements | "Do not push until answered", "nothing pushed", "v1.1.0 contains Phases 2–10", "no network code", "explainer out of scope" were superseded by §21, §38–§42 and are corrected in place. |
| C8 | Quarantine of the audit trail | `REA_REFERENCE_AUDIT.md`, `/rea/`, `reference/**` are never committed; V9-01 verifies `.gitignore` really excludes them. |

---

## 4. Binding decisions

1. Window default 460×680, rail 64 DIP, System theme default (unchanged).
2. New runtime dependency allowed **only** if licence is MIT/BSD/Apache and listed in the SBOM and ASSET_PROVENANCE: **NAudio** (MIT) for Core Audio. If the agent prefers raw COM interop for fewer dependencies, that is acceptable; decide in V9-10 and record why.
3. Network use is limited by the allow-list law **L26** (§39.3): Downloads engine, manual update actions and the optional loopback AI helper only. Audio Guard, rules engine, process page, cleaner, organizer and documents stay network-free; the IL-level test in C10 enforces it.
4. Audio Guard is a feature inside FPM, not a second product. It reuses the `--toolbar-only` host pattern for a `--background` tray mode.
5. Rule data is declarative JSON shipped with the app (`Assets/rules/*.json`), user overrides in `%LOCALAPPDATA%\FPM\rules\`. Nothing downloads rules.
6. Author info lives in one file, `AuthorInfo.cs` (Core). The email is **not** shown in the app unless you confirm (Q-B).
7. Release channel: v1.0.0 (.NET 10 baseline) then v1.1.0 → v1.6 per §42.

---

## 5. Questions for the owner (original list — **all closed by §21; open ones are in §41**)

| ID | Question | Default if unanswered |
|---|---|---|
| Q-A | Approve rewriting git history with `git filter-repo` to remove the Microsoft installer blob? (destructive; makes a backup clone first) | *Closed:* approved (§21) |
| Q-B | May your email appear in the app's About page and README? | No; link only portfolio, LinkedIn, GitHub |
| Q-C | Should Audio Guard replace your separate Audio Guardian app, or coexist? | Coexist; detect and warn if both run |
| Q-D | Keep GPL-3.0-or-later for FPM? (Your audio repo is MIT; MIT code can be ported into GPL, not the reverse.) | Keep GPL-3.0-or-later |
| Q-H | Final name for the "Circle to Act" tool | "Capture & Act" |
| Q-E | Are `audio-auto-mute-rust` / `audio-auto-mute-Python` allowed to be copied into `reference/` (read-only, git-ignored)? | Yes, they are your own code |
| Q-F | Do you want a local-LLM explainer in Deep Cleaner at all? | No (rules only) |

---
## 6. Phases

### Phase 1 — Organization, repo hygiene, GitHub readiness

**Goal:** nearly all source on GitHub for recovery and version control; nothing copyrighted, secret, personal or generated.

**Before → Now**
- Before: `.gitignore` audited in V8 (§19.3), but history still holds a Microsoft installer; tracked/ignored status of agent docs, REA output and reference folders has never been proven against `git ls-files`.
- Now: a verified, documented split — **tracked** (all source, tests, tools, installer script, docs for contributors, CI), **ignored** (build output, installer output, reference, agent-only files, local data), with a script that proves it.

**Design**
1. `tools/repo-audit.ps1` (new, read-only). Prints: tracked files > 5 MB; tracked binaries (`.exe .dll .msi .zip .pdb .nupkg`); tracked files matching secret patterns; tracked files whose path or first 200 lines contain `Microsoft`/`Windows` trademarks in marketing context; anything under `reference/`, `rea/`, `installer-output/`, `bin/`, `obj/`; tracked images (each must be listed in ASSET_PROVENANCE). Exit 1 on any finding outside an allow-list file `tools/repo-audit.allow.json`.
2. `.gitignore` rewritten in labelled sections: build output · IDE · installer output · agent-only (`AGENT_STATE.md`, `FPM_Master_Plan_*.md`, `docs/freebuff/`) · reference (`reference/`) · REA output · screenshots from reference app · local data/logs · secrets (`*.pfx`, `*.snk`, `.env*`, `*.key`). Do **not** ignore source, tests, `docs/`, `tools/`, `installer.iss`, `build-installer.ps1`, `.github/`.
3. Repo layout audit: confirm the real tree first, then only move what is clearly misplaced. Target shape (adapt names to what exists):
   - `app/` (solution + six projects) · `tools/` (scripts + IconGen) · `docs/` (`readiness/`, `legal/`, `dev/`, `images/` for **own** screenshots only) · `installer.iss`, `build-installer.ps1` at root · `.github/workflows/` · `LICENSE`, `README.md`, `CHANGELOG.md`, `SECURITY.md`, `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md`.
   - Files ≤ 400 lines (existing law); split the offenders found by the audit script.
4. `docs/legal/ASSET_PROVENANCE.md` — one row per non-original asset: path, source, licence, attribution, date checked. Includes: icon glyph sources used by IconGen, fonts, sounds, third-party NuGet packages (mirrors `sbom.cdx.json`).
5. Microsoft-material audit: search `docs/`, `docs/dev/POPUP_SPECS.md`, `docs/images`, README, strings (`Strings*.resx`), XAML and C# for Microsoft logos, quoted marketing sentences, screenshots, product art, and trademarks used as FPM branding. Allowed: the factual compatibility sentence "FPM is not affiliated with Microsoft" and nominative references in `AGENTS.md` (git-ignored anyway). Fix or remove everything else.
6. History purge (needs Q-A approval): make a full backup clone, run `git filter-repo --path "<path of Microsoft PC Manager Installer.exe>" --invert-paths` (path from `git log --all --name-only`), re-run `git count-objects -vH`, expire reflog, `git gc --prune=now --aggressive`, then re-run the audit. Never force-push; the owner pushes.
7. Recovery: a documented `docs/dev/RECOVERY.md` — clone, restore tools, build, restore user data from `%LOCALAPPDATA%\FPM` (user data is **not** in git by design).
8. gitleaks: add `.gitleaks.toml` and a CI job (AR-27); until gitleaks exists locally, `repo-audit.ps1` runs a regex fallback and says so.

**Safety:** audit scripts are read-only. History rewrite only after Q-A. Never print a secret value; print path + pattern name.

**Tests:** a Pester or xUnit test that runs the audit against a fixture repo with one planted fake secret and one planted `.exe`; both are caught.

**Done when:** `repo-audit.ps1` exits 0; `git rev-list --objects --all` shows no Microsoft installer; ASSET_PROVENANCE covers every tracked image/font; a fresh clone builds with the documented commands.

---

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

### Phase 5 — About page + author branding

**Design**
- Settings → **About** page (and palette route "About FPM"), two cards:
  1. **About FPM:** version, build date, commit, licence (GPL-3.0-or-later), "Not affiliated with Microsoft", links: Source (`github.com/farmanullah1/FPM`), Report an issue, Third-party notices, Privacy ("FPM sends no telemetry"), Check for updates (opens release page; no in-app network).
  2. **About the author:** logo, **Farmanullah A.**, "Software Engineer · .NET, React.js & Docker", short bio (owner supplies the text, Q-B-like; until supplied, the agent writes a neutral two-line placeholder-free sentence from the profile README facts: Karachi, builds Windows and web apps), buttons: Portfolio `farmanullah1.github.io/My-Portfolio`, LinkedIn `linkedin.com/in/farmanullah-ansari`, GitHub `github.com/farmanullah1`. Email only if Q-B is yes. Links open in the default browser, never in-app.
- **Logo:** the owner's image (`FARMANULLAH A. — SOFTWARE ENGINEER`, circuit-style "FA" on white). Store the original at `app/PCManager/Assets/Brand/author-logo.png` and ASSET_PROVENANCE row "Original, owner-made, © owner". The background is white, so in Dark theme show it on a rounded light badge; provide a 2× version; also use it in the README footer (not as the FPM app logo).
- `AuthorInfo.cs` (Core) is the single source for name, title, URLs; the XAML binds to it. Strings go through resx (i18n lint stays 0).
- Splash screen and installer are **not** changed to author branding; FPM keeps its own emblem.
- Keyboard + automation names on every link; focus order logical.

**Tests:** AuthorInfo URLs well-formed `https`; About page has no empty field; logo present at both DPIs.

**Done when:** page renders in Light/Dark at 360/460/640/1280 with real screenshots in PROGRESS_LOG.

---
### Phase 6 — Debloat UX (Windows + Android)

**Before → Now:** both debloat features exist (Win11Debloat port, UAD port), off by default, hidden until Settings → Features; live apply and Android device actions have **never been run**.

**UX changes**
1. **Three-step flow:** *Choose* → *Review* → *Apply*, with a persistent stepper. Nothing applies before the Review step.
2. **Presets:** Minimal · Recommended · Privacy · Gaming · Custom, each showing a count and a "What changes" diff. Default selection: none.
3. **Each tweak card:** plain title, one-line effect, risk dot (Safe / Caution / Advanced), "Reversible: yes/no/partly", current state read from the system ("Currently: Enabled"), and a "Why?" drawer.
4. **Search + filter** (category, risk, changed-by-FPM), keyboard-navigable list, no horizontal scroll at 360.
5. **Safety bar:** restore point + export "undo script" **as data FPM understands** (not a downloaded script), automatic before Apply; result table per tweak (Applied / Skipped / Failed + reason); one-click "Undo this run".
6. **Android:** device card (model, Android version, authorised state), package list with UAD-derived categories and the *Recommended / Advanced / Expert / Unsafe* ladder; Unsafe is hidden, protected packages unselectable; uninstall = `pm uninstall -k --user 0` only (never factory-reset style actions); "Disable" offered before "Uninstall"; a backup list of removed packages for re-install.
7. **Empty states:** "No ADB found — FPM does not bundle platform-tools. Install them yourself and pick the folder." (existing law).
8. **First enable:** a one-time explanation sheet (what it does, how to undo, "I understand" checkbox).

**Rule engine hook:** the "Recommended" preset and the risk dots come from rule JSON, so you can adjust without code.

**Tests:** preset resolution; risk filters; apply-plan builder refuses unknown tweak ids; undo plan round trip against a fake registry; Android package ladder; protected packages refused. **Live apply stays an owner-run test (§10).**

**Done when:** screenshots for all three steps at 4 widths × 2 themes; no tweak applies without passing Review.

---

### Phase 7 — App-wide: central rule engine, scrolling, polish

#### 7a. Central rule engine (the "rule-based system wherever needed")
- **Model:** `Fact` (named, typed, time-stamped value: `ram.used.pct`, `disk.c.free.gb`, `startup.count`, `proc.<id>.mem.delta10m`, `battery.pct`, `audio.device.connected`…) → `Rule` (id, scope, condition tree, severity, cooldown, enabled, thresholds, `Explain` template) → `Outcome` (`Insight` | `SuggestedAction` | `AutoAction` for opt-in automations only).
- **Evaluators:** pure functions over a fact snapshot; no I/O inside rules; deterministic; unit-testable with synthetic facts.
- **Data:** `Assets/rules/*.json` (shipped, read-only) + `%LOCALAPPDATA%\FPM\rules\overrides.json` (user thresholds/enable). A schema file validates both at start; a bad override is ignored with a visible warning.
- **Consumers:** Home tips, Health check, Process insights, Storage, Startup, Memory/Boost, Cleaner scoring, Debloat presets, Audio Guard, Toolbar threshold pulses.
- **UI:** Settings → **Rules** page: list by scope, toggle, edit threshold, "Why did this fire?" (shows the facts and the condition), "Test now", reset to default. No rule can raise a SafetyGuard limit (L17).
- **Honest labelling:** insights say "Rule: …". Do not call it AI unless a model is actually used.

#### 7b. Scrolling audit (every page)
Checklist, per `ScrollViewer`/list: mouse wheel works with the pointer over any child (use a shared `ScrollHelper` attached behaviour to forward wheel to the nearest scroller); at the end of an inner list wheel passes to the outer scroller; touchpad/precision and touch panning (`PanningMode`); keyboard scroll; no horizontal scroll at 360; consistent slim scrollbar style (token), auto-hide, hit-target ≥ 12 DIP on hover; virtualisation for lists > 100; scroll position preserved on back-navigation; scroll-into-view on keyboard focus; correct at 125/150/200 % DPI (owner-blocked verification, V8-21b). Output: `docs/readiness/SCROLL_AUDIT.md` table of every scrollable region with pass/fail.

#### 7c. Fix-ups of v8.2 and previously "done" items
Re-verify rather than trust: Snap Layouts (Phase 8), rocket Boost animation timing with reduced motion, theme switching without flash, splash on slow disks, Pop-out windows remembering size per monitor, toolbar surviving app close, virtual-desktop following, tray icon DPI, Settings → Features gating. Each item gets a one-line PASS/FAIL in PROGRESS_LOG with evidence; FAIL becomes a card.

#### 7d. More improvements worth shipping (pick by value; each is its own small card)
1. **Command palette** (Ctrl+K) across every feature and setting, incl. all Toolbox tools (also satisfies L11).
2. **Undo center:** one page listing every FPM action (cleaner, debloat, startup, audio, eco mode) with Undo where reversible.
3. **Scheduled safe checks:** weekly *scan-only* reminder (never auto-delete); opt-in.
4. **Disk map** (treemap) for Tier R.
5. **Battery health** page (design capacity vs full-charge capacity from `powercfg /batteryreport` parsed locally, laptop only).
6. **Startup impact** estimate from the Windows boot trace when available; otherwise "Unavailable".
7. **Export/import settings** (JSON, no personal data, schema-checked).
8. **Diagnostics bundle** with redaction (paths, device IDs, usernames) — mirrors your Rust app.
9. **Accessibility:** Narrator names for every new control; high-contrast theme check; text scaling 150 %.
10. **Localisation-ready:** every new string in resx; i18n lint must stay at 0 missing.
11. **Performance budget:** idle CPU < 1 %, idle RAM < 150 MB with Audio Guard off, < 170 MB on; measured and logged.

---

### Phase 8 — Toolbar and window controls

#### 8a. Maximize hover flyout (your requirement: "hover Maximize → multiple size options")
- **Verify first:** on Windows 11, hover the custom maximize button for ≥ 600 ms. Native Snap Layouts only appears if `WM_NCHITTEST` returns `HTMAXBUTTON` for the button rect **and** the button is hit-test-transparent to WPF. The log only proves the message, not the flyout. Capture a screenshot or screen recording; record the result.
- **Default behaviour (decision):** an **FPM size flyout** on hover (300 ms intent delay, 150 ms close grace, no flicker when moving from button to flyout):
  | Preset | Size |
  |---|---|
  | Mini | 360 × 520 |
  | Standard (default) | 460 × 680 |
  | Wide | 640 × 720 |
  | Desktop | 1280 × 800 |
  | Maximize / Restore | system |
  | Snap layouts… | sends `Win+Z` so Windows 11 opens its own picker |
- **Setting:** Settings → General → "Maximize hover shows: FPM sizes | Windows Snap Layouts". On Windows 10, always FPM sizes.
- Presets clamp to the monitor work area and DPI, keep the window on the same monitor, animate resize 160 ms (instant under reduced motion), and remember the last preset per page type.
- Flyout is keyboard reachable (focus the maximize button, Down arrow opens), has automation names, and works in Light/Dark.

#### 8b. Show toolbar improvements
- **Motion:** drag-lift (shadow grows, slight scale 1.02), magnetic snap to edges with a short overshoot, tuck/auto-hide to a 6 DIP sliver that peeks on hover, expand/collapse with width tween, value cross-fade on change, threshold pulse (RAM/CPU/temp over the rule threshold), hover sparkline popover, press ripple. All off under reduced motion and when the toolbar is on battery-saver power mode (setting).
- **Behaviour:** snap to any edge/corner per monitor; remember position per monitor and per virtual desktop; restore on resolution change; stays on top without covering full-screen video/games (detect and hide); click-through "ghost" mode on a hotkey; quick toggle for items (CPU, RAM, disk, net, temp, battery, **Audio Guard state**); right-click menu: layout (horizontal/vertical/compact), opacity, lock position, hide for 1 h, close toolbar.
- **Survival:** toolbar keeps running after the main window closes; never closes an owner-started `FPM.exe --toolbar-only` (law).
- **Tests:** snap geometry maths (pure), per-monitor persistence, reduced motion, hide-in-fullscreen detection via interface fake.

**Done when:** screen recordings (or frame captures) of drag, snap, tuck, peek, pulse, plus the maximize flyout, stored in PROGRESS_LOG; Snap Layouts result stated honestly.

---

### Phase 9 — Animations and hover effects everywhere

**Rule:** one motion kit, tokens only; nothing hand-coded per page.
- **Tokens:** durations `fast 90 ms · base 160 ms · slow 280 ms · hero 600 ms`; easings `standard`, `decelerate`, `spring-lite`; reduced-motion switch collapses everything to ≤ 1 frame (opacity only).
- **Interaction states (all buttons, rows, cards, nav items, toggles, chips, list rows):** hover (background tint + 1 DIP lift + glow in amber), pressed (scale .98), focus (amber ring, 2 DIP, high-contrast safe), disabled; Icon3D hover tilt/glint; tooltips with 400 ms delay.
- **Transitions:** page forward/back slide + fade with direction awareness; list item enter stagger (cap 8 items); expanders animate height; progress → completion check; number tickers for sizes/percentages; skeleton shimmer for loading (never fake data).
- **Feature moments:** Boost rocket, scan sweep, cleanup "particles to bin" (cheap), success pulse, Audio Guard status chip morph.
- **Performance:** GPU-friendly (`RenderTransform`, `Opacity`), no layout-animating properties in lists, 60 fps on a mid laptop, drop to 30 fps/disabled when battery saver is on, paused when the window is minimised.
- **Audit tool:** `tools/motion-audit.ps1` greps XAML for hard-coded `Duration`/`Easing` values outside the kit and fails on any (ratchet like lint-xaml).

**Done when:** audit passes; a hover-state gallery page (dev-only, `--dev`) shows every control in every state; reduced-motion run recorded.

---

### Phase 10 — Toolbox v2

**Before → Now:** a grid of tools. **Now:** a searchable, categorised, favourites-aware hub.
- **Layout:** search box (palette-integrated), category chips (System · Network · Files · Dev · Text · Power · Capture), Favourites and Recent rows at the top, grid/list toggle, drag to reorder favourites, **tool drawer** (opens a tool in place, back arrow, Pop-out).
- **Existing tools** keep their palette routes (L11). Any Microsoft-flavoured label is renamed (C7).
- **New offline tools (no network except where stated):**
  | Category | Tool |
  |---|---|
  | Network | Adapter info, ping/trace (uses ICMP only on user click; labelled), DNS flush (typed action), listening-ports viewer (read-only, with owning process) |
  | System | Environment variables viewer (read-only; edits are typed + approved), PATH checker (finds missing/duplicate entries), power-plan switcher (`powercfg` typed), battery report, disk SMART summary if exposed |
  | Files | Large-file finder, duplicate finder (hash compare, review-only), empty-folder finder, file hasher |
  | Dev | JSON format/validate, Base64, URL encode/decode, GUID generator, regex tester, timestamp converter, colour picker |
  | Text | Clipboard history (opt-in, off by default, never persisted unless enabled), case/trim/sort helpers |
  | Capture | Capture & Act (renamed), colour picker |
  | Audio | Audio Guard shortcut, per-app volume mixer view (read-only unless Audio Guard on) |
- Every tool: purpose line, "Runs locally", keyboard shortcut, empty/Unavailable state, tested pure logic.
- **Cards:** one per category so no card exceeds 400 lines per file.

**Done when:** every tool reachable from palette and Toolbox; search finds by synonym; screenshots at 4 widths × 2 themes.

---

## 7. Card list (ordered)

Legend: 🔒 needs owner decision/action · ⚙ code · 📄 docs/evidence

| ID | Card | Phase | Notes |
|---|---|---|---|
| V9-00 | Verify plan facts: file map, Python audio repo (if copied to `reference/`), Snap Layouts state, Microsoft strings, icon sources | all | 📄 read-only, produces `docs/readiness/V9_BASELINE.md` |
| V9-01 | `repo-audit.ps1`, `.gitignore` rewrite, ASSET_PROVENANCE, RECOVERY.md | 1 | ⚙📄 |
| V9-01b | History purge of Microsoft installer blob | 1 | 🔒 Q-A; backup first; owner pushes |
| V9-02 | Microsoft-material + label audit and renames | 1 | ⚙📄 |
| V9-03 | gitleaks config + CI job, THIRD_PARTY_NOTICES refresh | 1 | ⚙ |
| V9-04 | Rule engine core (facts, rules, schema, tests) | 7a | ⚙ prerequisite for 2,3,4,6 |
| V9-05 | Settings → Rules page | 7a | ⚙ |
| V9-06 | About page + AuthorInfo + logo | 5 | ⚙ 🔒 Q-B |
| V9-07 | Scroll audit + shared ScrollHelper + fixes | 7b | ⚙📄 |
| V9-08 | Motion kit tokens + audit tool | 9 | ⚙ |
| V9-09 | Interaction states pass (hover/press/focus) across controls | 9 | ⚙ |
| V9-10 | Audio Guard core (journal, device watcher, endpoint/session control) | 2 | ⚙ decide NAudio vs interop |
| V9-11 | Audio Guard battery + power + rules | 2 | ⚙ |
| V9-12 | Audio Guard UI, tray, `--background`, auto-start, installer cleanup | 2 | ⚙ |
| V9-13 | Orphan inventory + candidate finder + scorer | 3 | ⚙ |
| V9-14 | Cleaner scope tiers, evidence drawer, dry run, quarantine retention, Keep-forever | 3 | ⚙ |
| V9-15 | Helper `RemoveOrphanFolder` + Tier 3/4 gating | 3 | ⚙ safety-critical |
| V9-16 | Process icons + grouping + detail drawer | 4 | ⚙ |
| V9-17 | Process insights, Eco mode, export; **no-network test for new assemblies** | 4/2 | ⚙ |
| V9-18 | Debloat UX flow (Choose → Review → Apply) + presets | 6 | ⚙ |
| V9-19 | Maximize flyout + setting | 8a | ⚙ |
| V9-20 | Toolbar motion and behaviours | 8b | ⚙ |
| V9-21 | Toolbox v2 shell (search, categories, favourites, drawer) | 10 | ⚙ |
| V9-22 | Toolbox tools batch A (system/network) and B (dev/text/files) | 10 | ⚙ two cards |
| V9-23 | README, profile-README line, screenshots, CHANGELOG, version 1.1.0 | 1 | 🔒 owner pushes/tags |
| V9-24 | Command palette completeness + Undo center | 7d | ⚙ |
| V9-25 | Perf budget measurement, accessibility pass, owner test matrix run | all | 📄 🔒 |

---

## 8. File-location map

*Guessed from the V8 evidence; V9-00 must confirm every row by opening the real tree.*

| Concern | Likely location |
|---|---|
| Models, constants, `AuthorInfo` | `app/PCManager.Core/` |
| Services (cleanup, audio, process, rules) | `app/PCManager.Services/` |
| View-models | `app/PCManager.ViewModels/` |
| Views, styles, motion kit, Icon3D | `app/PCManager/` (`Views/`, `Themes/`, `Controls/`) |
| Elevated typed commands | `app/PCManager.Helper/` |
| Tests | `app/tests/PCManager.Tests/` |
| Rule data | `app/PCManager/Assets/rules/` |
| Scripts and gates | `tools/` (`lint-xaml.ps1`, `contrast-check.ps1`, new `repo-audit.ps1`, `motion-audit.ps1`) |
| Installer | `installer.iss`, `build-installer.ps1` (repo root) |
| Evidence | `docs/readiness/PROGRESS_LOG.md`, new `SCROLL_AUDIT.md`, `V9_BASELINE.md` |
| Legal | `docs/legal/ASSET_PROVENANCE.md`, `THIRD_PARTY_NOTICES.md` |

---

## 9. Acceptance checklist (v1.1.0)

- [ ] `repo-audit.ps1` exit 0; no Microsoft installer in history; fresh clone builds.
- [ ] Build 0 warnings / 0 errors; all tests green; lint ratchet not raised; contrast, IconGen, i18n gates pass.
- [ ] Audio Guard: Off by default, no timers when off, journal restore proven, passes the IL-level no-network test (C10), coexists with Audio Guardian.
- [ ] Cleaner: orphan scoring works on the fixture, nothing user-data-like pre-ticked, Tier 3/4 gated, dry-run writes nothing, quarantine restore works.
- [ ] Process: icons, grouping, detail drawer, insights, Eco mode (reversible), redacted export.
- [ ] About page with logo, links open in the browser, no email unless Q-B = yes.
- [ ] Debloat: three-step flow, nothing applies before Review, undo works on fakes; live run recorded by the owner.
- [ ] Rules page works; scrolling audit has no FAIL; motion audit passes; reduced motion verified.
- [ ] Maximize flyout works and Snap Layouts state is documented honestly.
- [ ] Toolbar motion and snapping verified; Toolbox v2 complete with palette routes.
- [ ] Idle CPU < 1 %; RAM budget met; evidence includes **what was not checked**.

---

## 10. Owner hardware test matrix (the agent cannot do these)

| # | Test | Pass condition |
|---|---|---|
| 1 | Pair wireless earphones, play audio through them, switch them off | Speakers stay silent within 3 s; status shows "Muted by FPM" |
| 2 | Switch earphones on again with restore enabled | Sound returns only on the endpoint FPM muted |
| 3 | Mute speakers manually, then disconnect/reconnect earphones | FPM does **not** unmute what you muted |
| 4 | Kill `FPM.exe` while muted by FPM, restart | Journal recovery restores the sound |
| 5 | Sign out / shut down while muted | Next login: sound is restored |
| 6 | Battery-saver on/off; low-battery threshold | Rule fires once, restores on exit of condition |
| 7 | Run Audio Guardian and FPM Audio Guard together | Warning shown; no double-mute loop |
| 8 | Windows 11: hover Maximize | FPM flyout (or native Snap Layouts, per setting) appears and works |
| 9 | DPI 150 % / 200 %, Narrator/NVDA | Layout intact; every new control announced |
| 10 | Live Windows debloat apply on a restore-pointed VM | Applies, results table correct, Undo restores |
| 11 | Android: real device, one disable and one re-enable | Works; protected packages unselectable |
| 12 | Tier 3 cleanup on a deliberately orphaned Program Files folder you create | Quarantined, restorable, typed confirm required |

---

## 11. Known gaps in this plan (stated, not hidden)

- The `audio-auto-mute-Python` repo and both repos' source were **not read**; Audio Guard rules for battery-power muting are designed from your profile's description. V9-00 and V9-10 must compare against the code once it is in `reference/` (Q-E).
- File paths and project folder names are inferred; card V9-00 verifies them.
- Bluetooth headset battery depends on the headset exposing it to Windows; the plan requires "Unavailable" otherwise.
- Snap Layouts availability varies by Windows build; the FPM flyout is the dependable path.

---

# v9.1 ADDENDUM — repo is live on GitHub (2026-12-10 17:41)

> Appended to v9. Where this addendum and §0–§11 disagree, **this addendum wins**.
> **Not verified:** the live state of `github.com/farmanullah1/FPM` (description, topics, releases, whether the history
> purge happened before the push). The page fetch was rate-limited twice (the fetch service's limit, not GitHub's).
> Card V9-00 must read it with `gh` or `git` and record the facts.

## 12. Change of order: the push has happened

The first push may already have put `Microsoft PC Manager Installer.exe` (blob `b2b6cc9…`, commits `91c5f14`, `6d211f3`) on GitHub.

**V9-00a — Urgent check (read-only, first thing):**
1. `git rev-list --objects --all | findstr b2b6cc9` locally; `git ls-remote origin`; `git count-objects -vH`.
2. On GitHub: search the repo for the installer file name, check Releases/Tags, branches, and any open PRs.
3. If the blob **is** on the remote: tell the owner. The fix is `git filter-repo` locally (backup clone first), then **the owner** force-pushes all refs and tags. Rewriting a pushed history is destructive, so it needs the owner's explicit yes. Afterwards GitHub may still serve cached objects by commit SHA; the owner can ask GitHub Support to run garbage collection and purge cached views. Forks or clones made in the meantime keep the old data.
4. If it is **not** on the remote: record that and skip the rewrite. Q-A becomes "close".

This replaces the v9 default "do not push until answered".

## 13. `.gitignore` and `.gitattributes` review (your two files)

Proposed replacements are in `gitignore.v9.proposed` and `gitattributes.v9.proposed`. Apply them in V9-01 only after `tools/ignore-check.ps1` passes.

**Real bugs found**
| # | Line | Problem | Fix |
|---|---|---|---|
| G1 | `capture/`, `inbox/` | Unanchored. Windows git runs with `core.ignorecase=true`, so this also hides a **source** folder `Capture/` — and Phase 10 adds a Capture & Act tool. It would never be committed, silently. | `/capture/`, `/inbox/` |
| G2 | `packages/` | Hides any `Packages/` source folder (Android debloat package logic is a likely name). | `/packages/`, `/app/packages/` |
| G3 | `publish/`, `artifacts/`, `coverage/` | Same risk for a namespace folder of that name. | anchor at root and `/app/` |
| G4 | `reference/` | Matches any folder called `reference` anywhere in the tree. | `/reference/` |

**Gaps (add):** `*.pdb *.dmp *.etl .idea/ *.rsuser *.token *.orig *.rej *.bak Desktop.ini *:Zone.Identifier gitleaks-report*`. In `.gitattributes`: `*.iss` (CRLF), `*.svg` (LF), more binaries (`*.7z *.pdf *.nupkg *.wav *.mp3 *.mp4 *.db *.dat`), `docs/** linguist-documentation`. The odd `*.gitignore text` line is removed (`.gitignore` already covers it).

**Good as is:** secrets patterns, runtime-data patterns, agent/planning files (`FPM_Master_*.md` also covers `FPM_Master_Plan_v9.md`), `*.exe` ignore (installers belong on the Release page), CRLF policy.

**New tool `tools/ignore-check.ps1` (part of V9-01):** for every tracked-looking source file under `app/`, `tools/`, `docs/`, `.github/` (`*.cs *.xaml *.resx *.csproj *.ps1 *.json *.md *.iss`) run `git check-ignore -v`; any hit fails. Also fails if a file under `reference/`, `rea/`, `installer-output/` or named like an agent file shows up in `git ls-files`. Prints path and pattern only.

**PowerShell note:** with CRLF checkout, Windows PowerShell 5.1 reads non-ASCII `.ps1` files as ANSI unless they have a UTF-8 BOM. The audit checks every `.ps1` with non-ASCII characters has a BOM.

## 14. Reference folders now in the repo (all git-ignored)

| Folder | Licence | How it is used |
|---|---|---|
| `reference/Audio Guardian Python` | the owner's own code | **Read in V9-00**, port rules and defaults into Audio Guard (Phase 2). Replaces every "[VERIFY]" about the Python app. The Rust app is **not** in `reference/`; the plan used its public page only. Add it too if you want a line-by-line check. |
| `reference/win11debloat` | MIT | data port only; attribution in THIRD_PARTY_NOTICES |
| `reference/universal-android-debloater` | **GPL-3.0** (verify the exact text) | data/logic port. **Licence check (V9-03):** if the text says "GPL-3.0-only", FPM must be **GPL-3.0-only** or the UAD-derived lists must be dropped; "-or-later" is not available for derived code. Q-D is therefore re-opened. |
| `reference/rea-rea-agents-6.10.1` | read its own README | observation tooling only; output never committed |

Rules unchanged: never execute their scripts, never copy their binaries into the repo, never bundle platform-tools. Also: the folder name with spaces (`Audio Guardian Python`) must be quoted in every script.

**`farmanullah-readme/` folder (your logo):** decide in V9-01 where it lives. It is a profile-README asset, so it should not sit at the FPM repo root. Copy the logo to `app/PCManager/Assets/Brand/author-logo.png` (About page) and `docs/branding/author-logo.png` (README footer), list it in ASSET_PROVENANCE as "original, © owner", and keep `farmanullah-readme/` out of the FPM repo (git-ignore it or move it to your profile repo).

## 15. GitHub: releases, installer, README, description, topics

**Release pipeline (card V9-26).** `release.yml` exists but has never run. On tag `v*` (the owner creates the tag):
1. `windows-latest`: install Inno Setup (pinned version via choco; verify the package and its checksum), restore, build 0/0, test, gates, `build-installer.ps1 -Portable`.
2. Upload to the Release: `FPM-Setup-<ver>.exe`, `FPM-Portable-<ver>.zip`, `sbom.cdx.json`, `SHA256SUMS.txt`.
3. Build provenance attestation for the artifacts (`actions/attest-build-provenance`, pinned by commit SHA) so users can verify the installer came from this repo's CI.
4. Release notes generated from the matching `CHANGELOG.md` section; a fixed "Install / Verify checksum / SmartScreen" footer.
5. Pin every Action by full commit SHA; `permissions:` minimal; no secrets in logs; a dry-run on a `v0.0.0-test` **draft** release before the real one.
6. **Unsigned installer:** Windows SmartScreen will warn. Say so in the README. Options for later (AR-35, owner decision): SignPath Foundation (free for open-source projects, requires an application — verify current terms) or a paid certificate. Never invent a signature.
7. After v1.0.0: a winget manifest (separate PR to the community repo, owner-approved).

**Repo health files (card V9-27):** `SECURITY.md` (how to report, no telemetry statement), `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, issue forms (bug, feature, cleaner false-positive, debloat tweak), PR template with the safety checklist, `dependabot.yml` (NuGet + Actions), `CODEOWNERS`, labels, a `docs/` index, branch protection suggestion (owner sets it).

**README rewrite (card V9-23, expanded).**
Hero with **own** screenshots only (Light + Dark), badges (build, release, licence, downloads), one-sentence pitch, feature grid, **"Safety model"** section (scan → review → approve → quarantine → log → undo; what FPM will never touch), **"What FPM never does"** (no telemetry, no registry cleaners, no RAM tricks, no Microsoft files), Install (installer, portable, checksum verification), Build from source, Architecture (Mermaid diagram of the six projects), Roadmap (this plan), FAQ ("Will it conflict with Microsoft PC Manager?", "Is it safe?", "Why unsigned?"), Credits and third-party notices, Author section with the logo, "Not affiliated with Microsoft".

**Suggested GitHub description (≤ 350 chars):**
`FPM — a free, open-source, privacy-first Windows PC manager: safe cleanup with review & undo, boost, startup and process manager, optional debloat and audio guard. WPF/.NET 8, GPL-3.0. No telemetry.`

**Suggested topics (max 20):** `windows` `windows-11` `windows-10` `pc-manager` `system-optimizer` `pc-cleaner` `disk-cleanup` `debloat` `startup-manager` `process-manager` `wpf` `dotnet` `csharp` `fluent-design` `desktop-app` `open-source` `privacy` `inno-setup` `gpl3` `audio-control`.
Setting them is a repository change: the agent prepares the exact `gh repo edit` command and the owner runs or approves it.

Also: a **social preview image** (1280×640) made from FPM's own art (no Microsoft elements), a `docs/images/` set of real screenshots, and a short demo GIF.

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

## 17. More features and rule-based systems app-wide

1. **Health score** on Home: explainable breakdown (storage, memory, startup, updates, security basics) with the rule that cost each point; trend over time (local).
2. **Startup advisor:** rule-based "safe to disable / keep" with evidence (publisher, impact, last used), reversible.
3. **Smart Boost suggestions:** rule "game or heavy app in foreground → suggest Boost"; always asks, never acts alone unless the owner enabled the automation.
4. **Gaming/Focus mode (opt-in):** pauses FPM's scans and animations, suggests closing heavy background apps (approval per app), restores on exit.
5. **Security overview (read-only):** Defender, firewall, UAC, BitLocker status via supported APIs; "Unavailable — reason" when not readable.
6. **Driver and Windows Update status (read-only):** counts and dates; opens Windows' own pages for action.
7. **Privacy dashboard:** read-only view of telemetry-related settings, links to the Debloat privacy preset.
8. **Weekly report page:** local summary (space freed, top growth, battery notes), no email, no upload.
9. **Battery coach rules** (laptops): high-drain apps, charge-limit hint, saver suggestions.
10. **Explain-this everywhere:** every insight, tip and cleaner row has the same evidence drawer fed by the rule engine.
11. **Notifications digest:** at most one grouped toast per hour; per-feature mute; respects Windows Focus.
12. **Per-app network speed** only if available without heavy ETW; otherwise the toolbar keeps the total speed and says "Per-app unavailable".

## 18. UI/UX and animation additions (extends Phases 7–9)

- **First-run tour** (skippable, replayable from About), **empty states** with FPM's own illustrations, **skeleton loaders**, a single **toast system**, a **keyboard-shortcuts sheet** (`?`), **density** setting (comfortable/compact), **accent presets** (amber default + 3 alternates, all contrast-checked), **per-page transitions** that follow navigation direction, **number tickers**, **progress → success morph**, **hover lift + amber glow** on every card, Icon3D hover tilt, **pressed-scale** feedback, focus rings that pass high-contrast.
- Constraints repeat on purpose: tokens only, reduced motion respected, 60 fps budget, motion paused when minimised and on battery-saver, Light and Dark, 360/460/640/1280.
- A dev-only **component gallery** (`--dev`) shows every control in every state; screenshots from it feed the README.

## 19. New and changed cards

| ID | Card | Notes |
|---|---|---|
| **V9-00a** | Urgent remote-history check (§12) | read-only; first card |
| V9-00 | now also reads `reference/Audio Guardian Python`, the live GitHub page, UAD licence text | 📄 |
| V9-01 | includes `ignore-check.ps1`, applying the two proposed files, logo placement (§13–14) | ⚙ |
| V9-03 | gitleaks + **licence compatibility check (UAD)** | 🔒 Q-D |
| V9-23 | README rewrite as in §15, description/topics command prepared | 🔒 owner runs |
| **V9-26** | Release pipeline dry-run on a draft release, attestation, checksums, SmartScreen note | 🔒 owner tags |
| **V9-27** | Repo health files, issue forms, dependabot, social preview | ⚙ |
| **V9-28** | Cleaner features CL1–CL5 (caches and dev junk) | ⚙ |
| **V9-29** | Cleaner features CL6–CL10 (duplicates, large files, empties, Windows leftovers, Recycle Bin) | ⚙ |
| **V9-30** | CL11–CL15 (uninstall companion, profiles, timeline, report, privacy files) + local learning layer | ⚙ |
| **V9-31** | Home health score, Startup advisor, Smart Boost suggestions | ⚙ |
| **V9-32** | Gaming/Focus mode, security overview, update status, privacy dashboard | ⚙ |
| **V9-33** | Weekly report, notifications digest, first-run tour, shortcuts sheet | ⚙ |
| **V9-34** | Component gallery + animation/hover pass on remaining screens | ⚙ |

**Recommended order:** V9-00a → V9-00 → V9-01/01b → V9-02/03 → V9-04/05 (rule engine) → V9-26 (first real Release as v1.0.0) → everything else toward v1.1.0.
**Release split:** v1.0.0 = what is already finished, once hygiene is clean. v1.1.0 = Audio Guard, Cleaner v2, Process v2, About, Toolbox v2. v1.2.0 = the §16–§18 features.

## 20. Additional owner questions

| ID | Question | Default |
|---|---|---|
| Q-G | Was the first push done with the installer blob still in history? (V9-00a will answer it) | assume yes until proven |
| Q-I | UAD licence text: "only" or "or later"? Choose: FPM GPL-3.0-only, or drop UAD-derived data | verify before release |
| Q-J | Signing route for v1.x (none, SignPath Foundation, paid certificate) | none; README warns |
| Q-K | Add the Rust Audio Guardian into `reference/` too? | no |

---

## 21. Owner decisions (2026-12-10 17:49) — these close §5 and §20 and win over every default above

| ID | Decision | What the agent does |
|---|---|---|
| Q-A | **Approved:** rewrite git history to remove the Microsoft installer. **No push until the rewrite is complete and verified.** | V9-01b runs as below. The agent never pushes or force-pushes; the owner does that after reading the verification report. |
| Q-G | Assume the first push **included** the installer until V9-00a proves otherwise. | If V9-00a shows it never reached the remote, record that and skip the force-push steps; the local rewrite is still done. |
| Q-B | **Yes**: the owner's email may appear in the About page and README. | Take the address from the owner's own profile README or ask once; never guess it. Put it in `AuthorInfo.cs` only, shown as a `mailto:` link. |
| Q-C | **Coexist.** Audio Guard and Audio Guardian both stay. | Coexistence check and one-line warning (Phase 2); never kill or modify Audio Guardian; no shared files or registry keys. |
| Q-D | Keep **GPL-3.0-or-later**; the owner's MIT audio code may be ported in. | Credit the MIT origin in `THIRD_PARTY_NOTICES.md`. |
| Q-I | Verify the UAD licence. **"GPL-3.0-only" → drop UAD-derived data. "GPL-3.0-or-later" → keep it.** | See V9-03 steps below. |
| Q-E / Q-K | Python audio repo is in `reference/`. **The Rust repo is not to be added** (Q-K is the more specific answer and overrides "both" in Q-E). | Port from the Python reference plus the Rust public page already summarised in Phase 2; do not ask for the Rust folder again. |
| Q-F | **"Both"** — read as: rules/score engine **and** an optional local-LLM explainer. | Build both; the LLM part is **off by default** and bound by the limits below. |
| Q-H | Name it **"Capture & Act"**. | Rename everywhere (strings, palette, docs, tests). |
| Q-J | **Do not sign** v1.x installers; warn in the README. | No signing step in CI; README "Unsigned installer" section with checksum verification and SmartScreen steps. |

### 21.1 V9-01b — history rewrite, exact procedure
1. **Backup first:** `git clone --mirror <repo> ..\FPM-backup-<date>.git` (outside the working tree, never committed). Record its path in `AGENT_STATE.md`.
2. Work in a **fresh clone**, not the owner's working folder. Find every path the blob had: `git log --all --name-only --format= | findstr /i "PC Manager Installer"` and `git rev-list --objects --all | findstr b2b6cc9`.
3. Run `git filter-repo --invert-paths --path "<exact path>"` (add `--path` per path found). Also scan for other Microsoft binaries or screenshots (`.exe .msi .msix .png .jpg` over 100 KB in history) and list them for the owner **before** removing anything beyond the installer.
4. Verify: blob absent from `git rev-list --objects --all`; `git fsck --full`; `git count-objects -vH` smaller; build and tests still pass from the rewritten clone; tags and branch names preserved; commit count unchanged unless the commits only touched the blob (report any dropped commit).
5. Write `docs/readiness/HISTORY_REWRITE.md` (old/new HEAD, removed paths, verification output, backup location). **Stop.** The owner reviews and runs the force-push (`git push --force-with-lease --all` and `--tags`). Then: ask GitHub Support to purge cached objects and PR refs; check forks/clones; delete and recreate any Release that referenced the old tags.
6. After the force-push, collaborators (none expected) must re-clone.

### 21.2 V9-03 — UAD licence gate
Open `reference/universal-android-debloater/LICENSE` and the `Cargo.toml` `license` field, plus any per-file headers on the package lists. Record the exact wording in `docs/legal/UAD_LICENCE_CHECK.md`.
- **"GPL-3.0-only"** (or any text without "or later"): **remove UAD-derived data and logic** from the repo (package lists, descriptions, ladder labels, categories) and from history if it was committed, and rebuild the Android debloat from first-party sources only: the owner's own curated list of widely-documented protected packages, plus the device's own `pm list packages` output and Android's public package documentation. Keep the feature **off by default**; record the change in CHANGELOG.
- **"GPL-3.0-or-later":** keep the data, add attribution and the licence text to `THIRD_PARTY_NOTICES.md`.
- Ambiguous or missing: treat as "only" and ask the owner.

### 21.3 Optional local-LLM explainer (Q-F), hard limits
Off by default; enabled in Settings → Features → "Local AI explainer", with a one-time disclosure sheet. Talks only to a model server **already running on this PC** (`127.0.0.1`, e.g. Ollama) — FPM never downloads models and never calls the internet. Sends **metadata only** (rule id, size, age, folder name class, evidence list), never file contents, paths of personal files, or names of documents. Output is **explanation text only**; it cannot add, tick or approve anything and cannot change SafetyGuard (L17). If no local server is found: "Unavailable — no local model server detected". A test proves the HTTP client is bound to loopback and that no request body contains a file path outside the redacted form. This is the one allowed exception to the "no network code" decision in §4.3; it lives in its own assembly namespace so the no-network test still covers every other part.

### 21.4 What this changes elsewhere
- Phase 5 About page: email link now included; README author section too.
- Phase 3: the "local explainer" is no longer out of scope.
- §15 release notes: add the "Unsigned installer" README section and no signing job.
- Cards: V9-01b is **owner-approved**; V9-03 gains the UAD gate; V9-06 gains the email link; V9-30 gains the explainer; no other card changes.

---

# v9.2 ADDENDUM — more cleanup, organization, toolbar, popups, general (2026-12-10 23:10)

> Appended after §21. Extends §16–§18 and Phases 7–10; does not repeat them. Same laws (L1–L20). Same order rule:
> V9-00a, hygiene and the rule engine come first; everything below ships in v1.2.0 or later.
> **Assumption to confirm (Q-L):** "organization features" is read as **file/folder organization** (sorting Downloads,
> tidying folders, renaming) **plus app-side organization** (favorites, groups, profiles). If you meant only one, the agent drops the other.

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

## 23. Organization features

Organizing is **moving, renaming and grouping**, never deleting. Everything is preview → approve → journal → undo.

### 23.1 File organization (new "Organizer" tool, Toolbox → Files, Off until used)
| # | Feature | Design |
|---|---|---|
| OR1 | **Downloads organizer** | Rule-based sort by type/date/source into sub-folders (`Documents`, `Images`, `Archives`, `Installers`, `Video`, `Audio`); preview table (file → destination) with per-row skip; runs on demand. |
| OR2 | **Auto-organize watcher** (opt-in) | Watches one or more folders; moves only files **older than N minutes and not locked**, never partial downloads (`.crdownload`, `.part`, `.tmp`); daily cap; pause switch; every move journaled. |
| OR3 | **Rules editor** | Condition (extension, name pattern, size, age, source-URL zone mark if present) → destination template (`{type}\{yyyy}\{MM}`); test-run shows matches; rules cannot target system or program folders. |
| OR4 | **Bulk rename** | Patterns (`{date}`, `{n:000}`, case, replace), live preview, collision handling, undo. |
| OR5 | **Duplicate-aware move** | If an identical file exists at the destination, offer "keep one" instead of creating `file (1)`. |
| OR6 | **Folder tidy-up** | Detect empty folders, single-file folders, deeply nested leftovers; suggest flattening; review-only. |
| OR7 | **Desktop tidy** | Group desktop files into a dated folder; shortcuts and `.lnk` kept in place by default. |
| OR8 | **Project-folder guard** | Folders containing `.git`, `*.sln`, `package.json`, `pyproject.toml` etc. are **never** reorganized or flagged as clutter. |
| OR9 | **Organizer history and undo** | One journal (`%LOCALAPPDATA%\FPM\organizer\journal.json`) with batch undo; same ownership rule as Audio Guard (L19): undo only if the file is still where FPM put it. |
| OR10 | **Dry-run by default** | First run of any rule is always a preview. |

Out of scope on purpose: renaming or moving anything under Windows, Program Files, `AppData`, OneDrive-placeholder (online-only) files, system-attribute files.

### 23.2 App-side organization
- **Favorites and groups** across features, Toolbox tools, cleaner profiles and palette entries; drag to reorder; groups collapse.
- **Home layout editor:** show/hide/reorder Home cards (the reference-like layout stays the default; reset button).
- **Profiles ("Modes"):** Work · Gaming · Battery saver · Presentation — each is a bundle of settings (toolbar items, notifications, Audio Guard rules, startup suggestions). Switch manually or by rule (e.g., on battery saver). Reversible and visible in the Undo center.
- **Tags/notes on startup items and processes** ("needed for VPN"), shown as chips; used by the rule engine to suppress repeat advice.
- **Settings search** and **settings grouping** by task ("Privacy", "Performance", "Appearance"); every setting reachable from the palette.
- **Backup/restore of FPM's own config** (JSON, schema-checked, no personal paths unless chosen).
- **Activity timeline:** one chronological page of everything FPM did (clean, organize, mute, boost, debloat) with filters and undo.

## 24. "Show Toolbar" v2 (extends Phase 8b; items below are additional)

| # | Improvement | Detail |
|---|---|---|
| TB1 | **Layouts** | Pill, bar, vertical rail, compact orb; resizes smoothly; remembers per monitor and per layout. |
| TB2 | **Widgets (add/remove/reorder by drag)** | CPU, RAM, disk, network up/down, GPU, CPU/GPU temp where exposed (else "Unavailable"), battery %, time left, Audio Guard state, clock, free space per drive, **quick actions** (Boost, Clean, Mute, Focus). |
| TB3 | **Expand-on-hover mini panel** | Hover a widget → small panel with 60-second sparkline, top 3 processes for CPU/RAM, and a single suggested action from the rule engine ("Chrome uses 2.1 GB — End group?" goes through approval). |
| TB4 | **Click behaviours** | Click opens the page; Ctrl+click pops out; middle-click pins the widget; right-click menu. |
| TB5 | **Smart visibility** | Auto-hide in full-screen apps/games and during presentations; show on screen-edge hover; fade to a set opacity when idle; honors Focus assist. |
| TB6 | **Edge docking improvements** | Snap with magnet zone, work-area aware (taskbar position, multiple monitors, mixed DPI), restores after display/dock changes and sleep/resume, never lands off-screen. |
| TB7 | **Virtual-desktop modes** | "Follow me" (default) or "Pin to this desktop". |
| TB8 | **Threshold alerts** | Rule-driven color shift and pulse (never flashing faster than 3 Hz), optional toast with a cooldown; per-widget thresholds edited in the Rules page. |
| TB9 | **Quick-action drawer** | Pull-out drawer from the toolbar with Boost, Quick clean (scan-only, then approve), Mute/Unmute, Toolbox favorites, Modes switcher. |
| TB10 | **Themes and size** | Light/Dark/System, accent presets, 3 sizes, corner radius token; glass look only when contrast checks pass. |
| TB11 | **Resource discipline** | The toolbar's own cost shown in its menu ("this toolbar uses 0.3 % CPU, 42 MB"); one shared sampler with the main app; polling slows when hidden or on battery. |
| TB12 | **Robustness** | Single instance, crash-safe restart, survives explorer.exe restart (taskbar-created message), never closes an owner-started `--toolbar-only`. |
| TB13 | **Accessibility** | Keyboard focus, UIA names, screen-reader live region for alerts, hotkey to focus the toolbar. |

Tests: geometry (pure), multi-monitor and DPI cases via fakes, widget layout serialization, explorer-restart handling, no-timer-when-hidden check.

## 25. Popups v2 (Health check, Deep cleanup, flyouts, dialogs, toasts)

**Principle:** every popup is one of five kinds, all built from one shared base so they look and behave alike.

| Kind | Used for | Rules |
|---|---|---|
| **Window popup** (`FpmWindow`) | Health check, Deep cleanup, Pop-outs | Own title bar, remembers size/position per monitor, opens on the same monitor as the app, snaps to a side of the main window if room, Esc closes only if nothing is running. |
| **Flyout** | Maximize sizes, widget mini panels, menus | Anchored to its trigger, 300 ms intent delay, 150 ms close grace, keyboard open/close, never clipped by the screen edge (flips). |
| **Dialog** | Confirmations, approvals | Modal to its window, focus trapped, default button is the **safe** one, destructive actions show exact counts and bytes; **typed confirmation** for Tier 3/4, debloat apply and history-affecting actions. |
| **Sheet** | Evidence drawer, "Why?", first-enable disclosures | Slides from the side or bottom, scrollable, keyboard dismiss. |
| **Toast** | Results, alerts | Non-modal queue (max 3 visible), grouped by feature, action buttons (Undo, View), respects Focus assist and reduced motion. |

**Improvements**
1. **Progress popups** with real numbers: stage list (Scanning · Scoring · Checking · Done), elapsed time, current item, **Cancel that is instant and safe**, "Run in background" that continues into a toast.
2. **Result popups** end on a summary: bytes freed, items, skipped with reason, **Undo** and **Open report** buttons. No celebration without data.
3. **Health check window:** staged checks with live rows, each row expandable ("Why?"), one "Fix selected" that goes to the approval dialog; a score ring with a breakdown; "Re-check" and "Copy report".
4. **Deep cleanup window:** the scope control, evidence drawer and sticky summary bar from Phase 3; a **side-by-side before/after** of drive space.
5. **Motion:** enter/exit transitions from the motion kit (scale .96→1 + fade, 160 ms; instant under reduced motion), backdrop dim only for modal dialogs, shadow tokens, no blur on low-end GPUs (setting).
6. **Placement and stacking:** a `PopupManager` keeps one popup of each kind per owner, brings an existing one to front instead of opening a second, closes children with the parent, avoids covering the toolbar, and restores minimized popups with the main window.
7. **Keyboard and a11y:** Tab order, Esc, Enter default, accelerator keys, UIA names, announced progress, focus returns to the trigger on close.
8. **Safety wording rules:** buttons say what they do ("Move 42 items to quarantine", not "OK"); no dark patterns; "Cancel" never hidden; each destructive dialog states how to undo.
9. **Popup gallery (`--dev`)** shows every popup kind in Light/Dark and at 360/460/640/1280 for screenshots and the audit.

Tests: PopupManager single-instance and parent-close logic (pure), dialog default-button rule, toast queue limits and cooldown, remembered placement per monitor with a fake screen provider.

## 26. More things for the overall app

1. **Quick Look search ("Find anything")**: one box for features, settings, Toolbox tools, running processes, startup items and files-by-name in chosen folders (local index of names only, off by default).
2. **Scheduled tasks inside FPM** (not Windows Task Scheduler by default): "scan-only every Monday 09:00" with a toast; stored locally; visible and cancellable.
3. **Safe Mode for FPM:** a Settings switch that disables every automation and every write action, leaving read-only dashboards, for troubleshooting.
4. **Restore center:** snapshots (quarantine batches, organizer journal, debloat runs, audio journal) in one list with Undo and expiry dates.
5. **Health trend charts** (local only): free space, memory pressure, startup count over weeks, with rule annotations.
6. **Update-awareness without telemetry:** an optional manual "Check releases" link that opens the GitHub Releases page; no background network.
7. **Crash and diagnostics page:** last errors, "Create redacted bundle", "Copy version info"; no auto-upload.
8. **Language and region:** resx-ready, right-to-left layout test, date/number formats from system.
9. **Accessibility pack:** high-contrast theme check, text scale 100–200 %, focus visuals, Narrator names verified.
10. **Performance guard:** FPM measures its own CPU/RAM and warns itself ("rule: FPM above 1 % idle CPU for 5 min — disable animations").
11. **Portable mode:** if a `portable.flag` sits beside the exe, data lives beside it (for the portable zip), never in `%LOCALAPPDATA%`.
12. **Quality gates added to CI:** `repo-audit`, `ignore-check`, motion audit, scroll audit report, i18n lint, SBOM diff.

## 27. New cards (after V9-34)

| ID | Card | Notes |
|---|---|---|
| V9-35 | Cleanup CL16–CL21 | ⚙ |
| V9-36 | Cleanup CL22–CL26 | ⚙ privacy wording review |
| V9-37 | Cleanup CL27–CL32 (reports, simulator, allow/deny lists, self-test) | ⚙ |
| V9-38 | Organizer core: journal, rules engine reuse, OR1–OR5, OR8–OR10 | ⚙ safety-critical, ownership-undo |
| V9-39 | Organizer watcher + desktop tidy + folder tidy (OR2, OR6, OR7) | ⚙ opt-in |
| V9-40 | Favorites/groups, Home layout editor, Modes/profiles | ⚙ |
| V9-41 | Activity timeline + Restore center | ⚙ |
| V9-42 | Toolbar v2 layouts and widgets (TB1–TB4, TB9, TB10) | ⚙ |
| V9-43 | Toolbar behaviour (TB5–TB8, TB11–TB13) | ⚙ |
| V9-44 | `PopupManager` + five popup kinds + gallery | ⚙ |
| V9-45 | Progress/result popups for Health check and Deep cleanup | ⚙ |
| V9-46 | Quick Look search, in-app schedules, FPM Safe Mode | ⚙ |
| V9-47 | Trend charts, diagnostics page, portable mode, performance guard | ⚙ |
| V9-48 | Accessibility + i18n + RTL pass for everything added in v9–v9.2 | 📄⚙ |

**Release plan update:** v1.0.0 clean baseline → v1.1.0 (Audio Guard, Cleaner v2, Process v2, About, Toolbox v2) → v1.2.0 (§16–§18 features, popups, toolbar v2) → v1.3.0 (organizer, modes, search, trends).

## 28. Acceptance additions
- [ ] Organizer: dry-run default, nothing moved without preview approval, journal undo works, project folders untouched, partial downloads ignored.
- [ ] Every popup comes from the five kinds; PopupManager prevents duplicates; Esc/focus/UIA verified; destructive dialogs show counts and undo path.
- [ ] Toolbar: all widgets add/remove/reorder, snaps correctly on two monitors and mixed DPI, hides in full-screen, survives explorer restart, idle cost shown and < 1 % CPU.
- [ ] Each new cleaner rule has a fixture test, a false-positive test and a protected-path refusal test.
- [ ] Safe Mode disables all writes and automations (test proves it).

## 29. Open question
| ID | Question | Default |
|---|---|---|
| Q-L | "Organization features" = file/folder organizing **and** app-side favorites/modes? | both |

---

# v9.3 ADDENDUM — FPM Documents: viewer and editor for 17 file families (2026-12-10 23:16)

> Decisions from the owner: **target = FPM (Windows)**, **edit depth = full editing for all types**.
> FPM has no document viewer today, so this is a new suite, **"FPM Documents"** (Toolbox → Files, palette "Documents", file-association optional).
> It extends v9.2, never overrides V9-00a/hygiene order. Ships from **v1.4.0**, in waves (§35).

## 30. Honest scope: what "full editing for all" means

"Full" is defined per type below. Where a perfect result is impossible with offline, licence-clean libraries, the UI says so with a **capability badge** (View · Edit · Annotate · Convert · Sign · OCR) instead of pretending. Things that cannot be offered, and why:

| Limit | Reason | What FPM does instead |
|---|---|---|
| Pixel-exact Word/PowerPoint layout | no free, offline, GPL-compatible Office layout engine exists | faithful reader + editor for content, styles, tables, images, lists; a "Layout may differ from Word" notice; unknown OOXML parts are **preserved on save** |
| Reflowing edits inside an existing PDF | PDF is positioned drawing, not text flow | text edit by redact + overlay, annotate, forms, page tools, OCR text layer; clearly labelled |
| Creating `.rar` | proprietary format | read/extract RAR; create zip/7z |
| Editing Google Docs/Sheets/Slides online, live co-editing, Notion/Confluence live pages | needs network and accounts (L: no telemetry/no network) | open **local exports or synced copies** (.docx/.xlsx/.pptx/.md/.html); `.gdoc/.gsheet/.gslides` are link files: shown as a link card |
| DRM-protected e-books, protected PDFs without password | circumvention not allowed | refuse with explanation; ask for password |
| Legally "qualified" e-signatures | requires a trust provider | validate signatures and place the owner's own certificate signature; label "not a qualified signature" |
| Open online articles by URL | Documents itself never touches the network (L23) | **superseded by §40/Q-AT:** the user's explicit "Open URL" action hands the URL to the **Downloads engine**, which saves the page; Documents then opens the saved file in Protected View |

## 31. New laws

- **L21 Untrusted-file isolation.** Every document is untrusted. Parsing and rendering run in a separate low-privilege process (`FPM.DocHost.exe`) in a Job Object with memory/CPU/time caps; a crash or timeout closes only that tab.
- **L22 Nothing active runs.** Macros (VBA), scripts, ActiveX, embedded executables, `javascript:` in PDFs, form submission URLs, external links, remote images and OLE are never executed or fetched. FPM shows what it blocked and can **strip** it (typed action).
- **L23 Documents stay on the PC.** No uploads, no telemetry, no cloud calls. A test proves `PCManager.Documents*` assemblies reference no `System.Net.*` / WebView network features. (Only exception: the loopback AI helper of §21.3, with the stricter per-document consent in §33.)
- **L24 Non-destructive editing.** Open read-only by default; edits write **"Save as copy"** by default; overwrite needs confirmation and first writes `<name>.fpm-bak` (kept N days) — plus autosave to a recovery folder, undo/redo, version snapshots.
- **L25 Honest capability.** Each handler declares what it can do; the UI shows only real actions; unsupported = "Unavailable — reason".

## 32. Architecture

- New projects: `PCManager.Documents` (models, `IDocumentHandler`, capability flags, conversion graph), `PCManager.Documents.Formats.*` (one folder per family, each file < 400 lines), `PCManager.DocHost` (isolated parser/renderer process, named-pipe typed requests like the elevated helper), view-models in `PCManager.ViewModels/Documents`, views in `PCManager/Views/Documents`.
- `IDocumentHandler`: `Probe(bytes/path)` (magic bytes first, extension second, never trust extension), `Capabilities`, `Open(stream, options)`, `Render(page/range)`, `Edit(command)`, `Save(target, mode)`, `Convert(to)`, `GetMetadata`, `Scrub`. Edits are **typed commands** (insert text, set cell, replace image…) so undo/redo and journaling are uniform.
- **Library policy:** only MIT/BSD/Apache-2.0/LGPL (dynamic) or MS-PL packages, each pinned, listed in `sbom.cdx.json`, `THIRD_PARTY_NOTICES.md` and `ASSET_PROVENANCE.md`. **Excluded:** AGPL (e.g. iText), commercial or non-commercial-only (Aspose, Syncfusion, Spire free, EPPlus ≥ 5), anything whose licence the agent cannot read. Agent must check licence text and the current version with `dotnet package search`/the package's own repo, **never from memory**; candidates below are starting points to verify, not decisions.
- **Microsoft-authored dependencies** (Open XML SDK, WebView2, Microsoft.Data.Sqlite): licence-clean packages used *as dependencies*, not copied code. Q-M asks whether you accept them (default **yes** for Open XML SDK and Sqlite; **WebView2 only if Q-N = yes**).
- File association and "Open with FPM": an **unchecked** installer task; never set as default silently; Windows controls defaults anyway.
- UI: Documents hub (recent, pinned, drop zone) as an in-app page with back arrow and Pop-out; **tabs**, split view, thumbnails sidebar, find (Ctrl+F), zoom, dark page mode, print, properties, "Convert…", "Scrub metadata…", drag-drop, command palette entries. Popups follow §25.
- Rule-engine tie-in: **document insights** — "macro present", "hidden metadata (author, GPS)", "very large embedded images", "broken links", "unsigned", "tracked changes pending", "password-protected".

## 33. Optional local AI for documents (off by default)

Same loopback-only model server as §21.3, but because it needs content: **per-document consent sheet** each time ("this text will be sent to a model on this PC"), never for documents flagged confidential by the owner, never automatic. Features: summarize, explain a clause/formula/regex, suggest rewrite, extract key fields, translate. Output is a **suggestion** inserted only on the owner's click. Transcription with a local Whisper-class model is a separate optional feature: the owner supplies the model file; FPM never downloads one.

## 34. The 17 families — viewer + editor + extras

Library names are **candidates to verify** (licence and version), not commitments.

| # | Family | Viewer | Editor (full for this type) | Extras / limits |
|---|---|---|---|---|
| 1 | **Text** (.docx .txt .rtf, Google Docs exports .docx/.odt) | paged and web layout, styles, tables, images, headers/footers, comments, tracked changes view | rich editor: character/paragraph styles, lists, tables, images, links, find/replace, spell-check (Windows spell-check API), comments, accept/reject tracked changes, headers/footers, page setup; `.txt` encoding detection and conversion; `.rtf` through WPF `RichTextBox`; `.docx` via Open XML SDK (MIT) | export PDF/TXT/MD/HTML; unknown parts preserved; word count, readability stats; "Layout may differ" notice |
| 2 | **PDF** | PDFium-based rendering (e.g. PDFiumCore), text select, search, outline, thumbnails, layers, attachments | annotate (highlight, note, draw, stamp), **redact** (true removal), page tools (rotate, reorder, delete, merge, split, extract), edit text via redact+overlay, add images, flatten, compress, bookmarks, metadata; form filling | password open/save, print, compare two PDFs; PdfSharp/PdfPig-class libs for structure and text |
| 3 | **Spreadsheets** (.xlsx .csv, `.ods` if library allows) | grid with freeze panes, sheets, formats, merged cells, conditional formats, charts | cell edit, formulas (calc engine with unit-tested common functions; unsupported function → shows "not computed" not a wrong number), formatting, sort/filter, tables, charts (line/bar/pie/scatter), data validation, import/export CSV with delimiter/encoding detection | large CSV streaming (millions of rows via virtualization); pivot basics; ClosedXML/NPOI-class lib, CsvHelper-class parser; charts via ScottPlot/LiveCharts-class |
| 4 | **Presentations** (.pptx; Google Slides via exported .pptx) | slide renderer (text, shapes, images, tables, notes), thumbnails, presenter view | edit text/images/shapes, reorder/duplicate/delete slides, notes, themes (basic), tables, simple transitions metadata preserved; slideshow mode | animations are preserved but not played; export PDF/PNG |
| 5 | **Images and scans** (.jpg .png .tiff .bmp .webp .heic if codec) | WIC decoding, multi-page TIFF, EXIF panel, zoom/pan, histogram | crop, rotate, straighten, perspective fix for scans, brightness/contrast/sharpen, annotate, redact/blur, resize, convert, batch convert/compress | **scrub EXIF/GPS** (typed action); scan to PDF; no cloud |
| 6 | **Web documents** (.html .htm .mhtml, saved pages) | **reader mode** (pure WPF via HtmlAgilityPack-class parser) and, only if Q-N, WebView2 with **all network blocked, scripts off by default** | edit HTML source (code editor + live preview), clean saved pages (strip scripts, trackers, ads containers), extract text/Markdown | online pages arrive only via the Downloads engine on an explicit user action (§40) |
| 7 | **Emails and messages** (.eml .msg .mbox, chat exports: WhatsApp .txt, Telegram/Discord JSON) | thread view, headers, attachments list/preview, remote images blocked, HTML sanitized | **annotate and tag**, edit exported text, redact, split/merge mbox, export thread to PDF/Markdown, save attachments; `.eml` re-save with edits via MimeKit-class lib | `.pst/.ost` unsupported (Unavailable, reason); message search across a folder (local) |
| 8 | **E-books** (.epub, .mobi/.azw3 DRM-free) | reflow reader, TOC, font/size/theme, search, bookmarks, highlights | EPUB editor: metadata, cover, chapter text, TOC, CSS, images, validate; MOBI/AZW3 read + **convert to EPUB**; notes and highlights saved in a sidecar | DRM → refused; `.mobi` editing via convert-edit-export |
| 9 | **Forms and fillable documents** (PDF AcroForm, HTML forms, survey exports) | detect fields, highlight, tab order | fill, save, flatten, clear, **form designer** (text, checkbox, radio, dropdown, date, signature) to author fillable PDFs, import/export field data (JSON/CSV) | JavaScript in forms is not run (L22); submit URLs shown, never called |
| 10 | **Databases and data files** (.sql .json .xml .csv .sqlite .db .yaml) | JSON/XML/YAML tree + text, SQL syntax view, SQLite table browser | tree and grid editors, validate (JSON Schema, XSD), format/minify, query SQLite (parameterized, **read-only by default**, write mode with explicit toggle and backup), `.sql` script **viewing only unless the owner runs it against a chosen local SQLite copy** | no server connections (no network) |
| 11 | **Multimedia documents** (audio/video + transcripts .srt .vtt .txt) | player with waveform, speed, markers; transcript synced to time | transcript editor (timing, speakers, find/replace), cut/trim audio or video **only if a licence-clean library is verified**, extract audio, subtitle conversion, bookmarks/chapters | codecs depend on Windows; local transcription optional (§33); no upload |
| 12 | **Code and technical files** (source, scripts, configs, logs) | syntax highlight for ~40 languages, folding, minimap, large-file mode, encoding/line-ending status | AvalonEdit-class editor: find/replace with regex, multi-cursor, diff/merge (DiffPlex-class), format JSON/XML/YAML/INI/TOML, lint config files, bracket matching, log filtering | scripts are **never executed** by the viewer; "Open in your editor" button |
| 13 | **Archives** (.zip .7z .rar .tar .gz) | browse tree, preview files inside without extracting, sizes, ratios | add/remove/rename in zip/7z, extract selected, create zip/7z with optional AES (zip/7z), test integrity | **zip-slip** and **zip-bomb** defenses (path normalization, ratio/size/entry-count caps), nested-archive depth limit; RAR read-only; password prompt, never stored |
| 14 | **Collaborative and cloud documents** (local exports/synced copies, wikis, notes, Markdown) | Markdown/HTML/OPML/`.docx` from exports; link-file cards for `.gdoc` etc.; wiki-export folders as a browsable set | Markdown editor with live preview (Markdig-class), notes with tags and backlinks, **3-way merge** of two diverged local copies | no real-time collaboration, no sign-in (§30) |
| 15 | **Signed and legal documents** (signed PDF, certificates, signed XML/DOCX, e-signed contracts) | signature panel: signer, certificate chain, time, **intact / modified-after-signing / unknown-signer / expired / revoked-unknown**, with plain-language meaning | **sign** with the owner's own certificate from the Windows store (typed action + approval; `.pfx` password kept in memory only), visible signature appearance, drawn-signature image placement (labelled "not a certified signature"), timestamp only if a local/offline TSA is configured, certificate viewer for `.cer/.pem/.p7b`, hash/verify file | never says "legally valid"; revocation check needs network so reports "Unknown (offline)"; uses BCL `System.Security.Cryptography.Pkcs` and `SignedXml` first |
| 16 | **Presentation and visual documents** (SVG, diagrams, charts, infographics, `.drawio`) | SVG (SharpVectors-class), draw.io XML renderer, chart-from-data viewer | **canvas editor**: shapes, connectors, text, images, layers, align/distribute, export PNG/SVG/PDF; chart builder from a table (bar/line/pie/scatter) with theme-aware colors | `.vsdx` read via best-effort or "Unavailable"; no JavaScript diagram engines unless Q-N = yes (Mermaid text kept as text otherwise) |
| 17 | **Scanned and OCR documents** (scanned PDFs/images) | page view with **recognized text overlay**, confidence heatmap | OCR via **Windows.Media.Ocr** (built in, offline, uses installed language packs) with optional Tesseract-class engine + bundled English data; **deskew, despeckle, crop, binarize**, per-word correction UI, table detection (basic), export to TXT/DOCX/**searchable PDF** (invisible text layer) | language packs list shows what is installed; "Unavailable — install a Windows OCR language" otherwise; batch OCR with queue and cancel |

### 34.1 Cross-cutting features (all types)
1. **Convert hub:** a visible matrix of supported conversions (e.g. DOCX→PDF, image→PDF, CSV↔XLSX, EPUB→PDF, MOBI→EPUB, MD→DOCX/HTML, SVG→PNG); impossible pairs are greyed with the reason.
2. **Metadata scrubber:** author, comments, revision history, hidden text/sheets, EXIF/GPS, PDF XMP, e-mail headers — preview then typed action; **before/after report**.
3. **Compare:** text diff for documents, page diff for PDFs/images, cell diff for sheets.
4. **Search:** in-document, across open tabs, and across a chosen folder (local index, **off by default**, names + text, stored in `%LOCALAPPDATA%\FPM\docindex`, deletable).
5. **Batch tools:** convert, OCR, compress, rename, merge, split, scrub on many files, with preview/approval/journal/undo.
6. **Protect:** password-protect where the format supports it (PDF, zip/7z, OOXML), remove password with the password, never crack.
7. **Accessibility:** reading order check for PDFs/DOCX, alt-text editor for images, screen-reader friendly viewer, text-to-speech via Windows voices (local).
8. **Recovery:** autosave, crash recovery list, version snapshots (last N), `.fpm-bak` retention.
9. **Privacy:** recent files list local, clearable, off option; thumbnails cache clearable in Cleanup (CL).
10. **Print and export:** print preview, page ranges, "Print to PDF", image export.
11. **Large files:** streaming and virtualization; hard caps (e.g. 500 MB default) with a "Raise limit" confirm.
12. **Safe open for suspicious files:** files from the Internet zone (Mark of the Web) open in **Protected View** (read-only, no active content) until the owner clicks "Enable editing".

## 35. Cards and waves (after V9-48)

| Wave | ID | Card |
|---|---|---|
| Foundation | V9-50 | Library audit: licence/version/size of each candidate, decision table in `docs/legal/DOC_LIBS.md`; Q-M/Q-N answered |
| | V9-51 | `PCManager.Documents` model, handler interface, capability badges, typed edit commands, undo/redo |
| | V9-52 | `FPM.DocHost` isolated process (Job Object limits, pipe protocol, timeouts), **no-network test**, Protected View |
| | V9-53 | Documents hub, tabs, recent/pinned, drop zone, find, zoom, print, recovery, `.fpm-bak` |
| Text and code | V9-54 | Text/code/Markdown/config editors, encodings, diff/merge |
| | V9-55 | DOCX + RTF reader and editor (styles, tables, images, tracked changes) |
| Data | V9-56 | JSON/XML/YAML/CSV editors, SQLite browser/query, validation |
| | V9-57 | XLSX viewer/editor, formulas, charts, large CSV |
| PDF | V9-58 | PDF viewer, search, outline, annotate, page tools, compare |
| | V9-59 | PDF redact, compress, protect, forms fill/designer |
| Images/OCR | V9-60 | Image viewer/editor, TIFF multi-page, EXIF scrub |
| | V9-61 | OCR pipeline, correction UI, searchable-PDF export, batch OCR |
| Slides/visual | V9-62 | PPTX viewer/editor, slideshow |
| | V9-63 | SVG/draw.io viewer, canvas editor, chart builder |
| Messages | V9-64 | EML/MSG/MBOX + chat export viewers, annotate, export |
| Books/web | V9-65 | EPUB reader/editor, MOBI/AZW3 convert, HTML reader mode and cleaner |
| Archives | V9-66 | Archive browser/editor with zip-slip/bomb defenses |
| Media | V9-67 | Audio/video player, transcript editor, subtitle tools (+ optional local transcription) |
| Signing | V9-68 | Signature validation (PDF/OOXML/XML), certificate viewer, sign with own certificate |
| Notes | V9-69 | Collaborative-export handling, notes/backlinks, 3-way merge |
| Cross-cutting | V9-70 | Convert hub, metadata scrubber, batch tools, folder index |
| | V9-71 | Document insights (rule engine), local AI assistant (per-document consent) |
| | V9-72 | Accessibility, i18n/RTL, performance budget, fuzz and corpus tests, README + screenshots |

**Testing policy (non-negotiable for this suite):** per family a small **self-made fixture corpus** (original files, no Microsoft/third-party documents), round-trip tests (open → edit → save → reopen equal), malformed/truncated/oversized fuzz inputs that must fail safely, zip-bomb/zip-slip fixtures, password files, a no-network test, and DocHost crash/timeout tests. Fixtures are generated by test code where possible so no licensing questions arise.

**Release plan:** v1.4.0 = foundation + text/code/data/PDF/images/OCR; v1.5.0 = spreadsheets, presentations, archives, signing, convert hub; v1.6.0 = the rest. Installer: Documents is a normal part of FPM; OCR language data and the optional transcription model are separate optional components.

## 36. Questions for the owner

| ID | Question | Default |
|---|---|---|
| Q-M | Accept licence-clean Microsoft-authored NuGet packages as dependencies (Open XML SDK, Microsoft.Data.Sqlite)? | yes |
| Q-N | Allow the WebView2 runtime for rendering saved HTML/SVG/Mermaid (network blocked, scripts off)? | no — pure WPF reader mode only |
| Q-O | Is a 500 MB default file-size cap acceptable? | yes |
| Q-P | Should "Open with FPM" be offered as an unchecked installer task? | yes |

---

# v9.4 ADDENDUM — platform decision, Mister Download Manager, Documents gaps, gap review (2026-12-11)

> Appended after §36. **Where v9.4 disagrees with anything earlier, v9.4 wins.** §41 is the single consolidated question list.
> **Not verified (read this first):** the MDM facts below come from its public GitHub page (stored copy dated 2026-11-04), **not from its code**. `docs/ARCHITECTURE.md`, the crate sources and the copy in your `reference/` folder were not read; card V9-80 reads them and may change details. I also have not seen the Rust parts you say FPM already has: V9-00 inventories them.

## 37. Gap review of the whole plan (answer to "are we missing something?")

Yes. Added here; each gets a card in §42.

| # | Gap | Fix |
|---|---|---|
| X1 | **.NET 8 is out of support** (end of support was **10 Nov 2026**, per Microsoft's own announcement; it recommends .NET 10 LTS, supported to Nov 2028). The plan still said .NET 8. | §38: retarget to .NET 10 **before v1.0.0** |
| X2 | **Three addenda with "this wins" chains** make the file hard for FreeBuff to follow. | §42 gives one canonical card order and a reading guide per card; cards stay small (≤ 15 files, ≤ 1 session) |
| X3 | **Elevated helper threat model** missing (new typed commands such as `RemoveOrphanFolder`; AR-43 replay still open). | V9-73 `docs/dev/HELPER_THREAT_MODEL.md`: pipe ACL, caller identity check, nonce/replay protection, command allow-list, path canonicalization, fuzz tests |
| X4 | **Data schema versioning and migration** (settings, rules overrides, journals, quarantine index, organizer/audio journals, doc index). Upgrades could corrupt user data. | V9-74: `schemaVersion` everywhere, forward-only migrations, backups before migrating, upgrade tests 1.0→1.x |
| X5 | **Antivirus false positives** (unsigned, self-contained, elevated helper, registry writes, a download engine, torrent client, bundled yt-dlp). | V9-75: no packers, reproducible build, VirusTotal/Defender pre-check **by the owner**, a false-positive submission checklist, README notes |
| X6 | **Governance**: contribution terms, licence headers, privacy statement. | V9-76: SPDX headers (`GPL-3.0-or-later`), DCO sign-off, `PRIVACY.md` (no telemetry; what the Downloads feature contacts), `NOTICE`/attribution files, GitHub security settings list |
| X7 | **Uninstall/upgrade/coexistence tests** (Audio Guardian keys, native-messaging registry entries, auto-start values, services). | V9-77 |
| X8 | **Debloat drift:** tweaks depend on Windows build numbers; live apply never run. | V9-78: build-number guard per tweak, "Experimental" label until the owner-run matrix passes |
| X9 | **Performance budgets** must cover the new engine, sidecar and document host. | V9-79 (size budgets are dropped per owner; CPU/RAM/idle budgets stay) |
| X10 | **Name collision:** "FPM" is also a well-known packaging tool and FastCGI manager. | README always says "FPM — Farmanullah PC Manager"; repo topics include `pc-manager` |
| X11 | **Network laws** said "no network code" in several places; a download manager changes that. | §39.3 new laws L26–L29 and an explicit allow-list of network-capable components |
| X12 | **Windows 10** is past end of support; supported but secondary. | Minimum OS decision in Q-R |
| X13 | **Version honesty:** v1.0.0 with live debloat/Android never run is overclaiming. | Ship v1.0.0 with those two features labelled **Experimental** (Q-AH) |

## 38. Platform decision: .NET 10 + Rust hybrid (my call, as you asked)

**Decision 1 — Retarget everything to .NET 10 LTS now.** Reason: .NET 8 no longer gets security fixes. Plan (card V9-49, before the first release): confirm the installed SDK; add `global.json` pinning the SDK; change target frameworks (`net10.0`, `net10.0-windows` for WPF); update NuGet packages to versions **verified with `dotnet list package --outdated`**, never from memory; build 0/0, 838+ tests, lint/contrast/IconGen/i18n gates, self-contained publish, installer test on a clean VM, and a before/after startup and memory measurement. Keep a `net8` rollback branch until v1.0.0 is tagged. Fix any WPF behavior changes found (record them). Update CI `actions/setup-dotnet` and the SBOM.

**Decision 2 — Do NOT rewrite FPM fully in Rust.** Reasons (honest):
- The UI is hundreds of WPF/XAML views with Icon3D, the motion kit, Fluent styling, UI Automation names and 838 tests. A Rust UI (egui or similar) would restart all of that and lose native Windows accessibility and the Microsoft-PC-Manager-style look you asked for.
- Windows APIs used everywhere (registry, Core Audio, WMI, shell, services) are easier and safer to maintain from C# than Rust for the UI-side logic.
- A rewrite would delay every feature in this plan by months with no user-visible gain.
This decision is revisited only if a measured limit appears.

**Decision 3 — Keep a hybrid, put Rust where Rust wins:**
| Rust component | Form | Why |
|---|---|---|
| **Download engine** (from MDM: `mdm-engine`, `mdm-torrent`, `mdm-tools`, `mdm-ipc`, `mdm-nmhost`, `mdm-mcp`, `mdm-cli`) | **Sidecar process** `fpm-dl.exe` (+ native-messaging host exe) talking to FPM over a named pipe | crash isolation, licence boundary is clear, MDM already has IPC |
| **Native scan kernel** (optional) | `fpm_scan.dll` (cdylib, C ABI, `catch_unwind`, versioned ABI): parallel directory walk, hashing (BLAKE3/SHA-256), duplicate and large-file finder, similar-image hash | speed for Cleaner/Organizer/Docs index. **Adopted only if a benchmark on your real PC shows ≥ 2× faster than the C# version**; otherwise it is dropped |
- WPF stays the single UI. MDM's egui app is **not** embedded (two UI stacks would hurt consistency and smooth scrolling). Its UX ideas are re-created in WPF.
- Repo layout: `rust/` workspace (`rust/crates/...`), `rust-toolchain.toml` pinned (MDM needs a recent stable, edition 2024: confirm the exact version from its `Cargo.toml`), `Cargo.lock` committed, `cargo deny` (licences/bans), `cargo audit`, `cargo clippy -D warnings`, `cargo test`. CI builds Rust before .NET; the installer packs the Rust outputs; `build-installer.ps1` gains a Rust stage and fails if `cargo` is missing.
- **FFI/IPC rules:** typed, versioned messages; no raw pointers across the boundary except via a tiny audited C ABI; every request has a timeout; the sidecar is started and supervised by FPM (restart on crash with backoff) and refuses connections from other users (pipe ACL).
- **Existing Rust in your repo:** unknown to me. V9-00 lists it (crate names, purpose, licence) and V9-49b decides keep/merge into the new `rust/` workspace.

## 39. Mister Download Manager (MDM) integration → FPM "Downloads"

### 39.1 What MDM is (from its page; verify in V9-80)
GPL-3.0-or-later (same as FPM — code can be integrated; keep copyright notices and `ATTRIBUTION.md`), "early preview" (22 commits), clean-room Rust workspace. Features: multi-connection segmented downloads with live rebalancing; resume after crash/restart/drop; queues + scheduler (overnight, shutdown afterwards); browser capture for Chrome, Edge, Brave (Firefox "in testing") with hand-back to the browser when MDM is not running; a video-download button on web pages using **yt-dlp + ffmpeg**; torrents and magnet links (librqbit) with file selection and seeding; per-download and global speed limits, optionally only while the user is at the PC; IDM-compatible command-line switches, a CLI, a local API and an **MCP server**; 86 languages with RTL; dark mode; portable build; keyboard/screen-reader support; no ads/account. Crates: `mdm-engine`, `mdm-app` (egui), `mdm-cli`, `mdm-mcp`, `mdm-nmhost`, `mdm-ipc`, `mdm-tools`, `mdm-torrent`, `mdm-labserver` (HTTP test server with fault injection). Extension folder `extension/`, i18n folder, website. Its benchmark claims are self-reported; FPM does **not** repeat them in its README until FPM measures its own.

### 39.2 Feature parity matrix (every MDM feature gets an FPM home)
| MDM feature | FPM implementation |
|---|---|
| Segmented multi-connection download, rebalancing | engine as-is in sidecar; WPF page shows a **segment map** (bar of colored parts) |
| Resume after crash/restart | engine journal; FPM shows "Recovered N downloads" on start |
| Queues, scheduler, shutdown-after | WPF Queues sidebar + calendar/time scheduler; shutdown/sleep/hibernate after with a 60 s cancelable countdown; **never shuts down while Audio Guard/Cleaner/Debloat is mid-action** |
| Browser capture (Chrome/Edge/Brave, Firefox) | extension + native-messaging host; FPM Settings → Browsers has "Install integration" per browser (registers the host in the registry under HKCU only, shows exactly what it writes), and "Remove integration" |
| Hand-back to browser if FPM not running | keep |
| Video grabber (yt-dlp + ffmpeg) | "Videos" tab: paste URL or use the in-page button, choose quality/format/subtitles, playlists; **pinned bundled yt-dlp and ffmpeg**, hash-verified at start; optional manual "Update yt-dlp" (owner click, hash/signature verified, never silent) |
| Torrents and magnets with file selection and seeding | "Torrents" tab; **off by default** until enabled in Settings → Features → Downloads → Torrents; seeding limits; no built-in search/indexer; legal notice |
| Speed limits (per download/global/only when at PC) | WPF controls + rule engine ("limit to 2 MB/s while on battery/metered/Teams call") |
| IDM-compatible CLI switches, CLI | keep `fpm-dl` CLI; **FPM.exe** forwards `/d URL /p path /f name /n /a /s /q` style switches to the sidecar |
| Local API | **off by default**, loopback only, per-launch random token, no CORS; shown in Settings with a "Who can use this" explanation |
| MCP server | **off by default**; only an explicit allow-list of safe tools (list/add/pause/resume with confirmation prompts in FPM, never "run file", never delete); every tool call logged in the Activity timeline |
| 86 languages + RTL | import MDM's `i18n/` strings for the Downloads page (check each file's licence); FPM's own i18n lint and resx pipeline stay; RTL test |
| Dark mode, a11y, keyboard | follow FPM themes/tokens, UIA names, keyboard-first list |
| Portable build | FPM portable mode (§26.11) stores downloads DB beside the exe |
| Test server with fault injection (`mdm-labserver`) | used by FPM tests: loopback only, never touches the Internet in CI |

### 39.3 New laws (replace the blanket "no network code")
- **L26 Network allow-list.** Only these components may use the network: the **Downloads engine** (sidecar), the optional **manual** "Check for updates / Update yt-dlp" actions, and the optional **loopback** AI helper. Everything else (cleaner, rules, process, audio, documents, organizer, UI) stays network-free, and the existing no-`System.Net` tests keep guarding those assemblies. A new allow-list file `docs/legal/NETWORK_ALLOWLIST.md` is checked by a test.
- **L27 No telemetry, still.** The engine sends requests only for URLs the user (or an enabled browser extension on the user's click) provided. No phone-home, no analytics, no crash upload, no update ping.
- **L28 Downloads are untrusted files.** Every completed file gets the **Mark of the Web** (Zone.Identifier); nothing is auto-run or auto-opened (Documents opens them in Protected View); archives are scanned for zip-slip/bombs before extraction; an optional "scan with Windows Security" action uses the OS tool; executables show Authenticode status before "Open".
- **L29 Rights and responsibility.** No DRM circumvention, no site-specific bypasses beyond what yt-dlp itself provides, no built-in torrent search. A first-use notice: "Download only content you have the right to." Native-messaging registration and extension installs are user-initiated and reversible.

### 39.4 UI (WPF, "update our UI a little")
- **Downloads page** (in-app page with back arrow and Pop-out; also a compact **mini window** and a **toolbar widget** with total speed and active count):
  - Left: categories/queues (All, Active, Queued, Completed, Failed, Videos, Torrents, Scheduled), tags, search.
  - Main: virtualized list (10 000+ rows, smooth scroll, stable selection while sorting): name, icon, size, progress, speed, ETA, source site favicon (cached locally), status; row hover reveals Pause/Resume/Open/Folder/More.
  - Detail sheet: segment map, speed graph (60 s), connections, headers, mirrors, checksum field (verify SHA-256/MD5 on finish), retry/resume info, log.
  - Add dialog: URL list (paste many), clipboard watcher (opt-in), file name/category/folder, credentials (stored in Windows Credential Manager only), cookies from a **user-provided** file only (never reads browser cookie stores), speed limit, schedule, "Start paused".
  - **Finished popup** (toast): name, size, avg speed, buttons Open · Show in folder · Scan · Organize.
  - Motion: smooth progress easing, row insert/remove transitions, reduced-motion respected (§18).
- **Integration with the rest of FPM:** Organizer rules (OR1) sort finished downloads by type; Cleaner removes stale `.part`/`.mdm` temp files and old installers (CL5, with the engine's own file extensions listed by V9-80); Documents opens finished files; Toolbar network widget shows active downloads; Rule engine insights ("a download is using all bandwidth", "queue paused on metered connection"); Audio Guard unaffected; Activity timeline logs adds/finishes (no URLs unless the owner enables "log URLs").
- **Defaults:** download folder `Downloads\FPM`, categories (Documents, Video, Music, Compressed, Programs, Other) editable; max 4 simultaneous downloads, 8 connections per file (tune in V9-81 against your real connection and server limits); retry with backoff.
- **More than MDM (owner asked for more):** duplicate detection (URL/hash), mirror/alternate URLs, batch from text/CSV/HTML link extraction (saved page via Documents), site-login profiles, proxy support (system proxy default, per-download override), bandwidth by schedule (day/night), "Pause when battery < N %", "Pause on metered Wi-Fi", post-download actions (extract, move, open, run a user-chosen program **after a confirm dialog**), history search and export, resume across network changes, IPv6, HTTP/2 where the engine supports it, certificate-error handling that never silently accepts bad certs.

### 39.5 Licence and provenance work (card V9-80)
1. Read MDM's `LICENSE`, `ATTRIBUTION.md`, every crate's `Cargo.toml` and `cargo deny`/`cargo tree` output; record in `docs/legal/MDM_LICENCE_CHECK.md`. Confirm "GPL-3.0-or-later" in every crate and file header you copy.
2. **Vendor, don't link blindly:** copy the chosen crates into `rust/crates/` with their headers, `UPSTREAM.md` recording the upstream commit hash, what was changed, and how to re-sync. No git submodule (reference stays git-ignored).
3. yt-dlp (Unlicense) and **ffmpeg**: ffmpeg is LGPL or GPL **depending on the build**. Use an LGPL-configured build or a GPL one only with source-offer compliance; record the exact build, source URL, version and hash in `THIRD_PARTY_NOTICES.md`. The agent verifies the licence text; it does not guess.
4. Extension: Chrome Web Store/Edge Add-ons/Firefox AMO publishing needs accounts (owner decision, Q-AK); until then ship as an unpacked extension with guided install.
5. Remove MDM branding where it would mislead (name, icons, website links) while **keeping** required attribution; FPM's own art only (L18).
6. No video or torrent downloads in CI or by the agent against real sites; tests use `mdm-labserver` on loopback.

### 39.6 Risks stated plainly
MDM is an early preview, so the agent must run its tests and fuzz the range/redirect/header parsing before trusting it. Video grabbing depends on yt-dlp tracking website changes, so it will break without updates (hence the manual update action). Native messaging and browser extensions are a security surface (local-only, `allowed_origins` locked to the FPM extension id, no remote code). The MCP server can be abused by prompt injection from web pages if enabled carelessly (hence off by default, allow-list, confirmations).

## 40. Documents suite: missing types and features (answer to the first question)

**Add these families** (the 17 you listed stay as planned in §34):
| Added type | Handling |
|---|---|
| OpenDocument (`.odt .ods .odp`), `.pages/.numbers/.key` | ODF read/edit via a verified licence-clean library or convert path; iWork read-only via embedded preview/convert, else "Unavailable" |
| Comics (`.cbz .cbr`), DjVu, XPS | reader (zip/rar based); DjVu/XPS via verified library or "Unavailable" |
| LaTeX/BibTeX/RIS, AsciiDoc, Jupyter `.ipynb`, OPML, mind-maps | code/Markdown-style editors, notebook viewer (cells, outputs, **no execution**) |
| Calendar/contacts (`.ics .vcf`) | viewer/editor, merge, export CSV |
| Fonts (`.ttf .otf .woff2`) | specimen viewer, glyph map, metadata, licence field; no install without confirm |
| Disk images/installers (`.iso .msi .msix .exe` properties) | **inspect only**: contents list, signature, hashes; never run |
| `.torrent` and `.metalink` | viewer → "Send to Downloads" |
| Windows shortcuts `.lnk`, `.url`, registry `.reg` | inspector showing target/arguments/risk flags; `.reg` viewer **never merges** |
| Logs (`.log`, `.evtx`), crash dumps | filter/search viewers; `.dmp` header info only |
| 3D/CAD (`.stl .obj .glb`, `.dwg` preview) | simple 3D viewer (WPF 3D) for STL/OBJ/GLB; DWG "Unavailable" |
| More images | RAW (via Windows codecs if installed), WebP, HEIC (codec-dependent), animated GIF/APNG, ICO/CUR, PSD flattened preview |
| Password-manager exports (CSV) | detected and **opened in a locked view with a warning to delete after use**; never indexed or added to recent files |

**Add these features:** tabs with **workspaces** (save a set of open docs), collections/tags (shared with Organizer), **New → Document / Spreadsheet / Slides / Note / Markdown** from FPM's own templates, PDF/A export, regex-based **redaction patterns** (emails, phone numbers, card-like numbers, with review), signature templates, **screen/clipboard OCR** hotkey, text-to-speech reading mode, **local translation** only through the optional loopback model (§33), side-by-side/linked scrolling, recent-files privacy mode, command-line open (`FPM.exe --open file`), "Open in Documents" from Downloads finished popup, **open URL → save page via Downloads → open in Protected View** (explicit user action; replaces the earlier "no online articles" limit). Google Docs/Sheets/Slides still **never** use accounts or APIs; owner exports or synced copies only.

## 41. CONSOLIDATED QUESTIONS — answer these and §36/§29 are closed

Defaults apply if you skip a question. Answered earlier and closed: Q-A, Q-B, Q-C, Q-D, Q-E, Q-F, Q-G, Q-H, Q-I, Q-J, Q-K.

**A. Platform and Rust**
1. **Q-Q** Retarget to .NET 10 before v1.0.0, keeping a `net8` rollback branch? *Default: yes.*
2. **Q-AI** Confirm the hybrid (WPF + Rust sidecar + optional native scan kernel) and **no full Rust rewrite**? *Default: yes.*
3. **Q-AJ** Which Rust code does FPM already contain (names/folders)? *Default: V9-00 finds it.*
4. **Q-R** Minimum OS: Windows 10 22H2 and Windows 11, **x64 only**? ARM64 later? *Default: x64 only.*
5. **Q-AL** Your weakest PC FPM must run well on (RAM/CPU/disk)? *Default: 8 GB RAM, 4 cores, HDD.* (Installer size limits are dropped.)

**B. Downloads (MDM)**
6. **Q-AM** Bundle pinned **yt-dlp and ffmpeg** inside the installer (hash-verified, manual updates)? *Default: yes.*
7. **Q-AN** ffmpeg: allow only an **LGPL build** (safer licence) or a GPL build with source-offer compliance? *Default: LGPL.*
8. **Q-AK** Browser extension: sideload/unpacked only for now, or publish to Chrome/Edge/Firefox stores (needs developer accounts, possibly fees)? *Default: sideload only.*
9. **Q-AO** Torrents: ship **disabled** until enabled in Settings? *Default: yes.*
10. **Q-AP** Local API and MCP server: ship **disabled**, loopback only? *Default: yes.* Do you actually want MCP (AI assistants controlling downloads)?
11. **Q-AQ** Keep MDM's own egui app out of the product (only engine, CLI, host, MCP reused)? *Default: yes.*
12. **Q-AR** Default download folder and categories as in §39.4? *Default: yes.*
13. **Q-AS** Track upstream MDM changes (re-sync notes in `UPSTREAM.md`) or freeze at the vendored commit? *Default: freeze, re-sync manually.*
14. **Q-AT** Allow "open URL in Documents" through the Downloads engine (explicit action)? *Default: yes.*
15. **Q-AU** First-use legal notice for video/torrent downloads — keep? *Default: yes.*

**C. Documents suite (carried from §36)**
16. **Q-L** "Organization features" = file/folder organizing **and** app-side favorites/modes? *Default: both.*
17. **Q-M** Accept Open XML SDK and Microsoft.Data.Sqlite as licence-clean dependencies? *Default: yes.*
18. **Q-N** Allow the WebView2 runtime (network blocked, scripts off) for saved HTML/SVG? *Default: no, pure WPF reader.*
19. **Q-O** File-size cap for documents 500 MB (raise with confirm)? *Default: yes.*
20. **Q-P** "Open with FPM" as an unchecked installer task? *Default: yes.*
21. **Q-AV** Where does Documents live: inside FPM as a normal part, or an optional installer component? *Default: normal part (size no longer matters).*
22. **Q-AW** Priority for v1.x: rank your top daily needs among Documents, Downloads, Audio Guard, Cleaner v2, Organizer, Process v2, Toolbar v2, Toolbox v2. *Default order: Hygiene → Downloads → Audio Guard → Cleaner v2 → Process → Toolbar/Popups → Organizer → Documents → Toolbox.*

**D. Release, repo, and owner info**
23. **Q-AH** Ship v1.0.0 with Windows/Android debloat labelled **Experimental** until the owner-run tests pass? *Default: yes.*
24. **Q-AX** Your email address to show in About/README, and the 2–3 sentence bio you want (or let the agent write a neutral one)? *Default: neutral bio; email needed from you.*
25. **Q-AY** Contributions: accept outside pull requests with DCO sign-off? *Default: yes.*
26. **Q-AZ** Are you willing to run the VirusTotal/Windows Security false-positive checks on each installer yourself? *Default: yes.*
27. **Q-BA** Enable these GitHub settings (secret scanning + push protection, Dependabot, private vulnerability reporting, branch protection, Discussions)? *Default: all yes; you click them.*
28. **Q-T** Where did IconGen's glyph shapes come from (own drawing, Fluent UI System Icons, other)? The agent will check, but you know. *Default: agent audits.*
29. **Q-BB** Languages: English first with RTL-ready layout; add Urdu (and import MDM's translations for Downloads) in v1.3? *Default: yes.*
30. **Q-BC** Local AI: which loopback server do you have (Ollama, LM Studio, llama.cpp, none), and may Documents send text to it **only with per-document consent**? *Default: any OpenAI-compatible loopback endpoint; consent per document.*
31. **Q-BD** Audio Guard: which wireless earphones do you use (model)? It tells us whether Windows exposes their battery. *Default: unknown → "Unavailable" path tested.*
32. **Q-BE** Do you want a project website (GitHub Pages) or just the README? *Default: README only.*

## 42. Canonical card order and reading guide (replaces the scattered tables for execution)

**Rule for every card:** read `AGENTS.md`, §0–§4, **only the sections named here**, then do the card. Max ~15 files and one session per card; if bigger, split and say so. Cards numbered below are new in v9.4; earlier V9-xx cards keep their meaning.

| Order | Card | Reads | Goal |
|---|---|---|---|
| 1 | V9-00a | §12, §21.1 | remote history check |
| 2 | V9-00 | §1, §8, §14, §37 | baseline, inventory of existing Rust, reference reads, file map |
| 3 | V9-49 | §38 | **.NET 10 retarget** (branch, gates, VM installer test) |
| 4 | V9-49b | §38 | merge/organize Rust into `rust/` workspace, CI Rust stage |
| 5 | V9-01 / 01b / 02 / 03 | §13, §21 | hygiene, history rewrite, licence gates |
| 6 | V9-04 / 05 | §7a | rule engine + Rules page |
| 7 | V9-73 / 74 / 76 | §37 | helper threat model, schema migrations, governance files |
| 8 | V9-26 / 27 | §15 | release pipeline dry run; repo health files → **v1.0.0 (owner tags)** |
| 9 | V9-80 | §39.5 | MDM licence and architecture audit, vendoring plan |
| 10 | V9-81 | §39.2 | engine + sidecar + IPC, resume, queues, limits (tests on labserver) |
| 11 | V9-82 | §39.4 | Downloads page, mini window, toolbar widget, popups |
| 12 | V9-83 | §39.2 | browser extension + native host install/remove, CLI switches |
| 13 | V9-84 | §39.2 | videos (yt-dlp/ffmpeg), torrents (off by default), API/MCP (off by default) |
| 14 | V9-85 | §39.4 | integrations: Organizer, Cleaner, Documents, Rules, Activity |
| 15 | V9-10…12 | Phase 2 | Audio Guard |
| 16 | V9-13…15, 28…30, 35…37 | Phase 3, §16, §22 | Cleaner v2 and features |
| 17 | V9-16, 17 | Phase 4 | Process v2 |
| 18 | V9-19, 20, 42, 43, 44, 45 | §24, §25 | Maximize flyout, Toolbar v2, popups |
| 19 | V9-38…41 | §23 | Organizer, favorites, modes, timeline |
| 20 | V9-50…72 + 86 | §30–§36, §40 | Documents suite (+ **V9-86** added families in §40) |
| 21 | V9-75, 77, 78, 79 | §37 | AV false positives, uninstall/upgrade tests, debloat guard, perf budgets |
| 22 | V9-06, 07, 08, 09, 18, 21, 22, 24, 31–34, 46–48, 72 | their sections | About, scrolling, motion, debloat UX, Toolbox, polish, accessibility |

**Releases:** v1.0.0 (.NET 10, hygiene, current features; debloat Experimental) → v1.1.0 (**Downloads**, Audio Guard, Cleaner v2, Process v2, About) → v1.2.0 (popups, Toolbar v2, §16–§18 features) → v1.3.0 (Organizer, modes, search, trends, Urdu) → v1.4–v1.6 (Documents waves).
**Feature freeze rule:** no new feature cards are added during a release's final week; only fixes and evidence.

## 43. Acceptance additions
- [ ] Solution builds on .NET 10 with 0/0 and all tests; Rust `cargo test/clippy/deny/audit` green; installer builds with the Rust stage.
- [ ] Downloads: pause/resume/crash-recovery proven against `mdm-labserver` faults; scheduler and shutdown countdown work; Mark of the Web set on every file; nothing auto-runs.
- [ ] Network allow-list test passes (only Downloads + manual updates + loopback AI use the network).
- [ ] Browser integration installs and **removes cleanly** (registry entries listed and verified gone).
- [ ] API and MCP are off by default; enabling them shows a clear explanation; every MCP action is logged.
- [ ] Downloads list scrolls smoothly with 10 000 rows (perf trace: no frame over 33 ms on the owner's PC).
- [ ] MDM licence check and `UPSTREAM.md` exist; every vendored file keeps its header and attribution.

---

# v9.5 ADDENDUM — engineering standards, .NET/Rust split, full download manager, debloat hardening, stability audit, structure, Git (2026-12-14)

> Appended after §43. **Where v9.5 disagrees with earlier text, v9.5 wins.** Sections: §44 facts check · §45 agent skills ·
> §46 .NET vs Rust · §47 download manager · §48 debloat hardening · §49 UI/UX + stability audit · §50 directory structure ·
> §51 Git workflow · §52 cards and questions.

## 44. Fact check of the owner's reference summaries (done 2026-12-14)

| Claim in the owner's summary | What I could verify | Stance in the plan |
|---|---|---|
| MDM has ~24.2k stars, 87 languages, crates `mdm-remote`, `mdm-aria2`, `mdm-crash`, `mdm-debrid`, `mdm-extract`, `mdm-geo`, an Android app, Rust 1.98+, CMake/LLVM/NASM | My page read is a **stored copy dated 2026-11-04**: 21 stars, 22 commits, 86 languages, crates `mdm-engine/app/cli/mcp/nmhost/ipc/tools/torrent/labserver`, Rust 1.95+, no CMake/LLVM/NASM. The repo may have grown since; I cannot tell. | Treat the owner's list as **claimed**. Card V9-80 reads the real workspace in `reference/misterdownloadmanager` (`Cargo.toml` members, `build.rs`, README) and the plan adapts. Star counts are irrelevant to engineering and are not used. |
| MDM licence "GPL-3.0" | GitHub label "GPL-3.0"; README (Nov copy) says "version 3 or (at your option) any later version". | V9-80 reads per-file headers. Only crates whose headers say "or later" (or whose licence permits it) are vendored into a GPL-3.0-or-later FPM. |
| UAD licence "GPL-3.0" | Live read today of `Cargo.toml`: `license = "GPL-3.0"`, version 0.5.1, no `license-file`. In SPDX, plain `GPL-3.0` is the deprecated alias for **GPL-3.0-only**. The `LICENSE` text and file headers were **not** read. | Under your own rule (Q-I): "only" or unclear ⇒ **no UAD-derived data or code in FPM**. Android debloat is built from first-party data and the *ideas* of UAD (categories, safety ladder, logging, multi-user). V9-03 still reads the real text and may reverse this only if it clearly says "or later". |
| Win11Debloat is MIT | Taken from your summary and the earlier plan; not re-read. | V9-00 re-reads its `LICENSE`. MIT ⇒ data port with attribution. |
| Model "Freebuff (DeepSeek V4.1 Flash Efficient)" | I cannot verify this model name or its limits. | §45 assumes a **modest effective context** and weak long-range consistency, so every rule favours small steps and verification by command output. |

## 45. Agent skills and development guidelines (for FreeBuff)

Files to install: `docs/readiness/skills/fpm-agent-operating-rules.md`, `fpm-coding-standards-dotnet.md`, `fpm-coding-standards-rust.md`,
`fpm-scripts-and-registry-safety.md` (supplied in the v9.5 package). They are read on **every** card in addition to the two older skills.

### 45.1 Operating rules (efficient-model discipline)
1. **One card, ≤ 15 files, one session.** If the card grows, stop and split it; write the split in AGENT_STATE.
2. **Read before write, minimal context:** open the card file, then at most 6 source files before the first edit (raised from 3 by §53). Use `grep`/search to find usages instead of reading whole projects.
3. **Plan first:** write a numbered checklist (≤ 10 items) into AGENT_STATE, then execute it item by item and tick it off.
4. **Compile after every small change group** (one project at a time), tests after each project is green. Never stack ten edits before the first build.
5. **Never guess an API, package version, path, flag or licence.** Verify with `dotnet list package`, `cargo doc`/`cargo tree`, `--help`, reading the source, or reading the licence file. If it cannot be verified, write "Unavailable/unknown" and ask.
6. **No big-bang edits:** no mass renames, no formatting-only diffs mixed with logic, no moving folders except in the card that says so (`git mv`, one project per commit).
7. **Small outputs:** pipe long command output to a file and show the last 40 lines; never paste whole files into chat; use targeted edits.
8. **Checkpoint** into AGENT_STATE every ~30 tool calls (what is done, what is next, last build/test result), so a context reset loses nothing.
9. **Stop-and-ask triggers:** a licence is unclear; a change would delete user data; a new network call; a new helper command; a push, tag or setting; a test needs a real device; a gate fails twice for the same reason.
10. **Honest evidence:** PROGRESS_LOG states commands run, numbers, screenshots, and **what was not checked**. "Should work" is not evidence.
11. **Anti-patterns that fail review:** stubs/TODOs/fake data; swallowing exceptions; `.Result`/`.Wait()`; `Task.Run` around blocking I/O to "fake" async; `unwrap()` in non-test Rust; copy-pasted Microsoft text; logging personal paths; raising the lint ratchet; disabling a failing test.
12. **Git hygiene for the agent:** commit per green card with a conventional message and the attribution lines the session requires; **never push, tag, merge to main, or change repo settings**.

### 45.2 C# / .NET 10 standards
- Language/runtime: the SDK's stable C# version, **no preview features**; `Nullable` enabled; `TreatWarningsAsErrors`; `AnalysisLevel` latest; `.editorconfig`, `Directory.Build.props` and **central package management** (`Directory.Packages.props`), deterministic builds, SBOM from the build.
- Architecture: Core (models, interfaces) ← Services ← ViewModels ← App; DI via `Microsoft.Extensions.*`; MVVM with CommunityToolkit.Mvvm source generators; **no logic in code-behind**; views never touch services directly.
- Async: async all the way, `CancellationToken` on every long operation, **never block the UI thread** (no `.Result`, `.Wait()`, `Thread.Sleep`, synchronous file/registry/WMI on the UI thread); use `Channel<T>`/`IAsyncEnumerable` for streams; marshal to UI via Dispatcher only in the view layer.
- Resources: `IDisposable`/`IAsyncDisposable`, `SafeHandle` for native handles, `LibraryImport` (source-generated P/Invoke), COM behind interfaces so tests use fakes.
- Data: immutable records for models, `System.Text.Json` with source generation and `schemaVersion`, atomic file writes (temp → flush → rename), no mutable statics.
- Errors: typed results for expected failures, exceptions only for exceptional ones; never `catch (Exception)` without logging and either rethrow or a visible, tested fallback; user-facing messages say what happened and what to do.
- Logging: `ILogger`, structured, **no personal paths/URLs/user names** unless the owner enabled verbose logging; redaction helper in Core.
- Testing: xUnit with the repo's existing assertion/mocking libraries (check first; prefer hand-written fakes); every bug fix has a regression test; every new safety rule has a refusal test; deterministic time via an injected clock.
- Performance: virtualize lists > 100 items, freeze brushes/geometries, avoid per-frame allocations in animations, measure before optimizing.

### 45.3 XAML / WPF standards
Design tokens only (no hard-coded colors, sizes, durations); control templates and styles in resource dictionaries; every interactive element has `AutomationProperties.Name`; keyboard order and focus visuals; Light/Dark via dynamic resources; layouts verified at 360/460/640/1280; reduced motion respected; every new window derives from `FpmWindow`; files < 400 lines; lint-xaml ratchet never raised.

### 45.4 Rust standards (sidecar and any native kernel)
- Workspace with pinned toolchain; edition as in the vendored upstream; `cargo fmt`, `clippy -D warnings`, `cargo test`, `cargo deny`, `cargo audit` in CI.
- `#![forbid(unsafe_code)]` in every crate except one audited FFI module; no `unwrap()`/`expect()`/`panic!` outside tests (use `?` with `thiserror` in libraries, `anyhow` only in binaries); `catch_unwind` at any FFI boundary.
- Async runtime as upstream uses; **bounded channels**, timeouts on every network and IPC operation, cancellation on shutdown, no blocking calls on async threads.
- IPC types with `serde` + `#[serde(deny_unknown_fields)]`, explicit `protocol_version`, size limits, authenticated pipe; contract tests against golden JSON shared with the C# side.
- Files: preallocate, write to a temp/part file, **atomic rename on completion**, journal for resume, Windows long-path and reserved-name handling, never trust server file names (sanitize `Content-Disposition`), no writing outside the chosen folder.
- TLS: rustls or the platform's verifier as upstream; **never** accept invalid certificates silently; proxies via system settings by default.
- Tests: property tests for range/segment math, fault-injection tests via the lab server, fuzz targets for header/range/URL parsers.
- Logging with `tracing`, no URLs or paths unless verbose is enabled.

### 45.5 Scripts, registry and process safety (for build tools and debloat)
- Dev/build scripts: `Set-StrictMode -Version Latest`, `$ErrorActionPreference = 'Stop'`, parameter validation, UTF-8 **with BOM** if non-ASCII, no `Invoke-Expression`, never download-and-run, never edit the user's machine settings outside a documented switch.
- Runtime changes (debloat, tweaks, services) are **typed C# actions**, never ad-hoc PowerShell strings; the helper accepts only catalog ids, not paths or commands.
- Registry: right hive and WOW64 view, record type and prior value before writing, verify by reading back, undo from the journal; no deletion of keys outside the catalog.
- Processes: arguments passed as an array (never concatenated), no shell, timeouts, captured output size caps, known exit codes handled.

### 45.6 Definition of done (every card)
Build 0/0 · tests green incl. new ones · gates (lint, contrast, IconGen, i18n, `repo-audit`, `ignore-check`, Rust gates if touched) · no new network use outside the allow-list · UI at 4 widths × 2 themes with reduced motion · keyboard + automation names · no UI freeze > 100 ms in a trace for the touched flows · PROGRESS_LOG evidence with the "not checked" list · CHANGELOG · AGENT_STATE · one commit.

## 46. Hybrid architecture: .NET 10 (C#) vs Rust, component by component

**Decision rule.** Use **C#** by default (Windows APIs, COM, WMI, registry, WPF, existing tests). Use **Rust** only when at least one is true: (a) a long-running network/IO engine that must not crash the UI; (b) a hot loop a benchmark proves ≥ 2× faster; (c) a tiny standalone executable is required (native-messaging host); (d) the upstream we reuse is Rust and vendoring is cheaper and safer than porting.

| Component | Language | Why | Boundary |
|---|---|---|---|
| WPF shell, pages, popups, toolbar, tray, motion kit, Icon3D | **C#/XAML** | native UI, UIA, existing 838 tests | — |
| ViewModels, navigation, settings, i18n | **C#** | MVVM, resx pipeline | — |
| Rule engine (facts → insights), Settings → Rules | **C#** | needs live Windows facts; easy to test | — |
| Cleanup engine, SafetyGuard, scoring, orphan detection, quarantine, restore point | **C#** | registry/MSIX/shell APIs, safety-critical, already tested | hashing kernel may call Rust later |
| Elevated helper (`FPM.Helper`) | **C#** | existing typed pipe and tests; Windows privileges | named pipe (typed commands) |
| Process/Startup/Storage/Memory/Health pages and sensors | **C#** | WMI, PDH, performance counters | — |
| Audio Guard (Core Audio, power events, battery, tray) | **C#** | COM + WinRT + notifications; no heavy compute | — |
| Windows debloat catalog and executor | **C#** | registry, Appx `PackageManager` API, services | helper for HKLM |
| Android debloat (ADB wrapper, package logic, logs) | **C#** | spawns the user's `adb.exe` with array arguments; parsing is simple | process boundary |
| Toolbox tools (JSON/Base64/regex/PATH/ports/etc.) | **C#** | trivial, UI-bound | — |
| Documents: viewers/editors/convert/OCR/signing UI | **C#** | OOXML, PDFium bindings, `Windows.Media.Ocr` are .NET/WinRT; WPF rendering | isolated `FPM.DocHost` (C#) |
| Documents: archive reading and safe extraction | **C#** first; reuse **Rust `mdm-extract`** only if V9-80 shows it is safer/faster and licence-clean | zip-slip/bomb defences already needed in both | process or FFI |
| **Download engine** (segmentation, rebalancing, resume, retry, limits, queues, scheduler) | **Rust** | long-running IO engine, upstream is Rust, crash isolation | sidecar `fpm-dl.exe`, named-pipe IPC |
| Torrents (librqbit), yt-dlp/ffmpeg/gallery-dl runners | **Rust** (in sidecar) | upstream integration | sidecar |
| **Native-messaging host** | **Rust** | tiny, no runtime dependency, browsers launch it | stdin/stdout ↔ sidecar pipe |
| Local API, MCP server, CLI | **Rust** (sidecar/CLI binary), off by default | upstream, shares the engine | loopback / stdio |
| Browser extensions (Chromium family, Firefox) | **JavaScript** (MV3 where required) | browser requirement | native messaging |
| Native scan kernel (parallel walk, hashing, duplicates, perceptual hash) | **Rust, optional** | adopt only if benchmark ≥ 2× on the owner's PC | C-ABI cdylib with `catch_unwind` |
| Crash/freeze reporting (local) | **C#** (in-app watchdog + local dump option) | WPF dispatcher hooks; never uploaded | local files |
| Local AI helper client | **C#** | loopback HTTP client, consent UI | allow-listed |
| Installer (Inno Setup), `build-installer.ps1`, CI | **Inno/PowerShell/YAML** | existing pipeline | — |
| Contract tests (C# ↔ Rust IPC) | **both** | golden JSON files checked by xUnit and `cargo test` | files in `contracts/` |

Rules for the boundary: typed, versioned messages; every request has a timeout; supervisor restarts the sidecar with backoff; sidecar runs as the **current user** only (never elevated); the elevated helper never talks to the sidecar.

## 47. Download manager — full specification (modeled on Mister Download Manager)

### 47.1 Core capabilities (all required)
| Capability | Specification |
|---|---|
| **Segmented download with dynamic chunk allocation** | Probe with HEAD/`Range: bytes=0-0`; if ranges are supported split into segments; **work-stealing**: when a connection finishes, split the largest remaining segment in half (minimum segment size configurable, default 1 MiB) so all connections stay busy until the last byte; per-host and global connection caps; validate `ETag`/`Last-Modified`/length on every resume (restart if changed); sparse/pre-allocated file; no ranges ⇒ single stream with resume disabled and a visible note. |
| **Pause / resume / retry** | Journal beside the part file (`.fpmdl`) records segment map and validators; crash-safe resume on next start; retry with exponential backoff + jitter on timeouts/resets/5xx; honour `Retry-After` for 429/503; no blind retry on 4xx; per-download retry limits; "Resume failed" explains why (server changed file, no range support, disk full). |
| **Queues** | Named queues with priority, max concurrent downloads, per-queue speed limit, drag-reorder, "start next when finished", "pause all", "stop on error". |
| **Scheduler** | Time windows and weekdays per queue, start/stop, bandwidth by schedule, post-actions (nothing / close FPM / sleep / hibernate / shutdown) with a cancelable 60 s countdown; never shuts down during a cleaner/debloat/audio action. |
| **Bandwidth/speed limiting** | Token-bucket per download, per queue, global; "only while I'm at the PC" (input idle detection), "limit on battery/metered Wi-Fi" through the rule engine. |
| **Auto-categorization and save-path rules** | Rules by extension, MIME type, domain, URL regex, size range → category + folder template (`{category}\{site}\{yyyy}\{MM}`); conflict policy (ask / rename / overwrite / skip); safe file names (strip reserved names, control chars, trailing dots/spaces, long paths); default categories Documents, Video, Music, Compressed, Programs, Other. Rules editable in a table with "test this URL". |
| **Browser extensions via Native Messaging** | Chromium family (Chrome, Edge; Brave/Opera/Vivaldi if upstream supports them and the owner wants them, Q-BI) and **Firefox**. Extension intercepts a download only when FPM is running and the user setting allows it; otherwise returns it to the browser. Media capture: detect media requests (progressive files, HLS/DASH manifests) and show a download button/menu; hand video pages to yt-dlp. Permissions minimal; no remote code; no page data leaves the PC. |
| **Native host registration** | Per-user keys only: Chromium `HKCU\Software\Google\Chrome\NativeMessagingHosts\<name>`, Edge `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\<name>`, Firefox `HKCU\Software\Mozilla\NativeMessagingHosts\<name>` (**verify each path against the browser's current documentation**), pointing at a JSON manifest in `%LOCALAPPDATA%\FPM\nmhost\`. Manifest `allowed_origins` (Chromium, extension id) / `allowed_extensions` (Firefox, gecko id) locked to FPM's own extension. "Install/Remove integration" shows exact keys and removes them cleanly. |
| **Video / media** | yt-dlp + ffmpeg (bundled, pinned, hash-verified), format/quality picker, subtitles, playlists, post-processing; gallery-dl only if the licence check passes and the owner wants it (Q-BG). |
| **Torrents** | librqbit via sidecar; file selection, seeding limits, magnet/.torrent handling; **off by default**; no search/indexers. |
| **Integrity** | Optional checksum entry (SHA-256/MD5) verified after completion; Mark of the Web on every file; AV scan hook through Windows Security on demand. |
| **UX** | Downloads page, mini window, toolbar widget, finished popup (§39.4), history with search/export, import/export of settings and rules. |

### 47.2 Decision for each crate/feature in the owner's list (adopt / defer / exclude)
| MDM component (as claimed) | Decision | Reason |
|---|---|---|
| `mdm-engine`, `mdm-ipc`, `mdm-tools`, `mdm-nmhost`, `mdm-torrent`, `mdm-cli`, `mdm-mcp` | **Adopt** (vendor after V9-80) | core download manager; MCP/API off by default |
| `mdm-labserver` | **Adopt for tests only** | loopback fault injection |
| `mdm-extract` (zip, tar, gz, xz, 7z, RAR) | **Adopt if licence-clean** | post-download extraction; **verify RAR handling licence** (RAR decoders often carry restrictive terms) and add zip-slip/bomb caps |
| `mdm-crash` (crash/freeze reports, minidumps) | **Adopt the idea, local only** | minidumps can contain personal memory; never uploaded; user-initiated sharing with a warning |
| `mdm-aria2` | **Defer** | external aria2 control is niche; add later if wanted |
| `mdm-debrid` (Real-Debrid, AllDebrid, Premiumize, TorBox, Mega-Debrid) | **Defer, owner approval needed** | third-party accounts and API keys; new network destinations (L26 allow-list change); keys only in Credential Manager |
| `mdm-remote` (HTTPS remote control, pairing, send-to-device) | **Exclude from v1.x** | large attack surface (remote control of a PC); revisit only with a threat model and owner approval |
| `mdm-geo` (IP-based country lookup) | **Exclude** | an outbound lookup that discloses the user's IP is telemetry-like (L27) unless it uses a fully offline database |
| Android companion app (Kotlin) | **Out of scope** | separate product |
| `mdm-app` (egui UI) | **Not used** | FPM keeps one WPF UI (§38) |
| 87 languages | **Import for the Downloads page** after per-file licence check; RTL test | i18n |
| Rust 1.98+ / CMake / LLVM libclang / NASM on Windows | **Install only if the vendored crates really need them** (read `Cargo.toml`, `build.rs`) | they raise CI time and the owner's setup; record exact prerequisites in `docs/dev/BUILD_RUST.md` |

### 47.3 Production-readiness criteria
Fault-injection matrix on the lab server (drops mid-segment, slow servers, wrong lengths, changed ETag, 206/200 confusion, redirects, 429/503 with Retry-After, TLS errors, hostile `Content-Disposition`); large files > 4 GB; 10 000-item queue; disk full; path too long; file locked by antivirus; proxy and IPv6; Unicode names; crash at every stage then resume; 24-hour soak with random pause/resume; memory per active download measured and logged. FPM publishes **its own** measured numbers only.

## 48. System optimization and debloat enhancements

### 48.1 Windows (inspired by Win11Debloat, MIT — data port with attribution; never run its scripts)
- **Catalog, not scripts:** every tweak is a typed catalog entry (`id`, title, plain effect, risk Safe/Caution/Advanced, applies-to Windows 10/11 and build range, scope current-user / all-users, `Apply` and `Revert` operations, how to read current state). Source: Win11Debloat's feature list ported to JSON with a provenance field.
- **Categories to cover:** preinstalled app removal; privacy and telemetry; AI features (Copilot, Recall, AI in Edge/Paint/Notepad); system tweaks (context menu, mouse acceleration, Sticky Keys, Storage Sense, startup delay, fast start-up, lock screen, BitLocker auto-encryption, Modern Standby network); Windows Update controls (**Advanced** with a plain warning that it can leave the PC unpatched); appearance (dark mode, transparency, animations, spotlight); Start/Search (pinned apps, recommendations, Bing/Copilot in search, WebView2 memory option); taskbar (alignment, widgets, End Task, buttons); File Explorer (default location, extensions, hidden files, nav pane, drive letters); multitasking (snap, Alt+Tab); optional features (Sandbox, WSL); Xbox Game Bar; other browser bloat. Windows 10 vs 11 applicability is checked per tweak.
- **Safe registry handling (the 6-step contract):** read current value and type → write the prior state to the run journal → apply with the correct hive/WOW64 view → read back and verify → log → undo from the journal. HKLM changes go through the helper as **catalog ids only**.
- **App removal:** use the Windows package-management API (current user by default); "all users/provisioned" is Advanced with typed confirmation; show what will be removed, with a reinstall path (Store link).
- **Other-user and Default-user (Sysprep-style) changes:** Advanced, off by default, extra confirmation, dry-run mandatory.
- **Guardrails:** restore point + registry export before Apply; build-number guard (skip with reason if the Windows build is outside the tweak's range); Explorer restart handled; dry-run diff; per-tweak result table (Applied/Skipped/Failed + reason); one-click **Undo this run**; export/import selection (JSON, no personal data).
- **Never:** execute `Win11Debloat.ps1` or any downloaded script; run PowerShell built from user or catalog strings; touch Microsoft PC Manager or protected components.

### 48.2 Android (inspired by Universal Android Debloater — **ideas only; UAD-derived data is not used** unless V9-03 proves "or later")
- **Design ideas to implement from scratch:** safety ladder (Recommended / Advanced / Expert / Unsafe-hidden), uninstall vs **disable** vs restore, multi-user (`--user N`, work profiles), multi-device with serial picker, export/import of the selection in **FPM's own JSON** (and a plain-list importer for a file the user supplies), full action log, re-run reminder ("OEM updates may reinstall removed apps").
- **Data source:** a small first-party starter list (protected packages and documented safe-to-disable system apps, from Android's public documentation and the device's own `pm list packages`), plus an **import-your-own list file** feature: the *user* may import a community list they obtain themselves; FPM does not bundle it.
- **ADB handling:** the user picks their `platform-tools` folder (FPM does not bundle it, Q-BH); on selection FPM runs `adb version` and `adb devices`, reports `unauthorized/offline/no device` clearly, uses **array arguments** (no shell), timeouts, output caps, and a closed set of operations: list, uninstall `-k --user N`, disable-user, enable/`install-existing`, backup list.
- **Safety:** protected packages unselectable; "Unsafe" hidden; nothing runs before review; every action logged with device serial **redacted in support bundles**; worst case guidance (bootloop → factory reset) shown honestly; root not required or offered.
- **Tests:** fake `adb` executable returning canned output; parser tests for odd package names; refusal tests for protected packages; multi-user and multi-device cases.

## 49. UI/UX overhaul and stability audit

**UI principles:** one navigation model (rail → page → sub-page with back arrow + Pop-out), consistent card/list patterns, responsive breakpoints (360/460/640/1280), tokens only, smooth scrolling (wheel pass-through, virtualization, inertia where WPF allows), motion kit with reduced-motion support, clear empty/Unavailable/error states, progress for anything > 300 ms, cancel for anything long.

**Stability framework (new, card V9-91):**
1. Global handlers: `Dispatcher.UnhandledException`, `TaskScheduler.UnobservedTaskException`, `AppDomain.UnhandledException` → a local crash dialog with a **redacted** report, "Restart", no upload.
2. **UI-thread watchdog:** a heartbeat on the dispatcher; if stalled > 2 s, log a local diagnostic (stack of the UI thread via a helper thread) and surface "FPM was busy" in diagnostics.
3. **Blocking-call guard:** analyzers (e.g. the VS threading analyzers — verify licence/version) plus a test that fails if known blocking calls appear in ViewModels/Views.
4. **UIA smoke test** (`tools/smoke`): launches FPM `--dev`, visits every page and popup, switches theme and width 3 times, opens/closes each popup, and fails on any exception or freeze.
5. **Soak test:** 30-minute loop of navigation + sensors + toolbar with memory/handle counts logged; growth beyond a threshold fails.

**Feature audit matrix (card V9-90):** generate `docs/readiness/FEATURE_AUDIT.md` with one row per feature (Home/Boost, Health check, Deep cleanup, Storage, Startup, Process, Memory, Toolbox tools, Settings, Debloat Windows/Android, Toolbar, popups, onboarding, Restore/Agents, Troubleshoot, About, Audio Guard, Downloads, Documents…). Columns: workflows · happy path · empty/Unavailable · error paths · cancel · long-running without freeze · keyboard · automation names · 4 widths × 2 themes · reduced motion · perf trace · result (PASS/FAIL + evidence). **Every FAIL becomes a fix card** (V9-92…); features are not "done" until their row is PASS.

## 50. Directory structure (target; migrate gradually, never mass-move)

```
FPM/
├─ app/                           # .NET 10 solution (existing layout kept; V9-00 verifies names)
│  ├─ PCManager.sln
│  ├─ PCManager.Core/             # models, interfaces, AuthorInfo, redaction helpers
│  ├─ PCManager.Services/         # cleanup, audio, process, rules, debloat, adb, downloads client
│  ├─ PCManager.ViewModels/
│  ├─ PCManager/                  # WPF app: Views/, Themes/, Controls/, Assets/ (Brand, rules, icons)
│  ├─ PCManager.Helper/           # elevated typed helper
│  ├─ PCManager.Documents/        # document suite (later waves)
│  ├─ PCManager.DocHost/          # isolated document process (later)
│  └─ tests/PCManager.Tests/ (+ smoke/ contract/)
├─ rust/                          # Cargo workspace (own toolchain, own CI job)
│  ├─ Cargo.toml  rust-toolchain.toml  deny.toml  UPSTREAM.md
│  └─ crates/
│     ├─ fpm-dl-engine/ fpm-dl-ipc/ fpm-dl-tools/ fpm-dl-torrent/ fpm-dl-extract/
│     ├─ fpm-dl-cli/ fpm-dl-mcp/ fpm-nmhost/ fpm-dl-labserver/ (test-only)
│     └─ fpm-scan/                # optional native kernel (only if benchmark justifies)
├─ extensions/
│  ├─ chromium/                   # MV3 extension for Chrome, Edge (and other Chromium browsers)
│  ├─ firefox/                    # Firefox build (gecko id, allowed_extensions)
│  └─ shared/                     # common JS, manifests templates, tests (e2e)
├─ contracts/                     # golden JSON for the C# ↔ Rust IPC, JSON Schemas, rule schema
├─ data/                          # shipped data, never code
│  ├─ debloat/windows/ (catalog JSON + provenance)   ├─ debloat/android/ (first-party starter list)
│  ├─ rules/ (also copied into the app Assets)        └─ categories/ (download categories, app aliases)
├─ scripts/                       # first-party DEV/BUILD scripts only (PowerShell, bash)
│  └─ (no runtime PowerShell/ADB scripts: runtime actions are typed C#; ADB is the user's adb.exe)
├─ tools/                         # gates: lint-xaml.ps1, contrast-check.ps1, IconGen/, repo-audit.py, ignore-check.py, smoke/
├─ assets/                        # brand art, social preview, installer images (own art only)
├─ docs/
│  ├─ readiness/ (PROGRESS_LOG, PHASE2_PLAN, skills/, FEATURE_AUDIT.md)
│  ├─ legal/  dev/  branding/  images/ (own screenshots)  freebuff/ (git-ignored)
├─ reference/                     # git-ignored: win11debloat, universal-android-debloater, misterdownloadmanager, Audio Guardian Python, REA
├─ .github/ (workflows, ISSUE_TEMPLATE, dependabot, CODEOWNERS)
├─ installer.iss  build-installer.ps1  installer-output/ (ignored)
└─ README.md LICENSE CHANGELOG.md SECURITY.md PRIVACY.md CONTRIBUTING.md CODE_OF_CONDUCT.md THIRD_PARTY_NOTICES.md
```
Notes: `installer.iss` stays at the repo root (AppId never changes). Folders that do not exist yet are created by the card that first needs them. A rename or move happens only in a card that says so, with `git mv`, one project per commit, build green after each.

## 51. Git workflow (final step) — who does what

`[AGENT]` = local commands the agent may run. `[OWNER]` = you run it (push, merge, tag, settings). The branch you called the ".net branch" is named **`net10`** here; use your real name if it differs.

**0. Preconditions (do not skip)**
1. `[OWNER]` V9-00a and V9-01b are finished: the history rewrite touched **all refs, including `net10`**, and `docs/readiness/HISTORY_REWRITE.md` shows the blob gone. Otherwise the branch you merge still contains the Microsoft installer.
2. `[AGENT]` Working tree clean: `git status` shows nothing to commit; `git branch --show-current` → `net10`.

**1. Verify everything on `net10`** `[AGENT]` (record numbers in PROGRESS_LOG)
```
dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore        # 0 warnings, 0 errors
cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false && cd ..
powershell -NoProfile -File tools/lint-xaml.ps1 -Strict
powershell -NoProfile -File tools/contrast-check.ps1
python tools/repo-audit.py && python tools/ignore-check.py
cd rust && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo deny check && cd ..   # once rust/ exists
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Portable   # installer + portable zip + SBOM + checksums
```
If any command fails: fix, re-run **all** of them.

**2. Commit** `[AGENT]` One conventional commit per card (`feat:`, `fix:`, `chore:`, `docs:`), signed off (`git commit -s`), with the session's attribution lines. Final check: `git log --oneline origin/main..net10`.

**3. Normalise line endings once** `[AGENT]` (only if `.gitattributes` changed): `git add --renormalize .` in its own commit `chore: renormalize line endings`.

**4. Safety tag for rollback** `[OWNER]`: `git fetch origin && git tag pre-net10 origin/main && git push origin pre-net10`.

**5. Bring `main` into the branch** `[OWNER or AGENT locally]`: `git fetch origin && git merge origin/main` (merge, not rebase, so shared history is not rewritten). Resolve conflicts, then **repeat step 1 completely**.

**6. Push the branch** `[OWNER]`: `git push -u origin net10` (normal push; no force).

**7. Open the pull request** `[OWNER]`: `gh pr create --base main --head net10 --title "Move FPM to .NET 10; Rust download engine; v1.0.0 baseline" --body-file docs/readiness/PR_BODY.md`. Check: CI green; `git diff --stat origin/main...net10` shows no `reference/`, `rea/`, installers, secrets; the PR body lists what was **not** verified.

**8. Merge** `[OWNER]`: in GitHub choose **"Create a merge commit"** (keeps one commit per card; do not squash). CLI equivalent: `gh pr merge --merge`. Local alternative: `git switch main && git pull && git merge --no-ff net10 && git push origin main`. Never force-push `main`.

**9. After the merge** `[OWNER]`: `git switch main && git pull`; rebuild and retest from `main` (step 1); then create the tag yourself: `git tag -a v1.0.0 -m "FPM 1.0.0" && git push origin v1.0.0`; the release workflow builds a **draft** release; verify the checksums; publish. Delete the branch only after the tag: `git push origin --delete net10`.

**10. Rollback if needed:** `git revert -m 1 <merge-commit>` on `main` (new commit; no history rewrite), or return to tag `pre-net10`.

## 52. New cards and questions

| ID | Card | Reads |
|---|---|---|
| V9-86a | Install skill files (operating rules, C#, Rust, scripts/registry) and wire them into AGENTS.md | §45 |
| V9-87 | Engineering baseline: `.editorconfig`, `Directory.Build.props`, `Directory.Packages.props`, analyzers, warnings-as-errors check | §45.2 |
| V9-88 | Contract tests C# ↔ Rust (`contracts/` golden JSON) and `docs/dev/BUILD_RUST.md` | §46, §47 |
| V9-89 | Browser extensions: Chromium MV3 + Firefox, native host manifests, e2e script | §47.1 |
| V9-90 | Feature audit matrix generation (`FEATURE_AUDIT.md`) | §49 |
| V9-91 | Stability framework: handlers, watchdog, blocking-call guard, smoke + soak tests | §49 |
| V9-92 | Windows debloat catalog rebuild: 6-step registry contract, build guard, dry run, undo | §48.1 |
| V9-93 | Android debloat rebuild: first-party list, import-your-own, multi-user/multi-device, fake-adb tests | §48.2 |
| V9-94… | One fix card per FAIL row from V9-90 | §49 |
| V9-95 | Git workflow runbook: `docs/dev/RELEASE_RUNBOOK.md` and `docs/readiness/PR_BODY.md` template | §51 |

**Order:** V9-86a/87 right after V9-00; V9-88/89 with the Downloads wave (§42 row 9–13); V9-90/91 before v1.0.0 freeze; V9-92/93 after the rule engine; V9-95 before the first merge.

**New questions** (defaults if skipped):
| ID | Question | Default |
|---|---|---|
| Q-BF | Real name of the ".net branch"? | `net10` |
| Q-BG | `mdm-debrid`, `mdm-aria2`, `gallery-dl`: wanted at all, later? `mdm-remote` and `mdm-geo` stay excluded. | defer all three; exclude remote/geo |
| Q-BH | Keep "do not bundle Google platform-tools" (you pick your own folder)? | yes |
| Q-BI | Extension targets beyond Chrome, Edge and Firefox (Brave, Opera, Vivaldi)? | Chrome, Edge, Firefox first; others if upstream proves them |
| Q-BJ | Real context/size limits of your FreeBuff model, so I can size cards? | assume small; ≤ 15 files per card |
| Q-BK | May the agent create `PR_BODY.md` and the runbook (it still never pushes/merges)? | yes |

---

## 53. Owner decisions (2026-12-14 16:11) — close Q-BF to Q-BK

| ID | Decision | Effect in the plan |
|---|---|---|
| Q-BF | The branch is **`net10`**. | §51 commands stand as written. |
| Q-BG | Keep the default: **defer** `mdm-debrid`, `mdm-aria2`, gallery-dl; **exclude** `mdm-remote`, `mdm-geo`. | §47.2 unchanged; none of the five is built in v1.x. |
| Q-BH | Keep: FPM does **not** bundle Google platform-tools; the user picks their own folder. | §48.2 unchanged. |
| Q-BI | **Add Brave, Opera and Vivaldi** to the Chromium family (alongside Chrome and Edge) and Firefox. The owner notes these Chromium-based browsers can generally use Chrome Web Store extensions. | V9-89 targets: Chrome, Edge, Brave, Opera, Vivaldi, Firefox. See §53.1. |
| Q-BJ | Owner describes the FreeBuff preset (DeepSeek V4.1 Flash Efficient) as a free, ad-supported preset with a very large context window and a lowered reasoning-effort setting; it may be served in a quantized build. **I cannot verify these specifications.** | Card size stays ≤ 15 files; the read budget before the first edit rises from 3 to **6 files** (big context is not the limit, consistency under low reasoning effort is). Checklists, small builds and "verify by command output" stay mandatory. |
| Q-BK | The agent **may write** `docs/dev/RELEASE_RUNBOOK.md` and `docs/readiness/PR_BODY.md`; it still never pushes, tags or merges. | Card V9-95 is unblocked. |

### 53.1 Extension and native-host scope for the Chromium family
- One Chromium MV3 extension build serves Chrome, Edge, Brave, Opera and Vivaldi; Firefox has its own build.
- **Installing from the Chrome Web Store works on these browsers in general, but FPM's extension is not published** (Q-AK default: sideload). Until it is published, each browser needs the unpacked extension loaded in its developer mode; Opera may need its own steps. The agent writes per-browser instructions and tests each.
- **Native-messaging registration is not identical across browsers.** The agent must look up each browser's current documentation for: the HKCU registry key, the manifest folder, and whether the browser reuses Chrome's key. Do not copy key names from this plan or from memory; record the verified path and the doc URL per browser in `docs/dev/NATIVE_HOST.md`.
- Each browser gets its own row in the owner-run matrix (§10): install integration, capture a download, capture a video, remove integration (registry keys gone).
- A browser that cannot be verified is listed as "Unavailable — not tested" in the UI and README, not claimed.

---

## 54. FINAL canonical order (2026-12-15) — supersedes the order lines in §7, §19, §27, §35, §42 and §52

Gates are hard stops: do not start the next gate until the current one is green and the owner steps (⚑) are done. `⚑` = owner runs it.

| Gate | Order | Cards / steps | Notes |
|---|---|---|---|
| **G0 Facts and safety** | 1 | V9-00a remote check | read-only |
| | 2 | V9-00 baseline (file map, existing Rust, references, licences) | read-only |
| | 3 | V9-01 hygiene (audit tools, `.gitignore`/`.gitattributes`, provenance, recovery doc, logo placement) | |
| | 4 | **V9-01b history rewrite** → ⚑ force-push all refs and tags, ⚑ ask GitHub Support to purge caches | rewrite **before** creating `net10` so the branch is born clean |
| | 5 | V9-02 Microsoft-material audit and renames ("Capture & Act") | |
| | 6 | V9-03 licence gates (UAD, MDM, gitleaks) | |
| **G1 Engineering baseline** | 7 | V9-86a install skills · create local branch `net10` | agent may create the local branch; never pushes |
| | 8 | V9-87 engineering baseline (`.editorconfig`, props, analyzers) | |
| | 9 | **V9-49 .NET 10 retarget** · V9-49b Rust workspace + CI stage | rollback = `pre-net10` tag |
| | 10 | V9-04/05 rule engine + Rules page | |
| | 11 | **V9-17a no-network IL test** (L26) | needs the allow-list file |
| | 12 | V9-73 helper threat model · V9-74 schema migrations · V9-76 governance files | |
| **G2 Stabilise and release v1.0.0** | 13 | V9-90 feature audit matrix → V9-91 stability framework → fix cards (V9-94…) until every row is PASS or recorded as known issue | debloat labelled Experimental |
| | 14 | V9-75 antivirus false-positive prep · V9-77 install/upgrade/uninstall tests · V9-79 perf budgets | |
| | 15 | V9-26 release dry run (draft) · V9-27 README/GitHub presentation · V9-95 runbook and PR body | agent writes files only |
| | 16 | ⚑ §51 steps 4–9: safety tag `pre-net10`, merge `main` into `net10`, push, PR, **merge commit**, tag **v1.0.0**, verify checksums, publish | |
| **G3 v1.1.0** | 17 | Downloads: V9-80 → V9-88 → V9-81 → V9-82 → V9-83 + V9-89 → V9-84 → V9-85 | |
| | 18 | Audio Guard: V9-10 → V9-11 → V9-12 | owner hardware matrix |
| | 19 | Debloat rebuild: V9-92 (Windows) → V9-93 (Android) | |
| | 20 | Cleaner v2: V9-13 → V9-14 → V9-15 | Tier 3/4 gated |
| | 21 | Process v2: V9-16 → V9-17 · About: V9-06 | |
| **G4 v1.2.0** | 22 | Popups/toolbar/window: V9-44, V9-45, V9-19, V9-20, V9-42, V9-43 | |
| | 23 | Cleaner features: V9-28…V9-30, V9-35…V9-37 · App features V9-31…V9-34 | |
| | 24 | Scroll/motion polish: V9-07, V9-08, V9-09 | |
| **G5 v1.3.0** | 25 | Organizer V9-38…V9-41 · V9-46, V9-47 · Toolbox V9-21, V9-22 · Urdu/RTL V9-48 | |
| **G6 v1.4 → v1.6** | 26 | Documents: V9-50 … V9-72, V9-86 (added families) | one wave per release |
| **Always** | — | Before **every** release: V9-75, V9-77, V9-79 re-run; owner matrix §10 + §54.2; `repo-audit` + `ignore-check` clean | |

Debloat rule card V9-78 (build-number guard) is part of V9-92.

### 54.1 Dependencies that must not be reordered
1. History rewrite (4) before any push of `net10` or any new branch.
2. `net10` retarget (9) before Rust CI work depends on the .NET 10 SDK pin.
3. Rule engine (10) before Audio Guard, Cleaner v2 and Process insights.
4. No-network test (11) before any card that adds network use, so L26 is enforced from the start.
5. Contract tests (V9-88) before the sidecar is wired into the UI (V9-82).
6. Feature audit (13) before the v1.0.0 tag, so "done" means evidence, not belief.

### 54.2 Owner hardware-matrix additions (extends §10)
| # | Test | Pass condition |
|---|---|---|
| 13 | Kill the download sidecar mid-download, restart FPM | download resumes from the journal; file completes and checksum matches |
| 14 | Scheduler "shut down after queue", then cancel during the 60 s countdown | PC stays on; countdown cancels |
| 15 | For **each** browser (Chrome, Edge, Brave, Opera, Vivaldi, Firefox): install integration, capture a download, remove integration | capture works; after removal the registry keys listed in `docs/dev/NATIVE_HOST.md` are gone; untested browsers show "Unavailable — not tested" |
| 16 | Video download of a video you have the right to download | file saved; tools hash-verified at start |
| 17 | Torrents enabled in Settings, one lawful torrent (e.g. an open-source OS image) | works only after enabling; seeding limits honoured |
| 18 | Enable the local API and MCP | token required; MCP tools ask for confirmation; every call appears in the Activity timeline |
| 19 | Open a document containing a macro | opens read-only in Protected View; the macro does not run |
| 20 | Upgrade 1.0 → newer on a profile with settings, rules overrides, quarantine | everything intact; a backup of the old data exists |
| 21 | Uninstall | auto-start values and native-host keys removed; asks before deleting user data |
| 22 | Scan the installer with Windows Security and VirusTotal (owner action; uploads the file to a third party) | no unexpected detections, or a false-positive report prepared |
| 23 | SmartScreen warning on the unsigned installer | wording in README matches what you see |

### 54.3 Items added by this audit
`tools/repo-audit.allow.json` · logo files in `docs/branding/` and `app/PCManager/Assets/Brand/` · templates `NATIVE_HOST.md`, `BUILD_RUST.md`, `FEATURE_AUDIT.md`, `PR_BODY.md` · written `RELEASE_RUNBOOK.md` (card V9-95 verifies it) · card V9-17a · `OPEN_QUESTIONS.md` · `.gitignore` entries for `/ORDER.md` and extension build outputs · `ORDER.md` (the agent's memory file).
