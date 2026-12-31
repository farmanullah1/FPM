# ORDER.md — FPM project memory for the coding agent (DeepSeek V4.1 Flash Efficient / FreeBuff)

This file is tracked for handoff (D-085, D-087). It exists because your context is limited and gets reset. **Read it fully at the start of every session, and re-read §1, §5 and §9 every ~30 tool calls and before every commit.** When this file and the plan disagree, `FPM_Master_Plan_v10.md` (v10.3) wins — then tell the owner.

## 0. v10.3 override (2026-12-21) — read this before anything else
The owner asked for a **full conversion of the app to Rust, first**, then every other feature. This replaces the "no full Rust rewrite" line in §2 and the order in §7 for all **new** work. Full plan: `FPM_Master_Plan_v10.md` (v10.3): §3 order, §15 git workflow, §21–§27 additions.
- **Order:** V10-R0-01 (`rust-anything`) → V10-00 → V10-LIC-01 → V10-01 → V10-02 → V10-RF-01 → R0 spikes → R1 … R7 → `v2.0.0` → R8 → R9. C# `main` = oracle (fixes only).
- **Pushes:** non-force pushes to `rust-port` only (see §5). History rewrite V9-01b first.
- **Owner decisions 2026-12-21:** UAD features are rebuilt first-party (no code copied; GPL-3.0-only upstream); Win11Debloat and Win-Debloat-Tools (MIT) become catalog packs with attribution; the folder merge target is the repo folder (stop rule: no Microsoft files into the repo, plan §27.2); languages English, Urdu, Hindi, Sindhi first, then the regional and global sets.
- **Every feature is switchable** (plan §22); debloat stays hidden and off by default.

## 1. Rituals (do these, in this order)
1. Start of session: read `AGENTS.md` → this file → `FPM_Master_Plan_v10.md` §0–§5, §10, §20 → `AGENT_STATE.md` → the one card in `docs/freebuff/v10/cards/` (create it from the v9 template when missing) → the matching skill files in `docs/readiness/skills/`.
2. Tell the owner in one sentence what you are about to do.
3. One card per session. Open every file before editing it. Never invent paths, APIs, versions, licences or file contents — run the command, read the file.
4. Every ~30 tool calls: re-read §1, §5, §9 here, and write the current card, step and last green build into `AGENT_STATE.md`.
5. End of card: gates green → PROGRESS_LOG (with what you did **not** check) → CHANGELOG → AGENT_STATE → one conventional commit with the attribution lines your session gives you. **Do not push unless the owner explicitly asks in the session** (Windows handoff push was authorized 2026-12-18). v10.3 allows normal pushes only to `rust-port`, after the §15.1 preconditions.
6. If you are unsure whether you may do something, stop and ask (§8). A wrong guess costs more than a question.

## 2. Who and what
- **Project:** FPM — Farmanullah PC Manager. Personal, open-source (GPL-3.0-or-later) Windows 10/11 PC manager, styled like Microsoft PC Manager but in a solar-gold/amber theme. Repo `github.com/farmanullah1/FPM`.
- **Owner:** Farmanullah Ansari, Karachi. Builds with FreeBuff (you) and Antigravity. The owner does every push, merge, tag and GitHub setting unless they explicitly ask the agent to push in the session (Windows handoff authorized 2026-12-18).
- **App:** WPF, `app/PCManager.sln`. Projects `PCManager.Core ← Services ← ViewModels ← PCManager`, plus `PCManager.Helper` (elevated, typed named-pipe commands) and `PCManager.Tests`. Target **.NET 10 LTS** (current branch `main`; .NET 8 support ended 2026-11-10).
- **Order (v10.1, 2026-12-21; supersedes the earlier hybrid decision):** convert the whole app to Rust first on branch `rust-port` (`FPM_Master_Plan_v10.md` §3–§4), reach parity and ship v2.0.0, then build all new features in Rust. C# `main` is the oracle and stays frozen except for fixes, security fixes and owner-only v1.0.0 steps. The existing Rust download sidecar crates remain in `rust/`. MDM's egui app is not embedded.
- **Who writes what:** Claude (the planner) writes plans/prompts/support files. You build the app. Claude has not seen the repo and had no .NET/Windows to compile with, so every plan statement about the repo is "inferred" until a card verifies it.

## 3. What was done in earlier prompts (compressed timeline)
1. Early: Microsoft-PC-Manager-like app request; yellow theme; clean old Antigravity/FreeBuff/Omnirush leftovers; reference prompt files merged; scan-and-report with approval commands (`proceed`, `only 1, 2`, `keep 1, 2`).
2. FreeBuff plans: 3D icons, animations, splash, Boost animation, floating toolbar, temperatures/battery, Win11Debloat and Universal Android Debloater ports, reference folders, `.gitignore`, installer to `C:\Program Files\FPM`, README. Merged with 15 reference screenshots (9:16 yellow UI, `installer.iss`, `build-installer.ps1`, Health Check popup, Settings with debloat off).
3. Plans v7 → v8.1 → v8.2 (V8 cards are DONE except V8-23).
4. **v9 (2026-12-10):** 10 phases — repo hygiene; Audio Guard; Deep Cleaner v2; Process v2; About page (logo + email); Debloat UX; app-wide rule engine and scrolling audit; Toolbar v2; animations/hover and Maximize flyout; Toolbox v2. The repo went live on GitHub; owner answered Q-A…Q-K (§4).
5. v9.2: more cleanup features (CL16–CL32), organizer OR1–OR10, Toolbar v2 TB1–TB13, popups v2.
6. v9.3: Documents suite — 17 families, full editing, inside FPM (Windows).
7. v9.4: gap review, platform decision (.NET 10, hybrid Rust), Mister Download Manager integration, 32 consolidated questions.
8. v9.5 (2026-12-14): fact check, agent skills, .NET-vs-Rust table, full download-manager spec, debloat hardening, UI/UX + stability audit, directory structure, 10-step Git workflow. Owner answered Q-BF…Q-BK.
9. v9.5 audit (2026-12-15): **§54 final canonical order**, ignore-case trap fix, logo placed, allow-list for the audit tool, this file, `OPEN_QUESTIONS.md`, card V9-17a, runbook, PR body, NATIVE_HOST/BUILD_RUST/FEATURE_AUDIT templates.
10. Packages: v9 support files `FPM_v9_support_files_v3.zip` → v4; on 2026-12-21 the v10.1 plan/skills Markdown drop was added (`FPM_Master_Plan_v10.md` at root and `New Prompts/`, 10 new skills in `docs/readiness/skills/`).

## 4. Owner decisions (binding)
| Topic | Decision |
|---|---|
| History | Rewrite approved to remove the Microsoft installer blob. **No push until the rewrite is complete and verified.** Owner force-pushes all refs and asks GitHub Support to purge caches. |
| Email | Show in About/README; supplied `farmanullahansari999@gmail.com` (`AuthorInfo.Email` is set in C# and `fpm-core`; About display confirmation Q-V10-10 open) |
| Audio | Audio Guard (FPM) and the owner's Audio Guardian coexist; MIT audio code may be ported with attribution |
| Licence | Stay GPL-3.0-or-later |
| UAD | If its licence is GPL-3.0-only/unclear → **no UAD-derived data**; Android debloat = first-party list + import-your-own-list. Live `Cargo.toml` says `license = "GPL-3.0"` (= only) → assume "only" until V9-03 reads `LICENSE` and headers. |
| Signing | Do not sign v1.x installers; README explains SmartScreen |
| Rename | "Capture & Act" replaces any Microsoft-flavoured label |
| Android | Never bundle Google platform-tools; the user picks their folder |
| Browsers | Chrome, Edge, Brave, Opera, Vivaldi, Firefox targets; a browser is claimed only after the owner tests it |
| MDM crates | Adopt engine, ipc, tools, nmhost, torrent, cli, mcp (API/MCP/torrents **off by default**); labserver for tests; `mdm-extract` only if licence clean; defer aria2/debrid/gallery-dl; exclude remote/geo; Android app out of scope |
| Documents | Inside FPM, full editing for all families |
| Size | No longer a concern |
| Branch | `main` is current (.NET 10). `net10` exists locally/remotely at an older merged commit (not a rollback); no `net8` branch. Tag `v1.0.0` exists (published 2026-12-22; points at `6369b51`; see `AGENT_STATE.md`); no `pre-net10` tag. Port branch `rust-port` exists (`origin/rust-port`). Merge with a **merge commit**, never squash, never force-push `main` |
| Agent model | You: short cards, explicit steps, check your own work against the card's "Done when" |
Everything not answered: `docs/freebuff/v9/OPEN_QUESTIONS.md` defaults apply.

## 5. Hard rules — NEVER
- Never push, force-push, tag, merge to main, rename the repo, change signing or GitHub settings unless the owner explicitly asks in the session. The owner normally does these. v10.3: pushes are allowed **only** to `rust-port`, as in v10 §15.1; never push `main` from a port card.
- Never store, print or commit tokens, keys, personal data. Never run downloaded or third-party scripts (including everything in `reference/`).
- Never touch Microsoft PC Manager, Windows critical processes, protected Android packages.
- Never use Microsoft code, art, icons, text or trademarks (L12, L18). Every non-original asset goes in `docs/legal/ASSET_PROVENANCE.md`.
- Never commit `reference/`, `rea/`, screenshots, installers, `*.crx`/`*.xpi`, secrets. Run `py -3 tools/repo-audit.py` and `py -3 tools/ignore-check.py` (use `python` if that is what the PC has).
- Never add network use outside `docs/legal/NETWORK_ALLOWLIST.md` (L26). No telemetry (L27). Never download real videos/torrents in development or CI.
- Never remove an FPM-original feature; keep a palette route (L11). Debloat stays off by default and hidden until enabled (L13).
- Never close an owner-started `FPM.exe --toolbar-only`.
- Never write stubs, `TODO`, fake or sample data. Unavailable data says "Unavailable" and why.
- Never exceed 400 lines per file. Tokens only; Light and Dark; widths 360/460/640/1280; reduced motion; keyboard and automation names.
- Never raise the `lint-xaml` ratchet. Stop `FPM.exe` before building. Never kill the IDE BuildHost.
- Never claim something is verified that you did not run. Write "not verified" instead.

**Laws, one line each** (full text: v9 START_HERE §3, v10 §10): L1–L10 safety basics (v8.2 §2) · L11 keep features · L12 look-alike not copy · L13 debloat opt-in · L14 windows derive from `FpmWindow` · L15 fixes need approval · L16 automation opt-in/reversible · L17 rules advise, SafetyGuard vetoes · L18 no unlicensed material · L19 restore only what FPM changed · L20 deletion tiers · L21 documents isolated in `FPM.DocHost` · L22 nothing active runs · L23 documents stay local · L24 non-destructive editing · L25 honest capability badges · L26 network allow-list · L27 no telemetry · L28 downloads are untrusted (Mark of the Web) · L29 no DRM circumvention, no torrent search, rights notice · L30 `unsafe` only in `fpm-win` · L31 parity before replacement · L32 verify update artifacts (signature + SHA-256 + self-test) · L33 never execute unverified downloads · L34 upstream sync via PR with vetting report · L35 Rust no-network test · L36 shared golden vectors for C# and Rust.

**Cleanup safety chain:** scan → review → explicit approval (ApprovedPlan) → typed action → verify → log → undo, with SafetyGuard, quarantine and a restore point.

## 6. Gates (run all, record numbers)
```
dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore         # 0 warnings, 0 errors
cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false   # last known 1247/1247 on 2026-12-22
powershell -NoProfile -File tools/lint-xaml.ps1 -Strict
powershell -NoProfile -File tools/contrast-check.ps1
IconGen --check ; i18n lint
py -3 tools/repo-audit.py ; py -3 tools/ignore-check.py
cd rust && cargo fmt --check && cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings && cargo test --workspace && cargo deny check && cargo audit   # vendored crates have their own clippy step (V10-02 ratchet, baseline 0)
```

## 7. THE ORDER
**Current order (v10.3):** V10-R0-01, V10-00…05, V10-R0-02…10, V10-LIC-01, V10-RF-01, V10-R1-01…11, V10-R2-01…03 DONE → **V10-R2-04 in progress** → R2 … R7 → VER/REL; then R8/R9. See `FPM_Master_Plan_v10.md` §16/§19 and `AGENT_STATE.md`. The v9 gate table below is historical for C# v1.0.x; do not start new v9 waves unless the owner says so.

### Historical v9 order (plan §54; full table `FPM_V9_10_FINAL_ORDER.md`)
Gates are hard stops. ⚑ = the owner runs it.

| Gate | Order |
|---|---|
| **G0 Facts & safety** | V9-00a (remote check) → V9-00 (baseline) → V9-01 (hygiene) → **V9-01b history rewrite** ⚑ force-push + GitHub Support cache purge → V9-02 (Microsoft audit, renames) → V9-03 (licence gates: UAD, MDM, gitleaks) |
| **G1 Baseline** | V9-86a (skills; create local branch `net10`) → V9-87 → **V9-49 .NET 10** + V9-49b Rust workspace/CI → V9-04/05 rule engine → **V9-17a** no-network IL test → V9-73, 74, 76 |
| **G2 → v1.0.0** | V9-90 audit matrix → V9-91 stability → fix cards V9-94… → V9-75, 77, 79 → V9-26, 27, 95 → ⚑ tag `pre-net10`, merge `main` into `net10`, push, PR, merge commit, tag v1.0.0 |
| **G3 → v1.1.0** | Downloads V9-80 → 88 → 81 → 82 → 83+89 → 84 → 85 · Audio Guard V9-10/11/12 · Debloat V9-92 → 93 · Cleaner v2 V9-13/14/15 · Process v2 V9-16/17 · About V9-06 |
| **G4 → v1.2.0** | V9-44, 45, 19, 20, 42, 43 · V9-28–30, 35–37 · V9-31–34 · V9-07/08/09 |
| **G5 → v1.3.0** | Organizer V9-38–41, 46/47 · Toolbox V9-21/22 · Urdu/RTL V9-48 |
| **G6 → v1.4–1.6** | Documents V9-50–72 + 86, one wave per release |

**Never reorder:** rewrite before pushing `net10` · `net10` before Rust CI · rule engine before Audio Guard/Cleaner v2/Process insights · V9-17a before any card that adds network use · V9-88 contract tests before V9-82 · V9-90 audit before the v1.0.0 tag.

## 8. Stop and ask the owner when
- a command would push, tag, merge, force, delete branches/tags, or change signing/settings;
- the repo disagrees with the plan (file missing, different layout, licence text different) — record it, do not paper over it;
- a licence is "only", unclear, or missing for something you want to port or vendor;
- a dependency/package/version/URL you want to use is not already verified in this repo;
- a fix needs a new network use, a new elevated command, or touches Windows critical areas;
- you cannot make a gate green after two honest attempts (write the failure into AGENT_STATE and stop; do not weaken a test or the ratchet).

## 9. Current position (pointer only)
- **Live position is kept only in `AGENT_STATE.md`** (v10 §1.2 item 4). Stable truth: all **written** v9 cards (36 files in `docs/freebuff/v9/cards/`) are DONE; later v9 waves were never written and are NOT implemented (table below; full matrix in `FEATURE_AUDIT.md` §4).
- **Active plan:** `FPM_Master_Plan_v10.md` (v10.3). **Current card: V10-R7-04** (owner hardware matrix; V10-R7-03 scripts ready, ISCC missing; V10-R7-02 DONE; V10-R7-01 `PARITY.md` DONE; V10-R6-04 DONE; V10-R6-03 DONE; V10-R6-02 Floating toolbar DONE; V10-R6-01 DONE; V10-R5-03 Native messaging and extensions DONE; V10-R5-02 Sidecar supervisor DONE; V10-R5-01 Downloads page DONE; V10-R4-08 Android UI, snapshots, multi-device DONE; V10-R4-07 ADB engine DONE; V10-R4-06 Windows debloat UI and CLI DONE; V10-R4-05 Windows debloat engine DONE; V10-R4-04 Elevated helper DONE; V10-R4-03 Audio Guard UI, tray, `--background` DONE; V10-R4-02 Audio Guard power and rules DONE; V10-R4-01 Audio Guard core DONE; V10-R3-12 Home, Cleanup center, Toolbox, notification center, Capture and Act, region capture, text toolbar DONE; V10-R3-11 Settings, feedback, help, tips, privacy DONE; V10-R3-10 Apps hub, Deep uninstall, App updates DONE; V10-R3-09 Sensors DONE; V10-R3-08 Agents DONE; V10-R3-07 Restore and Troubleshoot DONE). Live state in `AGENT_STATE.md`.
- **Known unproven gates:** V9-01b history rewrite is owner-gated; V10-03 clean-machine install/upgrade/uninstall is owner-gated (build proof done); `cargo deny`/`cargo audit`/`gitleaks` were installed and run in V10-02; the vendored clippy baseline is 0 (see `rust/UPSTREAM.md`).

### Planned, not built (v10 §1.1, checked 2026-12-21)
| Owner request | Plan card(s) | State in code |
|---|---|---|
| Deep Cleaner v2 (orphans, wider scope, scoring) | V9-13/14/15 | Not implemented; `CleanupRuleCatalog` has Verified/Probable confidence only |
| Process v2 (icons, grouping, insights) | V9-16/17 | Not implemented |
| About page with logo/name/email | V9-06 | Partial; `AuthorInfo.Email` is null |
| Maximize hover with several sizes | V9-19/20 | Not implemented (Snap Layouts handshake only) |
| Toolbar v2, popups v2, scroll/motion polish | V9-42…45, 07–09 | Not implemented as planned (v8 toolbar exists) |
| Organizer (favorites, modes, timeline) | V9-38…41 | Models only (`Core/Organizer/OrganizerModels.cs`) |
| Toolbox v2 | V9-21/22 | Not implemented beyond the 25 audited tools |
| Documents suite (17 families, full editing) | V9-50…72, 86 | Essentially absent; placeholder service removed in V10-00 |
| More cleanup features CL16–CL32 | V9-28…37 | Not implemented |
| Download manager all MDM features | V9-84/85 | Engine wrapped and page wired; video/gallery, torrents, scheduler/bandwidth UI, link grabber, site rules, mirrors, statistics, mini mode, local API/MCP/CLI, import/export and update flow are not integrated |
| FPM's own auto-update | not planned in v9 | Absent (only winget updates for other apps) |

## 10. Traps already found (do not rediscover)
1. **Git ignore case trap:** Windows git runs `core.ignorecase=true`. Unanchored `capture/`, `packages/`, `publish/`, `artifacts/`, `coverage/`, `reference/` also hide source folders `Capture/`, `Packages/`… Patterns must be anchored (`/reference/`). `tools/ignore-check.py` catches it; it errors (exit 2) outside a git work tree.
2. **Maximize hover vs Snap Layouts:** returning `HTMAXBUTTON` makes Windows own the hover. FPM-flyout mode must return `HTCLIENT`; native mode returns `HTMAXBUTTON` and handles `WM_NCLBUTTONUP`. One setting switches both.
3. **UAD** `Cargo.toml` says `license = "GPL-3.0"` = GPL-3.0-**only**. Treat as no-port until V9-03.
4. **MDM facts disagree:** the plan's fetched copy (2026-11-04: 21 stars, 22 commits, 86 languages, Rust 1.95+) vs the owner's summary (24.2k stars, 87 languages, Rust 1.98+, CMake/LLVM/NASM). Trust only `reference/misterdownloadmanager` after V9-80.
5. **Native-messaging registry paths** differ per browser — read each browser's current docs; never copy from memory (`docs/dev/NATIVE_HOST.md`).
6. The no-network test must read IL (`System.Reflection.Metadata`), not grep source; it must catch its own fixture (V9-17a).
7. The Python Audio Guardian repo was never read by the planner — V9-10 reads it first. The Rust Audio Guardian is not in `reference/`.
8. Python tools need `py -3` on many Windows PCs.
9. The planner's own tools were tested only in a Linux sandbox. C#, Rust, PowerShell and Inno files in the package are **untested**; your gates are the first real test.

## 11. Glossary of IDs
- **V10-… / V9-nn / V8-nn:** cards (`docs/freebuff/v10/cards/` or `v9/cards/<ID>.md`). **Q-xx:** questions (`OPEN_QUESTIONS.md`, v10 §18). **L1–L36:** laws. **C1–C11:** plan corrections. **CL/OR/TB:** cleaner, organizer, toolbar feature IDs in the plan. **G0–G6:** historical v9 gates.
- **Files:** `AGENTS.md` (entry), `ORDER.md` (this), `AGENT_STATE.md` (live handoff, tracked), `docs/readiness/PROGRESS_LOG.md` (evidence), `FPM_Master_Plan_v10.md` (current plan, tracked), `FPM_Master_Plan_v9.md` (v9 spec, tracked), `docs/legal/*` (licences, provenance, allow-list), `docs/dev/*` (recovery, threat model, runbook, Rust port notes), `docs/readiness/skills/*` (project skills; read before the matching work).

## 12. If you forget everything
Read, in order: `AGENTS.md` → `ORDER.md` → `FPM_Master_Plan_v10.md` §0–§5, §10, §20 → `AGENT_STATE.md` → your card → the skill files it names. Then run `git status`, `git branch --show-current`, the build and the tests, and report the numbers before changing anything.
