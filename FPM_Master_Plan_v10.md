# FPM Master Plan v10.3 — Rust conversion FIRST, then everything else; feature chooser; themes; languages; debloat catalogs; self-updating Downloads engine; skills

Date: 2026-12-21 · Author: Claude (planner) · Executor: FreeBuff / DeepSeek V4.1 Flash Efficient · Owner: Farmanullah A.
**v10.3 change (2026-12-22): audit against the real repo; §28 corrects v10.2 and wins over earlier sections.**
**v10.2 change (2026-12-21 23:00, owner request 17:52 and answers): adds §21 gap review, §22 feature registry + first-run chooser, §23 theme studio, §24 languages (English, Urdu, Hindi, Sindhi first), §25 third-party integration (UAD rebuilt first-party; Win11Debloat, Win-Debloat-Tools, MDM), §26 more features, §27 the 57 GB investigation and folder consolidation; 10 new skills; new cards (§16); new questions Q-V10-16…20.**
**v10.1 change (2026-12-21 13:00, owner request): the order is now (1) run `rust-anything` and convert the whole app to Rust on branch `rust-port`, (2) reach parity and ship v2.0.0, (3) only then build every new feature and the full MDM/update work. §3, §4.2, §16, §18, §19 are rewritten for this order; §20 lists the skill files the agent must use.**
Precedence: **v10 → v9 (`FPM_Master_Plan_v9.md`, still the detailed spec for every feature it describes) → v8.2 → older.** Where v10 and v9 disagree, v10 wins. Nothing in v10 weakens a law; it adds L30–L36.

---------------------------------------------------------------------------------------------------

## 0. How to read this file (for the agent)
1. Read `AGENTS.md` → `ORDER.md` → this file §1–§5 and §10 → `AGENT_STATE.md` → **one** card from §16. Re-read §1, §10 and §19 every ~30 tool calls.
2. v10 is a **plan and a set of prompts**. It does not claim anything is built. Every statement about the repo in §1 was read on 2026-12-21 from a shallow clone of `main` at `0c25b81`; anything marked **Unverified** must be checked by a card before you rely on it.
3. One card per session, ≤ 15 files, evidence in `PROGRESS_LOG.md` including what was **not** checked.
4. If you are about to do something §10 forbids, or §18 says the owner decides, stop and ask.

---------------------------------------------------------------------------------------------------

## 1. Verified state of the repo (read 2026-12-21, `main` @ `0c25b81`)

| Fact | Evidence (what I read) |
|---|---|
| 1,373 tracked files | `git ls-files` |
| C# ≈ **98.4k lines** in 708 files; XAML ≈ **12.6k** in 83 files; **941** `[Fact]/[Theory]` tests (the reported 1,209–1,215 count includes theory cases) | line counts, grep |
| Rust ≈ **64.4k lines** in 117 files — but ≈ **59k is vendored upstream** (`engine` 47.8k, `labserver` 11.2k). FPM's own Rust ≈ **5.3k** (`ipc` 1.35k, `sidecar` 1.7k, `pipe` 0.7k, `store` 0.4k, `motw` 0.4k, `nmhost` 0.4k, `atomic` 0.3k, `framing` 0.2k) | per-crate `wc` |
| Solution on **.NET 10** (`global.json` 10.0.405), WPF, six projects under `app/src/` | file listing |
| Rust workspace: edition 2024, `rust-version = 1.98`, toolchain pinned 1.100.0, `unsafe_code = "forbid"`, clippy `pedantic`, 386 packages in `Cargo.lock` | `rust/Cargo.toml`, `Cargo.lock` |
| Extensions exist: `extensions/chromium`, `extensions/firefox`, `extensions/shared/native-bridge.js` | tree |
| `contracts/v1/{server,discovery,client}` — language-neutral JSON contracts for the download sidecar | tree |
| CI: `ci.yml`, `codeql.yml`, `release.yml` (tag `v*.*.*` → draft release); installer `installer.iss` + `build-installer.ps1` | tree |
| **2026-12-21 snapshot:** no `v1.0.0` tag yet at that audit; as of 2026-12-22, `v1.0.0` tag and release exist (`6369b51`, see §19 / `AGENT_STATE.md`) | `AGENT_STATE.md` |
| Audio Guard (V9-10/11/12), Windows debloat rebuild (V9-92), Android first-party debloat (V9-93), rule engine (V9-04/05), downloads page/sidecar/native host (V9-80…83), feature gates (V9-84) exist and are audited with UIA scripts | `AGENT_STATE.md`, `PROGRESS_LOG.md`, file tree |

### 1.1 The important finding: "all v9 plan cards DONE" is true only for the cards that had files
`AGENT_STATE.md` says every card in `docs/freebuff/v9/cards/` is done. That folder holds only the **36 cards written so far** (V9-00…05, 10–12, 17a, 26/27, 49/49b, 73/74/76, 80–85, 86a, 87–93, 95–97). The **later-wave cards were never written**, so large parts of the owner's list are **not implemented**. I checked the code:

| Owner request | Plan card(s) | State in code (2026-12-21) |
|---|---|---|
| Deep Cleaner v2: orphan detection for uninstalled apps, wider scope (Windows, user folders, Program Files), rule/score "AI" | V9-13/14/15 | **Not implemented.** "orphan" appears only in Deep uninstall's per-app leftover scan (`DeepUninstallViewModel*`). `CleanupRuleCatalog` has `Verified/Probable` confidence only. No scope tiers, no scoring, no whole-disk orphan scan. |
| Process v2: app icons, grouping, insights | V9-16/17 | **Not implemented.** `ProcessViewModel` has no icon, grouping or insight code. |
| About page with logo, name, email | V9-06 | **Partial.** About shows `Icon3D Key="Logo"`; `AuthorInfo.Email` is still `null` (owner has not supplied it). |
| Maximize hover with several sizes | V9-19/20 | **Not implemented.** `FpmWindow` only has the Snap-Layouts `HTMAXBUTTON` handshake. |
| Toolbar v2, popups v2, scroll/motion polish | V9-42…45, 07–09 | **Not implemented as planned** (V8 toolbar exists). |
| Organizer (favorites, modes, timeline, file organizing) | V9-38…41 | **Models only** (`Core/Organizer/OrganizerModels.cs`); no service, no UI. |
| Toolbox v2 | V9-21/22 | Not implemented beyond the 25 tools audited in V9-97. |
| Documents suite (17 families, full editing) | V9-50…72, 86 | **Essentially absent**: `Services/Documents/DocumentsService.cs` is **58 lines**; no DocHost project, no document libraries in the props. |
| More cleanup features CL16–CL32 | V9-28…37 | Not implemented. |
| Download manager "all MDM features" | V9-84/85 | **Engine vendored and wrapped** (page, queue, browser integration, MOTW). **Not integrated:** video/gallery (yt-dlp/ffmpeg/gallery-dl), torrents, scheduler UI, bandwidth UI, link grabber, site rules UI, mirrors UI, statistics, mini mode, local API, MCP, CLI, import/export, update flow. `V9-84` delivered **only the off-by-default gates**. |
| FPM's own auto-update | (not planned in v9) | **Absent.** Only winget-based *other-app* updates exist (`AppUpdatesViewModel`). |

I tell you this plainly so the work is planned on reality: **the app is a solid, audited foundation (cleanup, rules, audio guard, debloat, downloads core), not yet the feature-complete product in the owner's list.**

### 1.2 Mistakes and stale statements in the current docs (fix in card V10-00)
1. `AGENT_STATE.md` / `ORDER.md` / `PHASE2_PLAN.md`: "all v9 cards DONE" → rewrite as "all **written** v9 cards done; waves V9-W… not started" and add §1.1's table.
2. **[Resolved in V10-00]** `rust/UPSTREAM.md` previously said "Nothing is vendored yet" while listing `mdm-engine`; it now documents `mdm-engine` and `mdm-labserver` as vendored.
3. `AGENTS.md` says the `net8` branch is the rollback; `ORDER.md` says `net10` and tag `pre-net10`. Pick one story and state what exists on GitHub (V10-01 reads the branch list).
4. `ORDER.md` §3 still lists the package as "v4" and §9's "Current position" is volatile: keep position only in `AGENT_STATE.md`.
5. `cargo deny check` and `cargo audit` have **never run** (AR-48): the supply-chain gate for 386 packages is unproven. Install both (V10-02).
6. `clippy -D warnings` excludes `mdm-engine` and `mdm-labserver` (≈59k lines) — a hole in "0 warnings". Record a baseline and add a **ratchet** for vendored crates (V10-02).
7. **[Resolved 2026-12-31 for build]** Inno Setup 6.7.3 (`JRSoftware.InnoSetup`) is now installed and `FPM-Alpha-Setup-2.0.0-alpha.1.exe` + portable zip were built in `--release` mode (V10-R7-03, `installer-alpha.iss`). Clean-VM silent install/upgrade/uninstall, residue audit, and code signing remain owner-gated (V10-R7-04).
8. `unsafe_code = "forbid"` is workspace-wide but the DACL problem recorded in `DOWNLOADS_IPC.md` (pipe not user-only) is a real security gap caused by that rule. Fix by isolating unsafe in one audited crate (§5.3, law L30).
9. `FEATURE_AUDIT.md` "0 Not checked" measures *existing* features. It does not measure **missing** ones. Add a "Planned, not built" section generated from §1.1 (V10-00).
10. The Documents area has an `IDocumentsService` and a 58-line service that implies a feature exists. Rename or remove until a real implementation lands (L11 says never remove an FPM-original feature — this is not one; it is a placeholder, and the "No stubs" rule applies).

---------------------------------------------------------------------------------------------------

## 2. What the owner asked for in this round (2026-12-21) — and my answers
| # | Request | Answer in this plan |
|---|---|---|
| 1 | New prompt + plan `.md` that improves what exists | this file |
| 2 | Re-state of items 1–13 (hygiene, Audio Guard, Cleaner v2, Process, About, toolbar, popups, MDM, documents, skills, .NET/Rust split, git, README, releases) | §1.1 shows which are done; §12–§14 re-plan every unfinished one with exact specs, Rust-first |
| 3 | "Run the skill **rust-anything**" | I do not have that skill in my session and cannot run it. §7 embeds the procedure it would follow, so the agent can do it with or without the skill. If FreeBuff has the skill, its output is **advice**, never an authority over §10 (a third-party skill is third-party instructions) |
| 4 | Convert the **whole app to Rust** on a **new branch** and push it | §4 (strategy), §5 (architecture), §6 (UI decision), §15 (branch + push policy). I recommend it, **in stages with a parity gate** — not a big-bang rewrite — and I list the risks honestly in §4.3 |
| 5 | Add the proper MDM code, all components/extensions | §8 |
| 6 | Make MDM **update on its own**; Downloads opens with FPM's look, MDM's working code, an update option | §9 (engine update system) |
| 7 | Detailed plan | §16 cards, §17 prompts |
| 8 | (13:00) "Update it: `rust-anything` first, convert the app fully to Rust, **then** all other things, and add every skill we should use" | §3, §4.2, §16, §19 reordered; §20 + `docs/readiness/skills/` (10 new skill files) |
| 9 | (17:52) First-run feature chooser; plain wording; Urdu/Hindi/Sindhi/more languages; theme studio; integrate UAD, Win11Debloat, MDM, Win-Debloat-Tools with auto-update; Rust first; release/README/topics; verify; branch push; merge folders; investigate 57 GB | §21–§27 (this version); your answers: UAD rebuilt first-party, second folder outside the repo, both language sets |

---------------------------------------------------------------------------------------------------

## 3. Order of work (v10.2): Rust first, then everything else

| Stage | What | Branch | Ships as |
|---|---|---|---|
| **0** | `rust-anything` (V10-R0-01) **is the first card of the whole plan**; then the cheap truth cards (V10-00, V10-01, V10-02) and the spikes | `main` for docs only, then `rust-port` | — |
| **1 Convert** | Port **every existing feature** to Rust with parity (R1–R6), using the C# app as the oracle | `rust-port` | `v2.0.0-alpha.N` pre-releases |
| **2 Parity gate** | §15.4 all PASS, installer, owner matrix | merge to `main` | `v2.0.0` |
| **3 Everything else** | Full MDM Downloads + the self-updating engine (§8, §9), Cleaner v2, Process v2, About, window/toolbar/popups/motion polish, Guards, Organizer, Toolbox v2, then Documents (§12, §13) — **all written natively in Rust** | `main` (short feature branches) | `v2.1`, `v2.2`, … |

**C# `main` meanwhile:** frozen except bug fixes, security fixes and the owner-only steps to tag `v1.0.0` (so there is a stable installer for users today). **No new features are built in C#.** This avoids writing every feature twice.
**Why not features first:** you asked for the conversion first. It also means each new feature (Cleaner v2, Documents…) is written once, in the final language, on the final UI toolkit.
**Cost of this order:** no new features until parity (months). The mitigation is the phase gates in §4.2: each gate leaves a working, tested Rust build, and the C# `v1.0.x` installer stays available.

---------------------------------------------------------------------------------------------------

## 4. Port strategy

### 4.1 Principles
1. **Strangler, not big-bang.** Each service is ported behind the **same JSON contracts / golden fixtures** the C# version already passes. When both pass the same vectors, behaviour is identical by construction.
2. **Conversion first, new features after parity.** Until §15.4 passes, a port card changes no behaviour and adds no feature. After parity, every new engine (Cleaner v2 scoring/orphan scan, Process insights, Organizer, Documents) is a Rust crate with a typed, versioned contract. (Alternative S1/S2 in §18 if the owner changes the order.)
3. **Vertical slices.** A port card delivers: Rust crate + its tests + its UI page + its accessibility audit, not a layer across the whole app.
4. **Data compatibility.** The Rust build reads the C# build's `%LOCALAPPDATA%\FPM` data (settings, quarantine index, journals, rule overrides, schema-versioned by V9-74) and **never** corrupts it; a newer file is never overwritten.
5. **No behaviour change during a port card.** Behaviour changes are separate cards (they need an owner-visible reason).
6. **The oracle stays alive** until §15.4 passes; after the merge the C# tree moves to `legacy/csharp` tag, not deleted from history.

### 4.2 Phases (v10.2 order)
| Phase | Content | Exit gate |
|---|---|---|
| **R0 Method + spikes** (≤ 2 weeks) | **`rust-anything` first**; truth cards; UI framework scorecard (§6); `fpm-win` unsafe crate + user-only pipe DACL; golden-vector exporter; benchmarks; Rust no-network test; CI | decisions recorded; skeleton window opens with custom chrome, Snap Layouts, DWM corners, AccessKit tree, Urdu string shaped |
| **R1 Foundation** | `fpm-core`, `fpm-rules`, `fpm-settings`, `fpm-i18n`, `fpm-diag`; app shell, navigation, theme tokens, motion kit, command palette | tokens + contrast checks pass; settings round-trip with C# data; rules engine passes `starter.rules.json` vectors |
| **R2 Safety engine** | `fpm-cleanup`: SafetyGuard, scanner, plan/approval, executor, quarantine, history, undo, restore point | **same golden vectors as C#**; nothing destructive without `ApprovedPlan` |
| **R3 System pages** | process, startup, boost/memory, storage + disk analysis, health check, protection, restore, troubleshoot, agents, sensors, apps/deep uninstall/app updates | each page: UIA/AccessKit audit equal to its `FEATURE_AUDIT.md` row |
| **R4 Automation + debloat** | `fpm-audio` (Audio Guard), `fpm-debloat-win`, `fpm-adb`, elevated `fpm-helper` | owner hardware matrix rows for audio, debloat VM |
| **R5 Downloads (existing scope)** | native UI over the existing sidecar crates: page, queue, browser integration, MOTW, gates | contract + labserver fault tests; matrix 13–15 |
| **R6 Shell surfaces** | tray, floating toolbar, popups, windows, notifications, onboarding, tour (as they exist today) | virtual-desktop and DPI runs |
| **R7 Parity + release** | parity matrix, perf budgets, installer, owner matrix, pre-releases → **v2.0.0** | §15.4 |
| **R8 Everything else** (after v2.0.0) | in this order: **Downloads complete + engine update system** (§8, §9) → Cleaner v2 → Process v2 + About → window/toolbar/popups/motion polish → Guards → Organizer + Toolbox v2 | each feature's acceptance |
| **R9 Documents** | `fpm-dochost` + families in waves (§13.6) | per-family capability badges honest |

### 4.3 Honest effort and risk (read before you commit to this)
- **Size:** about 98k C# + 12.6k XAML to re-express, plus ≈ 25 features still unbuilt. For a free, low-reasoning model working one ≤ 15-file card per session, expect **hundreds of sessions / many months**. The plan is built so that it can be stopped at any phase and still leave a working, tested Rust core.
- **Performance:** the WPF app already measured startup p50 1.72 s, idle 83–95 MB, scan 90k files/s. A Rust rewrite should beat idle memory and startup; **scan speed is already I/O-bound** (V8-21a), so do not expect 2× there. Benchmarks decide (card V10-R0-04), not belief.
- **UI is the real risk, not logic.** Rust GUI toolkits lack some of what WPF gives for free: mature UI Automation, complex-script text shaping (Urdu, planned RTL), rich text editing (needed by Documents), IME, high-contrast themes, screen readers. §6 forces these to be tested **before** committing 100k lines.
- **`unsafe`:** Win32/COM (WASAPI, registry, UIA, DWM, pipes) needs it. §5.3 confines it to one crate.
- **LibreHardwareMonitor** (planned for CPU temperature, D-043) is a .NET library. A Rust app cannot embed it. Options: keep a tiny optional C# helper just for sensors; use WMI/ACPI thermal zones + NVML/ADLX; or drop CPU-package temperature. Owner decides (Q-V10-09). The existing "Unavailable — reason" behaviour stays.
- **If the port stalls:** C# `v1.0.x` is still installable and nothing is lost. That is why the port is a separate branch.

---------------------------------------------------------------------------------------------------

## 5. Target architecture (Rust workspace)

### 5.1 Layout (extends v9 §50; `rust/` becomes the product, `app/` becomes the oracle)
```
FPM/
├─ app/                     # C# oracle. Frozen except fixes until §15.4.
├─ rust/
│  ├─ Cargo.toml  rust-toolchain.toml  deny.toml  clippy.toml  UPSTREAM.md
│  ├─ crates/
│  │  ├─ fpm-win/           # THE ONLY crate allowed `unsafe` (Win32, COM, registry, pipes, DWM). Audited.
│  │  ├─ fpm-core/          # models, errors, paths, redaction, AuthorInfo
│  │  ├─ fpm-rules/         # rule engine (JSON schema shared with C#)
│  │  ├─ fpm-settings/      # versioned settings + migrations (reads C# files)
│  │  ├─ fpm-features/      # feature registry, chooser state (§22)
│  │  ├─ fpm-golden/        # shared golden-vector test helpers (L36)
│  │  ├─ fpm-i18n/          # string tables (Fluent/JSON), RTL helpers
│  │  ├─ fpm-diag/          # local crash reports, watchdog, redacted logs
│  │  ├─ fpm-cleanup/       # SafetyGuard, scanner, plan, executor, quarantine, history
│  │  ├─ fpm-cleaner-ai/    # scoring/orphan engine (rules + weights, no network)
│  │  ├─ fpm-system/        # process, startup, memory, storage, health, protection, restore
│  │  ├─ fpm-sensors/       # battery, thermals (typed Unavailable reasons)
│  │  ├─ fpm-audio/         # Audio Guard (WASAPI sessions, endpoint events, battery, rules)
│  │  ├─ fpm-debloat-win/   # typed registry/app actions, journal, undo
│  │  ├─ fpm-adb/           # ADB protocol client, package engine, snapshot/restore
│  │  ├─ app-shell/         # package `fpm-app-shell` (Tauri 2 + WebView2 main binary)
│  │  ├─ alpha/             # package `fpm-alpha` (side-by-side alpha AppId/data dir)
│  │  ├─ nav/               # package `fpm-nav` (navigation keys & page catalog)
│  │  ├─ bench/             # package `fpm-bench` (Criterion hot-path benchmarks)
│  │  ├─ helper/            # package `fpm-helper` (elevated typed-command helper bin)
│  │  ├─ nmhost/            # package `fpm-dl-nmhost` (native messaging host bin)
│  │  ├─ sidecar/           # package `fpm-dl-sidecar` (download sidecar bin)
│  │  ├─ ipc framing pipe store motw atomic  # packages `fpm-dl-*` (existing FPM crates)
│  │  ├─ engine labserver   # packages `mdm-engine`, `mdm-labserver` (vendored MDM; see UPSTREAM.md)
│  │  └─ (planned post-v2.0.0) fpm-organizer/, fpm-tools/, fpm-update/, fpm-dochost/, fpm-cleaner-ai/
│  ├─ fuzz/  benches/  tests/golden/
├─ contracts/               # language-neutral JSON contracts + golden vectors (shared by C# and Rust)
├─ extensions/              # chromium/, firefox/, shared/ (JS, MV3)
├─ data/                    # debloat catalogs, fpm_packages.json, rules, cleanup rules (JSON, shared)
├─ installer/ installer.iss build-installer.ps1
├─ tools/                   # python audit tools, PowerShell UIA audits (kept; adapted)
└─ docs/ …
```

### 5.2 Component-by-component: C# today → Rust target (answers v9 request §3 again, now with the Rust-everything choice)
| Component (C# today) | Rust target | Notes / risk |
|---|---|---|
| `Core` models, `AuthorInfo`, paths, redaction | `fpm-core` | trivial; do first |
| `Core/Rules` + `Services/Rules` | `fpm-rules` | JSON schema already neutral; port loader + hysteresis/hold/cooldown; shared vectors |
| Settings + `SchemaMigrations` | `fpm-settings` | must read existing files byte-compatibly |
| Localization `.resx` (English/Urdu, 1,177 keys) | `fpm-i18n` | convert once to JSON/Fluent with a script; keep keys; RTL-ready |
| `Cleanup/*` (SafetyGuard, scanner, executor, quarantine, history, plan freshness, parser) | `fpm-cleanup` | **highest safety risk**; golden vectors first; no destructive call without `ApprovedPlan` |
| `Cleaners/*`, `CleanupRuleCatalog` | `fpm-cleanup` rule data in `data/cleanup/*.json` | data-driven so adding a cache is a JSON row + test |
| Deep uninstall, app leftovers, app usage tracker | `fpm-system` + `fpm-cleaner-ai` | registry Uninstall keys via `fpm-win` |
| Process, Memory, Boost | `fpm-system` | **never** ship "RAM cleaner" tricks (L1–L10); working-set trim only as today |
| Startup, boot time | `fpm-system` | Run keys, Startup folder, tasks, services |
| Storage, disk map/treemap/growth/drive health | `fpm-system` (+ `fpm-ui` charts) | directory walking with `jwalk`/own walker; benchmark vs C# |
| Health check (7 stages) | `fpm-system` | per-stage isolation preserved |
| Protection (Defender, hosts, DNS, Windows Update) | `fpm-system` + helper | hosts edit through helper only |
| Restore / Troubleshoot / Agents | `fpm-system`, `fpm-helper` | typed closed command set stays |
| Sensors (battery, temps) | `fpm-sensors` | LHM issue in §4.3 |
| Audio Guard (WASAPI/MMDevice, session mute, Bluetooth battery via cfgmgr32, power events, rules, tray) | `fpm-audio` + `fpm-win` | COM interfaces: use `windows` crate bindings, not hand-typed IIDs (the C# build hit wrong IIDs in V9-12) |
| Windows debloat (catalog, planner, executor, journal, CLI) | `fpm-debloat-win` | `data/debloat/windows/catalog.json` unchanged |
| Android debloat (adb locator, package engine, snapshots, multi-user/device) | `fpm-adb` | implement the ADB smart-socket protocol directly **or** shell to the user-chosen `adb.exe` with typed args; recommended: shell out (no platform-tools bundled — owner rule) |
| Elevated helper (typed named pipe) | `fpm-helper` | user-only pipe DACL + client image check closes AR-43 |
| Downloads: engine, sidecar, pipe, ipc, store, motw, nmhost, extensions | keep as is (already Rust) | UI re-built natively (§8) |
| Toolbox (25 tools), Capture & Act (OCR) | `fpm-tools` | OCR via Windows.Media.Ocr (WinRT through `windows` crate) |
| Tray, notifications, Jump List, global hotkey | `fpm-app` + `fpm-win` | `RegisterHotKey`, shell notify icon |
| Floating toolbar, windows (`FpmWindow`), Snap Layouts, DWM corners | `fpm-ui` + `fpm-win` | §6 spike must prove HTMAXBUTTON vs flyout (C9 in v9) |
| Theme tokens, 3D icons (IconGen from SVG) | `fpm-ui` tokens (JSON) + SVG renderer (`resvg`/`tiny-skia`) | keep `tools/icons/*.svg` as source of truth; IconGen `--check` becomes a Rust bin |
| Documents suite | `fpm-dochost` + libs (§13.6) | new work, not a port |
| Installer (Inno) | unchanged | Rust stage already in `build-installer.ps1` |
| Python audit tools | unchanged | |
| PowerShell UIA audits (`tools/audit-*-uia.ps1`) | **kept**; they drive any app through UI Automation | Rust UI must expose UIA via AccessKit or the audits become the blocker |

### 5.3 `unsafe` isolation (law L30) — fixes the pipe-DACL gap
`fpm-win` is the **only** crate with `unsafe`. Rules: `#![deny(unsafe_op_in_unsafe_fn)]`, a `// SAFETY:` comment on every block, no `unsafe` outside it (`cargo geiger` count tracked in CI and may only go down once stable), small safe wrappers (`UserOnlyPipe`, `RegKey`, `ComScope`, `Dwm`), Windows-only tests on the dev PC. All other crates keep `#![forbid(unsafe_code)]`. First deliverable: a pipe server with a **user-only protected DACL** replacing the process-default DACL recorded in `docs/dev/DOWNLOADS_IPC.md`.

### 5.4 Shared data and contracts (one source of truth)
`data/` (catalogs, rules, packages, cleanup rules), `contracts/` (sidecar JSON schemas + golden vectors), `tools/icons/*.svg`. Both builds read the same files; a CI job runs the **golden-vector suite in C# and Rust** and fails on any difference (law L36).

### 5.5 Localization
Keep the 1,177 keys. Convert `.resx` → JSON once with a script (no hand editing). English complete, Urdu present, RTL layout flag in `fpm-ui`. A lint (`lint-i18n`) equivalent fails on a literal string in UI code.

---------------------------------------------------------------------------------------------------

## 6. UI framework decision — a timeboxed spike, scored, then the owner chooses

**Do not pick a toolkit from memory.** Candidates (verify versions, licences and current accessibility/RTL support from each project's own docs on the day, and record the URL and date):
| Candidate | Why it is on the list | Known questions to test |
|---|---|---|
| **egui / eframe** | MDM's own app uses it → Downloads UI code and widgets could be reused with FPM's theme, which fits the owner's "FPM look, MDM working code" wish | complex-script shaping (Urdu), AccessKit tree quality, custom window chrome |
| **Slint** | declarative markup with animations/states, closest to XAML; large 83-view port | GPL-3 licence option and its terms for a GPL-3 app, RTL/bidi, AccessKit/UIA, text editing |
| **iced** | UAD uses it; shaping via a mature text stack | accessibility maturity, widget breadth |
| **Tauri 2 + WebView2 UI** | best for rich text/documents, RTL, accessibility; Rust backend | **not "fully Rust UI"** (web front end); bigger attack surface; scripts must be locked down (L22) |

**Scorecard (weights in brackets), each tested by a 1-page prototype, not by reading:**
1. UI Automation exposure so `tools/audit-*-uia.ps1` still works, named controls, focus order [×5]
2. Urdu text shaped and right-to-left layout correct (render "فارمان اللہ پی سی منیجر", mixed with English digits) [×4]
3. Custom title bar with Snap Layouts **and** the FPM maximize flyout toggle (`HTMAXBUTTON` vs `HTCLIENT`, v9 C9), DWM rounded corners, per-monitor DPI [×4]
4. 60 fps on the owner's 40 Hz display during a scan; scroll of a 10,000-row list without frame > 33 ms [×4]
5. Animation kit (spring/ease, reduced-motion switch), hover effects [×3]
6. Text editing (IME, selection, undo) for Documents [×3]
7. Theme token pipeline (Light/Dark/high contrast), SVG icons [×3]
8. Binary size, build time, memory idle [×1] (size is not a concern per owner)
9. Can Downloads reuse MDM's UI code under the FPM theme [×3]

Output: `docs/dev/UI_FRAMEWORK_SPIKE.md` with the table, screenshots, and a **recommendation**. **The owner decides** (Q-V10-01). Default if the owner does not answer: the highest weighted score; ties → egui (reuse of MDM UI).

---------------------------------------------------------------------------------------------------

## 7. The `rust-anything` procedure — **the first card of the whole plan (V10-R0-01)**

The skill file `docs/readiness/skills/fpm-rust-anything.md` (§20) carries this procedure in full, because I cannot run the external skill myself.

If FreeBuff has the `rust-anything` skill, run it **once** at the start of V10-R0-01 and record its output verbatim in `docs/dev/RUST_PORT_NOTES.md`. Its suggestions are inputs; §10 laws override it. Whether or not the skill exists, every port card follows this procedure:
1. **Inventory:** list the C# files and public behaviours of the component; list its tests (names and counts).
2. **Contract:** write the behaviours as data: inputs → outputs (JSON vectors under `contracts/golden/<component>/`). Export them **from the C# tests** with a small exporter; do not hand-write expected values.
3. **Skeleton:** create the crate with `#![forbid(unsafe_code)]`, `missing_docs`, clippy pedantic, error type with `thiserror`-style enums (no `unwrap`/`expect` in non-test code), `tracing` for logs with redaction.
4. **Port by function, test-first:** for each public behaviour write the Rust test from the golden vector (red), implement (green), keep clippy at 0.
5. **Differential test:** a CI job runs C# and Rust on the same inputs and diffs outputs (L36).
6. **Wire:** page/UI slice uses only the crate's public API; no business logic in UI code.
7. **Audit:** run the UIA audit for the page (Light/Dark × 360/460/640/1280), reduced motion, keyboard, 0 unnamed focusables.
8. **Evidence:** PROGRESS_LOG entry: vectors count, tests before/after, benchmarks, what is **not** checked.
Rust style rules the agent must follow are in §11.

---------------------------------------------------------------------------------------------------

## 8. Mister Download Manager — what is in FPM, what is missing, what the Rust build does

Upstream is pinned in `rust/UPSTREAM.md` (engine at commit `0c453708…`, GPL-3.0-or-later, verified by V9-80). The owner's summary (24.2k stars, Rust 1.98+, CMake/LLVM/NASM) is accepted as the *current* upstream; V10-DL-00 re-reads the real tree and records crates, licences and build needs.

| MDM capability | FPM decision | Where it lives | Default | State today |
|---|---|---|---|---|
| Segmented multi-connection download, dynamic chunks, resume, retry, limits (`mdm-engine`) | **adopt** | `engine` (vendored), `fpm-dl` | on | vendored; used by C# page |
| Queues, scheduler (time windows, "shut down/sleep after queue" with 60 s cancel), bandwidth/speed limits | **adopt, full UI** | engine + `fpm-dl` commands + UI | on | **UI missing** |
| Categories and save-path rules, file-name rules | **adopt** | `fpm-dl` rules + UI + `data/downloads/categories.json` | on | partly (categories in plan v9 §39.4) |
| Mirrors, site rules (User-Agent, headers, proxy, cookies from the extension) | **adopt**; cookies/headers handled as secrets (never logged) | engine + UI | on | **UI missing** |
| Link grabber, batch add, clipboard watch | **adopt** | UI + `fpm-dl` | clipboard watch **off** | missing |
| Statistics, history, export/import of settings | **adopt** | `fpm-dl` store + UI | on | missing |
| Mini window / toolbar widget | **adopt** (FPM toolbar widget) | UI | on | missing |
| Mark of the Web, nothing auto-runs, Authenticode shown (L28) | **adopt** | `motw` | on | done |
| Browser integration (Chrome, Edge, Firefox via Native Messaging; Brave/Opera/Vivaldi = Chromium family; "Helium" is listed by the owner — **Unverified**, V10-DL-00 checks it) | **adopt** | `nmhost`, `extensions/` | install on user click | 6 browsers coded; owner has not run matrix row 15 |
| Video/media capture and download (`mdm-tools`: yt-dlp, ffmpeg) | **adopt** | tools manager in `fpm-dl` | **off** until first-use notice (L29) | **missing** |
| Gallery downloads (gallery-dl) | **defer** (owner Q-BG), revisit after video works | — | — | missing |
| Torrents (`mdm-torrent`, librqbit), magnet/.torrent association | **adopt**, off by default, seeding limits | `fpm-dl` | **off** | missing |
| Debrid accounts (`mdm-debrid`) | **defer** (needs account secrets; DPAPI storage design first) | — | — | missing |
| aria2 JSON-RPC (`mdm-aria2`) | **defer** | — | — | — |
| Archive extraction (`mdm-extract`: zip/tar/gz/xz/7z/RAR) | **adopt zip/tar/gz/xz/7z**; **RAR only if its licence is clean** (V10-DL-00 checks) | `fpm-dl`/`fpm-tools` | ask before extracting | missing |
| Local API + MCP server (`mdm-mcp`) | **adopt**, loopback only, per-install token, confirmation for every MCP action, all calls in Activity timeline | `fpm-dl` | **off** | gates only |
| CLI (`mdm-cli`) | **adopt as `fpm-dl-cli`** (headless use, scripts) | bin | n/a | missing |
| Crash reports (`mdm-crash`) | **adopt idea, local only** (no upload) → `fpm-diag` | `fpm-diag` | on | partial |
| Remote control / pairing / send-to-device (`mdm-remote`) | **exclude** (exposes the PC; breaks L26) | — | — | — |
| IP geolocation (`mdm-geo`) | **exclude** (network lookup, privacy) | — | — | — |
| MDM's Android app, server/headless mode, website/readme tooling, i18n translate script | **out of scope** (never run their scripts) | — | — | — |
| 87 UI languages | **import translations for Downloads strings only after licence check**, English + Urdu first | `fpm-i18n` | — | missing |
| Dark mode / themes | **replaced by FPM tokens** | `fpm-ui` | — | n/a |

**"Add all features" vs Q-BG.** You asked for *all* features; on 2026-12-14 you also chose to defer debrid/aria2/gallery-dl and exclude remote/geo for safety. This plan keeps that unless you change it (Q-V10-06). Every deferred item gets a card stub, so adding it later is a normal card, not a redesign.

**UI rule:** FPM look (tokens, motion kit, spacing), **MDM behaviour**. No MDM art, icons, theme or strings are copied (UPSTREAM rule 4). If the chosen toolkit is egui, MDM's *widget code* may be reused (GPL-compatible, headers kept) but restyled through FPM tokens.

---------------------------------------------------------------------------------------------------

## 9. Self-updating Downloads engine ("MDM updates on its own") — full design

### 9.1 What "updates on its own" can safely mean
MDM is someone else's GPL code. Letting a running PC pull and execute *whatever upstream published* would hand control of the PC to a third party's release pipeline. So FPM separates **tracking** from **installing**:

| Stage | Who/what | Automatic? |
|---|---|---|
| 1 **Track upstream** | CI workflow `upstream-sync.yml` (weekly + manual) in the FPM repo | automatic, **read-only** (reads public release info; no secrets) |
| 2 **Vet** | same workflow: licence-file hash unchanged, `cargo deny`, new-network-host diff, new-crate/`unsafe` diff, build, MDM tests on the loopback lab server, FPM contract tests | automatic; produces a report |
| 3 **Propose** | the workflow opens a **pull request** "Sync MDM engine to vX" with the report, label `needs-owner-review` | automatic; **never merged automatically** |
| 4 **Build & publish** | after the owner merges, `release-engine.yml` builds `fpm-engine-<ver>-win-x64.zip` + `engine-manifest.json` + signature (+ build-provenance attestation) and publishes them as release assets | automatic after merge |
| 5 **Install on the PC** | FPM's Downloads page ("Engine" panel): check → verify → self-test → swap → roll back on failure | **user-controlled**: Manual / Notify (default) / Auto-install-when-idle |

So the engine does update "by itself" from the user's point of view (a notice, one click, or fully automatic if they choose), but only after your review and FPM's own checks — the safe equivalent.

### 9.2 Artifacts
`engine-manifest.json` (schema in `contracts/v1/update/engine-manifest.schema.json`):
```json
{ "schema": 1, "engine_version": "x.y.z", "upstream_repo": "anefzaoui/misterdownloadmanager",
  "upstream_commit": "<40 hex>", "fpm_commit": "<40 hex>", "ipc_contract": "1.n",
  "min_fpm": "2.0.0", "files": [{"name":"fpm-dl.exe","sha256":"…","size":0}, {"name":"fpm-nmhost.exe","sha256":"…","size":0}],
  "licence": "GPL-3.0-or-later", "source_url": "<tag of the FPM repo containing the corresponding source>",
  "released": "YYYY-MM-DD", "notes_url": "…", "revoked_versions": [] }
```
Signature: **ed25519 over the manifest**, public key pinned in `fpm-update`; private key held by the owner (CI secret or offline signing) — *the agent never sees or stores it* (Q-V10-05 decides who signs; this is the "signing" the owner said not to change without consent, so it needs the owner's explicit yes). Provenance attestation (`actions/attest-build-provenance`, already used by `release.yml`) is published too; in-app verification of the attestation is **optional** (heavy) — the pinned-key signature + SHA-256 is the mandatory check.

### 9.3 State machine in `fpm-update` (client)
`Idle → Checking → (UpToDate | UpdateAvailable) → Downloading → Verifying → SelfTesting → ReadyToSwap → Swapping → Active` with `Failed(reason)` and `RolledBack` exits.
1. **Check**: HTTPS GET of the fixed manifest URL (`github.com/farmanullah1/FPM/releases/latest/download/engine-manifest.json` + `.sig` — exact URL verified in V10-UP-01). No cookies, no identifiers, no telemetry beyond the IP that any HTTPS request reveals (disclosed on the consent dialog).
2. **Compare**: semver; ignore if `min_fpm` > installed FPM; refuse if version is in `revoked_versions` or is a downgrade (unless the user chose "roll back").
3. **Download** to `%LOCALAPPDATA%\FPM\engine\staging\<ver>\` (size cap, redirect allow-list = github.com release hosts only, TLS via the vendored `rustls` stack, resume allowed).
4. **Verify**: signature valid → each file SHA-256 equals manifest → file sizes → Authenticode status recorded (unsigned is expected; shown, not trusted).
5. **Self-test** (nothing touches the live engine yet): run the new `fpm-dl.exe --self-test` against the loopback lab fixture inside the staging folder: hello/init/ready handshake with the **contract version FPM expects**, one tiny download from `127.0.0.1`, resume after kill, MOTW write. Any failure → delete staging, report, keep current.
6. **Swap** only when the queue is idle, or after the user confirms "Pause downloads and update" (running jobs are paused through the journal and resumed afterwards — hardware row 13 semantics). Atomic rename into `engine\<ver>\`; `engine\current.json` points to the active version; the previous version stays for **one-click rollback**.
7. **Health watch**: if the new engine fails the handshake or crashes 3 times in 10 minutes → automatic rollback to the previous version and a notice.
8. **Never** update while a download is mid-write without the journal; never run an engine that failed any step; never accept an unsigned or mismatching manifest; never fall back to "update anyway".

### 9.4 UI (Downloads page, FPM look)
Header strip: `Engine 1.4.2 · upstream a1b2c3d · Up to date ✓ · [Check now] [What's new] [Roll back…] [Settings]`.
States: *Checking* (inline progress), *Update available* (changelog from `notes_url` shown as plain text, size, "Update when idle / Update now"), *Updating* (progress by stage, cancel until Swapping), *Failed* (reason + "Keep current engine"), *Rolled back*.
Settings → Features → Downloads → **Engine updates**: Manual / Notify (default) / Auto-install when idle; "Channel: Stable (reviewed) / Preview (opt-in)". First-use **consent dialog** explains exactly what is contacted (GitHub release host) and what is sent (nothing but a normal HTTPS request).
Also shown: licence (GPL-3.0-or-later), link to the corresponding source, upstream commit, and the one-line "MDM is © its authors; FPM wraps it with its own interface".

### 9.5 Network allow-list change (needs the owner's explicit approval; L26)
Add to `docs/legal/NETWORK_ALLOWLIST.md`:
| `fpm-update` (engine + FPM update client) | fetch update manifest and artifacts | fixed GitHub release URLs of `farmanullah1/FPM`; signature + SHA-256 verified; user-chosen policy (default **Notify**, check at most once/24 h, only when the Downloads page opens or on click) | **Notify after consent** |
The existing "manual update actions only" wording is replaced by this row. **Rust no-network test (L35):** CI fails if any crate other than `fpm-update`, `engine`, `fpm-dl`, `fpm-ai-local` (loopback only) has `reqwest`, `hyper`, `ureq`, `tokio` net features, `socket2` or `windows` networking features in `cargo tree`. This is the Rust twin of the IL test V9-17a.

### 9.6 FPM itself (same machinery, separate channel)
The user said "this app also has auto-update features, so add more items". FPM's own update uses `fpm-update` too: signed `fpm-manifest.json` (installer URL, SHA-256, notes, min Windows), user-controlled policy (Manual/Notify/Auto-download, **install always asks**), installer run silently with `/VERYSILENT /CLOSEAPPLICATIONS` only after verification, rollback = keep previous installer in `%LOCALAPPDATA%\FPM\updates\` (last 2), "skip this version", release-notes viewer, delta updates **not** in v2.0 (size no concern). Also the tools manager (yt-dlp, ffmpeg) uses the same verify-before-swap flow with pinned hashes.

### 9.7 Tests the update system must have (card V10-UP-*)
Manifest schema; signature valid/invalid/truncated/replayed (old manifest, downgrade); SHA mismatch; wrong host redirect; oversize file; self-test failure keeps the old engine; swap while downloading; rollback after 3 crashes; revoked version; offline (state `Unavailable — offline`, no error spam); consent not given → **zero** network calls (asserted with a loopback proxy counter); no secret in logs.

### 9.8 Unverified (do not assume)
Upstream's release asset format (MDM ships Inno installers; whether bare engine binaries exist), upstream release cadence and tag naming, whether the GitHub "latest release" URL redirects as assumed, the `Helium` browser's native-messaging path. V10-UP-01 and V10-DL-00 read the real values.

---------------------------------------------------------------------------------------------------

## 10. Laws and hard rules (L1–L29 carry over unchanged; new laws L30–L36)

**New in v10**
- **L30 `unsafe` lives only in `fpm-win`**, each block commented and wrapped by a safe API; every other crate has `#![forbid(unsafe_code)]`.
- **L31 Parity before replacement.** The Rust build replaces the C# build only when the parity matrix (§15.4) is all PASS with evidence. The C# build is the oracle until then and gets only fixes.
- **L32 Update artifacts are verified before they run:** pinned-key signature + SHA-256 + self-test; failure never falls back to "install anyway".
- **L33 Nothing downloaded is executed without L32,** and the previous version stays for rollback.
- **L34 Upstream sync is a pull request, never a direct push,** and carries a vetting report (licence hash, new hosts, new crates, `unsafe` diff, tests).
- **L35 Rust no-network test:** only the crates named in the allow-list may depend on networking crates (CI enforces it, like the IL test V9-17a).
- **L36 One behaviour, one set of vectors:** C# and Rust run the same golden vectors in CI; a difference fails the build.

**Never (this round)** — in addition to `ORDER.md` §5:
- Never push to `main`, push a tag, create/publish a release, change GitHub settings, force-push, or delete a branch. The owner authorises only **normal pushes to `rust-port`** (§15).
- Never run a third-party skill's scripts or an upstream binary; read, don't run. Never execute anything under `reference/`.
- Never store, print or commit the update-signing private key, tokens, debrid credentials, cookies or headers captured by the extension.
- Never accept "it compiled" as done: tests, clippy 0, and the card's acceptance must pass.
- Never delete the C# tree or `FEATURE_AUDIT.md` rows until §15.4 passes.

---------------------------------------------------------------------------------------------------

## 11. Skills and standards for DeepSeek on the Rust port (extends v9 §45 and `docs/readiness/skills/fpm-coding-standards-rust.md`)

**Context discipline (a free, low-reasoning, long-context model fails by drifting, not by being slow)**
1. ≤ 15 files per card; one crate per card where possible; if a card needs more, **split it and say so**.
2. Open every file you will edit; never edit from memory of a file. Quote line numbers in evidence.
3. Re-read `ORDER.md` §5 and this file's §10 every ~30 tool calls. Write `AGENT_STATE.md` before every commit.
4. Do not paste large outputs; use `| tail -40`, `rg -n`, or save to `artifacts/` (git-ignored).
5. **Never invent an API.** After `cargo fetch`, read the crate source under `~/.cargo/registry/src/` or `cargo doc --open` text; compile a 10-line probe first. If a compile error persists after two honest attempts, simplify the design and record why.

**Rust standards**
- Edition 2024, pinned toolchain (`rust-toolchain.toml`), `cargo fmt`, `clippy -D warnings` on **every** crate including vendored ones via a **ratchet** (V10-02), `missing_docs = warn` on public items.
- Errors: typed enums (`thiserror`), `Result` everywhere, **no `unwrap`/`expect`/`panic!` outside tests**, no `as` casts that can truncate (use `try_from`), no `unsafe` (L30).
- Async only where the work is I/O-bound and long (`tokio` in `fpm-dl`, `fpm-update`); UI and pure logic stay synchronous. No blocking call on the UI thread; long work on worker threads with cancellation tokens.
- Paths: `Path`/`PathBuf` only, never string concatenation; normalise with one function in `fpm-core`; handle long paths (`\\?\`), junctions and reparse points explicitly; case-insensitive comparison for Windows.
- Logging: `tracing`, redact user names and paths via one helper; no secrets ever.
- Serialisation: `serde` with `deny_unknown_fields` on contracts, explicit `schema` version, golden vectors.
- Dependencies: a new crate needs a row in `docs/legal/RUST_DEPENDENCIES.md` (licence, why, alternatives, `cargo deny` result). Prefer the standard library and crates already in the tree. No git dependencies, no build scripts that download anything.
- Tests: unit + golden-vector + `proptest` for parsers/path rules + `cargo fuzz` targets (exists in `rust/fuzz`) for every parser of untrusted data (manifests, documents, download metadata, native-messaging frames). Benchmarks with `criterion` for scan/hash/walk hot paths.
- Windows code: only via `fpm-win`; test on the real PC; never mutate the real registry in tests (use a fake `RegKey` trait).
- Safety invariants as code, not comments: `ApprovedPlan` is a type that only the review flow can construct; deletion functions accept only it.

**Commands (run all, record numbers)**
```
cd rust
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check && cargo audit
cargo test -p fpm-golden            # differential vectors (C# vs Rust)
cargo geiger -p fpm-win             # unsafe count tracked
```
plus the repo gates (`repo-audit.py`, `ignore-check.py`, `lint-i18n`, `contrast-check`) and, for any UI card, the matching `tools/audit-*-uia.ps1`.

---------------------------------------------------------------------------------------------------

## 12. Unfinished features from the owner's list — specs (**built in phase R8, after v2.0.0**, natively in Rust; deeper text in v9 §§ referenced)

### 12.1 Deep Cleaner v2 — rules + scoring "AI", orphans, wider scope (v9 Phase 3, V9-13/14/15 → V10-F-CL1…)
**Model:** facts → signals → score → tier → *advice*. The engine **advises; it never approves** (L17). SafetyGuard has the last word.
**Scope tiers (L20):**
| Tier | What | Default | Needs |
|---|---|---|---|
| T1 | user temp, browser/app caches of **installed** apps, crash dumps, thumbnails, logs | ticked | review |
| T2 | caches/data of installed apps beyond cache (e.g. old installer downloads, update leftovers) | unticked | review |
| T3 | **orphans of uninstalled apps** in `%APPDATA%`, `%LOCALAPPDATA%`, `ProgramData`, `Program Files`/`(x86)`, user folders, registry keys | **never ticked** | typed confirm + quarantine (30-day retention) + elevated helper for protected paths |
| T4 | system level (component store via DISM only, Windows\Temp, installer patch cache via sanctioned tools) | unticked | helper, restore point |
Never raw-delete `System32`, `WinSxS`, `Windows\Installer`; never follow junctions/symlinks; never touch Microsoft PC Manager.

**Orphan detection (`fpm-cleaner-ai`):**
1. *Installed set*: Uninstall keys (HKLM, HKCU, WOW6432), AppX/MSIX packages, winget list, services, scheduled tasks, App Paths, Start-menu shortcuts, running processes, startup entries.
2. *Candidates*: top-level folders and registry keys under the locations above; normalise names (case, punctuation, version suffixes), publisher/vendor, install location, executable presence.
3. *Signals (weights in `data/cleaner/orphan.rules.json`, user-adjustable in Settings → Rules)*: no matching installed entry (+), no running process (+), no startup/service/task reference (+), last write older than N days (default 90) (+), contains only cache-like data (+), known vendor fingerprint of a removed app (+); **negative**: user-document-like extensions, save/database files, shared vendor folders (Microsoft, Adobe common, Intel, NVIDIA), Windows component names, recent write, junction, owned by TrustedInstaller/SYSTEM, large unknown binary payload.
4. *Score* 0–100 → band **High (≥ 85) / Medium / Low** (Low hidden unless "Show uncertain"). Each row has a **Why?** panel listing the top signals and a "Keep this" action that whitelists it.
5. *Local learning only*: "Not an orphan" lowers that fingerprint's weight on this PC. No network, no upload.
6. *Optional explainer*: a loopback LLM (OpenAI-compatible endpoint on `127.0.0.1`) may phrase the explanation; **metadata only** (names, ages, sizes — never file contents), off by default.
**Safety:** re-scan immediately before action (plan freshness); verify file identity at delete time (TOCTOU); registry orphans are exported to `.reg` first; locked files are skipped and reported; everything goes through quarantine/undo.
**UI (FPM look):** Deep cleanup window gets a **Leftovers & orphans** mode; tier tabs; per-row evidence chips, age, size, owner app guess; review sheet; typed confirm for T3; report with undo. 
**Tests:** fixture trees; golden outputs; a **false-positive suite** of 50 real shared-folder layouts; property tests for name normalisation; SafetyGuard denial table.

### 12.2 Process v2 (V9-16/17 → V10-F-PR1…)
Icons (extract from the executable with `fpm-win`, cache by path+mtime, generic fallback), **grouping** (executable family, parent chain, window, package identity), per-app detail pane (path, publisher + signature state, redacted command line, start time, CPU/RAM/I-O/GPU, threads/handles, network connection count, startup/service/task link, parents/children), 60-second sparklines, filters (Apps/Background/Windows/Services), search, virtualised list.
**Insights from the rule engine:** "12 processes, 1.4 GB", unsigned and running from `Temp`, starts at sign-in but rarely used, memory grows steadily over 30 min (suspected leak — sampled, labelled "suspected"), duplicate instances, still running after its window closed.
**Actions:** End (graceful close → explicit second step), open file location, copy details, **Efficiency mode** (EcoQoS) with undo and L19 (restore only what FPM changed). Protected list unchanged; never end critical processes.

### 12.3 About (V9-06)
Owner logo (files are in `docs/branding/` and `Assets/Brand/`; provenance row exists), name, title, links, **email row only when `AuthorInfo.Email` is set** (Q-V10-10), version/commit/build date/runtime, licence, third-party notices (including MDM, Win11Debloat as reference, vendored crates from `cargo about`), "Copy diagnostic info", "Check for updates" (§9.6). Hover and entrance animation via the motion kit.

### 12.4 Window, toolbar, popups (v9 §24, §25; V9-19/20/42–45)
- **Maximize hover flyout:** size presets — Compact 360×640 · **Standard 460×680 (default)** · Wide 640×800 · Large 960×720 · Maximize · Snap left/right · "Remember per monitor". Implementation rule (v9 C9): FPM-flyout mode returns `HTCLIENT` for the button and draws its own flyout; native mode returns `HTMAXBUTTON` and Windows owns the hover (Snap Layouts); one setting switches both. The spike (§6) must prove both modes on the chosen toolkit.
- **"Show toolbar" reliability:** single instance, survives closing the main window, restores per monitor/DPI, edge docking with tuck/slide-out, never steals focus, hides for full-screen apps, multi-monitor hot-unplug safe, drawer with pinned tools, memory ring Boost, widgets from Toolbox. Full list TB1–TB13 in v9 §24.
- **Popups v2:** one anatomy for toasts, flyouts and dialogs (title, body, actions, Esc/Enter, focus trap, reduced-motion path), max one toast per 2 s with queueing, undo toasts (6 s), notification centre.

### 12.5 Scrolling and motion (v9 Phase 7/9; V9-07/08/09)
Smooth wheel/keyboard/touch scrolling with inertia, thin overlay scrollbars, sticky headers, scroll memory, virtualised lists (10,000 rows with no frame > 33 ms on the owner's 40 Hz display). **Motion kit tokens:** fast 120 ms, base 200 ms, slow 320 ms, standard/decelerate/accelerate curves, spring for toggles; hover lift 1–2 px with soft shadow, pressed state, focus ring ≥ 3:1; max three concurrent animations; everything honours reduced motion and the Windows animation setting.

---------------------------------------------------------------------------------------------------

## 13. More features (phase R8/R9, after v2.0.0; all default **Off** and reversible, L16; rule-based; no network)

### 13.1 "More like Audio Guard" — Guards (each is a rule pack in `data/rules/` + a Settings card)
| Guard | Trigger → action | Safety |
|---|---|---|
| Battery-saver guard | battery ≤ N% unplugged → lower brightness cap, pause background cleanup/downloads, notify | restores only what it changed |
| Download guard | free space < X GB or metered network → pause queue, notify | resumes when clear |
| Disk guard | free space low / fast growth → notify + suggest cleanup (never auto-delete) | advice only |
| Startup guard | new startup entry detected → notify with Keep/Disable | undo in Restore |
| Focus/Quiet-hours guard | schedule or full-screen app → quiet notifications, pause scheduled tasks | time-boxed |
| Game guard | detected full-screen game → pause scans/updates | resumes after |
| Network guard | metered/roaming → pause large transfers | rule-based |
| Device guard | USB/Bluetooth device connect/disconnect → profile (e.g. volume cap) | per-device memory |
| Power-plan guard | AC/battery → switch plan (typed API only) | restores previous |
| Scheduled maintenance | weekly health check + safe-tier cleanup preview | **preview only**, approval required |
Rule recipes appear in a gallery; each shows what it does, what it changes, and Undo.

### 13.2 More cleanup (v9 §16, §22: CL1–CL32)
Keep the v9 list (browser/dev/IDE/AI-tool caches, Windows Update leftovers, installer caches, crash dumps, thumbnail caches, old Windows.old (via sanctioned tool), shader caches, package-manager caches (npm, NuGet, cargo, pip, gradle — **ask before** because they cost re-download time), Docker/WSL notice only, duplicate finder, large-file finder, old downloads). Each rule is a JSON row + a test, with `Safe/Caution/Opt-in` tier and a "why it is safe" sentence.

### 13.3 Organizer (v9 §23; V9-38…41, OR1–OR10)
Rules to sort Downloads/Desktop by type/date/project (preview → approve → move with undo), favorites, modes (Work, Gaming, Battery), timeline of what FPM did, duplicate-aware moves, never overwrite.

### 13.4 Toolbox v2 (V9-21/22)
Tool search, favorites, per-tool history, drag to toolbar, new local tools (QR generate, Base64/URL encode, JSON/XML pretty-print, regex tester, checksum batch, file rename batch with preview, color tools, text diff, image compress). No network tools.

### 13.5 Rule engine everywhere (v9 Phase 7)
Every page may register facts and rules; all advice shows "Why?" and can be turned off per rule; overrides live in `rules/overrides.json` (versioned).

### 13.6 Documents suite — honest staging (v9 §30–§36, §40)
"Full editing for all 17 families" is a multi-year goal if Office-fidelity is meant. FPM's promise is **capability badges** (L25): each file shows exactly what it can do (View / Annotate / Edit text / Edit structure / Export). Waves (one release each):
| Wave | Families | Approach (libraries chosen in a licence/audit card — L18; none assumed) |
|---|---|---|
| D1 | text/code/markdown/CSV/JSON/XML/SQL view+edit, images view, archives list/extract | pure Rust, rope-based editor, syntax via tree-sitter or `syntect` (licence check) |
| D2 | PDF view, search, annotate, fill forms, merge/split | a permissively licensed renderer (check), `lopdf`-style editing |
| D3 | DOCX/ODT/RTF text edit, XLSX/CSV grid edit with formulas (basic), PPTX view/edit text | Open XML parsing in Rust (zip + XML), `calamine` for reading |
| D4 | images/scans editing (crop, rotate, annotate) + OCR | Windows.Media.Ocr via `fpm-win`; local only |
| D5 | email (`.eml`/`.msg`), e-books (`.epub`), chat exports, forms | parse-only first; sanitise HTML (nothing active) |
| D6 | signed/legal (verify signatures, never forge), diagrams/SVG, multimedia + transcripts | verification only; playback through OS media stack |
All documents open in **`fpm-dochost`**: a separate low-privilege process (job object, no network, no child processes, memory/CPU limits, `fpm-win` token restrictions), nothing active runs (macros, scripts, OLE, remote images — L22), results returned over a typed pipe. Save as copy by default, `.fpm-bak` before overwrite, autosave, undo (L24). Google Docs/Slides are cloud documents: FPM edits **exported files**, not the cloud copy.

---------------------------------------------------------------------------------------------------

## 14. Repository, README, description, topics, releases, installer, and what else was missing

### 14.1 GitHub description and topics (owner applies; I cannot change GitHub)
Current values: **Unverified** (V10-01 reads them). Proposed description (≤ 350 chars):
> FPM — a local-first PC manager for Windows 10/11 in solar gold: safe cleanup with approval and undo, process and startup tools, Audio Guard, opt-in debloat, and a built-in download manager. No telemetry. GPL-3.0-or-later.

Proposed topics: `windows` `windows-10` `windows-11` `pc-manager` `system-cleaner` `disk-cleaner` `system-optimization` `debloat` `android-debloater` `download-manager` `audio` `tray-app` `desktop-app` `privacy` `open-source` `gpl-3` `rust` `wpf` `dotnet` `native-messaging`. Commands for the owner:
```
gh repo edit farmanullah1/FPM --description "<text above>" --add-topic windows,windows-10,windows-11,pc-manager,system-cleaner,disk-cleaner,system-optimization,debloat,android-debloater,download-manager,audio,tray-app,desktop-app,privacy,open-source,gpl-3,rust,wpf,dotnet,native-messaging
```
(When the Rust build ships, drop `wpf`/`dotnet`.)

### 14.2 README improvements (card V10-04; real screenshots only, no mock-ups, no Microsoft material)
Add: honest **Status** table (built / in progress / planned — generated from `FEATURE_AUDIT.md` + §1.1), **Download** section with hash verification and the SmartScreen explanation (unsigned by owner decision), **Safety model** (scan → review → approval → typed action → verify → log → undo), **Privacy** (no telemetry, network only for Downloads and updates you allow), **Build from source** (SDK 10, Rust toolchain, Inno Setup, command list), **Architecture** diagram, **Rust port** note (branch `rust-port`, parity gate), **Credits & licences** (MDM, Win11Debloat as reference, vendored crates), FAQ, Contributing (DCO). Badges already exist; fix the ".NET 10" badge when Rust ships.

### 14.3 Releases and installer
- Release assets: `FPM-Setup-<ver>.exe`, `FPM-<ver>-portable.zip`, `SHA256SUMS.txt`, `sbom.cdx.json`, build-provenance attestation, release notes from `CHANGELOG.md`. Engine bundles (§9) are separate releases tagged `engine-v<ver>`.
- Rust port ships as **pre-releases** `v2.0.0-alpha.N` (GitHub "pre-release" flag) so users on v1.0.x never get it by accident.
- Installer: per-user and all-users modes, Start-menu/desktop shortcuts, "launch at sign-in" **unchecked**, "Open with FPM" task unchecked, uninstall removes auto-start values, native-host registry keys, `engine\` and asks before deleting user data (matrix rows 20–21).
- **Status (2026-12-31):** Inno Setup 6.7.3 (`JRSoftware.InnoSetup`) is installed and `tools/build-rust-installer.ps1` built `installer-output/FPM-Alpha-Setup-2.0.0-alpha.1.exe` (`6,129,466` B, SHA-256 `48bac99a78a73bf1a892f069397cfb1ba6c7d14385f1a72642bec40324fcb603`) + portable zip (`6,524,954` B). Clean-VM silent install/upgrade/uninstall, residue audit, and code signing remain owner-gated (V10-R7-04).
- Optional later: winget manifest (owner submits), `choco` no.

### 14.4 What else was missing (added to the plan)
1. **FPM self-update** (§9.6) and the engine/tool update flow (§9).
2. **Supply chain:** `cargo deny` + `cargo audit` actually run; `cargo vet` or equivalent reviewed-dependency list for the 386 packages; Dependabot already covers `nuget`, `github-actions` and `cargo` (verified in `.github/dependabot.yml`); pin actions by SHA (done in CI per V9-49b).
3. **Fuzzing in CI** (short smoke) for manifests, native-messaging frames, document parsers.
4. **Crash and hang reports, local only** (`fpm-diag`), with a redacted "copy report" — already partly in C# (V9-91); port it.
5. **Data migration tests** between versions (settings, quarantine, journals, rules) — run on every release (matrix row 20).
6. **Accessibility statement** + high-contrast theme test + screen-reader session (V8-21b left Narrator/NVDA human-blocked).
7. **Backup/restore of FPM's own data** (settings export exists; add quarantine/journal export).
8. **Reproducible-build notes** and a verification recipe in the README (hash of the release vs local build).
9. **Offline mode** statement: every feature except Downloads/updates works with no network (tested by L35).
10. **Uninstall residue audit** (registry, `%LOCALAPPDATA%\FPM`, scheduled tasks, native-host keys).
11. **Security policy test:** `SECURITY.md` points to private vulnerability reporting; owner enables it (docs/GITHUB_SETTINGS.md).

---------------------------------------------------------------------------------------------------

## 15. Git workflow for the Rust port

### 15.1 What the owner authorised on 2026-12-21
"Create a new branch on GitHub and push all the converted code to that branch." The agent may therefore: create **`rust-port`** from `main`, and make **normal (non-force) pushes to `rust-port` only**, after each green card or milestone. It may **not**: push to `main`, push tags, create releases, change repo settings, force-push, rewrite history, or delete branches. Each session still states "I am about to push branch rust-port (n commits)" first.
**Preconditions before the first push (V10-R0-08):** (1) `python tools/repo-audit.py` 0 errors and `ignore-check.py` 0 problems; (2) `git diff --stat origin/main...HEAD` shows no `reference/`, `rea/`, installers, secrets, screenshots; (3) gitleaks clean (install it — AR-27); (4) **history rewrite V9-01b status checked**: the Microsoft installer blob is still in history until the owner rewrites it. A new branch does not make that worse, but a later rewrite must include `rust-port`. **Recommended: finish V9-01b before pushing `rust-port`.**

### 15.2 Branch plan
```
main ──●───────────────────────────────●──(v1.0.x fixes)────────────●── merge at §15.4
        \                                                           /
         rust-port ──●──●──●── … ──(merge main into rust-port weekly)──●
```
Steps (agent = local, owner = GitHub-side):
1. `[AGENT]` after V10-01 and V10-02: `git switch main && git pull --ff-only && git switch -c rust-port`.
2. `[OWNER]` (recommended) `git tag pre-rust-port origin/main && git push origin pre-rust-port` (rollback marker).
3. `[AGENT]` work in cards; one conventional commit per card, `git commit -s`, attribution lines; run all gates first.
4. `[AGENT]` `git push -u origin rust-port` then `git push` (no force).
5. `[AGENT]` weekly: `git fetch origin && git merge origin/main` (merge, not rebase); repeat gates.
6. `[OWNER]` CI on `rust-port` must be green; PRs inside the branch are optional.

### 15.3 CI on `rust-port` (V10-R0-07)
Windows runner: Rust build + tests + clippy + deny + audit + differential vectors (C# oracle job + Rust job), repo gates, no-network test (L35), SBOM for the Rust workspace, artifact upload (installer built only on tags). The C# jobs stay for the oracle.

### 15.4 Parity gate — merge of `rust-port` into `main` (owner decision, merge commit, no squash)
All must be true, with evidence in `docs/dev/PARITY.md`:
1. Every row of `FEATURE_AUDIT.md` has a Rust-build PASS (same columns: workflows, empty/Unavailable, errors, cancel, no-freeze, keyboard, automation names, 4 widths × 2 themes, reduced motion, perf trace).
2. Golden vectors: 0 differences; data written by either build is read by the other.
3. Safety suite (SafetyGuard, plan freshness, quarantine round trip, helper command set) green; helper pipe DACL user-only; no `unsafe` outside `fpm-win`.
4. Perf budgets (startup, idle RAM, scan, 10,000-row scroll at 40 Hz) met or each miss recorded and accepted by the owner.
5. Installer built from the Rust tree: install / upgrade from v1.0.x / uninstall residue audit pass; owner hardware matrix (v9 §10 + §54.2) re-run.
6. Update system (§9) tested end-to-end including rollback.
7. README, THIRD_PARTY_NOTICES, About updated; `cargo deny`/`audit` clean.
Then: `[OWNER]` PR `rust-port → main` (merge commit); tag `legacy-csharp-1.x` on the last C# commit; a follow-up card removes `app/` (history keeps it); `[OWNER]` tag `v2.0.0`.

---------------------------------------------------------------------------------------------------

## 16. Cards (IDs `V10-…`; one card = one session; write the card file from `cards/_TEMPLATE.md` when you reach it)

**Execution order of the first cards (v10.2):** V10-R0-01 (`rust-anything`) → V10-00 → V10-01 → V10-02 → V10-R0-02 … R0-08 → R1 … The foundation cards below are cheap truth/safety cards; they do not delay the conversion.

**Foundation**
| ID | Goal | Done when |
|---|---|---|
| V10-00 | Correct stale docs (§1.2), add "Planned, not built" to FEATURE_AUDIT, fix `UPSTREAM.md`, AGENTS/ORDER pointers to v10.2 and the new skills | docs consistent; repo-audit clean |
| V10-01 | Read-only GitHub state: branches, tags, releases, description/topics, CI runs, open PRs (public pages or `gh` if available; else ask owner to paste) | `docs/readiness/V10_REMOTE_CHECK.md`; unknowns listed |
| V10-02 | Supply-chain gates: install `cargo-deny`, `cargo-audit`, `gitleaks`; clippy ratchet for vendored crates | commands run, numbers recorded |
| V10-03 | Installer proof for **C# v1.0.x** (Inno Setup installed, silent install/upgrade/uninstall) — so a stable installer exists while the port runs | exit codes + residue audit |
| V10-04 | README/description/topics/release-notes template (§14) | links valid, no mock-ups |
| V10-05 | v1.0.0 checklist for the owner (v9 §51 steps 4–9 adapted to `main`) | owner can follow it verbatim |
| V10-06 | `AuthorInfo.Email` + About email row once the owner supplies it (C# fix only; same row is ported later) | UIA name present; hidden when null |

**R0 Spikes and rails**
| ID | Goal | Done when |
|---|---|---|
| V10-R0-01 | **FIRST CARD.** Run `rust-anything` if present; otherwise follow `fpm-rust-anything.md`. Produce `RUST_PORT_NOTES.md`: component inventory with line counts, dependency order, crate plan, risk list, per-component test-vector plan | notes saved; no laws overridden; owner reads the crate plan |
| V10-R0-02 | Golden-vector exporter from C# tests → `contracts/golden/` | ≥ 1 component exported; format documented |
| V10-R0-03 | `fpm-win` crate; user-only DACL pipe; fake `RegKey`; `cargo geiger` baseline | pipe ACL test (other-user denied) |
| V10-R0-04 | Benchmarks: C# baseline (startup, idle RAM, scan files/s, 10k-row scroll) + Rust harness | numbers in `docs/dev/PERF_BASELINE.md` |
| V10-R0-05 | Rust no-network test (L35) | planted `reqwest` in a wrong crate fails CI |
| V10-R0-06 | UI framework spike (§6) | `UI_FRAMEWORK_SPIKE.md`, owner decision recorded |
| V10-R0-07 | CI for `rust-port` (§15.3) | green run |
| V10-R0-08 | Create `rust-port`, preconditions (§15.1), first push | branch visible on GitHub |

**R1 Foundation:** V10-R1-01 `fpm-core` · -02 `fpm-rules` (starter rules vectors) · -03 `fpm-settings` (reads C# data) · -04 `fpm-i18n` (resx→JSON, Urdu/RTL) · -05 `fpm-diag` (crash/watchdog) · -06 app shell + tokens + motion kit · -07 navigation, command palette, scroll system.
**R2 Safety engine:** V10-R2-01 SafetyGuard (deny/allow tables from C# tests) · -02 scanner + data-driven rules · -03 plan/ApprovedPlan/executor · -04 quarantine, history, undo, restore point · -05 Deep-cleanup window + Storage page.
**R3 System pages (one card each, each with UIA audit):** V10-R3-01 Process (basic) · -02 Startup + boot time · -03 Boost/Memory · -04 Storage map/treemap/growth/drive health · -05 Health check · -06 Protection · -07 Restore + Troubleshoot · -08 Agents · -09 Sensors (Q-V10-09) · -10 Apps hub, Deep uninstall, App updates · -11 Settings, Feedback, Help.
**R4 Automation & debloat [DONE]:** V10-R4-01 Audio Guard core · -02 battery/power/rules · -03 Audio Guard UI/tray/`--background` · -04 `fpm-helper` · -05 Windows debloat engine · -06 Windows debloat UI/CLI · -07 `fpm-adb` · -08 Android UI/snapshots/multi-device.
**R5 Downloads (existing scope) [DONE]:** V10-R5-01 Downloads page · V10-R5-02 `fpm-dl` supervisor/discovery/restart policy · V10-R5-03 native-messaging + extensions (six browsers).
**R6 Shell surfaces [DONE (core logic + golden vectors; live secondary windows open)]:** V10-R6-01 tray + notifications + Jump List + hotkey · -02 floating toolbar math · -03 toolbar editor + widgets · -04 popups/toasts/dialogs logic · -05 onboarding + tour + help logic.
**R7 Parity and release → v2.0.0:** V10-R7-01 `docs/dev/PARITY.md` **[DONE]** · -02 perf budgets **[DONE]** · -03 installer + portable zip built via Inno Setup 6.7.3 **[COMPILED; VM/residue audit owner-gated]** · -04 owner matrix run **[DOCS READY; owner-gated]** · -05 `v2.0.0-alpha.1` notes **[DRAFT READY; owner publishes]** · -06 merge gate (§15.4) **[owner]** · -07 `v2.0.0` tag **[owner]**.

**v10.2 additions (cards)**
| ID | Goal | Done when |
|---|---|---|
| V10-R0-09 | Alpha side-by-side policy: own AppId/folder/data dir, import a **copy** of v1 data (G1) | alpha install leaves v1 untouched (hash check) |
| V10-R0-10 | Folder consolidation + size audit (§27): list both folders read-only, run `size-audit.py`, write `docs/FOLDER_MERGE.md`; **stop rule §27.2** | owner approves the list before any copy or delete |
| V10-RF-01 | `git clone`/`git pull` the four references into `reference/` (git-ignored), record URL/commit/date/licence in `docs/legal/REFERENCE_SNAPSHOTS.md`; never run anything | snapshots file complete; `ignore-check.py` clean |
| V10-R1-08 | `fpm-features` crate + `data/features/registry.json` + first-run chooser screen + Settings → Features + surface-leak test (§22) | `registry-check.py` OK; leak test red→green |
| V10-R1-09 | Theme tokens + Appearance page v2.0.0 subset (§23) + contrast gate | schema + contrast tests; Light/Dark × 360/640/1280 screenshots |
| V10-R1-10 | i18n wave 1: English, Urdu, Hindi, Sindhi catalogs, fonts + provenance, RTL mirroring, live switch (§24) | key-parity test; RTL screenshots; owner approves Urdu strings |
| V10-R1-11 | `docs/PLAIN_LANGUAGE_STYLE.md` + glossary; review every string against it | style check list in PROGRESS_LOG |
| V10-DB-00 | **[DONE 2026-12-31]** Read the four reference repos (data only), build the debloat **parity matrix** | `docs/dev/DEBLOAT_PARITY.md`, nothing executed |
| V10-DB-01 | **[DONE 2026-12-31]** Catalog validator (`tools/validate-debloat-catalog.py`), excluded `Microsoft.PCManager` | 94 tweaks, 160 apps, 0 errors |
| V10-DB-02 | **[DONE 2026-12-31]** Win11Debloat pack refresh: added 4 `.reg` tweaks, kept `DisableClickToDo` | golden vectors + `fpm-debloat-win` 21/21 PASS |
| V10-DB-03 | Win-Debloat-Tools pack (one-time) | same |
| V10-DB-04 | Android: UAD features rebuilt (list, uninstall-for-user, disable, enable, restore, multi-user, multi-device, export/import, log) + own list | fake-adb tests; protected packages refused |
| V10-DB-05 | Easy mode: presets, review list, Apply, Undo; Advanced mode | UIA audit; plain-wording review |
| V10-DB-06 | **[DONE 2026-12-31]** Read-only `.github/workflows/catalog-sync.yml` (monthly schedule + `workflow_dispatch`, no auto-PR/push) | `actionlint` exit 0 |
| V10-REL-01 | README with **real** screenshots, description, topics (owner applies on GitHub) | links valid |
| V10-REL-02 | Installer build + `FPM-Setup-x.y.z.exe`, portable zip, SHA256SUMS, release notes draft (owner publishes) | install/upgrade/uninstall evidence |
| V10-VER-01 | **[DONE 2026-12-31]** Full C# (`1379/1379`) + Rust workspace (`147 suites / 607 passed`) verification sweep | `docs/readiness/VERIFY_V2.md` |
| V10-R8-F01…F22 | The 22 more features of §26, one card each after v2.0.0 | per card |
| V10-TH-01…03 | Theme studio v2.1: icon packs, SVG import (sanitiser + fuzz), `.fpmtheme` | fuzz target; preview-before-apply |
| V10-I18N-02/03 | Language waves 2 and 3 | key parity; native review |

**— Everything below starts only after v2.0.0 —**
**R8 Everything else (order as listed; each is its own release train):**
- *Downloads complete (V10-DL)* — -00 re-read MDM tree/licences/build needs, Helium check · -01 tools manager (yt-dlp, ffmpeg; hash-verified; first-use notice) · -02 scheduler + limits + shutdown countdown UI · -03 site rules, mirrors, cookies handling, link grabber · -04 statistics, history, import/export, mini mode, toolbar widget · -05 torrents (off by default) · -06 extraction (+ RAR licence verdict) · -07 local API, MCP, `fpm-dl-cli` (off by default) · -08 i18n import for Downloads strings · -09 browser matrix per browser (owner runs).
- *Update system (V10-UP, §9)* — -01 manifest schema, URL check, signing decision · -02 `fpm-update` client + state machine · -03 `fpm-dl --self-test` + lab fixture · -04 Engine panel UI + consent · -05 `upstream-sync.yml` (read-only, opens PR) · -06 `release-engine.yml` (build, sign, publish — owner enables) · -07 FPM self-update · -08 full test list §9.7.
- *Cleaner v2:* V10-F-CL1 orphan engine + signals + vectors · -CL2 tiers + helper commands + quarantine for T3 · -CL3 Deep-cleanup UI (Leftovers & orphans) · -CL4 extra cleanup rules CL16–CL32.
- *Process v2 + About:* V10-F-PR1 icons + grouping · -PR2 detail pane + sparklines · -PR3 insights + Efficiency mode · V10-F-AB About.
- *Window polish:* V10-F-WN1 Maximize flyout (both modes) · -WN2 Toolbar v2 · -WN3 popups v2 · -WN4 scroll + motion kit polish.
- *Guards:* V10-F-GD1…GD10 (§13.1).
- *Organizer + Toolbox v2:* V10-F-OR1…OR3 · V10-F-TB1…TB3.
**R9 Documents:** V10-D-00 DocHost process + token limits · D1 … D6 (§13.6), each preceded by a library-licence card.

---------------------------------------------------------------------------------------------------

## 17. Prompts for FreeBuff (paste-ready)

**A — Start a card**
```
Read AGENTS.md, ORDER.md, FPM_Master_Plan_v10.md §0–§5 and §10, AGENT_STATE.md, then the card <ID> (create docs/freebuff/v10/cards/<ID>.md from _TEMPLATE.md if it does not exist, using the table row in §16).
Tell me in one sentence what you will do. One card only, at most 15 files.
Open every file before editing. Never invent paths, crate APIs, versions or licences: read the file, compile a probe, read the licence text.
Tests first from golden vectors where the card says so. No unwrap/expect outside tests. No unsafe outside fpm-win. No stubs, TODO or sample data; unavailable data says "Unavailable" and why.
Run every gate in §11 (and the UIA audit for UI cards). Record numbers and what you did NOT check in PROGRESS_LOG. Update CHANGELOG and AGENT_STATE. One conventional commit with git commit -s and the attribution lines.
Do not push except to rust-port as allowed in §15.1; never to main; never tags, releases, settings, force-push.
```
**B — Port card (Rust)** — as A plus: "Follow §7 steps 1–8. Export vectors from the C# tests first. Report vector count, tests before/after, clippy result, and any behaviour difference you found (do not fix differences silently)."
**C — UI spike** — "Build the one-page prototype for toolkit <X> against the nine scorecard items in §6. Screenshot each, record versions and doc URLs, and write the table. Do not choose; recommend."
**D — Upstream sync review** — "Read the upstream diff between UPSTREAM.md's commit and <new>. Do not run upstream binaries. Report: licence file hash, new hosts/URLs, new crates, unsafe count, build/test results, contract-test results. End with PASS/HOLD and reasons."
**E — Resume** — "Resume from AGENT_STATE.md. Re-run the last build and tests, report the numbers, then continue the current card."
**F — Evidence only** — "Do not change code. Run the gates and audits, write evidence, list what you could not check."
**G — Stuck** — "Stop. Write in AGENT_STATE.md what you tried (two attempts), the exact error, and the smallest design that avoids it. Ask the owner only if the decision is theirs (§18)."

---------------------------------------------------------------------------------------------------

## 18. Owner decisions (defaults apply if you do not answer; earlier Q-IDs in `OPEN_QUESTIONS.md` still apply)
| ID | Question | Default |
|---|---|---|
| Q-V10-01 | UI toolkit for the Rust app — after the spike | **Answered 2026-12-22: Tauri 2 + WebView2** (spike score 115/150; `docs/dev/UI_FRAMEWORK_SPIKE.md`) |
| Q-V10-02 | Order: **S3** convert everything first, then all new features (**your 13:00 request**) · **S1** convert, but build new logic in Rust early with a thin C# client · **S2** finish features in C# first, port later | **S3** |
| Q-V10-03 | Ship the Rust build as `v2.0.0-alpha` pre-releases while C# `v1.0.x` stays the stable line? | yes |
| Q-V10-04 | Engine/FPM update policy default: Manual / **Notify** / Auto-install-when-idle; first-use consent; allow-list row (§9.5) | Notify after consent |
| Q-V10-05 | Who holds the **update-signing key** (ed25519)? This touches "signing", so I will not assume | you, offline or as a CI secret you create |
| Q-V10-06 | Keep MDM deferrals (debrid, aria2, gallery-dl) and exclusions (remote, geo)? | keep |
| Q-V10-07 | Finish the history rewrite (V9-01b) **before** the first push of `rust-port`? | yes (recommended) |
| Q-V10-08 | Branch name `rust-port`, rollback tag `pre-rust-port`, legacy tag `legacy-csharp-1.x` | as written |
| Q-V10-09 | CPU temperature in Rust: tiny optional C# helper with LibreHardwareMonitor / WMI+NVML only / drop | WMI+NVML, "Unavailable — reason" otherwise |
| Q-V10-10 | Your email address for About/README | **answered** (recorded in §19 / `AGENT_STATE.md`) |
| Q-V10-11 | Install on the dev PC: Inno Setup 6.x, `cargo-deny`, `cargo-audit`, `gitleaks` (agent cannot install tools with admin rights) | please do |
| Q-V10-12 | Documents priority order D1…D6 | D1, D2, D3, D4, D5, D6 |
| Q-V10-13 | Versioning: C# stays 1.x; Rust build is 2.0 | yes |
| Q-V10-14 | Keep the Python audit tools and PowerShell UIA audits as gates for the Rust build? | yes |
| Q-V10-16 | **Blocker for V10-R0-10.** What exactly are the two folders (names, paths) and does either hold files from Microsoft PC Manager 3.23.3.0? Those must not enter the repo | list them read-only first |
| Q-V10-17 | Urdu: who approves the Urdu, Hindi, Sindhi strings? I can draft; only a native reader can approve | you |
| Q-V10-18 | Let `catalog-sync` open PRs from Win11Debloat (MIT) automatically each week? | yes (PR only, never merged by itself) |
| Q-V10-19 | Default view for cleanup/debloat: Simple (one big button) or Advanced | Simple |
| Q-V10-20 | First-run chooser default preset: Recommended / Minimal / Everything | Recommended |
| Q-V10-15 | "Helium" browser listed in your MDM summary: is that a real target you use? | check, support only if native-messaging docs exist |

---------------------------------------------------------------------------------------------------

## 19. Current position and next action
- **Position as of 2026-12-31 (verified at commit `e398233`; details in `AGENT_STATE.md`, `docs/readiness/VERIFY_V2.md`, and `docs/readiness/PROGRESS_LOG.md`):**
  - **C# `main`:** `v1.0.0` tag and release exist (published 2026-12-22; tag points at `6369b51`; see `AGENT_STATE.md`). Owner-gated items remain: V9-01b history rewrite, V9-26 release dry run, GitHub settings, clean-machine test.
  - **Rust `rust-port`:** pushed through `797b995` (local UI polish commits `0459e83`, `e398233` pending push). Done: V10-R0-01, V10-00…05, V10-R0-02…10, V10-LIC-01, V10-RF-01, V10-R1-01…11, V10-R2-01…05, V10-R3-01…12, V10-R4-01…08, V10-R5-01…03, V10-R6-01…05, V10-R7-01 (`docs/dev/PARITY.md`), V10-R7-02 (`docs/dev/PERF_BASELINE.md`), V10-VER-01 (`docs/readiness/VERIFY_V2.md`), V10-DB-00, V10-DB-01, V10-DB-02, V10-DB-06. **V10-R7-03** alpha installer (`FPM-Alpha-Setup-2.0.0-alpha.1.exe`) & portable zip compiled with Inno Setup 6.7.3; clean-VM install/upgrade/uninstall & residue audit owner-gated.
  - **Owner answers recorded:** Q-V10-01 = Tauri 2 + WebView2; Q-V10-02 = S3; Q-V10-10 email supplied (`farmanullahansari999@gmail.com`).
- **Next action:** Complete owner-gated **V10-R7-04** hardware/VM matrix, then publish **V10-R7-05** (`v2.0.0-alpha.1`), merge **V10-R7-06**, and tag **V10-R7-07** (`v2.0.0`).

### Appendix A — one-line edits to existing agent files (card V10-00 applies them)
- `AGENTS.md` "Start here": add `0b. FPM_Master_Plan_v10.md (repo root) — current plan; v10.3 wins over v9. First card: V10-R0-01 (rust-anything). Skills: docs/readiness/skills/ (§20).`
- `ORDER.md` §2 and §7: add "v10.3: Rust conversion first on `rust-port` (C# `main` = oracle, fixes only), new features after v2.0.0"; keep §9 as a pointer to `AGENT_STATE.md`.
- `ORDER.md` §5: add "pushes are allowed **only** to `rust-port`, as in v10 §15.1".
- `rust/UPSTREAM.md`: replace "Nothing is vendored yet" by the table's truth.
- `AGENTS.md` / `ORDER.md`: point to **v10.3**; add "first card V10-R0-01, then V10-00, V10-RF-01"; add the 10 new skills; keep the `rust-port`-only push rule.
- `.gitignore`: add `/rust/fuzz/target/`, `/artifacts/`, `/installer-output/`, `/publish/` (see §27.1); keep `/reference/`; add `/artifacts/` if missing (check with `ignore-check.py`).

---------------------------------------------------------------------------------------------------

## 20. Skills the agent must use (files in `docs/readiness/skills/`; they are repo files because the account skill library is full)

Read the matching file **before** the first step of any card of that kind. Existing v9 skills still apply: `fpm-agent-operating-rules`, `fpm-safety-contract`, `fpm-wpf-verification` (oracle only), `fpm-coding-standards-dotnet` (oracle fixes only), `fpm-coding-standards-rust`, `fpm-scripts-and-registry-safety`, `fpm-downloads-safety`, `fpm-audio-safety`, `fpm-documents-safety`.

| New skill file | Read it when | What it contains |
|---|---|---|
| `fpm-rust-anything.md` | **first card**, and at the start of every port card | the conversion method: inventory → contract → crate plan → port → differential test → wire → audit → evidence; templates for `RUST_PORT_NOTES.md` |
| `fpm-rust-port-parity.md` | any port card | oracle rule, golden-vector export, differential CI, data compatibility, behaviour-difference log |
| `fpm-rust-app-standards.md` | every Rust card | crate layout, errors, lints, async rules, paths, logging, dependency policy, commands |
| `fpm-win-ffi-safety.md` | any code touching Win32/COM/registry/pipes/DWM | the `fpm-win` rules: RAII handles, SAFETY comments, COM scopes, fake registry, user-only DACL, WASAPI/IMMDevice via `windows` bindings |
| `fpm-rust-ui-toolkit.md` | UI spike, shell, any page | scorecard, tokens, chrome/Snap Layouts, accessibility, scroll/motion kit, Urdu/RTL, UIA audit |
| `fpm-rust-cleanup-safety.md` | R2 and all cleaner work | `ApprovedPlan` typestate, SafetyGuard tables, path normalisation, junctions, TOCTOU, quarantine, orphan scoring rules |
| `fpm-rust-testing.md` | every card | test pyramid, proptest, fuzz, criterion, fixtures, no real registry/filesystem damage, UIA audits |
| `fpm-update-safety.md` | update system, tools manager | manifest, signature, self-test, swap, rollback, consent, allow-list |
| `fpm-rust-git-release.md` | before any commit/push/CI change | `rust-port` policy, what may be pushed, gates, parity merge, releases |
| `fpm-rust-downloads-engine.md` | Downloads, MDM engine, tools | vendored-engine rules, network law, consent, tools via update client, disk safety |
| `fpm-rust-debloat-catalogs.md` | Windows/Android debloat, third-party packs | typed actions, never run scripts, dedupe/conflicts, presets, UAD rebuild, protected packages |
| `fpm-rust-documents-dochost.md` | Documents | isolated host process, fuzzing, no macros, copy-on-edit |
| `fpm-i18n-rtl-fonts.md` | languages, RTL | waves, catalogs, draft labelling, fonts + provenance, shaping tests |
| `fpm-rust-performance.md` | speed/memory | budgets, idle rules, IO, renderer fallback, `+crt-static` |
| `fpm-supply-chain.md` | dependencies, upstream | licence gate, cargo-deny/audit, snapshots, PR-only sync, secrets |
| `fpm-installer-packaging.md` | installer/release | Inno, alpha vs stable, manifest, assets, owner publishes |
| `fpm-feature-registry.md` | chooser, toggles | registry, zero-surface rule, core list, dependencies |
| `fpm-theme-studio.md` | appearance | tokens, contrast, SVG sanitising, `.fpmtheme` |
| `fpm-plain-language-ux.md` | any visible text | plain wording, Simple/Advanced, error format |
| `fpm-rust-agent-workflow.md` | every session | context discipline for DeepSeek, stuck protocol, evidence format |

---------------------------------------------------------------------------------------------------

## 21. Gap review of v10.1 — what was missing or wrong (added 2026-12-21 23:00)

**Mistakes and stale items in the repo docs (fix in V10-00; full list §1.2):** `UPSTREAM.md` says nothing is vendored (≈59k lines of MDM are); `AGENTS` says rollback to `net8`, `ORDER` says `net10`; `cargo deny` and `cargo audit` were never run; vendored crates are excluded from clippy; "all v9 cards DONE" is true only for the 36 card files that exist; no installer has been built from the current tree (Inno Setup is missing); `AuthorInfo.Email` is `null`.

**Gaps I found in my own v10.1 and now close:**
| # | Gap | Fix |
|---|---|---|
| G1 | An alpha build could overwrite or corrupt the stable v1 install and its data | alpha uses its own AppId, folder and data directory, and imports a **copy** of v1 data (card V10-R0-09, skill `fpm-installer-packaging`) |
| G2 | No fonts plan for Urdu/Sindhi/Hindi/Chinese (Segoe UI may not be bundled) | bundle open fonts (SIL OFL) with provenance (§24) |
| G3 | Weak PCs (8 GB, HDD) and GPU failures | software-renderer fallback, performance budgets (skill `fpm-rust-performance`) |
| G4 | The Rust MSVC build might need the VC++ runtime | `+crt-static` |
| G5 | A Rust panic would close the app with no report | panic hook writes a local, redacted report; `panic = "abort"` is not allowed in the main app |
| G6 | Helper elevation and manifest unspecified | `asInvoker` app + separate on-demand elevated helper (V10-R4-04) |
| G7 | Contributors need Rust prerequisites | `CONTRIBUTING.md` section (card V10-04) |
| G8 | Two of the four reference projects are dormant: UAD (last commit 2023-04-10) and Win-Debloat-Tools (archived) | "upstream watch": alerts, not PRs (§25) |
| G9 | Third-party scripts would be tempting to run | every tweak becomes a typed action; scripts are data only (skill `fpm-rust-debloat-catalogs`) |
| G10 | Every feature must be switchable | feature registry + first-run chooser (§22) |
| G11 | No theme/personalisation or language plan | §23, §24 |
| G12 | Wording is technical | plain-language style guide + skill `fpm-plain-language-ux` |
| G13 | Local disk is 57 GB while the repo is about 20 MB | §27 and `tools/size-audit.py` |
| G14 | "Merge both folders" could pull Microsoft files into the repo | §27.2 stop rule, question Q-V10-16 |

---------------------------------------------------------------------------------------------------

## 22. Feature registry and the first-run chooser (owner request 2026-12-21)

**Goal:** on first launch the user sees **every feature** with a plain one-line description and a switch. A feature that is off is **not visible anywhere**; it can be turned on again in Settings → Features.
- **Source of truth:** `data/features/registry.json` (**64 features** as of v10.3, validated by `registry.schema.json` and by `python tools/registry-check.py`). The Rust crate `fpm-features` loads it; C# `main` is not changed.
- **Zero surface when off:** no navigation item, command-palette entry, tray/toolbar item, settings page, scheduled job, background thread, network connection or CLI command. A test walks all surfaces for every feature and fails on any leak.
- **Core features** (cannot be off): Settings, Features, About, Language, Undo/history. They also keep the chooser reachable.
- **Dependencies:** turning a feature off lists what else will turn off (`requires`), with a plain confirmation; turning one on offers its requirements.
- **Defaults:** "Recommended" preset turns on safe cleaning, speed and protection features. **Off until chosen:** Windows/Android debloat (hidden), Downloads, Documents, Local AI, services/tasks managers, duplicate finders, context-menu cleaner, catalog updates, CLI. Presets: Recommended · Everything · Minimal · Custom.
- **Turning off never deletes data.** "Remove its data" is a separate, previewed action.
- **Where it lands:** R1 (`fpm-features`, V10-R1-08 and the chooser screen) so every later page is built behind a feature id from day one.
- **Honest limit:** features that exist only in the C# app today (e.g. nothing in Rust) simply appear in the registry when their Rust page lands; the registry may list a feature as `planned` only in docs, never in the UI.

---------------------------------------------------------------------------------------------------

## 23. Theme studio (Settings → Appearance)

Tokens, not colours (skill `fpm-theme-studio`, schema `data/design/theme.schema.json`, default `data/design/default.fpmtheme`, solar-gold).
| Group | Options | Ships |
|---|---|---|
| Mode | Light, Dark, System, High contrast | v2.0.0 |
| Colour | accent presets + custom picker; contrast check (AA) blocks unreadable pairs | v2.0.0 |
| Size | density (compact / comfortable / roomy), font scale 80–150 %, corner radius | v2.0.0 |
| Window | default size and position, remember last, start maximised | v2.0.0 |
| Motion | full / reduced / off (follows the OS setting) | v2.0.0 |
| Icons | 3D / flat / outline packs | v2.1 |
| Your own icons | import SVG (sanitised: no script, no external refs, ≤ 64 KB) | v2.1 |
| Layout | choose and reorder Home cards | v2.1 |
| Share | export/import `.fpmtheme` (JSON only, preview before applying, no personal data) | v2.1 |
- **Very responsive:** layouts work from 360 px to 4K and 150–200 % scaling; verified by the UIA audit matrix.
- **Live apply, always-visible "Reset to default".**

---------------------------------------------------------------------------------------------------

## 24. Languages (owner chose "both sets")

| Wave | Languages | Direction | When |
|---|---|---|---|
| 0 | **English (default)** | LTR | R1 |
| 1 | **Urdu, Hindi, Sindhi** | RTL, LTR, RTL | by v2.0.0 |
| 2 | Arabic, Persian, Pashto, Punjabi (Shahmukhi) | RTL | after v2.0.0 |
| 3 | Spanish, French, German, Portuguese, Russian, Chinese (Simplified), Turkish | LTR | after wave 2 |
- **Catalogs:** `data/i18n/<tag>.json`, one flat file per language, plural forms, English fallback per key, live switch, no restart.
- **Honesty:** machine drafts are labelled "Draft translation" until a native reader approves. I can draft Urdu/Hindi/Sindhi/English strings, but **only you can approve** them.
- **Sindhi:** Perso-Arabic script by default; Devanagari Sindhi is a later separate locale.
- **Fonts (SIL OFL, with provenance, no Segoe UI):** Noto Naskh Arabic, Noto Nastaliq Urdu, Noto Sans Devanagari, Noto Sans SC subset. Nastaliq needs extra line height.
- **UI toolkit must pass Urdu shaping and RTL mirroring in the spike (§6).**
- **Plain wording:** `docs/PLAIN_LANGUAGE_STYLE.md` has the rules and a glossary; new strings are reviewed against it.

---------------------------------------------------------------------------------------------------

## 25. Third-party integration (UAD, Win11Debloat, MDM, Win-Debloat-Tools) — brainstorm and decision

**Facts read on 2026-12-21 (shallow clones, not executed):**
| Project | Licence | Latest commit | State | How FPM uses it |
|---|---|---|---|---|
| Win11Debloat | MIT | `4e19892` (2026-12-20) | active | **Catalog pack** from `Config/Apps.json`, `Features.json`, `DefaultSettings.json`; every item re-expressed as a typed action; attribution kept |
| Win-Debloat-Tools (LeDragoX) | MIT | `9de201e` (2026-10-29) | **archived** upstream | one-time catalog pack (privacy, services, tasks, features, capabilities, cleanup); no auto-updates; watch for a successor |
| UAD (0x192) | GPL-3.0, no "or later" | `11f27c6` (2023-04-10) | **dormant** | **owner's decision: rebuild every feature first-party**, own lists; the owner may import UAD's list file; no source copied |
| MDM | GPL-3.0 | `214b135` (2026-12-21); FPM pin is `0c453708…` (2026-12-11) | active | vendored engine + FPM UI; update through §9 |

**Integration design ("catalog packs"):**
1. **Pack** = JSON validated by `contracts/v1/catalog/pack.schema.json`: sources (name, licence, commit), entries (id, plain title, plain reason, risk, OS builds, admin, reboot, typed registry or package action, revert, protected flag, source tags).
2. **Build pipeline (CI, `catalog-sync.yml`):** converts upstream JSON/`.reg` **as data** into the typed model, dedupes, runs the conflict test, writes a **diff report** and opens a **PR**. Nothing is ever pushed or executed.
3. **Unified Windows catalog:** one list, filter by Apps / Privacy / Speed / Appearance / Services / Gaming; **presets** Safe (default) · Recommended · Gaming · Privacy · Minimal; every tweak has a plain explanation, a dry-run, an undo and an OS-build check.
4. **Easy mode:** pick a preset → see a short, readable list of changes → "Apply" → restore point and Undo. **Advanced mode:** every entry, with source and exact change.
5. **Android (UAD features rebuilt):** uninstall-for-user / disable / enable / restore, multi-user, multi-device, selection export/import, action log, descriptions and risk tiers, protected-package refusal in code, optional user-imported UAD list. No platform-tools bundled (owner decision earlier).
6. **Auto-update ("they update, so do we"):** MIT packs update by PR (`catalog-sync`); MDM engine by §9; the user-facing update flow is the same consent flow (Notify by default). Dormant/archived upstreams produce **alerts** in a monthly `upstream-watch` report, not PRs.
7. **Never:** run an upstream script, download a list at run time without the signed manifest (L32/L33), copy GPL-3.0-only text, or let an update turn a feature on.
8. **Debloat stays hidden and off** until Settings → Features turns it on.

---------------------------------------------------------------------------------------------------

## 26. More features (added by me; all go through the registry, default off unless safe, typed actions, no network unless stated)
1. **Smart clean wizard** (Scan → Review → Clean; Simple/Advanced). 2. **Developer leftovers** (bin, obj, target, node_modules, `__pycache__`, `.gradle` by age, with a project-in-use check). 3. **Similar photos finder**. 4. **Duplicate files** (size → partial hash → full hash). 5. **Leftovers of removed apps** (orphan engine, §12.1). 6. **Right-click menu cleaner**. 7. **Windows services manager** (plain risk labels). 8. **Scheduled-tasks manager**. 9. **Privacy dashboard** (read state, one-click fix). 10. **DNS presets with undo**. 11. **Windows update helper** (pause, status). 12. **Storage sense** (what uses the disk). 13. **Browser cache cleaner** (never passwords/cookies unless chosen). 14. **Health check score** with plain next steps. 15. **Restore-point manager**. 16. **Startup impact timings**. 17. **Battery report** and charge-limit advice. 18. **Screenshot tools**. 19. **App updates** (read-only list first). 20. **Portable mode** (all data beside the exe). 21. **Export "what FPM changed" report** (plain text). 22. **Safe mode toggle** (disables every risky feature at once).
All 22 appear in the registry as they are built; none is promised for v2.0.0.

---------------------------------------------------------------------------------------------------

## 27. The 57.0 GB question and folder consolidation

### 27.1 Why is the "code" 57 GB?
- **What I verified:** the **tracked** repo is ≈ 20 MB (app 5.9 MB, `.git` 4.8 MB, rust 2.7 MB, docs 2.4 MB). So the 57 GB is **local files that are not in Git**. I cannot see your PC (it is not linked), so the following are **hypotheses ranked by likelihood**: (1) Rust `target/` folders (386-package workspace; also `rust/fuzz/target`, and `reference/*/target` if a reference was built) — often 5–30 GB; (2) .NET `bin/`/`obj/`, `publish/`, `installer-output/`; (3) `artifacts/` (UIA captures, CSVs, screenshots); (4) `New Prompts/` zips and old plan copies; (5) a local `.git` bloated by the Microsoft installer blob (history rewrite V9-01b fixes the remote; local needs `git gc --prune=now --aggressive` after); (6) the second folder (whatever holds the Microsoft PC Manager 3.23.3.0 files); (7) `%LOCALAPPDATA%\FPM-dev` quarantine and caches; (8) cargo registry/`~/.cargo` (outside the repo).
- **How to find out in two minutes (safe, read-only):** `python tools/size-audit.py --root <repo>` (top-level sizes, regenerable build output, `.git` size). PowerShell fallback: `Get-ChildItem -Directory | % { "{0,10:N1} GB  {1}" -f ((Get-ChildItem $_ -Recurse -Force -EA 0 | Measure Length -Sum).Sum/1GB), $_.Name } | sort -desc`.
- **How to delete what is safe:** `python tools/size-audit.py --root <repo> --clean` (dry run), then `--clean --yes` — removes only folders proven regenerable (`bin`/`obj` beside a `*.csproj`, `target` beside `Cargo.toml`, `node_modules` beside `package.json`, `__pycache__`, root `artifacts`/`installer-output`/`publish`/`.vs`/`coverage`). It never touches `.git`, source, symlinks, or anything outside the root. Everything else (zips, the second folder, `.git`) is **listed for you to decide**.
- **`.gitignore`:** add `/rust/fuzz/target/`, `/rust/**/target/`, `/artifacts/`, `/installer-output/`, `/publish/` (card V10-R0-10 checks with `ignore-check.py`).
- **Rust prevention:** set `CARGO_TARGET_DIR` outside the repo, or run `cargo sweep`; CI never caches `target` beyond 5 GB.

### 27.2 "Merge both folders into `microsoft-pc-manager-3-23-3-0`"
- **Your answer:** there are two separate folders, one outside the repo; merge everything into the repo folder, no new Rust folder.
- **Stop rule (important):** the name `microsoft-pc-manager-3-23-3-0` looks like **Microsoft's own PC Manager files**. FPM may contain **no Microsoft code, art, icons, text or trademarks**, and V9-01b removes a Microsoft installer from history. So card V10-R0-10 first **lists** both folders read-only; if either contains Microsoft files, they are **not** copied into the repo; they stay outside as a local, git-ignored reference or are deleted by you.
- **Method:** copy, never move; compare by SHA-256; a conflict list goes to `docs/FOLDER_MERGE.md`; the second folder is **not deleted** by the agent; Rust goes under `rust/` (already there), no new top-level folder.
- **Question for you:** Q-V10-16 (below).

---------------------------------------------------------------------------------------------------

## 28. v10.3 corrections (audit against `main` @ `0c25b81`, 2026-12-22). These win over §1–§27.
| # | v10.2 was wrong or silent | Correct |
|---|---|---|
| C1 | **Missed:** UAD's package list (`app/src/Core/Assets/android/uad_lists.json`, GPL-3.0-only) was committed in the public GPL-3.0-or-later repo | **[Removed from working tree in V10-LIC-01]**; history rewrite V9-01b remains owner-gated |
| C2 | Treated the Windows debloat catalog as new, with a new pack format | Exists (`tools/debloat_catalog_gen.py`, `contracts/v1/catalog/windows-catalog.schema.json`). After **V10-DB-01** & **V10-DB-02**: **94 tweaks, 160 apps, 16 excludedFeatures, 2 excludedApps** (`Microsoft.PCManager` excluded) |
| C3 | Treated Urdu as new | `Strings.ur.resx` exists with 26 of 1,270 strings. Machine drafts are labelled; partial languages do **not** block v2.0.0 (this replaces "wave 1 by v2.0.0" in §24) |
| C4 | Feature registry missed existing features (AI-tool cleanup, agents, restore, troubleshoot, app manager, capture, toolbar extras, download sub-features and more) | 64 features; every page key is claimed; `legacy_setting` keeps upgraders' choices; checked by `registry-check.py --repo .` |
| C5 | Downloads defaulted off (a regression) and update checks defaulted on (breaks the network allow-list) | Downloads on, as today; update checks off until the owner approves an allow-list row (`docs/legal/NETWORK_ALLOWLIST_PROPOSED.md`) |
| C6 | Data folder written as `%LOCALAPPDATA%\FPM`; density values did not match C# | Stable: `%LOCALAPPDATA%\FarmanullahPCManager`; Alpha (`installer-alpha.iss`): `%LOCALAPPDATA%\FPM Alpha`; density: compact / standard / roomy |
| C7 | The network gate used crate names that do not exist and failed on the real workspace | Fixed; 0 violations on the real `cargo metadata` |
| C8 | CI would not run on `rust-port` (`ci.yml` runs on `main` and PRs only) | `.github/workflows/ci-rust-port.yml` (draft, not run) |
| C9 | Most cards had no file | Card files for every step up to v2.0.0 and the debloat cards |
| C10 | Order conflict: "no new features until parity" vs new R1/DB cards | Built during the port: registry, chooser, theme basics, language framework (V10-R1-08…11). After v2.0.0: DB-01…06 new catalog features, theme studio v2.1, §26 |
| C11 | §22 said 40 features | 64 (see C4) |
