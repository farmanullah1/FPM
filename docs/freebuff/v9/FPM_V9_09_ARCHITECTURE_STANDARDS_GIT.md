# FPM v9 — Architecture, Standards, Downloads Spec, Debloat, Audit, Structure, Git

> Agent file `FPM_V9_09_ARCHITECTURE_STANDARDS_GIT.md` (git-ignored). Slice of `FPM_Master_Plan_v9.md` (v9.5 addendum §44–§53). Start at `FPM_V9_00_START_HERE.md`.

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
