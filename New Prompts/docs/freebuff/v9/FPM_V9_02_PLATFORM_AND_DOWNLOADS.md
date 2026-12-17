# FPM v9 — Platform And Downloads

> Agent file `FPM_V9_02_PLATFORM_AND_DOWNLOADS.md` (git-ignored). Slice of `FPM_Master_Plan_v9.md`, which holds the full text. Start at `FPM_V9_00_START_HERE.md`. Laws, decisions and card order live there. Section numbers (§) refer to the full plan.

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
