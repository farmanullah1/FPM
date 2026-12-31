# FPM — agent instructions

FPM is a WPF Windows PC manager (`app/PCManager.sln`) on **.NET 10 LTS** (retargeted in card V9-49; .NET 8 support ended 2026-11-10), with an existing Rust download sidecar under `rust/` and a full Rust port in progress on branch `rust-port` (`FPM_Master_Plan_v10.md`). Default branch is `main`; a `net10` branch exists as an older merged pointer; there is no `net8` branch. Tag `v1.0.0` exists (published 2026-12-22; see `AGENT_STATE.md`); there is no `pre-net10` tag. Remote state was read in 2026-12-21 (`docs/readiness/V10_REMOTE_CHECK.md`). This file is the entry point for any coding agent. Read it first, then only the documents the current card needs.

## Start here

0. **`ORDER.md` (repo root, tracked) — read it first, and again every ~30 tool calls or after any context reset.** It holds the project memory: what was decided, the hard rules, the final gate order and where you are.
0b. **`FPM_Master_Plan_v10.md` (repo root, tracked) — the current plan; v10.3 wins over v9.** Read §0–§5, §10 and §20. Done on `rust-port`: V10-R0-01, V10-00…05, V10-R0-02…10, V10-LIC-01, V10-RF-01, V10-R1-01…11, V10-R2-01…05, V10-R3-01…12, V10-R4-01…08, V10-R5-01…03, V10-R6-01…05, V10-R7-01…02 (V10-R7-03 scripts ready, ISCC missing). **Current card: V10-R7-04** (owner hardware matrix; V10-R7-02 DONE; V10-R7-01 `PARITY.md` DONE; V10-R6-04 DONE; V10-R6-03 DONE; V10-R6-02 Floating toolbar DONE; V10-R6-01 DONE; V10-R5-03 Native messaging and extensions DONE; V10-R5-02 Sidecar supervisor DONE; V10-R5-01 Downloads page DONE; V10-R4-08 Android UI, snapshots, multi-device DONE; V10-R4-07 ADB engine DONE; V10-R4-06 Windows debloat UI and CLI DONE; V10-R4-05 Windows debloat engine DONE; V10-R4-04 Elevated helper DONE; V10-R4-03 Audio Guard UI, tray, `--background` DONE; V10-R4-02 Audio Guard power and rules DONE; V10-R4-01 Audio Guard core DONE; R3-12 Home, Cleanup center, Toolbox, notification center, Capture and Act, region capture, text toolbar DONE; R3-11 Settings, feedback, help, tips, privacy DONE; R3-10 Apps hub, Deep uninstall, App updates DONE; R3-09 Sensors DONE; owner chose Tauri 2 + WebView2 for Q-V10-01). Following cards: R2…R7 (`docs/freebuff/v10/cards/`). All Rust skills are in `docs/readiness/skills/` (`fpm-rust-anything`, `fpm-rust-port-parity`, `fpm-rust-app-standards`, `fpm-win-ffi-safety`, `fpm-rust-ui-toolkit`, `fpm-rust-cleanup-safety`, `fpm-rust-testing`, `fpm-update-safety`, `fpm-rust-git-release`, `fpm-rust-agent-workflow`, plus the v10.2 additions).
1. `docs/freebuff/v9/FPM_V9_00_START_HERE.md` (tracked) — the v9 plan entry point: prompts, laws L1–L29, decisions, canonical card order.
   Then **only** your card file `docs/freebuff/v9/cards/<ID>.md` and the slice files (`FPM_V9_01…08`) it names. Full text: `FPM_Master_Plan_v9.md` (repo root, tracked).
   All **written** v9 cards (36 files in `docs/freebuff/v9/cards/`) are DONE; later v9 waves were never written and are NOT implemented — see `FPM_Master_Plan_v10.md` §1.1 and `docs/readiness/FEATURE_AUDIT.md` §4 (Planned, not built). Live position is kept only in `AGENT_STATE.md`.
   Precedence: **v10.3** → v9 → `FPM_Master_Plan_v8.2.md` (V8 history; its cards are DONE except V8-23) → `FPM_Master_Plan_v8.1.md` (superseded) → older FreeBuff/v7/v6 files (history only).
   v10.3 push rule (owner, 2026-12-21): normal non-force pushes to **`rust-port` only**. The V9-01b history rewrite must be finished and verified **before** the first `rust-port` push. C# `main` is the **oracle** — bug and security fixes only, no new features.
2. `docs/freebuff/FPM_FreeBuff_00_START_HERE.md` §1–§4 — the working protocol (one card per
   session; never invent paths/APIs/versions; 0 warnings/0 errors; commit after each green card).
3. `docs/readiness/README.md` — scope, success criteria, phase gates, definition of done.
4. `docs/readiness/PHASE2_PLAN.md` — the ordered wave/card plan and current position (V8 wave added by card V8-00).
5. `docs/readiness/PROGRESS_LOG.md` — the only place progress is evidenced.

`docs/readiness/skills/` contains project skills that must be applied on every card: `fpm-wpf-verification.md`, `fpm-safety-contract.md`,
`fpm-agent-operating-rules.md`, `fpm-coding-standards-dotnet.md` (oracle fixes only), `fpm-coding-standards-rust.md`, `fpm-scripts-and-registry-safety.md`, plus `fpm-downloads-safety.md`, `fpm-audio-safety.md`, `fpm-documents-safety.md` for those features. The ten v10 Rust skills (`fpm-rust-anything.md`, `fpm-rust-port-parity.md`, `fpm-rust-app-standards.md`, `fpm-win-ffi-safety.md`, `fpm-rust-ui-toolkit.md`, `fpm-rust-cleanup-safety.md`, `fpm-rust-testing.md`, `fpm-update-safety.md`, `fpm-rust-git-release.md`, `fpm-rust-agent-workflow.md`) are listed in `docs/readiness/skills/README.md`. They are repo files because
the account skill library is full; read them directly.

Paste-ready session prompts (start, resume, evidence-only, screenshot comparison) are in `docs/freebuff/v9/FPM_V9_00_START_HERE.md` §2.
The plan, handoff and prompt Markdown files (`ORDER.md`, `AGENT_STATE.md`, `docs/freebuff/`, `FPM_Master_Plan_v10.md`, `FPM_Master_Plan_v9.md`, `FPM_Master_Plan_v8.2.md`, `Prompts/*.md`, `New Prompts/**/*.md`, `BUILD_STATUS.md`, `PROJECT_SPEC.md`) are tracked since 2026-12-17 (D-085, D-087) so work resumes from a fresh clone. Read-only references, `REA_REFERENCE_AUDIT.md`, owner screenshots and zip/installer files stay ignored.

## Non-negotiables

- Installer: `powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 [-Portable]` → `installer-output\`.
  The Inno script is **`installer.iss` at the repo root** (not `installer/FPM.iss`); its AppId never changes.
- Build: `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` → **0 warnings, 0 errors**.
- Tests: `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false`.
- Gates: `tools/lint-xaml.ps1` (ratchet, never raised), `tools/contrast-check.ps1`, `IconGen --check`, `python tools/repo-audit.py`, `python tools/ignore-check.py`; Rust (once present): `cargo fmt --check`, `clippy -D warnings`, `test`, `deny check`, `audit` in `rust/`.
- Network: only the Downloads engine, manual update actions and the loopback AI helper may use the network (`docs/legal/NETWORK_ALLOWLIST.md`, law L26). No telemetry, ever. Development and CI never download real videos or torrents.
- Stop `FPM.exe` before building (DLL locks); never kill the IDE BuildHost.
- No stubs, `TODO`, fake/sample data; unavailable data says “Unavailable” and why.
- Files under 400 lines; tokens only; Light **and** Dark; 360/460/640/1280; reduced motion; keyboard and
  automation names.
- Never store/print/commit tokens, keys or personal data. Never push, tag, rename the repo or change signing without the
  owner's explicit confirmation. Never run downloaded or third-party scripts.
- Safety: scan → review → explicit approval → typed actions → verify → log → undo. Never touch
  Microsoft PC Manager, Windows critical processes, or protected Android packages.
- Never remove an FPM-original feature; moving it into a merged section must keep a palette route (v8 L11).
- Look like Microsoft PC Manager, never copy it: no Microsoft code, art, icons, marketing sentences or trademarks
  (v8 L12; label policy in v8.2 §6.5).
- Surfaces follow the presentation matrix in v8.2 §6.3 (Health check and Deep cleanup are windows; Process, Startup and
  similar are in-app pages with a back arrow and a Pop-out).
- Windows and Android debloat stay off by default and hidden until enabled in Settings → Features (v8 L13).
- Never close an owner-started `FPM.exe --toolbar-only` to force a capture; record the capture as open.

## State and reporting

- `AGENT_STATE.md` (tracked) carries the live handoff: current card, done cards, next three,
  blockers, last build/test output.
- `docs/readiness/PROGRESS_LOG.md` carries verified evidence per card, including what was **not**
  checked.
- Update `CHANGELOG.md` and `AGENT_STATE.md`, then commit with a conventional message.

## Reference material (read-only, never committed or built)

- `reference/win11debloat` — Win11Debloat source (MIT); port data to typed C# tweaks.
- `reference/universal-android-debloater` — UAD source/lists (GPL-3.0). **Licence gate first (card V9-03):** if the text is "GPL-3.0-only" do not port UAD-derived data; if "or later" port with attribution.
- `reference/Audio Guardian Python` — the owner's own audio-mute app (read-only; ported into Audio Guard under card V9-10…12). Quote the path: it contains spaces. The Rust Audio Guardian is not in `reference/`.
- Never execute their scripts; never bundle Google platform-tools; never copy Microsoft assets.
- `reference/misterdownloadmanager` — Mister Download Manager (Rust, GPL-3.0-or-later); vendor chosen crates into `rust/` with headers and `UPSTREAM.md`; never run its binaries or download real videos/torrents during development; tests use its loopback lab server only.
- `reference/rea-rea-agents-6.10.1` — REA tooling; use only as its own README documents, in a disposable VM (this PC is
  Windows Home: no Windows Sandbox), for observing the reference app. Its output (`REA_REFERENCE_AUDIT.md`, `/rea/`) is
  never committed.
- `reference/screenshots/` — the owner's screenshots of the reference app, for side-by-side comparison only. Git-ignored;
  never committed, embedded in the README, or copied into FPM.
