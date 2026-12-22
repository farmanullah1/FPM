# Changelog

All notable changes to Farmanullah PC Manager. Dates are ISO (`YYYY-MM-DD`). Status markers
follow the audit legend: **[DONE]**, **[PARTIAL]**, **[MISSING]**.

## [Unreleased]

- **Rust port UI crate `fpm-ui`; V10-R1-06 (partial, 2026-12-22)**: added `rust/crates/ui` (`fpm-ui`, `#![forbid(unsafe_code)]`, no external deps) with the motion policy ported from `PCManager.Core.MotionPolicy` (`MotionLevel`, `MotionEnvironment`, `MotionPolicy` with durations 120/200/200/140/2200/30 ms, resolve/allow-fades/allow-transforms/duration/stagger-delay with the 12-item cap) and WCAG 2.1 contrast helpers (`relative_luminance`, `contrast_ratio`, `meets_contrast`, `ContrastLevel`) plus `ThemeMode`/`ThemeTokens`. 8 Rust tests pass; clippy `-D warnings` and fmt clean. Owner chose **Tauri 2 + WebView2** for Q-V10-01 and the Tauri CLI 2.13.1 is installed via npm. **Not checked:** the Tauri app shell (window, title bar, chrome) is not built yet — that is the bulk of R1-06/R1-07 and needs a multi-session effort; no UIA audit, no tokens.json loaded from `data/design` yet.

- **Rust port diagnostics crate `fpm-diag`; V10-R1-05 (2026-12-22)**: added `rust/crates/diag` with local only diagnostics — a panic hook that writes a redacted `crash-YYYYMMDD-HHMMSS-mmm.txt` report (paths and user names become `%USERPROFILE%`/`$HOME` via `fpm-core`), a report writer that never overwrites an earlier file, and a heartbeat watchdog (`Stall`, one report per missing heartbeat gap, 2 s/500 ms C# defaults). 12 Rust tests, including a planted panic that must produce one redacted file. No network, no upload. **Not checked:** no Rust app shell installs the hook yet, so it is proven by tests only; `cargo deny`/`audit` and CI not run for this commit.

- **Rust port i18n crate `fpm-i18n`; V10-R1-04 (2026-12-22)**: added `rust/crates/i18n` (`#![forbid(unsafe_code)]`, workspace lints, dep `serde_json` only) that embeds `data/i18n/en.json` and `data/i18n/ur.json` at compile time via `include_str!`, resolves every key with English fallback then the key itself, reports the RTL flag per locale (`ur`/`sd`/`ar`/`fa`/`ps`/`pa-Arab` are RTL; `hi`/`en` LTR), and supports live language switching without restart. `Catalog::add_directory` loads `data/i18n/*.json` at runtime; `Catalog::parity` reports each locale's translated/missing/extra keys vs English. Tests: 13 catalog tests (loading, fallback, live switch, RTL, placeholders, invalid-JSON rejection) + 3 parity tests (Urdu 26/1272 keys at 2%, no extra keys, missing keys sorted). C# build **0/0**, Rust `cargo fmt --check` clean, `cargo clippy -p fpm-i18n --all-targets --locked -- -D warnings` exit 0, `cargo test -p fpm-i18n` **16 passed / 0 failed**. **Not checked:** Rust UI consuming `fpm-i18n`, live RTL layout audit, Hindi/Sindhi catalogs.

- **Rust port i18n crate `fpm-i18n`; V10-R1-04 (2026-12-22)**: added `rust/crates/i18n` with `Catalog` (one table per `data/i18n/<tag>.json`), English fallback then the key itself, `{0}` placeholders, live `set_language` returning the language plus RTL direction, `direction_for` (Urdu, Sindhi, Arabic, Persian, Pashto, Uyghur, Hebrew and any `Arab`/`Hebr`/`Thaa`/`Nkoo` script tag) and a key-parity report. Parity at this date: English 1270 keys, Urdu 26 translated, 1244 missing, 0 extra (recorded in `docs/dev/I18N_PARITY.md`). 16 Rust tests (13 catalog/switch, 3 parity). Workspace fmt/clippy/tests green. **Not checked:** no Rust UI yet, so the switch is proven by tests only; CI for this commit not observed.

- **Rust port settings and rules crates `fpm-settings`, `fpm-rules`; V10-R1-02/03 (2026-12-22)**: added `rust/crates/settings` (schema-aware load/save, unknown-field preservation, `.v<from>.bak` upgrade backup with rollback, never overwrites a newer schema, alpha folder isolation) and `rust/crates/rules` (fact catalog, strict rule-file loader, engine with hysteresis/hold/cooldown, overrides, embedded starter rules). The C# oracle exports `contracts/golden/fpm-settings/schema-version.json` (9 vectors) and three `contracts/golden/fpm-rules/` files (13 vectors); Rust replays all of them. Split the loader (406→311 lines), the C# exporter (412→three files) and the 703-line rules golden file into three files to restore the 400-line rule. Fixed a broken unknown-property vector that recorded `no error thrown`. C# build **0 / 0**, C# tests **1247 / 1247**, Rust workspace fmt/clippy clean and tests green, L35 7 guarded crates, repo-audit 0 errors, ignore-check 0 problems. **Not checked:** GitHub CI for this commit, `cargo deny`/`audit`/gitleaks, UI/installer.

- **Rust port core crate `fpm-core`; V10-R1-01 (2026-12-22)**: added the std-only `rust/crates/core` crate (`CoreError`, `AppInfo`/`AuthorInfo` with the owner email from `8cc9ed4`, `DevInstanceOptions`, `AppPaths`, `normalize_path`, redaction and hosts-file content/domain validation). Added C# oracle tests and exported three new golden-vector files (`identity`, `redaction`, `domain-validator`; 25 new vectors, 32 replayed by `fpm-core`). Build **0 / 0**, C# tests **1230 / 1230**, Rust workspace **798 passed / 1 ignored**, fmt/clippy clean, SBOM 413 components, repo gates green. **Not checked:** GitHub CI for this commit, live UI or installer.

- **Published v1.0.0 release verified and notes corrected (2026-12-22)**: confirmed the repo description (221 chars)
  and 20 topics are applied; the published `v1.0.0` release has `FPM-Setup-1.0.0.exe`, `FPM-portable-1.0.0.zip`,
  `SHA256SUMS.txt` and `sbom.cdx.json`, all downloaded and verified against `SHA256SUMS.txt`. Removed the false
  `gh attestation verify` claim from the release body and README (the manually uploaded v1.0.0 assets have no
  build-provenance attestation; API returns none) and clarified the uninstall data prompt and legacy
  `%LOCALAPPDATA%\FarmanullahPCManager` folder. Recorded that tag `v1.0.0` points at old `main` `6369b51`, not
  `rust-port` `bc7c8cf` which built the assets; owner decision pending.

- **README reflects the published v1.0.0 release (2026-12-22)**: added `docs/images/banner.png` at the top; the
  "Download and install" section now states v1.0.0 is published on Releases with the exact `FPM-Setup-1.0.0.exe`
  and `FPM-portable-1.0.0.zip` names, update the versioned silent/portable install commands and the
  `gh attestation verify` target to 1.0.0, and the Roadmap no longer lists publishing v1.0.0 (it moves to confirming
  the pending owner clean-machine install/upgrade/uninstall test). All 10 local image references verified to exist.

### Added
- **V10-05 v1.0.0 release runbook (2026-12-22, DONE)**: wrote `docs/readiness/RELEASE_RUNBOOK.md` (304 lines) with owner-only copy-paste steps in order: history rewrite (V9-01b: 3 required paths + old `publish/` output, fresh clone, Dependabot branch cleanup, `--force-with-lease`, GitHub Support purge, fresh-clone verification), scratch `0.0.1`/`v0.0.1` release dry run (4 assets, hashes, attestation, cleanup), GitHub settings, PR `rust-port` → `main` with merge commit + `CHANGELOG.md` `## [1.0.0]` preparation + gates on merged `main`, clean-machine V10-03 test (incl. known uninstall leftover `%LOCALAPPDATA%\FarmanullahPCManager`), tag `v1.0.0` → draft verify → publish, rollback and later releases (v1.0.x, alpha pre-release flag, engine bundles, winget). Fixed `.github/workflows/release.yml` so a `v*.*.*` tag push always creates a **draft** release (`DRAFT` env) and manual dispatch honours `draft`. Fixed the dry run to numeric `0.0.1` (`0.0.0-test` was rejected by `build-installer.ps1` and the tag/Version check); updated `docs/GITHUB_SETTINGS.md`, `docs/readiness/PR_BODY.md` (`rust-port` refs), `docs/dev/RELEASE_RUNBOOK.md` (superseded pointer), `docs/readiness/HISTORY_REWRITE.md` (`publish/` blobs pre-filled). Gates: actionlint 0, repo-audit 0 errors, ignore-check 0, tool tests 34/34, gitleaks 0 leaks. **Not checked:** all owner steps (rewrite, settings, dry run, merge, clean-machine test, tag/publish) not executed by the agent; workflow not run on GitHub; no C#/Rust rebuild.
- **V10-04 README, description, topics, release notes (2026-12-22, DONE)**: rewrote README with an honest Status table from `FEATURE_AUDIT.md` + plan §1.1 (built / partial / planned, not built), Audio Guard and Downloads features, real captures only (missing screens listed, no mock-ups), no-published-release status, hash/SmartScreen/attestation, build prerequisites (.NET SDK 10, Rust 1.100.0 + MSVC, Inno Setup 6, Python 3), C#/Rust/Python commands, architecture diagram, Rust port + alpha policy note, FAQ, privacy allow-list and acknowledgements. Added Rust prerequisites and gates to CONTRIBUTING.md (G7). Updated `docs/GITHUB_SETTINGS.md` draft: description 221 chars + 20 topics + matching `gh repo edit` command (owner applies; `gh` absent). Filled `docs/templates/RELEASE_NOTES.md` (install/verify/SmartScreen/attestation/portable/upgrade/alpha/licences; fixed dead THIRD_PARTY link). Links: 0 broken local, 14 external URLs HTTP 200. Gates: repo-audit 0 errors / 288 warnings unchanged, ignore-check 0, tool tests 34/34, gitleaks 0 leaks. **Not checked:** GitHub metadata not changed (owner applies), screenshots not recaptured, no C#/Rust rebuild (docs only), CI run not observed (API rate limit).
- **V10-R0-10 size audit and cleanup (2026-12-22, DONE)**: read-only audit before ≈70.2 GB (`rust/target` 57.7 GB, `artifacts` 6.1 GB, `publish` 1.5 GB, app `bin`/`obj` etc.; 28 regenerable folders = 66.1 GB). Owner approved deleting all except `artifacts/` and `installer-output/`; added `--keep` to `tools/size-audit.py` with a test (34 tool tests pass), deleted 26 folders and freed **59.8 GB** (`rust/target` 57.6 GB, `publish` 1.5 GB, app/tools `bin`/`obj`, `__pycache__`, reference fixture outputs); `artifacts/ui-spike/` and `installer-output/` untouched; after total **11.19 GB (10.42 GiB)**. `C:\Users\farma\Desktop\New folder` read-only listed: only `win11debloat/` (7.9 MB MIT clone), no Microsoft PC Manager files, nothing copied. **Not checked:** `.git` 1.2 GB rewrite/gc (V9-01b owner-gated), no clean-machine VM test.
- **V10-03 C# installer proof (2026-12-22, PARTIAL — build green; owner VM test pending)**: installed Inno Setup 6.7.3 and ran `build-installer.ps1 -Portable` → exit 0 for version 1.0.0 (C# tests 1218/1218, Rust 782 passed/1 ignored, no warnings). Fixed `installer.iss`: removed `runasoriginaluser` from `[UninstallRun]` (rejected by Inno 6.7.3) and replaced `IsTaskSelected` with `WizardIsTaskSelected`. Built `installer-output/FPM-Setup-1.0.0.exe` (56.5 MB, sha256 `d77c5236…`), `FPM-portable-1.0.0.zip` (79.8 MB, sha256 `62e62de3…`, includes `portable.flag`), `sbom.cdx.json` (21 components) and `SHA256SUMS.txt`; checksums verified. **Not checked:** owner clean-machine install/upgrade/uninstall, live uninstall cleanup, signing (setup is NotSigned).
- **V10-R0-09 alpha beside stable (2026-12-22, DONE)**: recorded `docs/dev/ALPHA_POLICY.md` (alpha AppId `{{B7E4D2A9-3C61-4F58-A1D0-6E2F9C4B7A83}}`, folder `FPM Alpha`, data dir `%LOCALAPPDATA%\FPM Alpha`, `v2.0.0-alpha.N` line) and added the `fpm-alpha` crate (`rust/crates/alpha`) with `import_v1_data`: copies v1 data into a new/empty alpha folder only, refuses overlapping paths, skips symlinks, verifies each copy's SHA-256, never writes v1. 6 tests hash every v1 file before/after (unchanged) and prove the alpha copy matches; Rust workspace **788 passed / 1 ignored**, fmt/clippy/deny/unsafe/no-network/SBOM (412 components) green. **Not checked:** `installer-alpha.iss`/live install (ISCC absent, R7-03), first-run UI prompt (no Rust app yet).
- **V10-R0-07 CI green on `rust-port` (2026-12-22, DONE)**: fixed the three red checks from `f1c14de`: repo-gates now installs `jsonschema==4.26.0` (Tool tests), `.gitleaks.toml` allowlists generated `data/i18n/*.json` for `generic-api-key`, and `tools/unsafe-check.py` matches the `fpm-win` package name from `Cargo.toml` instead of the `rust/crates/win` directory name (regression test added; 0 errors, 11 vendored warnings). Local tool tests **33/33**, gitleaks 510 commits / 0 leaks, actionlint 0. GitHub runs `51014895447` (CI: build/test, UI, repo gates, Rust, secret scan, golden vectors) and `51014895709` (CI rust-port) on `330645e` both **success**. **Not checked:** anonymous job logs unavailable; no C#/Rust source changed.
- **V10-RF-01 refresh reference snapshots (2026-12-22)**: pulled the clean reference clones (Win11Debloat to `ec862c44…`, 2026-12-21, MIT; UAD unchanged `11f27c67…`, 2023-04-10, GPL-3.0 no "or later"; MDM to `384084eb…`, 2026-12-22, GPL-3.0-or-later) and cloned missing Win-Debloat-Tools at `9de201e0…` (2026-10-29, MIT, archived). No licence change; updated `docs/legal/REFERENCE_SNAPSHOTS.md`. Nothing from `reference/` was built, run or imported.
- **Folder consolidation and merged V10-R0-07 work (2026-12-22)**: merged the sibling worktree folder `fpm-v10-r0-07` into the repo folder and removed it; brought its more complete V10-R0-07 CI/SBOM work and tests into `rust-port`; all branches were already ancestors of `rust-port`; `git pull --no-rebase origin main` was up to date; `rust-port` has no remote branch yet (first push still held in V10-R0-08). Details in `docs/FOLDER_MERGE.md`.
- **V10-LIC-01 remove embedded UAD package list and add safe import (2026-12-22)**: removed `app/src/Core/Assets/android/uad_lists.json` and `UAD_NOTICE.txt` (UAD is GPL-3.0-only; `git ls-files | grep -i uad_lists` empty), kept the first-party `fpm_packages.json`, added validated UAD-format user-file import (`FpmPackageParser.TryParseUadList`, duplicates last-wins, `Recommended`→`Safe`, `Unsafe`→`Critical`, missing description `No description yet`) stored only in `%LOCALAPPDATA%\FPM\android\lists\imported-uad-list.json`, and fixed the Debloat Android package-list button (`PickImportListCommand`, `Import a UAD list file`). Build **0/0**, tests **1218/1218**, lint/contrast/repo gates green. **Not checked:** live UI click-through and UIA audit; V9-01b history rewrite is still open.
- **V10-R0-08 `rust-port` branch & preconditions (2026-12-21, PARTIAL)**: verified all §15.1 preconditions (`repo-audit.py` 0 errors, `ignore-check.py` 0 problems, `gitleaks 8.30.1` 505 commits / 0 leaks, 0 forbidden paths vs `origin/main`) and created local branch `rust-port` from `main` (`d97d714`). **Push held** pending owner confirmation on V9-01b history rewrite timing (Q-V10-07).
- **V10-R0-07 CI for `rust-port` (2026-12-21, PARTIAL pending GitHub green run)**: `.github/workflows/ci.yml` now triggers on `main` and `rust-port`, pins checkout v7.0.1, setup-dotnet v6.1.0, upload-artifact v7.0.2, download-artifact v8.0.2 and taiki-e/install-action v2.91.5 by commit SHA, and adds: `repo-gates` (`lint-i18n`, `repo-audit`, `ignore-check`, tool tests); `golden-diff` (C# oracle exports with `FPM_EXPORT_GOLDEN=1`, verifies `contracts/golden`, uploads `golden-vectors`; Rust compares it and runs `fpm-golden`); Rust `cargo deny check` + `cargo audit` + Rust SBOM generation/upload (`rust-sbom`). Installer builds remain only in `release.yml` on tags. Added `tools/generate-rust-sbom.py` (reads `rust/Cargo.lock`: **411 components**, deterministic CycloneDX 1.5, 122,262 bytes, sha256 `ee733e029cc371eba99e93eaae7b8383b69c631693e971c558373c7aa4eac7d4`) with 4 tests, and `.gitattributes` `contracts/golden/** text eol=lf` (a fresh worktree checked the vectors out as CRLF and `fpm-golden` rejected them). Verified: `actionlint` 1.7.12 exit 0; C# build **0/0**, tests **1215/1215**, exporter step passes and `git diff` clean; repo-audit 1456 files 0 errors, ignore-check 1264/0, lint-i18n 83 XAML/1255 keys/0 literals, lint-xaml/contrast/IconGen OK, tool tests 8/8; Rust tests **782 passed, 0 failed, 1 ignored**; `cargo deny check` advisories/bans/licenses/sources ok; `cargo audit` 411 dependencies, 0 vulnerabilities, 1 allowed unmaintained warning (`chrono 0.4.46`, RUSTSEC-2026-0543); Rust SBOM step exit 0 (411 components). **Not checked:** GitHub Actions run/green (needs `rust-port` push in V10-R0-08), `release.yml` tag/installer execution.
- **V10-R0-06 UI framework spike (2026-12-21)**: built and measured all four candidates under git-ignored `artifacts/ui-spike/` (Windows 10 19045, 60 Hz, 125 % DPI, Rust 1.100.1, WebView2 159.0.4402.72) and wrote `docs/dev/UI_FRAMEWORK_SPIKE.md`. Scorecard (max 150): **Tauri 2.13.1: 115** (not fully Rust UI, 143.8 MB total private across 7 processes, larger attack surface), **egui 0.38.1: 101** (recommended pure-Rust option; 6.88 MB, 0>33 ms pacing on scan/scroll, MDM UI reuse, UIA `InvokePattern` PASS; bare egui reversed Urdu `123`→`321` so BiDi/DirectWrite layer required), **Slint 1.19.1: 99** (strong alternative; fastest native startup 1,021 ms, lowest private 103.5 MB, clean Urdu+`123`, UIA `InvokePattern` PASS), **iced 0.14.0: 69** (clean Urdu+`123`, 0 UIA elements). Decision left to owner (**Q-V10-01**). **Not checked:** 40 Hz, Snap Layouts/flyout `WM_NCHITTEST`, DWM corners, DPI transitions, full RTL, IME, high contrast, Narrator/NVDA, CSV pacing for Slint/iced/Tauri, MDM widget compile, Slint RF-2.0 legal review, Tauri CSP hardening.
- **V10-R0-05 Rust no-network dependency test (L35) (2026-12-21)**: added `tools/rust-no-network-test.py` and a `rust` CI step `No-network check (L35)`. It walks `cargo tree` for guarded workspace crates and fails on `reqwest`, `hyper`, `ureq`, `socket2`, `tokio` feature `net`, `windows`/`windows-sys` networking features, or a non-dev `mdm-labserver`; allow-list `fpm-update`, `fpm-ai-local`, `mdm-engine`, `fpm-dl`/`fpm-dl-*`, dev-only `mdm-labserver`. Clean workspace: exit 0 (3 guarded crates, 10 allow-listed); planted `reqwest` in `fpm-golden`: exit 1 listing reqwest/hyper/socket2/tokio net/windows-sys networking, then reverted. **Not checked:** CI run on GitHub, `actionlint`.
- **V10-R0-04 C# performance baseline and Rust benchmark harness (2026-12-21)**: added `docs/dev/PERF_BASELINE.md`, `tools/perf-baseline.ps1` and `tools/perf-scroll.ps1` (synthetic 10,000-row WPF list). Current .NET 10 / 60 Hz baseline: startup p50 **1696.4 ms** / p95 **1721.3 ms** (runs 2–6; first launch after rebuild 3043.6 ms); idle full shell private **85.8–88.8 MB**, toolbar-only **57.3–65.4 MB** (50 MB tray target still missed); Deep cleanup scan warm p50 **96 ms** / p95 **101 ms**, **121–129k files/s**; synthetic 10k-row scroll **0 frames >33 ms** of 1297 per run. Added Criterion crate `fpm-bench` (`rust/crates/bench`) with walk/scan/SHA-256/scroll-model benchmarks and 4 tests; fixture 5,001 files: walk 3.6377 ms, scan 6.1465 ms, SHA-256 1 MiB 620.01 µs, scroll model 4.0531 µs/pass. Rust tests **782 passed, 1 ignored**, C# **1215 / 1215**, fmt/clippy/deny/audit and repo gates pass. **Not checked:** Rust UI startup/idle/scroll (no Rust UI yet), real page with 10,000 rows, 40 Hz display.
- **V10-R0-03 fpm-win, user-only pipe DACL, fake RegKey, geiger baseline (2026-12-21)**: added `fpm-win` (`rust/crates/win`), the only crate allowed `unsafe`, with `#![deny(unsafe_op_in_unsafe_fn)]` and `// SAFETY:` on every block. `UserOnlyPipe` creates a protected DACL for the signed-in user SID only (plus `PIPE_REJECT_REMOTE_CLIENTS`) and passes real-Windows tests: same-user connect/byte exchange and a token without the current-user SID refused with `ERROR_ACCESS_DENIED`. Added read-only `RegKey` trait + `FakeRegKey` (2 tests) and the dependency/crate registers (`docs/legal/RUST_DEPENDENCIES.md`, `docs/dev/CRATES.md`). Installed `cargo-geiger 0.14.0`; `fpm-win` baseline: **0** unsafe functions/methods/impls/traits, **64 used / 99 total** unsafe expressions. Rust tests **778 passed, 1 ignored**, C# **1215 / 1215**, fmt/clippy/deny/audit pass. **Not checked:** existing `fpm-dl-pipe` is not yet wired to `UserOnlyPipe`.
- **V10-R0-02 golden-vector exporter and format (2026-12-21)**: added `GoldenVectorExporterTests` to emit and verify golden vectors from the C# oracle, exported 7 `HostsFileContent` vectors to `contracts/golden/fpm-core/hosts-file-content.json` (101 lines), and documented the format and exporter commands in `contracts/golden/README.md`. Added the test-only `fpm-golden` Rust crate to load and validate every golden file (strict schema, LF/BOM/400-line rules) with 2 tests; added it to the CI format step. Build **0 / 0**, C# tests **1215 / 1215**, Rust workspace tests pass (773 passed, 1 ignored), fmt/clippy clean. **Not checked:** Rust differential replay (component crates not started; CI differential job is V10-R0-07).
- **V10-02 supply-chain gates and vendored clippy ratchet (2026-12-21)**: installed `gitleaks 8.30.1` via `tools/secret-scan.ps1`, `cargo-audit 0.23.0` and `cargo-deny 0.22.3` via `cargo install --locked`. Full-history gitleaks found 11 false positives (all `generic-api-key` on `Thickness` values in `app/src/PCManager/Styles/Spacing.xaml`); added a narrow path allowlist and reran: **497 commits, 0 leaks**. `cargo audit`: **386 dependencies, 0 vulnerabilities**, 1 unmaintained warning (`chrono 0.4.46`). `cargo deny check`: advisories/bans/licenses/sources **ok**, 10 warnings (1 unused licence allowance, 9 duplicates). Vendored crates (`mdm-engine`, `mdm-labserver`) pass clippy with `-D warnings` at **0 warnings**; added the same CI step as a ratchet and recorded the baseline in `rust/UPSTREAM.md`. Added V10-02 card and evidence; `repo-audit.py` 0 errors, `ignore-check.py` 0 problems. **Not checked:** CI rerun on GitHub, authenticated settings/logs.
- **V10-01 GitHub remote state check (2026-12-21)**: added `docs/readiness/V10_REMOTE_CHECK.md` and the card file. Public repo is GPL-3.0 with `main` at `19b274c`; description/topics are stale (still says .NET 8); 10 remote branches (main, older merged net10, 8 Dependabot NuGet); no remote tags, releases or open PRs; CI on `main` last succeeded 2026-12-08 and the latest completed failure is the gitleaks full-history secret scan (other CI jobs passed); authenticated settings/alerts are unknown. Read-only: nothing changed on GitHub.
- **V10-00 doc truth fixes (2026-12-21)**: corrected handoff docs to v10.1 (`AGENTS.md`, `ORDER.md`, `AGENT_STATE.md`, `docs/readiness/PHASE2_PLAN.md`, `docs/readiness/FEATURE_AUDIT.md` §4, `rust/UPSTREAM.md`, `docs/freebuff/v9/FPM_V9_00_START_HERE.md`): all **written** v9 cards done, later v9 waves explicitly not built; branch/tag facts; v10.1 order and laws L30–L36; added **Planned, not built** table; fixed vendored `UPSTREAM.md`. Removed the unused `IDocumentsService`/59-line `DocumentsService` placeholder, its DI registration and one test. Build **0 / 0**, tests **1214 / 1214**.
- **V10-R0-01 Rust port inventory notes (2026-12-21)**: added `docs/freebuff/v10/cards/V10-R0-01.md` and `docs/dev/RUST_PORT_NOTES.md` with measured component counts (production C# 567 files/75,069 lines, XAML 83/12,599, tests 140 files/23,039 with 941 methods/1215 cases, Rust 117 files/64,434 of which 27/5,480 FPM-own), dependency graph, crate plan, per-component vector plan, risks R1–R16 and owner questions. No code or behaviour changed.
- **v10.1 prompt package tracked (2026-12-21)**: added the new `New Prompts/FPM_Master_Plan_v10.md` and 11 new readiness Markdown files, copied the 10 new Rust skills plus skills README to `docs/readiness/skills/`, un-ignored `/FPM_Master_Plan_v10.md` in `.gitignore`, and added the v10.1 plan/skills pointer to `AGENTS.md`. No V10 card was executed yet; the plan's next card is **V10-R0-01** (`rust-anything` / `RUST_PORT_NOTES.md`).
- **Post-merge UI audit rerun (2026-12-21)**: on the merged 11.0.1 dependency build, reduced-motion **32 / 32**, keyboard **32 / 32** (clean rerun), dialogs **92 / 92**, popups **18 / 18**, palette search **6 / 6**, Settings widths **88 / 88**, surfaces **28 / 28**, and pop-out keyboard **22 / 22** pass. Fixed `tools/audit-popups-uia.ps1` to wait for foreground activation and poll/retry the palette and help sheet after the first key press, removing the startup focus race that made `CommandPalette` Light/360 fail twice; a separate focused check passed 3/3. Fixed `tools/audit-settings-widths-uia.ps1` to navigate to Settings at 1280 before resizing, so it no longer depends on the saved last page (verified from an About start page). Fresh GitHub clone of `main` also verified: clean tree, 1373 tracked files, 82 New Prompts `.md`, 12 Prompts `.md`, restore OK, build **0 / 0**, tests **1215 / 1215**, smoke 3/3. On the merged build, `tools/a11y-smoke.ps1` passes and Rust `fmt`/workspace tests/clippy pass with installed rustc 1.100.1 (the pinned 1.100.0 toolchain manifest is missing and could not download).
- **Audio Guard UI, tray, `--background`, auto-start, installer cleanup; V9-12 (2026-12-20)**: added the Audio Guard in-app page (`Views/AudioGuardView.xaml`, `ViewModels/AudioGuard/*`) with state chip, honest device/connection/event line, battery card with explicit `Unavailable` reasons, per-rule toggle + `Test now`, whole-system/per-app mode, restore options, history filter + Undo, settings (auto-start, notifications, hotkey `Ctrl+Alt+M` with conflict checks, safe-volume cap); tray icon/menu (`AudioGuardTray.cs`) with state colour and tooltip <= 63 chars; `--background` host and `--dev --exit` hand-off; Settings -> Features Audio Guard card (off by default, hidden until enabled); opt-in HKCU Run `FPM-AudioGuard`; `installer.iss` launch flag `unchecked` and uninstall cleanup; 55 localized keys. Fixed COM/power defects found by the live run: `IMMDevice` IID (`...-81F1-...`), `IPropertyStore` IID (`...-CDBA1DBDCF99`), and `RegisterPowerSettingNotification`/`UnregisterPowerSettingNotification` DLL (`user32.dll`). Build **0 / 0**, tests **1209 / 1209**, gates green, live Audio Guard page + background mode + 8-combo Light/Dark x 360/460/640/1280 UIA check pass. **Not checked:** real Bluetooth battery/power/session events, owner earphone matrix, live Audio Guardian coexistence, live tray clicks/notifications, Inno rebuild (`ISCC.exe` absent), `cargo deny`/`cargo audit`.
- **Dependabot branches merged (2026-12-20)**: merged all remote branches (attest-build-provenance v4.2.2, CodeQL action v4, and `Microsoft.Extensions.DependencyInjection`/`.Abstractions`/`System.Drawing.Common`/`System.Management`/`System.ServiceProcess.ServiceController` 11.0.1); added matching `System.Diagnostics.EventLog` 11.0.1 to satisfy ServiceController's dependency; normalized workflow line endings to LF. Restore OK, Debug and Release builds **0 / 0**, tests **1215 / 1215**, smoke 3/3, feature UIA 32/32, Audio Guard live check pass.
- **Audio Guard startup safety follow-up (2026-12-20)**: enabling Audio Guard no longer mutes speakers before a real earphone disconnect. The state-based `audio.earphones-disconnected` rule now acts only on a real connected -> disconnected transition, startup/enable no longer evaluates rules, and a duplicate reconnect restore call was removed. Added 3 regression tests; mute events now show the readable device name instead of the raw endpoint ID ; the disconnect rule toggle now really controls disconnect mutes (2 more tests); tests **1215 / 1215**, build **0 / 0**, live page stays `Watching` with 0 journal entries on enable.
- **Audio Guard battery, power and rules; V9-11 (2026-12-20)**: added declarative audio rule support to the central engine (typed actions `mute-speaker`/`unmute-speaker`/`notify`/`cap-speaker`, 10 `audio.*` facts with explicit unavailable reasons, 8 starter audio rules, schema updated); `BatteryReader` + read-only `cfgmgr32` interop for Bluetooth earphone overall/left/right/case/charging with honest `Unavailable` reasons (never fake 0 %); `IPowerWatcher`/`PowerWatcher` with `RegisterPowerSettingNotification` (battery saver, lid) and `WTSRegisterSessionNotification` (lock/unlock), released on stop/dispose; `AudioRuleCoordinator` with overnight-safe `AudioQuietHours`, +5 % hysteresis, per-rule opt-in actions, whole-system vs per-app mode, journaled safe-volume cap and restore, per-device volume memory, opt-in pause-media key and Test now; `AudioGuardController.Cap.cs` ownership-tracked cap. Build **0 / 0**, tests **1188 / 1188**, all gates green. **Not checked:** real Bluetooth battery and power/session hardware events, live Audio Guardian coexistence, UI/tray (V9-12), owner hardware matrix, `cargo deny`/`cargo audit`, Inno Setup.
- **Audio Guard core; V9-10 (2026-12-18, split)**: implemented the off-by-default core under `app/src/Core/Audio` and `app/src/Services/Audio`: `AudioGuardState`/`AudioEndpoint`/`AudioSession`/`AudioGuardJournalEntry`/`AudioGuardPaths`, schema-versioned atomic ownership journal at `%LOCALAPPDATA%\FPM\audio-guard\journal.json`, raw Core Audio COM `IEndpointController`/`ISessionController` behind test fakes (per-app meeting guard), debounced `IDeviceWatcher` (3 s) with `IMMNotificationClient`, and `AudioGuardController` lifecycle (off by default, no timers/COM/events while off, journal-before-mute/rollback, restore only FPM-owned state, crash recovery while off, warn-once coexistence). Wired DI and startup/exit. Decision: raw COM interop instead of NAudio (no new package; MIT Audio Guardian credited in `THIRD_PARTY_NOTICES.md`). Split the monolithic card into **V9-10 core**, **V9-11 battery/power/rules** and **V9-12 UI/tray/`--background`/auto-start/installer**; reverted draft audio-rule changes from `bebda7d` to V9-11. Tests **1169 / 1169** (41 new Audio Guard cases), build **0 / 0**, all gates green. **Not checked:** real Core Audio hardware/earphone matrix, live Audio Guardian coexistence, live UI (V9-12), IL no-network test (V9-17a), `cargo deny`/`cargo audit`, Inno Setup, owner-gated push/merge/tag/signing.
- **Handoff docs refreshed and dialog audit focus fixed; V9-97 (2026-12-18)**: updated stale tracked handoff files (`AGENTS.md`, `ORDER.md`, `BUILD_STATUS.md`, `PROJECT_SPEC.md`, `docs/freebuff/v9/FPM_V9_00_START_HERE.md`, `docs/readiness/PHASE2_PLAN.md`, `docs/readiness/README.md`) to the verified state: V9-97 DONE, 0 `Not checked` cells, .NET 10, version 1.0.0, next cards V9-84 → V9-85 → V9-93. `tools/audit-dialogs-uia.ps1` now brings ExitDialog to the foreground before measuring focus. Fresh UI audits: reduced-motion **32 / 32**, keyboard **32 / 32**, dialogs **92 / 92** (0 unnamed, 0 out-of-bounds, focus inside all), popups **18 / 18** (0 unnamed, in bounds, Esc closes, empty state passes).
- **Feature audit complete: zero `Not checked` cells; V9-97 (2026-12-18)**: `FEATURE_AUDIT.md` closed the last open cells with test or `N/A` evidence where a safe live trigger does not exist: Home Error and temp-consent policy covered by `BoostCoordinatorTests` / `TempConsentTests`; Apps, Startup, Files and Agents Error marked `N/A` with live nearest states and code/test reasons (Store launch, real startup writes, real Downloads moves and Windows Home sandbox cannot be faulted safely); Deep cleanup Empty covered by `DeepCleanupTests` plus 13 measured C: rows. Every table row now has measured evidence and **0** status cells say `Not checked`.
- **Feature audit tool policy for transient popup hosts; V9-97 (2026-12-18)**: `tools/audit-features-uia.ps1` now moves the pointer to the top-left corner and does not count a framework `Popup` window host (for example a hover tooltip) as an unnamed control. Two consecutive full runs gave **32 / 32** rows with 0 unnamed focusable controls and 4/4 widths; the earlier Settings Light/Dark count of 1 was a transient popup host, not an app control.
- **Windows reinstall handoff verified; V9-97 (2026-12-18)**: all **82** `New Prompts/**/*.md` files and the handoff Markdown are tracked; `.gitignore` now also ignores `/Task notes/` (notes from another agent). Fresh gates: Debug and Release builds **0 warnings / 0 errors**, tests **1123 / 1123**, `lint-xaml -Strict`, `lint-i18n`, `contrast-check`, `IconGen --check`, `repo-audit.py`, `ignore-check.py` and audit-tool tests pass; live `smoke.ps1` **3 / 3**, `a11y-smoke` pass, feature UIA **32 / 32** twice; Rust `fmt`, `test` and `clippy -D warnings` pass. Not checked: `cargo deny`/`cargo audit` and Inno Setup are not installed here; owner-only history rewrite, doc templates and destructive/network/elevated workflows remain gated.

- **Onboarding, HelpSheet, About, ExitDialog row closed; V9-97 (2026-12-18)**: `FEATURE_AUDIT.md` records why Empty/Unavailable is `PASS` (HelpSheet missing-input and unknown-page fallbacks covered by `HelpSheetTests`; Onboarding, About and ExitDialog are fixed static dialogs) and why Error is `N/A` (static or read-only dialogs expose no error-producing action). Row Result is now **PASS**.

- **Restore failed restore-point request path; V9-97 (2026-12-18)**: added `tools/audit-restore-error-uia.ps1`; **4 / 4** rows pass in Light and Dark (`artifacts/v9-97-restore-error-uia.csv`): a test copy without `FPM.Helper.exe` returns `Restore point request failed: The elevated helper is missing from the application folder. Rebuild or reinstall the app.` after confirming the dialog, with no UAC prompt, no recorded restore point and the Create button re-enabled. `FEATURE_AUDIT.md` Restore Error paths cell is now PASS.

- **Troubleshoot failed readiness result path; V9-97 (2026-12-18)**: added `tools/audit-troubleshoot-error-uia.ps1`; **4 / 4** rows pass in Light and Dark (`artifacts/v9-97-troubleshoot-error-uia.csv`): a test copy without `FPM.Helper.exe` returns `Failed · 1 readiness check(s) flagged issues.` from the read-only `Check FPM readiness` fix, closes the confirm bar and repeats the same failure on recheck. `FEATURE_AUDIT.md` Troubleshoot Error paths cell is now PASS.

- **Health check error paths closed in the feature matrix; V9-97 (2026-12-18)**: no live probe fails on this PC, so `FEATURE_AUDIT.md` records the unit-test evidence (`HealthCheckRunnerTests.A_throwing_stage_becomes_unavailable_and_the_run_finishes`, `HealthCheckViewModelTests.An_unavailable_stage_keeps_its_reason_and_is_not_a_failure`) together with the live completed run and cancelled partial run. Health check window row is now **PASS**.

- **App updates missing-winget error path; V9-97 (2026-12-18)**: added `tools/audit-app-updates-unavailable-uia.ps1`; **4 / 4** rows pass in Light and Dark (`artifacts/v9-97-app-updates-unavailable-uia.csv`): with WindowsApps removed from the child PATH, the page shows `Unavailable — winget not found.`, lists 0 rows, re-enables Check, and keeps the same honest message after recheck. `FEATURE_AUDIT.md` App updates Empty/Unavailable and Error paths cells are now PASS.

- **Process refusal error path and status help text; V9-97 (2026-12-18)**: exposed `ProcessViewModel.StatusMessage` as `AutomationProperties.HelpText` on `ProcessView.xaml`; extended `tools/audit-process-actions-uia.ps1` with `EndTaskRefusalMessage`; **12 / 12** rows pass in Light and Dark (`artifacts/v9-97-process-actions-uia.csv`): End on a hidden windowless `powershell` process refuses graceful close with `powershell has no window to close.`, shows the confirm bar, and `Keep the app running` leaves the process alive and listed. Build 0 / 0, tests 1123 / 1123; `FEATURE_AUDIT.md` Process Error paths cell is now PASS.

- **Health check partial unchecked cards; V9-97 (2026-12-18)**: extended `tools/audit-health-actions-uia.ps1` with `CancelUncheckedCards`; **8 / 8** rows pass in Light and Dark (`artifacts/v9-97-health-actions-uia.csv`): cancelling a run labels unfinished stages `Not checked — the run ended before this stage.` instead of showing fake values. `FEATURE_AUDIT.md` Health check Empty/Unavailable cell is now PASS.

- **Home temperature unavailable state; V9-97 (2026-12-18)**: added `tools/audit-home-unavailable-uia.ps1`; **2 / 2** rows pass in Light and Dark (`artifacts/v9-97-home-unavailable-uia.csv`): the Home Temperature tile shows `Unavailable`, `System thermal zone`, and the reason `Windows blocks thermal zone access; hardware sensors need administrator rights` on screen, with no fake value. `FEATURE_AUDIT.md` Home Empty/Unavailable cell is now PASS.

- **Growth watch pop-out validation errors; V9-97 (2026-12-18)**: added `tools/audit-growth-watch-error-uia.ps1`; **6 / 6** rows pass in Light and Dark (`artifacts/v9-97-growth-watch-error-uia.csv`): after loading Storage, open the Growth watch pop-out from the Command Palette, enter non-numeric minimum `abc` and negative budget `-1`, and verify `Enter the minimum free GB and budget as positive numbers.` with the input kept and saved `Settings.Limits` unchanged (`{}`). `FEATURE_AUDIT.md` Command Palette & Pop-out windows row is now PASS.

- **Downloads live validation errors and template crash fix; V9-97 (2026-12-18)**: fixed two `TextBlock` labels in the Downloads browser-integration `DataTemplate` that used `{loc:T}` (a `DynamicResource` expression); opening Downloads with a saved `LastPageKey=downloads` crashed with `XamlParseException` and now the labels bind the localization indexer. Added `tools/audit-downloads-errors-uia.ps1`; **4 / 4** rows pass in Light and Dark (`artifacts/v9-97-downloads-errors-uia.csv`): invalid URL scheme (`ftp://example.invalid`) and invalid save folder (`C:\invalid<>folder`) are refused with the add panel still open and the URL kept; no network request or queue change. Build 0 / 0, tests 1123 / 1123; `FEATURE_AUDIT.md` Downloads row is now PASS.

- **Debloat Review/Cancel & invalid preset import audit; V9-97 (2026-12-17)**: added `tools/audit-debloat-errors-cancel-uia.ps1`; **4 / 4** rows pass in Light and Dark (`artifacts/v9-97-debloat-errors-cancel-uia.csv`): `Review debloat changes` → `Cancel` closes the review panel without applying changes, and `Import debloat preset` with malformed JSON shows `Import refused: The preset file is not valid JSON: ...` (dev settings restored). `FEATURE_AUDIT.md` Debloat Error paths and Cancel cells are now **PASS**.
- **Deep uninstall leftover scan & validation error audit; V9-97 (2026-12-17)**: extended `tools/audit-deep-uninstall-actions-uia.ps1` with `EmptyLeftoverTarget` (`Scan for leftovers` with empty input → `Enter an application name to scan for leftovers.`) and `ScanAppLeftovers` (`Scan app leftovers` on first app → `No orphaned remnants or leftovers detected for 'Microsoft Edge'.`); **10 / 10** rows pass in Light and Dark (`artifacts/v9-97-deep-uninstall-actions-uia.csv`). `FEATURE_AUDIT.md` Deep uninstall Error paths cell is now **PASS**.
- **Files Large files & Duplicates live scan audit; V9-97 (2026-12-17)**: extended `tools/audit-files-actions-uia.ps1` with `ScanLargeFiles` (`88 files · 27.6 GB`) and `ScanDuplicates` (`100 duplicate sets · 2.87 GB wasted`) read-only scans; **8 / 8** rows pass in Light and Dark (`artifacts/v9-97-files-actions-uia.csv`). `FEATURE_AUDIT.md` Files row updated.
- **Troubleshoot readiness fix execution audit; V9-97 (2026-12-17)**: extended `tools/audit-troubleshoot-actions-uia.ps1` with `RunFpmReadiness` (`FPM troubleshoot fixes` → `Check FPM readiness` → `Confirm and run` → `Verified · All 5 readiness checks passed. FPM subsystems are operating normally.`); **8 / 8** rows pass in Light and Dark (`artifacts/v9-97-troubleshoot-actions-uia.csv`). `FEATURE_AUDIT.md` Troubleshoot row updated.
- **Process End-task cancel audit; V9-97 (2026-12-17)**: extended `tools/audit-process-actions-uia.ps1` with `EndTaskCancel` (launches a harmless hidden `powershell` background process, invokes End in Background tab, cancels via `Keep the app running`, verifies the confirm bar closes and the process stays alive and listed, then cleans up the temp process); **10 / 10** rows pass in Light and Dark (`artifacts/v9-97-process-actions-uia.csv`). `FEATURE_AUDIT.md` Process Cancel cell is now **PASS**.
- **Settings Export/Import live round-trip audit; V9-97 (2026-12-17)**: extended `tools/audit-settings-transfer-uia.ps1` with `ExportRoundTrip` and `ImportRoundTrip` via the native file dialogs (temp JSON exported, validated, and imported with `Settings imported. Theme, Smart Boost, quarantine, motion and desktop-follow preferences were applied.`; temp file removed, dev settings restored); **8 / 8** rows pass in Light and Dark (`artifacts/v9-97-settings-transfer-uia.csv`). `FEATURE_AUDIT.md` Settings row is now **PASS**.
- **Toolbar `Edit toolbar layout` widget audit; V9-97 (2026-12-17)**: extended `tools/audit-toolbar-widgets-uia.ps1` with `WidgetEditToolbar` (launching `Edit toolbar layout` from the undocked drawer in full UI mode opens `Toolbox` with the Desktop toolbar editor and `Unavailable metrics` visible); **8 / 8** rows pass in Light and Dark (`artifacts/v9-97-toolbar-widgets-uia.csv`).
- **Image resize & convert happy-path audit; V9-97 (2026-12-17)**: extended `tools/audit-toolbox-panels-uia.ps1` with a live `Image resize happy` check (`40×20` temp PNG picked via `Browse`, max side `20`, `Resize and save` → `20×10` output PNG and `Saved 20 x 10 px ...`, temp files cleaned up); **40 / 40** rows pass in Light and Dark (`artifacts/v9-97-toolbox-panels-uia.csv`).
- **Toolbar `Deep cleanup` context menu audit; V9-97 (2026-12-17)**: extended `tools/audit-toolbar-menu-uia.ps1` to verify the `Deep cleanup` right-click menu item opens `FPM - Deep cleanup` and closes cleanly in Light and Dark (`16 / 16` rows pass in `artifacts/v9-97-toolbar-menu-uia.csv`); re-verified `.NET` build/tests, Rust `fmt`/`clippy`/`test`, all repo gates, and live UI/motion/dialog/toolbar/tour suites.
- **Toolbox layout import validation/export audit; V9-97 (2026-12-17)**: added `tools/audit-toolbox-layout-import-errors-uia.ps1`; **8 / 8** rows pass in Light and Dark (`artifacts/v9-97-toolbox-layout-import-errors-uia.csv`): malformed layout JSON through `Import layout` shows `Layout import failed: ...`; an unsupported Version 2 file and a missing export file each show `Layout import unavailable: choose a valid exported layout.`; saved layout and settings hashes unchanged in every case; `Export layout` writes a Version 1 JSON file with 9 entries. Dev settings/layout/export files backed up and restored.
- **Agents cache budget audit; V9-97 (2026-12-17)**: added `tools/audit-agents-cache-budget-uia.ps1`; **6 / 6** rows pass in Light and Dark (`artifacts/v9-97-agents-cache-budget-uia.csv`): selecting 2 GB shows `Cache budget: 1.02 GB measured of 2 GB` with no alert; selecting 1 GB saves `AgentCacheBudgetBytes=1073741824` and shows the `Recommendation only: ... above the budget ... nothing is removed from here` alert; selecting 10 GB clears the alert; dev settings backed up and restored to 2 GB; no cache deleted, no sandbox created. `FEATURE_AUDIT.md` Agents row workflows/result updated.
- **Apps hub remaining row audit; V9-97 (2026-12-17)**: added `tools/audit-apps-hub-rows-uia.ps1`; **6 / 6** rows pass in Light and Dark (`artifacts/v9-97-apps-hub-rows-uia.csv`): the `Deep uninstall` hub row is enabled and opens the page with its `Search installed apps` box; the `Startup apps` row opens `Startup apps list` and `Filter startup apps`; the `Microsoft Store` row is present and enabled without being invoked (no external Store launch). Dev settings backed up and restored. `FEATURE_AUDIT.md` Apps row workflows/happy path updated; error paths remain not checked.
- **Feedback screenshot attach/error audit; V9-97 (2026-12-17)**: added `tools/audit-feedback-screenshot-uia.ps1`; **10 / 10** rows pass in Light and Dark (`artifacts/v9-97-feedback-screenshot-uia.csv`): choosing an invalid `.txt` via the image picker attaches nothing (Clear remains disabled, feedback folder unchanged); choosing a temp PNG enables Clear; `Create local feedback bundle` copies the PNG with a matching SHA-256 alongside the `.md`; Clear removes the attachment; new files and temp files removed. `FEATURE_AUDIT.md` Feedback row error paths updated to PASS.
- **Protection input-validation error audit; V9-97 (2026-12-17)**: added `tools/audit-protection-errors-uia.ps1`; **8 / 8** rows pass in Light and Dark (`artifacts/v9-97-protection-errors-uia.csv`): hosts box `not a domain` shows `'not' is not a valid domain name.` and empty shows `Enter at least one domain to block.`; speed-test endpoint `ftp://example.invalid` shows `The speed-test endpoint must be an absolute http(s) URL.` and empty shows `Enter a speed-test endpoint URL.`; hosts file hash unchanged and dev settings (including `SpeedTestEndpoint`) backed up and restored. `FEATURE_AUDIT.md` Protection row error paths updated to PASS.
- **Cleanup Center invalid approval command audit; V9-97 (2026-12-17)**: added `tools/audit-cleanup-invalid-command-uia.ps1`; **4 / 4** rows pass in Light and Dark (`artifacts/v9-97-cleanup-invalid-command-uia.csv`): in the Deep cleanup window Advanced tab, `bogus` shows `"bogus" is not one of the three approval commands. Use ...` and `only 1,1` shows `Number 1 appears twice. Use ...`, with `Confirm and clean` hidden and cleanup history unchanged. `FEATURE_AUDIT.md` Storage and Deep cleanup window error paths updated to PASS.
- **Toolbox shortcut recorder error-path audit and Alt chord fix; V9-97 (2026-12-17)**: added `tools/audit-toolbox-shortcut-errors-uia.ps1`; **6 / 6** rows pass in Light and Dark (`artifacts/v9-97-toolbox-shortcut-errors-uia.csv`): with `GlobalHotkeyEnabled=false` seeded (dev settings backed up and restored), reserved `Ctrl+Alt+Shift+H` shows `Ctrl+Alt+Shift+H is reserved by Windows or FPM. Choose another shortcut.`, plain `b` shows `The shortcut needs a modifier (Ctrl, Alt, Shift or Win) and a key.`, and both keep the box and saved `CircleToActShortcut` at `Ctrl+Alt+Shift+Y`. Fixed `ToolboxView.xaml.cs` to map `Key.System` to `SystemKey` so Alt chords reach validation. `FEATURE_AUDIT.md` Toolbox row error paths updated to PASS.
- **Home Boost inline temporary-file consent audit; V9-97 (2026-12-17)**: added `tools/audit-home-consent-uia.ps1`; **12 / 12** rows pass in Light and Dark (`artifacts/v9-97-home-consent-uia.csv`): no consent question before Boosting, the panel shows the question with `Release safe temp files` / `Skip temp files this time` / `Cancel Boost consent` and the remember checkbox, Cancel closes with 0 Boost runs, Skip runs Boost keeping Ask, remember + Skip saves Never (2), and a fresh launch with Never never asks and runs Boost. Dev settings restored (BoostTempConsent back to 1); no temp files released (`0 bytes of temp removed`). `FEATURE_AUDIT.md` Home row workflows/result updated. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Startup empty filter audit; V9-97 (2026-12-17)**: added `tools/audit-startup-empty-uia.ps1`; **2 / 2** rows pass in Light and Dark (`artifacts/v9-97-startup-empty-uia.csv`): after `Set startup New baseline`, selecting the `New` filter shows 0 rows in the Startup apps list with no fake entries. The dev settings file is backed up and restored, baseline count stays 215. `FEATURE_AUDIT.md` Startup Empty/Unavailable cell now PASS. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Storage duplicate not-scanned empty state audit; V9-97 (2026-12-17)**: added `tools/audit-storage-empty-uia.ps1`; **2 / 2** rows pass in Light and Dark (`artifacts/v9-97-storage-empty-uia.csv`): the Storage Duplicate files card shows `Scan for identical files to see what can be removed.` and the `Scan duplicate files` button before any scan, with no fake rows. `FEATURE_AUDIT.md` Storage Empty/Unavailable cell now PASS; the empty-quarantine message is not live-reachable because this PC has 4,368 quarantine entries. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Storage plan cancel audit and Cleanup Center accessible names; V9-97 (2026-12-17)**: added `tools/audit-storage-cancel-plan-uia.ps1`; **4 / 4** rows pass in Light and Dark (`artifacts/v9-97-storage-cancel-plan-uia.csv`): Cleanup Center Advanced tab scans 12 rows, `proceed` review shows `You are about to delete 9 item(s), 427.44 MB. Confirm below to run the plan.` with `Confirm and clean` shown, then `Cancel` shows `Plan cancelled. Nothing was deleted.`, hides `Confirm and clean`, and keeps cleanup history unchanged. Added localized automation names to the Cleanup Center `Deep cleanup` and `Quick Scan` buttons (`CleanupCenterView.xaml`). `FEATURE_AUDIT.md` Storage Cancel cell now PASS. Build **0 / 0**; gates green.
- **Windows reinstall handoff verification; V9-97 / D-087 (2026-12-17)**: verified all 82 `New Prompts/**/*.md` and 52 `docs/freebuff/` files are tracked, support-package files are in their repo paths, and 0 untracked non-ignored files remain. Updated `.gitignore` (tracked handoff list in the header, added `*.7z`, kept references/screenshots/artifacts/installers/prompt zips and the Microsoft installer blob ignored) and `.gitattributes` (final v9 rules). Fresh checks: build **0 / 0**, tests **1123 / 1123**, XAML lint 0, contrast PASS, i18n 82 files/1177 keys/0 literals, IconGen 113/213 up to date, repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4. Live UI: `smoke.ps1` 3 / 3, `a11y-smoke` pass, `audit-features-uia` **32 / 32**, `audit-reduced-motion-uia` **32 / 32**, `audit-dialogs-uia` **92 / 92**, `audit-popups-uia` **18 / 18**; feature and reduced-motion audits now wait 800 ms after page selection so transitions settle. Evidence: `docs/readiness/HANDOFF_VERIFICATION.md`. Not checked: owner-only hardware/GitHub/history steps, destructive/network/elevated flows, remaining V9-97 cells, Rust gates and installer rebuild.
- **Protection empty state audit; V9-97 (2026-12-17)**: added `tools/audit-protection-empty-uia.ps1`; **2 / 2** rows pass in Light and Dark (`artifacts/v9-97-protection-empty-uia.csv`): after `Refresh status`, no quick scan running and the four not-run prompts are visible (quick scan, pop-up scan, network diagnostics, speed test). `FEATURE_AUDIT.md` Protection Empty/Unavailable cell now PASS. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Troubleshoot empty result state audit; V9-97 (2026-12-17)**: added `tools/audit-troubleshoot-empty-uia.ps1`; **4 / 4** rows pass in Light and Dark (`artifacts/v9-97-troubleshoot-empty-uia.csv`): initial `No troubleshoot action has been run.` with no confirm bar; selecting `Diagnose network` shows its preview; `Cancel` returns to `Fix cancelled. Nothing was run.` with the bar hidden. `FEATURE_AUDIT.md` Troubleshoot Empty/Unavailable cell now PASS. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Deep uninstall cancel confirmation audit; V9-97 (2026-12-17)**: added `tools/audit-deep-uninstall-cancel-uia.ps1`; **2 / 2** rows pass in Light and Dark (`artifacts/v9-97-deep-uninstall-cancel-uia.csv`): `Uninstall app` on the first installed app opens the `Uninstall application` confirmation dialog; choosing `No` closes it with 73 apps before and after, responsive, and nothing uninstalled. `FEATURE_AUDIT.md` Deep uninstall Cancel cell now PASS. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Debloat Android no-device state audit; V9-97 (2026-12-17)**: added `tools/audit-debloat-android-empty-uia.ps1`; **2 / 2** rows pass in Light and Dark (`artifacts/v9-97-debloat-android-empty-uia.csv`): with no phone connected the Android tab shows `ADB status: NoDevice — No Android device is connected.`, `No device listed`, the no-device onboarding reason, an empty `Android devices` combo and `Android device info`, with no fake device rows. The dev settings file is backed up and restored, so the opt-in toggles stay off. `FEATURE_AUDIT.md` Debloat Empty/Unavailable cell now PASS. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **App updates unselected state and cancel dialog audit; V9-97 (2026-12-17)**: added `tools/audit-app-updates-cancel-empty-uia.ps1`; **6 / 6** rows pass in Light and Dark (`artifacts/v9-97-app-updates-cancel-empty-uia.csv`): `Nothing selected` with `Update selected apps` disabled on 18 real updatable packages; selecting one shows `1 app(s) selected` and enables the button; `Update selected apps` shows the confirmation dialog, choosing `No` closes it and keeps 18 rows and the selection with nothing updated. `FEATURE_AUDIT.md` App updates Empty/Unavailable and Cancel cells now PASS (winget unavailable path covered by `AppUpdateTests`). Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Files initial state and cancel recycle review audit; V9-97 (2026-12-17)**: added `tools/audit-files-review-empty-uia.ps1`; **6 / 6** rows pass in Light and Dark (`artifacts/v9-97-files-review-empty-uia.csv`): before scan the page shows `Not scanned yet.`, `Nothing selected`, and a disabled `Move to Recycle Bin`; selecting a Downloads file enables review; `Cancel recycle review` closes the sheet and keeps all 8 rows and the selection, with nothing moved to the Recycle Bin. `FEATURE_AUDIT.md` Files Empty/Unavailable and Cancel cells now PASS. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Restore empty timeline filter and cancel audit; V9-97 (2026-12-17)**: added `tools/audit-restore-empty-cancel-uia.ps1`; **6 / 6** rows pass in Light and Dark (`artifacts/v9-97-restore-empty-cancel-uia.csv`): `No restore point created through FPM.` notice, timeline filter counts `All=26, Cleanup=21, Debloat=0, Android=0, Startup=5, Hosts=0, Restore point=0` with zero filters showing an empty list and returning to All, and choosing `No` in the Create restore point confirmation shows `Cancelled before requesting a restore point.` with no elevation. `FEATURE_AUDIT.md` Restore Empty/Unavailable and Cancel cells now PASS. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Agents unavailable state audit; V9-97 (2026-12-17)**: added `tools/audit-agents-unavailable-uia.ps1`; **8 / 8** rows pass in Light and Dark (`artifacts/v9-97-agents-unavailable-uia.csv`): Windows Sandbox is unavailable on Windows Home with its reason, `Create sandbox and deploy` is disabled, and the read-only page has no Cancel control (`cancelButtons=0`, Refresh completes on its own). `FEATURE_AUDIT.md` Agents Empty/Unavailable cell PASS (empty-agent state covered by `AgentTests`; this PC has 3 agents installed); Cancel cell `N/A`. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Toolbox unavailable metrics state audit; V9-97 (2026-12-17)**: added `tools/audit-toolbox-unavailable-uia.ps1`; **16 / 16** rows pass in Light and Dark (`artifacts/v9-97-toolbox-unavailable-uia.csv`): the Desktop toolbar editor opens from Tools settings → Edit toolbar, and the Unavailable metrics list shows all 7 metric titles and all 7 `Unavailable — ...` reasons with no fake values. `FEATURE_AUDIT.md` Toolbox Empty/Unavailable cell now PASS. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Toolbox tools idle state and keyboard audit; V9-97 (2026-12-17)**: added `tools/audit-toolbox-keyboard-empty-uia.ps1`; **32 / 32** rows pass in Light and Dark (`artifacts/v9-97-toolbox-keyboard-empty-uia.csv`): all 7 local panels open with their idle prompt and no fake data, Text cleaner output is empty, Focus timer shows default `25:00`, and 10 Tab presses per panel stay inside the panel with 0 null focus and 0 unnamed controls. `FEATURE_AUDIT.md` Toolbox 25 tools Empty/Unavailable and Keyboard cells now PASS. Repo-audit 0 errors, ignore-check 0 problems, audit tool tests 4 / 4.
- **Prompt Markdown handoff (D-087, 2026-12-17)**: tracked all prompt/instruction Markdown (`New Prompts/**/*.md`, `Prompts/*.md`), `FPM_FreeBuff_05_OPEN_SOURCE_INSTALLER_README.md`, `BUILD_STATUS.md` and `PROJECT_SPEC.md` so the full working instructions survive a reinstall. Non-Markdown `New Prompts/` files (zips, duplicate support files), `REA_REFERENCE_AUDIT.md`, `rea/`, `reference/`, `Screenshots/`, artifacts, installers, `.cloud-attachments/` and local data stay ignored. Removed `New Prompts/.gitignore` (duplicate package file that hid its own Markdown). `tools/repo-audit.py`, `AGENTS.md`, `docs/readiness/README.md`, `docs/readiness/DECISIONS.md` and `docs/dev/REPO_AUDIT.md` updated. `repo-audit.py` **0** errors (1282 files, 263 warnings), `ignore-check.py` **0** problems.
- **Clipboard fix, .NET 10 package pins and Text cleaner options audit; V9-97 (2026-12-17)**: pinned `System.Drawing.Common`, `System.Management`, `System.Diagnostics.EventLog`, `System.ServiceProcess.ServiceController`, `Microsoft.Extensions.DependencyInjection` and `.Abstractions` to **10.0.16** (D-086); the 11.0.1 packages shipped a .NET 11 `System.Private.Windows.Core.dll` that broke WPF `Clipboard.SetText` (`FileNotFoundException: System.Reflection.Metadata, Version=11.0.0.0`), so every copy button did nothing. Added `tools/audit-text-cleaner-uia.ps1`; 6/6 rows pass in Light and Dark (`artifacts/v9-97-text-cleaner-uia.csv`): Lower case, Title Case and Copy result (clipboard matches the cleaned text). Build **0 / 0**, tests **1123 / 1123**, lint 0, contrast PASS, i18n OK, IconGen up to date, repo-audit 0 errors (1184 files, 225 warnings), ignore-check 0 problems.
- **Repository handoff and ignore policy update (D-085, 2026-12-17)**: tracked the plan and agent memory files `ORDER.md`, `AGENT_STATE.md`, `FPM_Master_Plan_v9.md`, `FPM_Master_Plan_v8.2.md` and `docs/freebuff/` so work resumes from a fresh clone. `.gitignore` keeps `New Prompts/` (packaged copy with zips), `Prompts/`, `.cloud-attachments/`, references, screenshots, artifacts, installers and local status/spec files ignored. Updated `tools/repo-audit.py`, `tools/ignore-check.py`, `AGENTS.md`, `docs/readiness/README.md`, `docs/dev/REPO_AUDIT.md`, `docs/readiness/DECISIONS.md` (D-066 superseded by D-085). Gates: build **0 / 0**, tests **1123 / 1123**, lint 0, contrast PASS, i18n OK, IconGen up to date, repo-audit 0 errors (1184 files, 225 warnings), ignore-check 0 problems.
- **Toolbar context menu action live audit; V9-97 (2026-12-17)**: added `tools/audit-toolbar-menu-uia.ps1`; 14/14 rows pass in Light and Dark (`artifacts/v9-97-toolbar-menu-uia.csv`, dev settings restored): Dock left (`ToolbarDock=1`), Undock (`0`), Opacity 80% (`0.8`) and 100% (`1.0`), Always on top toggles `ToolbarTopmost`, Reset position restores the expanded default placement, Hide toolbar sets `ShowFloatingToolbar=false` and hides the window. Updated Floating toolbar cells in `FEATURE_AUDIT.md`. No product code changed.
- **Toolbar widget and context menu audit, toolbar-only Open fix; V9-97 (2026-12-17)**: added `tools/audit-toolbar-widgets-uia.ps1`; 6/6 rows pass in Light and Dark (`artifacts/v9-97-toolbar-widgets-uia.csv`): `Focus timer` starts and pauses (`Focus 24:59`), `Open FPM Window` hands off to the full UI, and the right-click menu lists 13 items and closes on Esc. Fixed `OpenFpm` in `FloatingToolbarViewModel` to call `IFloatingToolbarHost.OpenMainWindow` (the toolbar-only process had no main window and did nothing); `HandOffToFullUi` now passes `--dev` for dev runs. Updated Floating toolbar cells in `FEATURE_AUDIT.md`.
- **Onboarding perf trace live audit; V9-97 (2026-12-17)**: added `tools/audit-onboarding-perf-uia.ps1`; 2/2 rows pass in Light and Dark (`artifacts/v9-97-onboarding-perf-uia.csv`) with a temporary first-run profile (dev settings backed up and restored): Onboarding Light `2864 ms` / `152.18 MB` / `879` handles, Dark `2814 ms` / `151.66 MB` / `878` handles, `26` elements / `6` focusable / `0` unnamed, Skip clicks cleanly and `FPM DEV` shows. Updated Onboarding/HelpSheet/About/ExitDialog cells in `FEATURE_AUDIT.md`. No product code changed.
- **Pop-out, palette, Help sheet and Exit dialog perf trace live audit; V9-97 (2026-12-17)**: added `tools/audit-popout-perf-uia.ps1`; 8/8 rows pass in Light and Dark (`artifacts/v9-97-popout-perf-uia.csv`): Command Palette open Light `383 ms` / Dark `655 ms`, pop-out `Health score` Light `130 ms` / Dark `125 ms`, Help sheet Light `339 ms` / Dark `334 ms`, Exit dialog Light `3173 ms` / Dark `3231 ms`, all `Responsive=True`. Updated Command Palette and Onboarding/HelpSheet/About/ExitDialog cells in `FEATURE_AUDIT.md`. No product code changed.
- **Browser integration and CLI switches (V9-83, 2026-12-16)**: added the Downloads browser integration card and service: six per-user HKCU browser keys (Chrome, Edge, Brave, Opera, Vivaldi, Firefox), two manifests under `%LOCALAPPDATA%\FPM\nmhost`, `allowed_origins` locked to one 32-letter Chromium extension id, `allowed_extensions` locked to one Firefox add-on id, read-back after write, and Remove that deletes only what it wrote (never HKLM). Added `--download`, `--save-to` and `--name` switches with validation, single-instance pipe hand-off, and toolbar-only hand-off to the full UI. Live HKCU install/remove proof left 0 keys; build **0 / 0**, tests **1122 / 1122**, lint 0, contrast PASS, i18n OK, repo-audit 0 errors, ignore-check 0 problems. Live browser hand-off remains owner-run.
- **Stability framework (V9-91, 2026-12-15)**: added a local, redacted crash report formatter and crash dialog (Restart / Close, never uploaded), a UI-thread watchdog that logs when the dispatcher stalls for more than 2 s, a test that scans ViewModels/Views for known blocking calls, `tools/smoke.ps1` (UIA visit of all 16 nav pages, popup toggles, 3 theme/width cycles, optional forced crash check) and `tools/soak.ps1` (page loop logging WorkingSet, Private memory and handles). Build **0 / 0**, tests **1056 / 1056** (4 new). Smoke passed with the forced crash dialog; a 1-minute soak passed (30-minute soak not run).
- **Feature audit matrix and UIA probe (V9-90, 2026-12-14)**: added `docs/readiness/FEATURE_AUDIT.md` covering all nav rail pages, secondary windows, Command Palette routes, Settings sub-views, and the 25 Toolbox tools, plus `tools/audit-features-uia.ps1` probing all 16 default-visible nav rail pages across `Light`/`Dark` × `360/460/640/1280` widths. `tools/a11y-smoke.ps1` passed on `Home`, `Settings`, and `Deep cleanup` (`0` unnamed focusables, `keyboard-inside=True`), while `audit-features-uia.ps1` found unnamed focusable controls on 12 pages (`Protection` 8, `Agents` 7, `Deep uninstall` 3, `Restore` 3, `Process` 2, `Troubleshoot` 2, `Startup` 2, `Files` 2, `App updates` 2, `Storage` 1, `Apps` 1, `Toolbox` 1) — tracked in new fix cards `V9-96` and `V9-97`.
- **Browser extensions and Native Messaging host (V9-89, 2026-12-14)**: added `docs/dev/NATIVE_HOST.md` (HKCU keys, `%LOCALAPPDATA%\FPM\nmhost\` manifest paths, and doc URLs for Chrome, Edge, Brave, Opera, Vivaldi, and Firefox), MV3 extensions under `extensions/chromium/`, `extensions/firefox/`, and `extensions/shared/` (minimal permissions, no remote code, user-action only), `rust/crates/nmhost` (`fpm-nmhost.exe` 4-byte LE stdio host forwarding to `fpm-downloads`), `tools/nmhost-integration.ps1` (`List`/`Install`/`Remove` with `-DryRun`), and `tools/test-nmhost-e2e.ps1`. Verified registry Install/List/Remove (0 keys left) and full loopback e2e download (`fpm-nmhost` → `fpm-downloads` → `mdm-labserver`). Live browser testing across the 6 browsers remains owner-run.
- **Cross-language IPC golden contract tests and Rust build notes (V9-88, 2026-12-14)**: added `contracts/v1/` with 20 golden JSON files covering all 8 client commands, 11 server messages, and `ipc.json` discovery. Added strict contract tests in both Rust (`rust/crates/ipc/tests/contract_golden.rs` using `#[serde(deny_unknown_fields)]`) and C# (`app/tests/PCManager.Tests/DownloadsContractGoldenTests.cs` using `JsonUnmappedMemberHandling.Disallow`) that fail on any renamed, added, or missing field. Added `docs/dev/BUILD_RUST.md` from verified `Cargo.toml` and `x86_64-pc-windows-msvc` toolchain checks. Build **0 / 0**, .NET tests **1052 / 1052**, Rust workspace `fmt`/`clippy`/`test` green.

### Changed
- **Opt-in Debloat perf trace and reduced-motion live audit; V9-97 (2026-12-16)**: added `tools/audit-debloat-perf-motion-uia.ps1`; 6/6 rows pass across `Windows`, `Apps`, and `Android` tabs in Light and Dark (`ReduceMotion=true` + opt-in toggles seeded, dev settings restored) — 0 unnamed focusables, `Responsive=True`, `746–1791 ms` nav/tab switch. Updated Debloat cells in `FEATURE_AUDIT.md`. No product code changed.
- **Deep cleanup & Health check perf trace and reduced-motion live audit; V9-97 (2026-12-16)**: added `tools/audit-secondary-perf-uia.ps1`; 4/4 rows pass in Light and Dark with `ReduceMotion=true` seeded (dev settings restored) — `DeepCleanup` (`3690 ms` / `182.5 MB` Light, `3524 ms` / `181.57 MB` Dark) and `HealthCheck` (`3621 ms` / `167.28 MB` Light, `3322 ms` / `185.07 MB` Dark), 0 unnamed focusables, `Responsive=True`. Updated `FEATURE_AUDIT.md`. No product code changed.
- **Toolbox Image resize missing-input error live audit; V9-97 (2026-12-16)**: extended `tools/audit-toolbox-panels-uia.ps1` with `Image resize missing` (`Resize and save` with empty input shows `Choose an existing image first.` in Light and Dark; 0 FAIL/ERROR rows across the Toolbox panels run). Updated Toolbox 25 tools cells in `FEATURE_AUDIT.md`. No product code changed.
- **Reduced motion live UIA audit across 16 nav pages; V9-97 (2026-12-16)**: added `tools/audit-reduced-motion-uia.ps1`; 32/32 rows pass in Light and Dark with `ReduceMotion=true` seeded (dev settings restored) — every default-visible nav rail page navigates cleanly with 0 unnamed focusables and `Responsive=True`. Updated `Reduced motion` cells in `FEATURE_AUDIT.md`. No product code changed.
- **Undocked FloatingToolbarWindow & quick-tools drawer live audit; V9-97 (2026-12-16)**: added `tools/audit-toolbar-undocked-uia.ps1`; 4/4 rows pass in Light and Dark with `ToolbarDock=0` seeded (dev settings restored) for `CompactShell` quick-tools drawer open/close (`223 × 83` ↔ `223 × 293`, 11 buttons, 0 unnamed focusables) and `Boost from memory ring` (`responsive=True`). Updated Floating toolbar cells in `FEATURE_AUDIT.md`. No product code changed.
- **Settings transfer dialog launch & cancel audit; V9-97 (2026-12-16)**: added `tools/audit-settings-transfer-uia.ps1`; 4/4 rows pass in Light and Dark for `Export settings file` (`Export FPM settings`) and `Import settings file` (`Import FPM settings`) native dialog launch and Cancel (`responsive=True`), paired with `SettingsTransferTests` (8/8). Updated Settings cells in `FEATURE_AUDIT.md`. No product code changed.
- **Home Capture & Act live audit; V9-97 (2026-12-16)**: added `AutomationProperties.Name="{loc:Name Ui_772a4bcb65}"` to the `Capture` button in `HomeView.xaml` and extended `tools/audit-home-actions-uia.ps1`; 8/8 rows pass in Light and Dark including `Capture & Act` opening and closing cleanly (`responsive=True`). Updated Home / Boost cells in `FEATURE_AUDIT.md`.
- **Troubleshoot UIA list fix and live actions audit; V9-97 (2026-12-16)**: switched `TroubleshootView.xaml` from `ItemsControl` to `ListBox` (`Focusable="False"` on `ListBoxItem` with `AutomationProperties.Name="{Binding Title}"`) so `Troubleshoot fixes list` exposes fix items to UIA, and added `tools/audit-troubleshoot-actions-uia.ps1`; 6/6 rows pass in Light and Dark for `Troubleshoot: Refresh`, `FPM`/`Internet` category filtering, and fix preview `Cancel` (`responsive=True`). Added UTF-8 BOM to `tools/audit-settings-rules-uia.ps1` (`repo-audit.py` 0 errors). Updated Troubleshoot cells in `FEATURE_AUDIT.md`.
- **Agents Refresh live audit; V9-97 (2026-12-16)**: added `tools/audit-agents-actions-uia.ps1`; 2/2 rows pass in Light and Dark for `Agent management: Refresh` completing cleanly (`responsive=True`). Read-only. Updated Agents cells in `FEATURE_AUDIT.md`. No product code changed.
- **Storage Rescan live audit; V9-97 (2026-12-16)**: added `tools/audit-storage-actions-uia.ps1`; 2/2 rows pass in Light and Dark for `Rescan` completing cleanly with `System drive` present (`responsive=True`). Read-only; no cleanup executed. Updated Storage cells in `FEATURE_AUDIT.md`. No product code changed.
- **Files Scan and tab switching live audit; V9-97 (2026-12-16)**: added `tools/audit-files-actions-uia.ps1`; 4/4 rows pass in Light and Dark for `Files: Scan` and `Large files tab` / `Duplicates tab` / `Downloads tab` switching. Read-only; no files moved. Updated Files cells in `FEATURE_AUDIT.md`. No product code changed.
- **App updates Check live audit; V9-97 (2026-12-16)**: added `tools/audit-app-updates-actions-uia.ps1`; 2/2 rows pass in Light and Dark for `App updates: Check` completing and re-enabling cleanly (`completed; responsive=True`). Read-only; nothing upgraded. Updated App updates cells in `FEATURE_AUDIT.md`. No product code changed.
- **Apps hub Refresh and navigation live audit; V9-97 (2026-12-16)**: added `tools/audit-apps-actions-uia.ps1`; 6/6 rows pass in Light and Dark for `Refresh` and hub navigation to `Process management` and `App updates`. Updated Apps cells in `FEATURE_AUDIT.md`. No product code changed.
- **Protection Refresh status and Quick Scan cancel live audit; V9-97 (2026-12-16)**: added `tools/audit-protection-actions-uia.ps1`; 4/4 rows pass in Light and Dark for `Refresh status` and `Quick Scan` followed by `Cancel Windows Defender quick scan` (`outcome=cancelled; responsive=True`). Updated Protection cells in `FEATURE_AUDIT.md`. No product code changed.
- **Restore Refresh and tab switching live audit; V9-97 (2026-12-16)**: added `tools/audit-restore-actions-uia.ps1`; 6/6 rows pass in Light and Dark for `Restore: Refresh` (`8` default settings) and `Undo and recovery tab` / `Default settings tab` switching (`26` timeline entries). Read-only; nothing restored. Updated Restore cells in `FEATURE_AUDIT.md`. No product code changed.
- **Deep uninstall Refresh and Search empty-state audit; V9-97 (2026-12-16)**: added `tools/audit-deep-uninstall-actions-uia.ps1`; 6/6 rows pass in Light and Dark for `Deep uninstall: Refresh` (`73` apps) and `Search installed apps` empty-results filtering (`zzzz-no-such-app` → `0`) and restore. Read-only; nothing uninstalled. Updated Deep uninstall cells in `FEATURE_AUDIT.md`. No product code changed.
- **Startup Refresh and Filter live audit; V9-97 (2026-12-16)**: added `tools/audit-startup-actions-uia.ps1`; 6/6 rows pass in Light and Dark for `Startup: Refresh` (`215` items) and `Filter startup apps` (`Disabled` `49`, `All` `215`). Read-only; no startup items toggled. Updated Startup cells in `FEATURE_AUDIT.md`. No product code changed.
- **Process tabs, Refresh and Search empty-state audit; V9-97 (2026-12-16)**: added `tools/audit-process-actions-uia.ps1`; 8/8 rows pass in Light and Dark for `Process: Refresh`, `Search running apps` empty-results filtering (`zzzz-no-such-process` → `0`) and restore, and `Background`/`Memory`/`Apps` tab switching. Updated Process cells in `FEATURE_AUDIT.md`. No product code changed.
- **Home / Boost live actions and reduced motion audit; V9-97 (2026-12-16)**: added `tools/audit-home-actions-uia.ps1`; 6/6 rows pass in Light and Dark with `ReduceMotion=true` seeded for `Smart boost` toggle, `Boost` execution and `Set Smart boost` navigation to Settings. Dev settings restored. Updated Home / Boost cells in `FEATURE_AUDIT.md`. No product code changed.
- **Settings whitelist errors and Reduce motion live audit; V9-97 (2026-12-16)**: added `tools/audit-settings-errors-motion-uia.ps1`; 8/8 rows pass in Light and Dark for empty/missing protected-path validation errors and live `Reduce motion` toggle status messages. Dev settings restored. Updated Settings cells in `FEATURE_AUDIT.md`. No product code changed.
- **Floating toolbar live actions and perf trace; V9-97 (2026-12-16)**: added `tools/audit-toolbar-actions-uia.ps1`; 6/6 rows pass in Light and Dark for `--toolbar-only` startup/memory/handle perf trace (`2210 ms` / `127.62 MB` Light, `1308 ms` / `126.33 MB` Dark), hover expansion, `Boost from memory ring` and `Quick tools` invocation. Updated Floating toolbar cells in `FEATURE_AUDIT.md`. No product code changed.
- **Feedback form live audit; V9-97 (2026-12-16)**: added `tools/audit-feedback-form-uia.ps1`; 6/6 rows pass in Light and Dark for empty-form disabled buttons, filled enablement and local bundle creation (new `feedback-*.md` verified then removed; nothing uploaded). Dev settings restored. Updated Feedback cells in `FEATURE_AUDIT.md`. No product code changed.
- **Settings Rules reset and Test now live audit; V9-97 (2026-12-16)**: added `tools/audit-settings-rules-uia.ps1`; 6/6 rows pass in Light and Dark for a seeded override, Reset to shipped values (overrides file removed) and Test now (`Every fact was measured.`). Dev overrides restored. Updated Settings cells in `FEATURE_AUDIT.md`. No product code changed.
- **Settings all eight section resets live audit; V9-97 (2026-12-16)**: extended `tools/audit-settings-reset-uia.ps1`; 16/16 rows pass in Light and Dark with one seeded non-default profile per theme, verifying status messages and saved defaults for General, Privacy, Performance, Features, Cleanup, Notifications, Desktop toolbar and Appearance. Dev settings restored. Updated Settings cells in `FEATURE_AUDIT.md`. No product code changed.
- **Settings Appearance reset live audit; V9-97 (2026-12-16)**: added `tools/audit-settings-reset-uia.ps1`; 2/2 rows pass in Light and Dark with a seeded Dark/Reduce motion/Fahrenheit profile, confirming the status message and saved System/Celsius/off values. Dev settings restored. Updated Settings cells in `FEATURE_AUDIT.md`. No product code changed.
- **Toolbox File hash missing-file and Focus timer live audit; V9-97 (2026-12-16)**: extended `tools/audit-toolbox-panels-uia.ps1`; 8/8 new rows pass in Light and Dark (missing file error; Focus timer start/pause/reset). Updated Toolbox cells in `FEATURE_AUDIT.md`. No product code changed.
- **Toolbox File hash checker live audit; V9-97 (2026-12-16)**: extended `tools/audit-toolbox-panels-uia.ps1`; 6/6 rows pass in Light and Dark for SHA-256 calculation, matching and mismatching pasted hashes on a temp file. Updated Toolbox cells in `FEATURE_AUDIT.md`. No product code changed.
- **Toolbox Unit converter live audit; V9-97 (2026-12-16)**: extended `tools/audit-toolbox-panels-uia.ps1`; 4/4 rows pass in Light and Dark for `1 Metres -> Kilometres` and invalid value `abc`. Updated Toolbox cells in `FEATURE_AUDIT.md` and repaired the split Toolbox row. No product code changed.
- **Toolbox Text cleaner options audit; V9-97 (2026-12-16)**: extended `tools/audit-toolbox-panels-uia.ps1`; 2/2 option rows pass in Light and Dark (Remove line breaks + UPPER CASE → `'HELLO WORLD'`, options reset). Updated Toolbox cells in `FEATURE_AUDIT.md`. No product code changed.
- **Toolbox Text cleaner live action audit; V9-97 (2026-12-16)**: extended `tools/audit-toolbox-panels-uia.ps1`; 2/2 action rows pass in Light and Dark (input `'  hello   world  '` → Clean → `'hello world'`; 0 unnamed controls on all panels). Updated Toolbox cells in `FEATURE_AUDIT.md`. No product code changed.
- **ExitDialog focus and Esc cancel fix; V9-97 (2026-12-16)**: `ExitDialog` now focuses `Cancel` on load, activates itself, and marks Cancel as `IsCancel`, so focus stays inside the dialog and Esc cancels. Build 0/0; full dialog audit passed with `FocusInsideApp=yes` for Light and Dark ExitDialog.
- **Guided tour focus trap fix and live audit; V9-97 (2026-12-16)**: `TourOverlay.xaml` now sets `KeyboardNavigation.TabNavigation="Cycle"` on the tour card, so Tab no longer escapes to the main window. Extended `tools/audit-onboarding-tour-uia.ps1`; 12/12 rows pass in Light and Dark for Right/Left keys, 5-Tab focus containment, Next/Back/Finish and Skip guided tour. Build 0/0, XAML lint 0, 7/7 tour tests. Dev settings restored.
- **Onboarding guided tour live audit; V9-97 (2026-12-16)**: added `tools/audit-onboarding-tour-uia.ps1`; 6/6 rows passed in Light and Dark for `Show me around` opening the tour, Next/Back and Finish (8 Next clicks, Step 6 skipped while Features is hidden). Dev settings restored. Updated Onboarding cells in `FEATURE_AUDIT.md`. No product code changed.
- **Command Palette live search audit; V9-97 (2026-12-16)**: added `tools/audit-palette-search-uia.ps1`; 6/6 rows passed in Light and Dark for filter (`health` → 2 results), no-results state (`No command matches this search`) and Esc close. Updated Palette cells in `FEATURE_AUDIT.md`. No product code changed and no command was executed.
- **Health check pulse follows Windows animation preference; V9-97 (2026-12-16)**: `HealthCheckViewModel` now disables the scanning pulse when `ReduceMotion` is on or `MotionKit.Policy.AllowsTransforms` is false, wired in `App.xaml.cs`; added a unit test. Build 0/0 and 26/26 HealthCheck tests pass. Did not visually capture the pulse.
- **Settings search live audit; V9-97 slice (2026-12-16)**: added `tools/audit-settings-search-uia.ps1`; 6/6 rows passed in Light and Dark for search filter, Clear search and the no-results state. Updated Settings cells in `FEATURE_AUDIT.md`. No product code changed and no setting was toggled.
- **Deep cleanup Review open/Back audit; V9-97 slice (2026-12-16)**: extended `tools/audit-cleanup-actions-uia.ps1` to open Review and go Back without confirming; 8/8 rows passed in Light and Dark (10 rows / 466.17 MB selected in review; nothing deleted). Updated Deep cleanup cells in `FEATURE_AUDIT.md`. No product code changed.
- **Toolbox local panels accessible names and live UIA audit; V9-97 (2026-12-16)**: named all inputs, selects, read-only outputs and the tab strip in `AiToolWindow.xaml` (new `A11y_Toolbox_TextCase`, `A11y_Toolbox_Tabs` keys). Added `tools/audit-toolbox-panels-uia.ps1`; 14/14 rows passed in Light and Dark with 0 unnamed focusable controls. Build 0/0, i18n and XAML lint clean, 11/11 AiTool tests. No tool action was run.
- **Reduced-motion guards in floating toolbar and feature windows; V9-97 (2026-12-16)**: `FloatingToolbarWindow.AnimateTo` and `FeatureWindow.OnLoaded` now honour `MotionKit` transform/fade policy and the Windows animation setting. Build 0/0, 43/43 related tests passed, and the toolbar expanded live with `ReduceMotion=true`. Updated the motion cells in `FEATURE_AUDIT.md`.
- **Live Deep cleanup scan audit; V9-97 slice (2026-12-16)**: added `tools/audit-cleanup-actions-uia.ps1`; 6/6 rows passed — initial auto scan, manual rescan (13 rows measured) and Cancel scan, Light & Dark. Updated Deep cleanup cells in `FEATURE_AUDIT.md`. No product code changed; nothing was reviewed or deleted.
- **Live Health check actions audit; V9-97 slice (2026-12-16)**: added `tools/audit-health-actions-uia.ps1`; 6/6 rows passed — Cancel while running, Check again to completion, and Optimize now opening Deep cleanup (closed without confirming), Light & Dark. Updated Health check cells in `FEATURE_AUDIT.md`. No product code changed.
- **Keyboard Tab order in all 11 pop-out windows; V9-97 slice (2026-12-16)**: added `tools/audit-keyboard-popouts-uia.ps1`; 22/22 rows passed — all 11 pop-outs (10 Tab presses each), Light & Dark, 0 focus escapes and 0 null focus. Updated the Command Palette & Pop-out Keyboard cell in `FEATURE_AUDIT.md`. No product code changed.
- **Windows debloat catalog moved to `data/debloat/windows/`; V9-92 (2026-12-16)**: moved `catalog.json` from the app assets folder to `data/debloat/windows/catalog.json`, kept the embedded resource name, updated the generator and traceability doc; build 0/0, 53/53 Debloat tests, repo-audit and ignore-check clean. Live registry apply is left for the owner VM matrix.
- **Keyboard Tab order on the opt-in Debloat page; V9-97 slice (2026-12-16)**: added `tools/audit-keyboard-debloat-uia.ps1`; 6/6 rows passed — Windows, Apps and Android tabs (20 Tab presses each, Light & Dark), 0 focus escapes and 0 null focus, with opt-in toggles restored to off. Updated the Debloat Keyboard cell in `FEATURE_AUDIT.md`. No product code changed.
- **Release runbook verified against the repo; V9-95 (2026-12-16)**: `docs/dev/RELEASE_RUNBOOK.md` now records the checked remote, branches (`main`, `net10`, Dependabot heads), tags, workflows, scripts and `python` fallback; `docs/readiness/PR_BODY.md` already carries the required evidence and NOT verified sections. Nothing was pushed, tagged or merged.
- **Keyboard Tab order in secondary windows; V9-97 slice (2026-12-16)**: added `tools/audit-keyboard-secondary-uia.ps1`; 10/10 rows passed — Health check (running + result) and Deep cleanup windows (20 Tab presses) and Command Palette / Help sheet (8 Tab presses), Light & Dark, with 0 focus escapes and 0 null focus. Updated the matching Keyboard cells in `FEATURE_AUDIT.md`. No product code changed.
- **Keyboard Tab order and per-page perf recorded for all 16 nav pages; V9-97 slice (2026-12-16)**: added `tools/audit-keyboard-uia.ps1`; 32/32 rows (16 pages × Light/Dark, 20 Tab presses each) stayed inside the FPM window with 0 null focus (`artifacts/v9-97-keyboard-uia.csv`). Filled the Keyboard and Perf trace columns in `FEATURE_AUDIT.md` from that CSV and `artifacts/v9-97-perf-trace.csv` (nav 460–3173 ms, `Responsive=True`). No product code changed.
- **Onboarding live and all 11 pop-out windows verified; V9-97 slice (2026-12-16)**: `tools/audit-dialogs-uia.ps1` measured Onboarding live (temporary first-run profile, `First-run onboarding`, `Skip onboarding` clicked, `FPM DEV` shown) and all 11 Command Palette pop-out windows at 360/460/640/1280 in Light and Dark: `artifacts/v9-97-dialogs-uia.csv` has **92 / 92** rows with **0** unnamed focusables, **0** out-of-bounds and `Responsive=True` throughout. Named the Growth watch, Disk analysis and Storage map lists (and the Downloads pop-out scroll area with V9-83). Build **0 / 0**, tests **1122 / 1122**, `lint-xaml -Strict` 0, contrast PASS, `lint-i18n` OK, `repo-audit` 0 errors, `ignore-check` 0 problems.
- **Branches verified merged, PR #16 closed out, v4 plan synced (2026-12-16)**: every branch (`net10`, `origin/net10` and the four Dependabot heads) was already contained in `main`, so there was no merge commit to make and no conflict to resolve. The only open pull request, **#16 "pull .net"** (`main` → `net10`), could not produce a merge commit because the merge is a fast-forward; `net10` was fast-forwarded to `main` (`795cc1c..67a28c2`) and GitHub reports it merged. Re-checked the v4 support package in `New Prompts/` (62 files identical, 34 superseded by newer repo versions, so nothing was overwritten; the 9 "missing" paths are the package's pre-`app/src` layout) and synced the one newer file, the git-ignored `FPM_Master_Plan_v9.md`, which gains §54 (final canonical order). Updated the FPM line in the owner's profile README. Build **0 / 0**, tests **1059 / 1059**, `repo-audit` 0 errors / 201 wording warnings, `ignore-check` 0 problems, audit-tool tests 4/4. No product code changed.
- **ExitDialog UIA and Toolbox local-panel dispatch tests; V9-97 slice (2026-12-15)**: fixed owned-window lookup in `tools/audit-dialogs-uia.ps1` and verified `ExitDialog` (`--exit-smoke`, Light & Dark: `0` unnamed, `0` out-of-bounds, `Cancel` closes cleanly leaving `FPM DEV` alive) and `PopOut/Health score` (`Light` & `Dark`, `360/460/640/1280`). Added `AiToolTests.ToolboxViewModel_opens_all_local_panel_tools_via_IAiToolWindowService` covering all 8 local-panel tools. Build **0 / 0**, tests **1059 / 1059** (`NO_PROXY=127.0.0.1,localhost`).
- **Toolbox 25-tool verification and Pop-out UIA slice; V9-97 (2026-12-15)**: added `tools/audit-toolbox-uia.ps1` and `AiToolTests.Catalog_has_25_tools_across_5_categories_and_dispatches_safe_launches` verifying all 25 tools across 5 categories (`5` Capture, `6` Text, `2` Convert, `6` System, `6` Web), safe launcher dispatch, and `Toolbox` across `360/460/640/1280` in Light and Dark (`0` unnamed). Ran `tools/audit-dialogs-uia.ps1` (`PopOut/Tips` Light and `PopOut/Health score` Dark passed at all 4 widths with `0` unnamed, `0` out-of-bounds). Zero `FAIL` rows remain in `docs/readiness/FEATURE_AUDIT.md`. Build **0 / 0**, tests **1058 / 1058** (`NO_PROXY=127.0.0.1,localhost`).
- **Perf trace, reduced-motion, and secondary-surface UIA verification; V9-97 slice (2026-12-15)**: added `tools/audit-v97-remaining.ps1` and `tools/audit-v97-debloat-toolbox.ps1`, and recorded a live 16-page perf trace (`artifacts/v9-97-perf-trace.csv`: cold startup `3333 ms` / `153.28 MB` WS / `852` handles → `260.7 MB` WS / `1028` handles after all 16 pages, `Responsive=True` throughout). Verified `AppMotionPolicy` + `MotionPolicyTests` reduced-motion behavior, Health check (`0` unnamed, Light/Dark), Deep cleanup (`0` unnamed across 4 widths × 2 themes), Floating toolbar (`FPM - Toolbar`), Command Palette `Esc` close, and opt-in Debloat (`0` unnamed across 4 widths × 2 themes). Build **0 / 0**, tests **1057 / 1057** (`NO_PROXY=127.0.0.1,localhost`), `lint-xaml` 0, `contrast-check` PASS, `repo-audit` 0 errors, `ignore-check` 0 problems.
- **Settings sub-view widths and live opt-in Debloat audit; V9-97 slice (2026-12-15)**: added `tools/audit-settings-widths-uia.ps1` and `tools/audit-debloat-uia.ps1`. All 11 Settings sub-views pass at 360/460/640/1280 in Light and Dark (0 unnamed, 0 focusables outside window); fixed the Performance slider fixed width. Live Debloat opt-in is hidden before enabling and passes at 4 widths and 3 tabs in both themes; fixed Debloat row overflow and named its plan/history/Android lists. Build **0 / 0**, tests **1057 / 1057**.
- **Palette and Help sheet responsive fixes; V9-97 slice (2026-12-15)**: added `tools/audit-popups-uia.ps1` and verified the Command Palette and Help sheet at 360/460/640/1280 in Light and Dark, including in-bounds layout, Esc close, the palette empty state and one palette action. Replaced their fixed widths with capped widths so they fit at 360, and localized the palette hint. Build **0 / 0**, tests **1057 / 1057**.
- **Secondary-window UIA audit and toolbar fixes; V9-97 slice (2026-12-15)**: added `tools/audit-windows-uia.ps1` and measured Health check (running + result), Deep cleanup at 4 widths, and the floating toolbar strip + expanded drawer in Light and Dark (all 0 unnamed focusables). Fixed left/right docked toolbars expanding to a blank 2×2 window (moved `VerticalDockShell` out of `CompactShell`) and the docked-tab hover flicker loop. Build **0 / 0**, tests **1057 / 1057**.
- **Settings sub-views and popup UIA audit; V9-97 slice (2026-12-15)**: added `tools/audit-surfaces-uia.ps1` and measured all 11 Settings sub-views, the Command Palette, the Help sheet and the About view in Light and Dark. All report 0 unnamed focusables and stay responsive. Added names for the Notifications, Privacy and Help lists and the Help sheet content. Build **0 / 0**, tests **1057 / 1057**.
- **Settings Cleanup freeze fixed; V9-97 audit started (2026-12-15)**: expanding Settings → Cleanup with a large quarantine manifest froze the UI because the Undo Center rendered every entry in a non-virtualized list. The Undo Center now shows the 20 most recent quarantine entries and reports the total in the summary. Added localized names to the Cleanup whitelist list and the Undo Center lists. Live probe: expands with `Responding=True` and 0 unnamed focusables. Build **0 / 0**, tests **1057 / 1057** (1 new).
- **Unnamed focusable controls fixed (V9-96, 2026-12-15)**: added localized `AutomationProperties.Name` values to unnamed focusable controls across 12 nav rail pages (page ScrollViewers, list containers, complex-content action buttons). `tools/audit-features-uia.ps1` reports **0 unnamed focusables** on all 16 pages in Light and Dark; `a11y-smoke` passed, build **0 / 0**, tests **1056 / 1056**.
- **Engineering baseline & Central Package Management (V9-87, 2026-12-14)**: enabled `Nullable`, `ImplicitUsings`, `TreatWarningsAsErrors`, `AnalysisLevel=latest`, `Deterministic`, and `ContinuousIntegrationBuild` (when `CI=true`) in `app/Directory.Build.props`, and moved all 10 NuGet package versions into `app/Directory.Packages.props` (`ManagePackageVersionsCentrally=true`). Build **0 / 0**, tests **1048 / 1048** (with `NO_PROXY=127.0.0.1,localhost`). Threading/blocking-call analyzers deferred because NuGet is unreachable in this environment to verify licence and version.

### Added
- **Agent skill files and v9.5 / v3 plan docs (V9-86a, 2026-12-14)**: installed `fpm-agent-operating-rules.md`, `fpm-coding-standards-dotnet.md`, `fpm-coding-standards-rust.md`, and `fpm-scripts-and-registry-safety.md` under `docs/readiness/skills/`, updated `AGENTS.md` to reference all project skills, and synced the v3 plan/slice/card files (`FPM_V9_00_START_HERE.md`, `FPM_V9_09_ARCHITECTURE_STANDARDS_GIT.md`, `V9-86a`…`V9-95`). No application code changed.

### Changed
- **A downloading row says how much it has (V9-82, 2026-12-14)**: with a length from the server, an unfinished row now reads "received of total" (`184.0 KB of 2.0 MB`) instead of printing only the file's size, so a download at 9 % can no longer look finished; a finished row still prints just its size, and a server that sent no length still gets "Unavailable (N so far)". Seen live on a rate-limited download in both themes. Two tests, suite **1046 / 1046**, build 0/0.

### Fixed
- **Resuming a download continues it instead of starting a second one (V9-82, 2026-12-14)**: pausing `slow.bin` and pressing Resume produced a second job, `slow (1).bin`, written beside the partial file, because a job added without a name starts with its **folder** as the engine destination and files its resume state under that key — `resume` then looked the state up by the resolved file name, found nothing and began again. `Job` now keeps the exact resume-state path it was given at add time, `resume` uses it, and a resume with no state is refused with a sentence instead of silently restarting. New test `a_paused_download_resumes_into_the_file_it_started` (2 MiB at `rate=64K`, pause, resume, then one item, the same id, the same name, no `r (1).bin`), Rust suite **4 / 4** + **11 / 11** unit, `fmt --check` and `clippy -D warnings` clean. Proven again through the page at `rate=8K`: `running 237,568` → `paused 352,256` → `running 622,080`, one row named `slow.bin`, Light and Dark. One observation is left unexplained rather than "fixed": a single run's first add reported a numbered name with a clean folder. A per-job resume key looked like the answer but changed nothing measurable (a second-link test passes with either key), so it was reverted.

### Added
- **Pause, resume and cancel run on a live row (V9-82, 2026-12-14)**: against a rate-limited loopback download, the row's own buttons were clicked in order and each one reached the engine: `Downloading` with a half-filled bar and Pause/Cancel, `Paused` with Resume/Cancel, back to `Downloading` after Resume, and the empty-state card after Cancel — captured in Light and Dark (`artifacts/v9-82/row-{running,paused,resumed,cancelled}-*.png`), with the engine's `state.json` agreeing at every step. Two engine behaviours recorded rather than hidden: a resumed download starts a **second** job (`slow (1).bin`) beside the paused file instead of continuing it, and a cancelled item leaves `list` entirely, so nothing remains to show the user what they cancelled. The row also prints the file's total size while downloading, not the bytes received, and no speed — the contract's `progress` events are not consumed yet.
- **The Downloads page can add a link (V9-82, 2026-12-14)**: the header's secondary action opens an add panel — link, save folder (`Downloads\FPM` by default), a `Choose folder…` shell dialog and Add — and its result is shown in the panel itself: "Queued." or the engine's own refusal, in which case the queue is left untouched and the link stays in the box. The save folder is created first, and a folder that cannot be created gets its own sentence rather than a stack trace. Proven through UI Automation against the real engine: the panel was opened, the link typed, Add pressed, and the resulting row plus `state.json` (`done`, 2,097,152 bytes) came from `fpm-downloads.exe`. Building it exposed four real defects, all fixed: `SubPageHeader` registered its command properties with the *default value's* type — `string` — so the primary and secondary buttons were hidden on **every** in-app page (App updates had lost its `Check` button too); a `DataTemplate` does not resolve `{loc:T}`'s `DynamicResource`, so the row's Pause/Resume buttons printed `System.Windows.ResourceReferenceExpression`; list rows did not stretch, clipping their size label; and the engine named a download after its folder (`FPM`) when `add` carried no name, now `null` with a Rust test. Add and Refresh are disabled while a pipe call is in flight, so a click during the engine's cold start is no longer dropped. Suite **1044 / 1044**, build 0/0, `lint-xaml` 0, `lint-i18n` 81 files / 1,081 keys / 0 literals, `contrast-check` OK, `repo-audit` 0 errors, Rust 3 / 3 with `fmt` and `clippy -D warnings` clean. Proven to completion: the row from the loopback lab server shows **`Done` / `2.0 MB`** with a full progress bar in Light and Dark at 360/460/640/1280, matching the engine's own `state.json` (`done`, 2,097,152 bytes). Two things recorded, not hidden: an engine that cannot reach its server keeps retrying (`running`, 0 bytes) instead of failing with a code, and at 360 the shared header squeezes `Downloads` into a mid-word break.
- **The Downloads page (V9-82, 2026-12-14)**: a new rail entry and in-app page with its own header, breadcrumb and Pop-out window. It starts the download engine through the supervisor, reads the queue with the contract's `list`, and — this is the point — never confuses "the engine is not running" with "nothing is queued": a missing engine, a refused handshake, a protocol mismatch and a silent engine each show their own sentence, while a working engine with an empty queue shows the empty-state card. Rows carry the file name, folder, state, size and a progress bar that is hidden when the server never sent a length, with Pause/Resume/Cancel shown only where the state allows them. Captured with the real release `fpm-downloads.exe` running at 360/460/640/1280 in Light and Dark: the page read the engine's queue (`Queue read at 12:12`) rather than reporting it unavailable. Two guard tests the repo already had caught the missing registrations (the tray route catalog and the help sheet topic) and both were added. 14 new tests, suite **1041 / 1041**, build 0/0, XAML lint 0 literals, i18n 81 files / 1,071 keys / 0 literals. Looking at the first capture found a real defect: an empty `ListBox` painted a white slab over the empty-state card, glaring in Dark, so the list is now hidden until it has a row.
- **The download queue can be driven: add, pause, resume and cancel (V9-82, 2026-12-14)**: `DownloadsClient` now sends the contract's other four commands as wire-exact JSON (`{"type":"add",…}` with only the fields supplied, `{"type":"pause","id":…}` and its siblings) and reads the `added`/`state` answers while skipping progress for other downloads. `DownloadsRequest` refuses what the engine would refuse anyway — an `ftp:`, `file:` or relative/control-bearing address, a relative save folder, an empty id — before anything reaches the pipe, which is the contract's "client validates, sidecar re-checks". Resume data is kept on pause and deleted on cancel by the engine, so the page can offer both honestly. 14 new tests (24 with the list client), suite **1027 / 1027**, build 0/0, `repo-audit` 0 errors. No page yet.
- **The Downloads page's data source: the queue as the engine reports it (V9-82, 2026-12-14)**: `DownloadsClient.ListAsync` sends the contract's `list` command over a handshaken session and waits up to 10 s, skipping the `progress`/`state`/`completed` events that arrive in between; an `error` answer or a closed pipe comes back as a sentence with an empty list, never as an invented row. `DownloadItem` reads `fpm-dl-ipc`'s camelCase fields exactly, falls back from a missing name to the URL's file name, and reports a missing length as "Unavailable (N so far)" instead of drawing 0 % for a download that is nearly done; unknown kinds and states are shown as unknown rather than guessed. 10 new tests, suite **1013 / 1013**, build 0/0, `repo-audit` 0 errors. The page itself — XAML, navigation, captures — is the next step; nothing is wired to the UI yet.
- **FPM now starts, handshakes and restarts the download engine (V9-81, 2026-12-14)**: `DownloadsSidecarSupervisor` finds `fpm-downloads.exe` beside FPM (a portable copy without it says "not in the application folder — reinstall FPM"), starts it without a window, waits up to 10 s for an `ipc.json` whose pid is actually alive (a crash leaves the file behind and its pipe would point at nobody), refuses an engine built against another protocol with "different versions — update FPM" and never retries it silently, then runs the contract's `hello` → `init` → `ready` inside 5 s. A run that dies is restarted at 1, 2, 4, 8, 16 s, never more than every 30 s, and after five in a row it stops with a sentence instead of respawning forever; a run that stayed up a minute is forgiven. Stopping sends the contract's `shutdown` and only kills after three seconds. 37 new tests — including two that speak the handshake over a real Windows named pipe — suite **1003 / 1003**, build 0/0, `repo-audit` 0 errors. Also fixed: the sidecar's end-to-end test derived both spawned engines' pipe names from `USERPROFILE`, so in parallel one lost the name and exited 0 without a discovery file (now **3 / 3 in parallel**), and its fake token tripped the audit's secret pattern. `fpm-downloads.exe` is not copied by the installer and no page calls the supervisor yet.
- **`fpm-downloads.exe` runs a real download end to end (V9-81, 2026-12-13)**: the sidecar binary is in `rust/crates/sidecar` — it publishes `ipc.json` (pipe, 32-byte random token, pid, protocol), leaves quietly when another sidecar owns the pipe, serves the contract's nine commands and its events, keeps resume states in its own folder, and exits 0 on `shutdown` or after 60 s idle and 3 when the client speaks another protocol. It drives `mdm-engine` for `add`/`pause`/`resume`/`cancel`, coalesces progress to one message per download per 500 ms, hashes each finished file and writes the Mark of the Web before it announces `completed`, and strips every address out of a failure message. Proven against the loopback lab server: a spawned sidecar downloaded 256 KiB whose bytes, SHA-256 and `Zone.Identifier` (`ZoneId=3`) all check out, `list` reported it `done`, and `shutdown` exited 0 with `ipc.json` removed. 13 tests. Torrent, video and gallery kinds are refused with the reason — this engine handles http and https only — and nothing in the app starts the sidecar yet.

- **The download engine's pipe and handshake exist (V9-81, 2026-12-13)**: `rust/crates/pipe` (`fpm-dl-pipe`) binds `\.\pipepm-downloads-<sid-hash>` with a single claimed instance, reads and writes the contract's one-JSON-object-per-line messages under the 1 MiB cap, and runs `hello` -> `init` -> `ready` with the 5 s timeout, a constant-time token check and exit code 3 on a protocol mismatch. Twelve tests drive real named pipes. They caught two real bugs: `to_line` already ends with a newline and the handshake added a second one, which the client read as an empty answer and hung up (fixed by a message send path that does not re-terminate), and a refused client was left waiting forever instead of seeing the connection close. One security deviation, recorded in `docs/dev/DOWNLOADS_IPC.md`: the safe Tokio API gives the pipe the process default DACL (user, SYSTEM, Administrators) rather than a user-only protected one, which needs `unsafe`; the `ipc.json` token still gates every command. `fpm-dl.exe` itself and the C# supervisor do not exist yet.

- **FPM can now find the download engine and knows when to restart it (V9-81, 2026-12-13)**: `DownloadsDiscovery` reads the engine's `ipc.json` (pipe, token, pid, protocol) and refuses anything unusable — a missing file simply means "not running", an empty token or pipe is rejected, and a protocol from another FPM is reported rather than retried (the reader also survives a `"pid":"1"` file, because `JsonElement.TryGetInt32` throws on a non-number kind, a bug the tests caught). `SidecarRestartPolicy` restarts at 1 s, 2 s, 4 s, 8 s, 16 s then at most every 30 s, gives up after five attempts instead of respawn-looping, and forgives the history after 60 s of healthy uptime. 31 new tests, suite **966 / 966**, build 0/0. Neither piece is wired to a process or a pipe yet: `fpm-dl.exe` does not exist.
- **The download engine's own test suite runs, offline, against a vendored lab server (V9-81, 2026-12-13)**: `rust/crates/labserver` (23 files, 11,175 lines, plus the three test pages `pages.rs` embeds) and the engine's fixtures and integration tests came in with it, and its nine dev-dependencies were flattened the same way. `cargo test -p mdm-engine` → **629 passed, 0 failed** across 27 targets, every one driving the loopback lab server — resume, redirects, range errors, dropped connections, rate limits included, with no Internet and no real downloads. The first run found a **real defect** in the vendored code: `header_for` built the `Cookie` header with `HeaderValue::from_str`, which is visible-ASCII only, so a UTF-8 cookie value the jar had accepted was silently dropped — exactly what its own test and comment require. Fixed with `from_bytes` and recorded as a local change; nothing was skipped or weakened. CI and the installer now run the whole workspace's tests again (the remaining exclusions are lint posture only).
- **The download engine is vendored and compiles (V9-81, 2026-12-13)**: `rust/crates/engine` is Mister Download Manager's engine at commit `0c453708` — 40 files, 29,635 lines, GPL-3.0-or-later like FPM, annotated with an SPDX line and recorded in `rust/UPSTREAM.md` with every local change. `craft-atomic` was replaced by FPM's own `fpm-dl-atomic`, the `workspace = true` versions were flattened to the exact versions upstream's table names, and the browser-emulation feature stays off. `cargo check -p mdm-engine` **finishes clean** against a 270-package graph (`Cargo.lock` 320 entries) that builds aws-lc-sys, rustls, reqwest, tokio, hickory-resolver, suppaftp and windows-sys on this PC. FPM's own gates stay green: 73/73 Rust tests, clippy `-D warnings`, fmt, and the installer's Rust stage now checks the vendored crate and tests the rest. **Not done:** the engine's unit tests need the lab server and its dev-dependencies (78 compile errors today), and nothing runs the engine yet.
- **Licence gate for everything the download engine brings (V9-81, 2026-12-13)**: `docs/legal/DOWNLOADS_DEPENDENCIES.md` checks the engine's **53** direct dependencies before a line is vendored — versions from the pinned upstream `Cargo.lock`, licences from each crate's published metadata. All 53 resolved, none proprietary, none conflicting with GPL-3.0-or-later. Two real findings: Mozilla's root-certificate data (`webpki-root-certs`, `webpki-roots`) is **CDLA-Permissive-2.0**, which was missing from `rust/deny.toml` and would have failed the licence check (now allowed, with the reason beside it), and `brotli-decompressor` declares `BSD-3-Clause/MIT`, which is not valid SPDX and needs a `clarify` entry that cannot be written without running the tool. The C build `rquickjs` brings QuickJS, whose licence was read from source: MIT, Fabrice Bellard and Charlie Gordon.
- **Atomic write for the download engine, without the git dependency (V9-81, 2026-12-13)**: `rust/crates/atomic` (`fpm-dl-atomic`, no dependencies) replaces upstream's `craft-atomic`, which comes from a git repository the licence check excluded and `deny.toml` denies — upstream uses exactly seven items from it, at seven call sites. `atomic_write` puts the bytes in a sibling temporary file and renames it over the target, so a reader never sees half a file, and `retry_rename` retries for about 2.4 s because on Windows an antivirus scanner briefly locks a freshly written file and the rename would otherwise fail. Upstream's private-DACL option is not reproduced (this workspace forbids `unsafe`); FPM's data folders carry the user-only ACL instead. 9 tests; Rust suite **73 / 73**, clippy `-D warnings` clean.
- **The download engine re-checks every command it is given (V9-81, 2026-12-13)**: `check_url` accepts only `http`, `https` and `magnet` (a `file:`, `ftp:`, `data:` or protocol-relative URL, a raw newline or a value over 8 KiB answers `bad-url`); `check_dir` requires an absolute folder with no `..`, and proves it is writable with a create-and-remove probe instead of trusting the folder's attributes (`bad-path` otherwise); `check_checksum` requires exactly 64 hex digits, with or without a `sha256:` prefix (`bad-checksum` otherwise). A pipe client with the right token is still not trusted with a path or a URL. 11 tests; Rust suite **64 / 64**, clippy `-D warnings` clean.
- **Versioned queue file for the download engine (V9-81, 2026-12-13)**: `rust/crates/store` (`fpm-dl-store`) writes the sidecar's `state.json` with the rules every FPM store follows after V9-74 — `schemaVersion`, an atomic write, version 0 (a bare array) read and upgraded, a file from a **newer** FPM read but refused a write with its bytes left untouched, and a corrupt file copied to `state.json.corrupt.bak` instead of being wiped. Its items are the same `DownloadItem` struct the `list` command answers with, so the file and the protocol cannot drift. 10 tests; Rust suite **53 / 53**, clippy `-D warnings` clean. Resume data is not stored yet — its shape waits on the engine.
- **Mark of the Web for finished downloads (V9-81, 2026-12-13)**: `rust/crates/motw` (`fpm-dl-motw`, no dependencies) writes the `Zone.Identifier` stream Windows would have written had a browser saved the file — `ZoneId=3` plus the source URL — so Explorer offers **Unblock**, Office opens it in `Protected View` and `SmartScreen` judges it. It writes into the file's own NTFS stream, so the downloaded bytes and their SHA-256 never change. Only `http`, `https` and `magnet` URLs are recorded; empty, over-long, control-bearing URLs and relative or `..`-bearing paths are refused. 14 tests; Rust suite **43 / 43** with clippy `-D warnings` clean. Proven against a test-written file only — no engine exists yet to complete a real download.
- **Download sidecar protocol layer (V9-81, 2026-12-13)**: `rust/crates/ipc` (`fpm-dl-ipc`) implements the IPC contract written in V9-80 — the eight client commands, the eleven sidecar messages, `DownloadKind`, `DownloadState`, the contract's closed list of **13** error codes, `DownloadItem`, and the `ipc.json` discovery file with an atomic write, a constant-time token check and a protocol number that is reported rather than retried. Unknown properties are ignored and an unknown `type` is answered as `error/unknown-type` instead of closing the pipe; `total` is omitted when the server sent no length so the UI can say "size unknown". 20 tests check the JSON as wire text (property names, omitted fields, code spellings); suite 29/29 Rust with clippy `-D warnings` clean. The engine itself is still not vendored.
- **Rust workspace, pinned toolchain and CI stage (V9-49b, 2026-12-13)**: all Rust code now lives under `rust/` — one workspace (`Cargo.toml`, committed `Cargo.lock`, edition 2024, `rust-version` 1.98, GPL-3.0-or-later) whose first member is FPM's own `fpm-dl-framing` crate (the line framer and token matcher for the Downloads IPC contract, 9 tests, no third-party dependencies). `rust/rust-toolchain.toml` pins 1.100.0 with rustfmt and clippy, `rust/deny.toml` records the licence allow-list, `build-installer.ps1` gained a Rust stage that stops with a clear message when `cargo` is absent, and CI gained a `rust` job (format, clippy `-D warnings`, tests) with its action pinned by commit SHA. `cargo fmt --check`, clippy and **9 / 9** tests pass locally; `cargo deny` and `cargo audit` are not installed on this PC and were **not** run (AR-48).
- **Downloads licence and IPC groundwork (V9-80, 2026-12-11)**: `docs/legal/MDM_LICENCE_CHECK.md` records that Mister Download Manager is GPL-3.0-or-later (workspace field, all 20 crates inherit it), which crates FPM would vendor and which it will not (the egui app and every icon set, the `craft-libs` git dependencies, the CLI and MCP crates). `docs/legal/DOWNLOADS_TOOLS.md` decides that FPM **bundles no ffmpeg, yt-dlp or gallery-dl** and uses the user's copies, with the licence facts behind that choice. `docs/dev/DOWNLOADS_IPC.md` is the sidecar contract: a same-user named pipe, token handshake, 1 MiB line cap, closed command and error lists, 500 ms progress coalescing and a versioned state file. Nothing was copied or built.

### Changed
- **The installer now ships the download engine (V9-81, 2026-12-14)**: `build-installer.ps1` copies the release `fpm-downloads.exe` (15.4 MB) beside `FPM.exe` in the publish folder, which is the one place the supervisor looks; the step fails loudly if the Rust stage reported success but the binary is missing. The setup (56.4 MB) and portable zip (79.5 MB) both carry it, and `THIRD_PARTY_NOTICES.md` now says the sidecar is FPM's own GPL-3.0-or-later binary. SBOM components are unchanged at 21 because the generator reads NuGet assets only, so the Rust crates are covered by the notices table, not by the SBOM.
- **Release pipeline hardened (V9-26, 2026-12-11)**: every action in `release.yml` is pinned to a full commit SHA (checkout v7.0.1, setup-dotnet v6.1.0, attest-build-provenance v3.0.0), the job asks only for `contents: write` plus the two permissions the attestation needs, checkout no longer persists credentials, and the setup exe and portable zip get a build-provenance attestation. A new `draft` input lets the owner run the whole pipeline into a **draft** release without publishing. The README gained an **Unsigned installer** section with the exact hash checks and what SmartScreen shows.
- **GitHub presentation (V9-27, 2026-12-11)**: the `.NET 8` badge is now `.NET 10`, all 37 README links resolve, and `docs/images/social-preview.png` (1280×640) is composed from FPM's own emblem by `tools/make-social-preview.ps1` for the owner to upload.

### Added
- **Settings → Rules page (V9-05, 2026-12-11)**: the shipped rules are listed by scope with their condition, an Enabled toggle, an editable threshold for single-number rules, `Test now` and `Reset to shipped values`. `Test now` runs one real measurement pass — memory, system-drive free space, enabled startup entries, battery and a process scan whose signature check uses `WinVerifyTrust` — and reports, per rule, the status, the evidence and every fact it could **not** measure. Overrides round-trip through `rules/overrides.json` and a file from a newer FPM is never overwritten. 12 new tests; screenshot in `docs/images/rules-light-1280.png`.
- **Settings file versioning (V9-74, 2026-12-11)**: `settings.json` now carries `schemaVersion` and is upgraded forward-only — the original is copied to `settings.json.v<old>.bak` first, a failed upgrade restores the original bytes, and a file written by a newer FPM is never rewritten (defaults are used and `LoadNotice` says why). `Core/Persistence/SchemaMigrations` holds the shared reader/upgrader; 12 new tests cover legacy, newer, corrupt and failed-migration cases. The same envelope now covers the cleanup history, the startup journal, the debloat run records and the quarantine manifest: a 1.0 bare array is read as version 0, and a file written by a newer FPM is left untouched instead of being overwritten (the journals refuse to write, the quarantine manifest refuses to load, newer debloat records are skipped and counted, newer rule overrides are ignored with a warning). 25 tests in total.
- **SPDX headers and governance (V9-76, 2026-12-11)**: `// SPDX-License-Identifier: GPL-3.0-or-later` on all 587 tracked C# sources (generated files skipped), `tools/repo-audit.py` reports any file missing it, and the pre-v9 duplicate issue forms were merged into the supplied ones and removed, leaving exactly five templates.
- **Elevated helper threat model and a testable domain validator (V9-73, 2026-12-11)**: `docs/dev/HELPER_THREAT_MODEL.md` now records, from the code, how the helper is protected — a protected DACL that grants only the signed-in user's SID, a Medium no-write-up label, one server instance, a closed command set with a refusing default, fixed cleanup roots, reparse-point refusal, an 8 192-byte request cap and 3–30 minute timeouts. The one client-supplied string, the blocked host name, moved into `Core/HostsDomainValidator` so it can be tested: `HelperThreatModelTests` refuses 19 injection shapes (paths, `..`, wildcards, scheme, port, IP literal, whitespace, backslash, over-long labels) and covers the 100-domain cap. **AR-43 stays open** with the reason: there is no nonce and no client-image check, so a same-user process could win the connection race; the impact is bounded by the closed command set. Suite **893 / 893**.
- **Declarative rule engine (V9-04, 2026-12-11)**: `PCManager.Core.Rules` adds typed facts, a condition tree (`all` / `any`), pure condition matching with hysteresis, a stateful engine that honours a continuous-hold window and per-rule cooldowns, a strict loader that mirrors `rules.schema.json` (unknown properties, unknown fact names and id typos are rejected), and an override applier that ignores a bad entry **and says why**. Outcomes carry facts, status and advice only — a rule cannot widen a SafetyGuard limit. The shipped `starter.rules.json` is validated against the eight facts FPM actually measures, and 11 new tests cover hold, cooldown, hysteresis, missing facts, disabled rules and overrides (suite **867 / 867**). The Rules page and the runtime consumers land in V9-05.

### Changed
- **"Circle to Act" is now "Capture & Act" (V9-02, 2026-12-11)**: the label changed in the AI Toolbox tile, its window title, the Home status line, the command palette entry, the shortcut card text, both `Strings.resx` values, the Settings search keywords, the README and the popup spec — the internal identifiers (`CircleToAct` settings property, tool id, Icon3D key) stay as they are so existing `settings.json` files keep working. The Toolbox "Quick web links" row no longer names third-party brands in FPM's voice. A label audit over the product found no Copilot, no Edge Quick Links and no marketing sentences; every remaining audit hit is a component name FPM must reference (Microsoft Store, Defender, PC Manager coexistence, Learn links). Build 0/0, 856/856 tests, i18n 1,053 keys / 0 literals.
- **Android package-list attribution corrected (V9-03, 2026-12-11)**: UAD declares the bare SPDX id `GPL-3.0` and grants no "or later", so the reading is GPL-3.0-only; the earlier notes wrongly called the two licences compatible and named the wrong upstream repo. The shipped list is now evidenced exactly (2,400 entries, 0.81 MB, JSON-equal to upstream `11f27c6` / `uad_gui` 0.5.1) and ships with `app/src/Core/Assets/android/UAD_NOTICE.txt`. The owner's decision is to ask upstream and keep the data gated meanwhile: Android debloat stays off by default, hidden until enabled and experimental, and no new UAD-derived data is added until the answer lands. The list downloader in `PackageListProvider` uses a network path outside the L26 allow-list and is recorded as an open defect.
- **Owner artwork and provenance (V9-01, 2026-12-11)**: the author badge promised by `ASSET_PROVENANCE.md` did not exist; it is now a 320×180 PNG (35 KB) derived from the owner's logo at `app/src/PCManager/Assets/Brand/author-logo.png` and `docs/branding/author-logo.png`, and the provenance row records the source and the resize. Font and sound rows were filled from the tree (system fonts only, no bundled files).
- **Retargeted to .NET 10 LTS (V9-49, 2026-12-11)**: .NET 8 left support on 2026-11-10, so all six projects now target `net10.0` / `net10.0-windows` and both `global.json` files pin SDK **10.0.405**. Packages were moved to the versions `dotnet list package --outdated` reported (the `Microsoft.Extensions.*`, `System.Management`, `System.ServiceProcess.ServiceController`, `System.Diagnostics.EventLog` and `System.Drawing.Common` 8.0.x pins existed only for the net8 build), and the explicit `System.Text.Json` references were removed because it is part of the shared framework. CI, the release workflow and CodeQL pin `dotnet-version: 10.0.x`. Gates on .NET 10: build **0/0**, **856 / 856** tests, strict XAML lint 0 literals, contrast OK both themes, i18n 79 files / 1,053 keys / 0 literals, IconGen 113 / 213, repo audit 0 errors; installer exit 0 (setup 52.3 MB, portable 73.4 MB, 21-component SBOM).

### Fixed
- **`SHA256SUMS.txt` could not be checked outside Windows (2026-12-11)**: the installer build wrote the checksum file with `Set-Content`, i.e. CRLF line endings, so `sha256sum -c` on WSL or Linux reported `No such file or directory` for every entry even though the hashes were right. It is now written with LF; the rebuilt `installer-output\` verifies all three artifacts (`FPM-Setup-1.0.0.exe`, `FPM-portable-1.0.0.zip`, `sbom.cdx.json`) with `sha256sum -c`.
- **Flaky Boost settlement test (2026-12-11)**: `CompletedResultReturnsToIdleAfterSettlement` waited a fixed 400 ms for a 120 ms settle timer and failed once while `build-installer.ps1` ran the suite under load. It now waits for the phase with a 5 s bound and asserts the same outcome.
- **Elevated helper would have vanished from the .NET 10 build**: `PCManager.csproj` copied the helper from a hard-coded `net8.0-windows` folder, so the app would have shipped without `FPM.Helper.exe` and every elevated cleanup action would have failed. The glob now uses `$(TargetFramework)`.
- **Signature reading rewritten for current .NET (V9-49)**: `X509Certificate.CreateFromSignedFile` is obsolete and `X509CertificateLoader` cannot read Authenticode content, so `AppSignatureService` and the ADB signature verifier now read the signer through `CryptQueryObject` (`Services/Interop/NativeMethods.cs`, `AuthenticodeSigner.cs`) and load the certificate DER with `X509CertificateLoader`. No warning suppression was added; the test that reads a real signed Windows binary passes.

## [1.0.0] - 2026-12-10

### Added
- **Tips catalog and Tips window (HM-01, 2026-12-10)**: Home now rotates **twelve** local tips (`Core/Models/HomeTips.cs`) instead of three, and every tip's link stays inside FPM — the Tips window or the page it is about. The old first tip opened a `support.microsoft.com` page, which is gone. Closing the tip card now persists (`ShowHomeTips`) and Settings → General has a **Show tips on Home** switch; the new **FPM - Tips** window (portrait 560×760) is reachable from the tray window list and an **Open Tips window** palette entry. `HomeTipsTests` **6 / 6**, full suite **838 / 838**, build 0/0, strict XAML lint 0/0, i18n 79 files / 1,049 keys / 0 literals; live `--tray-smoke` logged `window 'Tips' open=True` alongside every other route. The window has its own route too — a **Tips** Jump List task and `--tips` flag — and was captured in Light and Dark (`artifacts/tips-light.png`, `artifacts/tips-dark.png`); the Settings switch was clicked live and `ShowHomeTips` flipped in `settings.json`. The same pass fixed the 64 DIP rail, where an automatic vertical scrollbar squeezed the 11 px labels into mid-word breaks (`Protectio n`): the rail bar is now hidden and item padding is zero, so every label but `Troubleshoot` stays on one line.

- **HM-07 coexistence notice.** Home now shows a dismissible card when Microsoft PC Manager is positively detected — its `MSPCManager` Uninstall key, an Uninstall entry naming both "Microsoft" and "PC Manager", or one of its shipped processes — and stays hidden when a registry read fails, so it never guesses. The notice is read-only: FPM still never touches their files, services or settings. Recogniser covered by 18 cases; suite **856 / 856**.

### Changed
- **Installer shape and package targets (2026-12-10)**: the setup now carries FPM-original wizard art (`installer\wizard-large.bmp` 164×314 and `wizard-small.bmp` 55×55, generated from the emblem — no Microsoft asset), and `installer.iss` points its publisher, support and update URLs at the real repository (`github.com/farmanullah1/FPM`) instead of the old `Farmanullah-PC-Manager` name. `System.Management`, `System.ServiceProcess.ServiceController`, `System.Diagnostics.EventLog`, `System.CodeDom` and `Microsoft.Extensions.DependencyInjection(.Abstractions)` are pinned to their **8.0.x** lines, so the plan's plain `dotnet build` command reports **0 warnings / 0 errors** without any suppression flags (it previously printed six "doesn't support net8.0-windows" warnings). The resolved graph is now **22** packages and `THIRD_PARTY_NOTICES.md` matches it exactly; the rebuilt installer exits 0 with 0 warnings and ISCC "Successful compile".
- **Plan compliance pass (2026-12-10)**: the rail is now the plan's **64 DIP with an 11 px label** (it had drifted to 68 DIP / 9.5 px), verified with fresh 360/460/640 captures in both themes where every label stays on one line; `AiToolWindow` and `OnboardingWindow` now derive from `FpmWindow`, so every captioned window shares the DWM chrome, theme frame and system menu (L14); and the README was rebuilt to the plan's §18 order — table of contents, grouped Features, hero Light/Dark pair, 3-column gallery, hash verification, all-users/only-me choice, portable and uninstall steps, Quick start, Roadmap, FAQ, Acknowledgements and Disclaimer — with the captures that do not exist listed as missing instead of mocked. Build 0/0, **832 / 832** tests, strict XAML lint 0/0, contrast OK both themes.

### Fixed
- **Image resize, OCR and every `System.Drawing` path (2026-12-10)**: `System.Drawing.Common` had been bumped to **11.0.0**, which only ships `net10`/`net11`/`win` assets, so a `net8.0-windows` project silently fell back to the package's `netstandard2.0` stub and threw `PlatformNotSupportedException` — the built app's image resize and Windows OCR could not run, and the two `AiToolTests` that exercised them failed on every build. The reference is pinned to **8.0.7**, the last line with a real `net8.0` asset; the full suite is now **832 / 832** green (previously 830 / 832) and `THIRD_PARTY_NOTICES.md` lists the restored graph, including the new transitive `Microsoft.Win32.SystemEvents` 8.0.0.

### Release
- **Release pipeline (V8-23, 2026-12-10)**: `.github/workflows/release.yml` turns a `v*.*.*` tag into a published release — it checks the tag against `app/Directory.Build.props`, installs Inno Setup, runs `build-installer.ps1 -Portable` (build, tests, publish, installer, portable zip, SBOM, checksums), fails if any of the four artifacts is missing, extracts the version's `CHANGELOG.md` section into the release notes with install, hash-verification, SmartScreen and requirements lines, and uploads `FPM-Setup-<v>.exe`, `FPM-portable-<v>.zip`, `SHA256SUMS.txt` and `sbom.cdx.json`. The tag, the push and the published release still need the owner's explicit go-ahead; nothing was pushed. The locally built 1.0.0 setup was then round-tripped per-user: silent install **exit 0** with the `FPM` / `1.0.0` uninstall entry, the app starting and closing through `--exit`, and silent uninstall **exit 0** leaving neither folder nor registry key. The upgrade path was checked the same way: the 3.23.3.0 setup from `publish/installer/` was installed per user, `LargeFileThresholdBytes` was changed, 1.0.0 installed over it (exit 0, exactly one uninstall entry now at `FPM` / `1.0.0`), and the changed setting plus the theme survived both the upgrade and a launch cycle.

### Docs
- **Carried sweep audit (V8-21c9d, 2026-12-10)**: the last "still valid" v8_02 rows were checked against the code instead of being re-implemented, and each is already in place — the six-project assembly split; the AUMID identity in `AppInfo`, the installer shortcuts and two tests; every §6.3 surface routed (16 pages / 11 feature windows); the debloat journal, presets and run timeline; and the Android layer (ADB parsing, UAD list loading, backup models, denylist). No product code changed. Still open, unchanged: a live debloat apply, Android device actions, and CPU temperature pending D-043.

### Security
- **Software bill of materials (V8-21d, 2026-12-10)**: `tools/generate-sbom.ps1` writes a CycloneDX 1.5 SBOM for the whole solution by reading the restored `obj/project.assets.json` of all six projects, so it lists the packages MSBuild actually resolved — declared and transitive — with each package's `pkg:nuget` purl and SHA-512 content hash. The generator is first-party and pinned: no tool is downloaded, which is what kept AR-42 open. Output is reproducible (sorted components, serial number derived from the component list, no timestamp), the CI build job regenerates and uploads it, `build-installer.ps1` writes it into `installer-output\` before the checksum step (so `SHA256SUMS.txt` covers it), and the README lists it among the release artifacts. This run: **23 components** from 6 restored projects, byte-identical on a second run.

### Docs
- **README v2 accuracy pass (V8-22, 2026-12-10)**: the README no longer points at the old `installer/` folder (the script is `installer.iss` at the root), no longer calls the installer "work in progress" (silent install, upgrade and silent uninstall are verified), and describes portable mode as it actually works (`portable.flag`/`--portable` → `.\Data`, with an honest fallback when unwritable). Every relative link in the README resolves on disk and the repository URL is the same in the README, About page and feedback catalog. Screenshots remain real captures; no mockups. The prepared GitHub description/topics command stays deferred because it changes external repo metadata.
- **Supply-chain checks (V8-21d, partial, 2026-12-10)**: `dotnet list package --vulnerable --include-transitive` reports **no vulnerable packages** in any of the six projects, and a new `.github/workflows/codeql.yml` runs CodeQL with the `security-extended` query pack on push, pull request and a weekly schedule (no analysis exists until something is pushed). `THIRD_PARTY_NOTICES.md` now lists the resolved declared and transitive packages (23 rows) instead of the stale 2026-11-27 versions. **Still open:** SBOM generator, gitleaks history scan, helper replay test against a live elevated pipe, and the owner-gated VM/installer matrix.
- **Resource alerts (V8-21c9c, 2026-12-10)**: a background monitor samples memory and battery once a minute and raises a tray alert when the battery drops to **20 %** while unplugged or memory reaches **90 %**, at most once per alert per **30 minutes**. Settings → Notifications gains a **Resource alerts** switch (on by default), and the existing quiet-hours/full-screen policy silences these like any other alert. `ResourceAlertTests` **9 / 9**, full suite **830 / 832** (2 pre-existing `AiToolTests` `PlatformNotSupportedException`), Debug and Release builds 0/0, strict XAML lint 0/0. Live `--dev`: the monitor starts with the shell and stays quiet while both readings are in range. **Not checked:** a real balloon for either threshold, the live Settings toggle and quiet-mode suppression.
- **Battery report tool (V8-21c9b, 2026-12-10)**: Toolbox → System gains **Battery report**, which runs Windows' own `powercfg /batteryreport` into the FPM data folder and opens the HTML report. A PC without a battery gets an honest *No battery detected* instead of an empty document, and a failing `powercfg` reports its own error. `BatteryReportToolTests` **2 / 2**, full suite **821 / 823** (2 pre-existing `AiToolTests` `PlatformNotSupportedException`), Debug and Release builds 0/0, strict XAML lint 0/0, i18n 78 / 1,046 / 0, contrast OK, IconGen 113/213. Live: the `powercfg` command exits 0 and writes a real report. **Not checked:** launching the card from the live Toolbox window.
- **Global hotkey (V8-21c9a, 2026-12-10)**: one system-wide shortcut, **Ctrl+Alt+Shift+H**, opens the Health check window even when FPM sits in the tray. `GlobalHotkeyService` registers the chord on the shell window with `WM_HOTKEY`/`MOD_NOREPEAT` through an injectable `IHotkeyRegistration` seam, reports an honest *Unavailable* when another app already owns the chord, and releases it on exit. Settings → General gains a **Global shortcut** card with a live toggle (no restart), and the setting round-trips through settings export/import. Debug and Release builds 0/0, `GlobalHotkeyTests` **8 / 8**, full suite **819 / 821** (2 pre-existing `AiToolTests` `PlatformNotSupportedException`), XAML lint **0 / 0** (strict), i18n 78 files / 1,046 keys / 0 literals, contrast OK both themes, IconGen 113/213. Live: a `--dev` instance registered the chord and an injected Ctrl+Alt+Shift+H opened the Health check window. **Not checked:** live toggle off/on, a real conflict with another app, toolbar-only mode and a capture of the new card.
- **HomeView token pass and zero-literal XAML gate (V8-21c8, 2026-12-10)**: `Views/HomeView.xaml` (53 → 0) now consumes spacing tokens for every margin, padding, corner radius and gap, using new shared `Thickness.None` / `Thickness.Bottom.2` / `Radius.HairlineHalf` / `Radius.Control` tokens plus a `Home.*` group in `Styles/Spacing.xaml` that keeps the compact bento rhythm in one place. `tools/xaml-lint-baseline.json` is now empty and CI runs `tools/lint-xaml.ps1 -Strict`, so any new literal spacing or colour value fails the build instead of ratcheting. Debug and Release builds 0/0, 811 / 813 tests (2 pre-existing `AiToolTests` `PlatformNotSupportedException`), i18n 78 files / 1,043 keys / 0 literals, contrast OK both themes, IconGen 113/213. Live: an earlier attempt to express the 2×2 card gap as a `Space.1` double in a `RowDefinition.Height` crashed Home prewarm (`XamlParseException: '4' is not a valid value for property 'Height'`) and was replaced with thickness tokens; the final build prewarms Home with no XAML errors and the rendered Home page keeps every card, gap and chip in place.
- **Deep uninstall context menus and XAML lint reduction (V8-21c7, 2026-12-09)**: added localized `ContextMenu` actions on `DeepUninstallView.xaml` rows (Desktop apps: Details, Scan leftovers, Uninstall; Store/MSIX apps: Uninstall) and eliminated all XAML spacing/colour literals from `Views/CleanupCenterView.xaml` (41 → 0) and `Views/ProtectionView.xaml` (52 → 0), ratcheting `tools/xaml-lint-baseline.json` down to **53 / 1 file** (`HomeView.xaml` only). Debug and Release builds 0/0, 808 / 813 tests in sandboxed run (3 pre-existing fails + 2 sandbox-restricted registry tests), i18n 78 files / 1,043 keys / 0 literals, contrast OK, IconGen 113/213.
- **Local app usage tracker and XAML lint reduction (V8-21c6, 2026-12-09)**: added `IAppUsageTracker` (`LocalAppUsageTracker` persisted in `app-usage.json`) and wired it into `DeepUninstallViewModel` so Deep uninstall observes running non-system processes during scans, enables `Last used` sorting and the `Rarely used` filter (30+ days unseen without inventing dates for unobserved apps), and eliminated all XAML spacing/colour literals from `Styles/Controls.xaml` (24 → 0) and `Views/StorageView.xaml` (30 → 0), ratcheting `tools/xaml-lint-baseline.json` down to **146 / 3 files**. Debug and Release builds 0/0, 2 new `AppUsageTrackerTests` pass (808 / 813 total in sandboxed test run: 3 pre-existing fails + 2 sandbox-restricted registry tests), i18n 78 files / 1,043 keys / 0 literals, contrast OK, IconGen 113/213.
- **Keyboard shortcuts overlay and XAML lint reduction (V8-21c5, 2026-12-09)**: added `KeyboardShortcutsCatalog` and `HelpSheetViewModel.OpenShortcuts()` wired to `Ctrl+/` in `MainWindow` and `"Keyboard shortcuts"` in the command palette (`MainViewModel`), and eliminated all XAML spacing/colour literals from `MainWindow.xaml` (21 → 0) and `MemoryView.xaml` (25 → 0) using new `Spacing.xaml` and theme overlay tokens (`App.OverlayHitTest`, `App.OverlayScrim`), ratcheting `tools/xaml-lint-baseline.json` down to **200 / 5 files**. Debug and Release builds 0/0, 2 new `KeyboardShortcutsTests` pass (806 / 811 total in sandboxed test run: 3 pre-existing fails + 2 sandbox-restricted registry tests), i18n 78 files / 1,043 keys / 0 literals, contrast OK, IconGen 113/213.
- **Jump List, notification balloon routing, CLI reports, and XAML lint reduction (V8-21c4, 2026-12-09)**: added Windows taskbar Jump List tasks (`JumpListCatalog`, `AppJumpList`) with single-instance `SHOW:<surface>` pipe routing (`--health-check`, `--deep-cleanup`, `--files`, `--toolbar-only`), notification balloon click-to-surface routing (`NotificationBalloonRoute`), structured `--report-json` and `--report-md` CLI output (`CleanupCliFormatter` in `CleanupCli`), and eliminated all XAML spacing literals from `FloatingToolbarWindow.xaml` (8 → 0), ratcheting `tools/xaml-lint-baseline.json` down to **246 / 7 files**. Debug and Release builds 0/0, 5 new `JumpListAndCliReportTests` pass (804 / 809 total in sandboxed test run: 3 pre-existing fails + 2 sandbox-restricted registry tests), i18n 78 files / 1,043 keys / 0 literals, contrast OK, IconGen 113/213.
- **Density, drag-drop, and XAML lint reduction (V8-21c3, 2026-12-09)**: added `UiDensity` (`Standard` / `Compact` with live `ThemeService.ApplyDensity` token swap, `SettingsViewModel.CompactDensity`, and `"Toggle compact density"` in the command palette), folder drag-drop onto `StorageView` to set `ScanPath`, and eliminated all XAML spacing literals from `AppsView.xaml` (3 → 0) and `ToolboxView.xaml` (7 → 0), ratcheting `tools/xaml-lint-baseline.json` down to **254 / 8 files**. Release build 0/0, 801 / 804 tests (all 2 new tests pass; 3 pre-existing fails), i18n 0 literals, contrast OK, IconGen 113/213.
- **Data-viz controls and StateView (V8-21c2, 2026-12-09)**: added token-driven `Sparkline`, `RadialGauge`, `SegmentedBar`, and unified `StateView` (`AppStateKind`: Content, Loading, Empty, Error, Unavailable) backed by pure Core math (`DataVizMath`) and unit tests (`DataVizAndStateViewTests`). Build 0/0 Release (`-p:NoWarn=NU1900 -p:SuppressTfmSupportBuildWarnings=true`), 799 / 802 tests (all 3 new tests pass; 3 pre-existing fails), XAML lint 264/10, i18n 78 files / 1,043 keys / 0 literals, contrast OK, IconGen 113/213.
- **Notification centre and undo toasts (V8-21c1, 2026-12-09)**: the title bar now has a bell with an unread badge and a flyout that lists the newest 50 allowed notifications newest-first, with kind, time, message, **Mark all read**, **Clear notifications** and an empty state; opening the centre marks entries read. History and read state are saved in `settings.json`, so badges and rows survive a restart. Every notification that passes the existing type/quiet-hours policy is recorded by `TrayNotificationService`, whether or not the tray icon is available. Reversible Startup toggles show a **6-second** bottom toast with the same message and an **Undo** action, wired to the existing startup undo command; Escape or a click outside closes it without undo. New neutral keys: Mark all read, Clear notifications, No notifications yet, Close notifications and Notification history. **797 tests** (3 new in this proof), Debug and Release 0/0, XAML lint 263/10, i18n 77 files / 1,043 keys / 0 literals, contrast OK, IconGen 113/213. Live: a real toast Undo reverted OneDrive and marked its journal entry undone; auto-dismiss logged **6000 ms**; real Esc and outside click closed without undo; unread badge survived restart, read state stayed read, and clear stayed empty after restart. Final OneDrive state is Off and no FPM process remains. **Not checked:** notification-centre Escape/outside close, RTL/screen-reader for the new surfaces. Evidence: `artifacts/v8-21c1/`.
- **V8-21b deferred remainder closed (2026-12-09)**: the Urdu/RTL pass now covers all 15 visible pages at 460/1280, all 11 feature windows, the command palette, help sheet, guided tour and raw toolbar. Captures found and fixed a double-mirrored tour spotlight, a clipped Protection subtitle, a clipped compact Storage header, a duplicate “Start with Windows” label and rail labels that split words; the rail is now the plan’s **68 DIP / 9.5 px**. A **100 % DPI** run (30 captures, `GetDpiForWindow=96` via Windows DPI virtualization) and the 125 % host matrix pass; **150/200 %** need the owner to change Windows display scale. Reduced motion was toggled live and a feature window opened; scroll retention (**55 %**) and **Scroll back to top** (100 % → 0 %) were driven through UIA. The guarded a11y smoke is **0 unnamed / 0 focus escape** on Home, Settings and Deep cleanup; it found a real Tab escape, fixed with `KeyboardNavigation.TabNavigation="Cycle"`. Build 0/0 Debug+Release, **788 tests**, lint 265/10, i18n 0 literals, contrast OK, IconGen 113/213. **Human-blocked:** Narrator/NVDA speech, DPI 150/200 %, subjective visual taste. Evidence: `docs/dev/UI_QA_v8.md` addendum.
- **Urdu/RTL text direction and rail title refresh (V8-21b)**: the neutral English build keeps mirrored RTL layout but leaves fallback words, numbers and punctuation LTR via per-control `FlowDirection`/`TextAlignment`; rail item titles now route through a `LocalizedTitleConverter` so they refresh on a language switch without recreating the page; `App.TextAlignment` tracks the selected culture; template-bound automation names and `TextBlock`s use one-way localized bindings. Accessible names (0 unnamed focusable on Home/Settings/Deep cleanup), high contrast, the guarded 300-Tab keyboard run, 1,046 neutral resources / 1,038 XAML-referenced keys, 0 hard-coded literals all remain green. Build 0/0 (Debug and Release), **788 tests**, XAML lint **265/10**, contrast OK both themes, IconGen **113/213**. A real Narrator speech session and the per-page Urdu RTL review remain open (the owner deferred the language part). Evidence: [`docs/dev/UI_QA_v8.md`](docs/dev/UI_QA_v8.md).
- **Accessibility and neutral localization (V8-21b, partial)**: every user-facing XAML value now
  resolves through the neutral resource file, with **1,046** entries and **1,038** referenced by
  code; `lint-i18n` reports **0** hard-coded literals. Home, Settings and Deep cleanup now each
  expose **0 unnamed keyboard-focusable controls**, and a guarded 100-Tab run on each surface
  (**300 total**) never left the FPM window. High contrast uses a black/white/yellow/cyan palette
  inspected at 460 and 1280 DIP on Home and Settings and in the Deep cleanup window. Runtime
  language switching refreshes visible text and accessible names without recreating the page. The
  pass also fixed a real Settings prewarm crash caused by an invalid automation-name template
  binding and removed WPF-invalid resource expressions from templates. Build 0/0 (Debug and
  Release), **788 tests**, XAML lint 265/10, contrast OK, IconGen 113/213. Code through `bd0b6ae`,
  tests `a9699d4`; a real Narrator speech session and the per-page Urdu RTL review remain open
  (the language part was deferred by the owner). Evidence: [`docs/dev/UI_QA_v8.md`](docs/dev/UI_QA_v8.md).
- **Performance measurement (V8-21a)**: the Release build now logs process-start-to-shell and
  scan file throughput, and the opt-in frame trace reports p50/p95 and slow frames against the
  display's real refresh instead of a fixed 16 ms. On this 40 Hz/125 % laptop startup measured
  **p50 1.72 s / p95 1.78 s**; idle private bytes were **83.5–94.6 MB** for the full shell and
  **54.9–67.8 MB** for `--toolbar-only`; the real read-only Deep cleanup scan measured
  **p50 1.38 s / p95 1.44 s warm** (90–94k files/s) after a **9.7 s** cold-data first pass; scan
  frames measured **p50 23.0–29.7 ms / p95 45.7–67.9 ms** at 40 Hz, with 10.7–16.9 % slow frames.
  The 1-hour soak and the logged budget misses are in [`docs/dev/PERFORMANCE_v8.md`](docs/dev/PERFORMANCE_v8.md).
  Code `d10af36`.
- **Visual/accessibility QA matrix (V8-21)**: every in-app page was captured at 360, 460, 640
  and 1280 DIP in Light and Dark, and all eleven feature windows in both themes, for **150 real
  `PrintWindow` captures**. The run also produced **86 UI Automation dumps**, checked at 1280 and
  360 DIP: 27,781 elements, 26,830 named, 4,725 keyboard-focusable, 441 unnamed focusable and no
  visible named element with empty bounds. Contrast passes every documented pair in both themes;
  the lowest text pair is 4.51:1 and the lowest non-text pair 4.29:1. The pass found and fixed
  real 360 DIP defects: Storage mojibake, collapsing Deep uninstall/Agents cards, clipped custom
  headers, three-column Toolbox cards, a sticky Files action bar, and long labels running under
  version/size columns. Code `5a0441d`; build 0/0, **780 tests**, lint **265/10**, contrast OK,
  IconGen 113/213. Full method, fixed-defect table and open items are in
  [`docs/dev/UI_QA_v8.md`](docs/dev/UI_QA_v8.md); captures are in git-ignored `artifacts/v8-21/`.
  DPI 100/150/200, a screen-reader/keyboard-only pass and live U8/U9 motion/scroll evidence remain
  open (V8-21a–d).

### Fixed
- **Release build showed “You must install or update .NET” despite .NET 8 being installed**: the
  helper-copy target recursively copied a stale self-contained helper publish (`win-x64/hostfxr.dll`,
  `coreclr.dll`) into the app root, so `FPM.exe` tried to use the runtime beside itself and ignored
  the installed runtime. The target now copies only the helper's direct output; the rebuilt Release
  folder contains no `hostfxr`/`coreclr`, and `FPM.exe` starts normally against the installed
  .NET 8.0.34 runtime.
- **360 DIP overflow found by V8-21**: page headers now measure their text in a constrained icon
  column; Deep uninstall rows and the Agents sandbox card reflow instead of collapsing; the
  Toolbox uses two columns at 360 DIP; Files trims its selection summary and wraps the Recycle
  action; and Storage no longer renders `Â·`/`â€º` mojibake. Fixed in `5a0441d`.
- **Troubleshoot prewarm crash and Dark AI-tool chrome**: `MainWindow` now maps
  `TroubleshootViewModel` to `TroubleshootView`, so page prewarming no longer throws
  `No view is registered for TroubleshootViewModel.` The Circle to Act window's tab body and
  selected header now use theme tokens instead of default WPF chrome, removing the white Dark-mode
  content pane and unreadable selected tab. Fixed in `b338771`; all gates were re-run on `a370fe6`.

### Added
- **Tray, notifications and Feedback (V8-20)**: the tray now has **Pages** and **Windows**
  submenus generated from a Core catalog: every in-app page (Debloat only while its feature is
  enabled) and all eleven feature windows, plus Open FPM and Boost now. A `--tray-smoke` audit
  programmatically invokes every route and logs the page or window it reached. Settings →
  Notifications groups the three real producers — Boost results, health check results and cleanup
  results — with per-type switches; quiet mode is applied before a balloon is shown, and a held
  alert logs the reason. Feedback is a bottom-rail page with problem type, summary, description,
  optional screenshot, a redacted diagnostic preview, a local Markdown bundle and a pre-filled
  GitHub issue. Nothing is uploaded, and the issue opens only when the user presses the action.
  Code `427c2bd`; build 0/0, **780 tests**, lint **265/10**, contrast OK both themes, IconGen
  113/213. Live at 125 % DPI: the tray smoke reached all 16 visible page routes and all 11 window
  routes, with Debloat correctly absent while off; Feedback was selected from the palette,
  rendered in both themes, wrote a bundle whose diagnostic section was non-empty and contained no
  user name or local path, and its diagnostic preview matched the bundle; a real health check
  logged a shown alert, then a disabled type and active quiet hours each held it with the correct
  reason; Notifications rendered its per-type switches and quiet card in both themes. Captures are
  in `artifacts/v8-20/`. The shell balloon itself was not captured, and a real tray click, the
  Boost and cleanup producers, the issue button and the 360/460/640/1280 matrix remain unexercised.
- **Guided tour and contextual help (V8-19)**: the welcome screen now ends in **Show me around**
  or **Skip**. Show me around applies the chosen settings and starts a nine-step coach-mark tour
  across Boost, Health check, Deep cleanup, Storage, Process, AI Tools, Restore, Settings → Features
  and `Ctrl+K`. Each step opens its page and highlights a `TourAnchor` target; a target that is not
  visible — for example the rail in compact mode — is skipped instead of pointing at nothing. The
  overlay has Back/Next/Skip, step dots, Esc and arrow keys, a focusable card with an automation
  name and description, and no spotlight animation, so reduced motion is unaffected. The shell
  **?** button (and F1) opens a short contextual help sheet for the current page. A once-per-build
  **What's new** sheet reads the shipped `CHANGELOG.md`; Settings → Help can replay the tour and
  explains the manual taskbar-pin step because Windows has no supported pin API. Code `987bd3b`;
  build 0/0, **769 tests**, lint **265/10**, contrast OK both themes, IconGen 113/213. Live at
  125 % DPI: Show me around opened step 1 of 9; Next reached all nine anchors across Home, Storage,
  Process, Toolbox, Restore and Settings; Finish returned to the starting page; Settings → Help
  replayed the tour; at 360 DIP compact mode it skipped the five hidden rail steps and reached
  `Ctrl+K` step 9; the help sheet rendered in both themes, the welcome and tour in both themes, and
  the Settings Help card with the taskbar-pin copy and the What's New sheet in Dark. Captures are
  in `artifacts/v8-19/`. Keyboard event delivery, a screen-reader session, the full
  360/460/640/1280 matrix and non-125 % DPI remain open.
- **Settings v2 + About (V8-18)**: Settings is now ten searchable, collapsible groups with a
  **Reset this section** action: General, Performance, Appearance, Features, Desktop toolbar,
  Cleanup, Notifications, Privacy & data, Help and About & data. Search matches every control's
  title and keywords, opens the owning section, restores the previous expansion when cleared and
  shows an honest no-results state. The page is split into section views so the shell stays 279
  lines rather than growing past the file-size rule. Added real controls for restore-toolbar-at-
  sign-in, cleanup quarantine/restore-point defaults, a theme dropdown (System/Light/Dark), the
  language choice and an edit-toolbar route. The new in-app **About** page reads the assembly
  version, SDK commit, build date, runtime and channel (Release/Debug/Portable) instead of hard-
  coded values, with licence, third-party notices, Releases, issue reporting and no-telemetry
  disclaimer. Code `4d44c3e`; build 0/0, **757 tests**, lint **265/10** (baseline lowered from
  289/11), contrast OK both themes, IconGen 113/213. Live at 125 % DPI: search
  `quarantine`, `commit`, `quiet hours`, `restore toolbar at sign-in` and `build date` each showed
  only the owning section; General collapsed 489 → 60 px and expanded back; **Reset Notifications**
  restored Off/22:00–07:00; About showed **Version 1.0.0 · Commit 4dc4df2 · build 2026-12-06
  19:16 · Debug**. Light/Dark captures are in `artifacts/v8-18/`. External-link buttons were not
  pressed and the full 360/460/640/1280 matrix, keyboard traversal and non-125 % DPI remain open.
- **Debloat feature gate (V8-17)**: Windows and Android debloat are now off by default and hidden
  until enabled in **Settings → Features**. Each has a one-time inline explainer covering scope,
  risks, undo and restore-point/backup expectations, followed by an explicit **Turn on**. While
  Windows debloat is off there is no rail item, Apps hub row, palette entry or `Ctrl+7` route, and
  `FPM.exe --debloat …` refuses with exit code 3 and the documented
  `Windows debloat is turned off in Settings → Features.` message. Existing journals stay readable
  from Restore → Undo. When enabled, the rail item sits between Apps and AI Tools and the Debloat
  page shows only the Windows/Apps or Android tabs that are enabled, opening Android directly when
  it is the only module on. Code `bba062e`; 715 tests, build 0/0, lint 289/11, contrast OK both
  themes, IconGen 113/213.
- **Agent management v2 (V8-16)**: the Agents page is now a working **Agent management · Preview**
  surface. Its Agent Security Sandbox card reads the real edition and optional-feature state, is
  honest on Windows Home, and enables the feature only through a confirmed typed helper command
  that never restarts Windows. The page discovers the fixed Antigravity, Freebuff, Omnirush,
  Cursor, VS Code, Windsurf, Claude, ChatGPT, Ollama and LM Studio catalog read-only, showing real
  version, running state, supported cache, startup state and a recommendation-only cache budget.
  **Clean cache** opens the existing Deep cleanup window filtered to that app, while **Run in
  sandbox** stays gated on real availability. A redacted Markdown footprint report lists startup
  items, scheduled tasks, folder sizes and listening ports without reading configs, tokens or
  chats. Code `0c74d1b`; 712 tests, build 0/0, lint 289/11, contrast OK both themes, IconGen 113/213.
- **Restore v2 (V8-15)**: the Restore page now measures a persisted default-settings baseline for
  browser, PDF/image/mail handlers, proxy, startup entries, FPM's hosts block and Debloat-journal
  Explorer/taskbar changes. It refreshes at startup and every 15 minutes, offers **Restore** or
  **Keep current** per row, confirms the proxy write, and persists the accepted baseline in settings.
  The **Undo & recovery** tab combines bounded cleanup/quarantine, Debloat, startup-journal,
  Android-snapshot, hosts and restore-point entries, with type/date filters and a real undo or an
  owner-specific route for each row. **Create restore point now** is confirmed; the Windows
  restore-point list is read-only and reports access-denied honestly when non-elevated. Code
  `68a2790`; 700 tests, build 0/0, lint 289/11, contrast OK both themes, IconGen 113/213.
- **Troubleshoot page (V8-14c)**: Protection now opens a dedicated in-app Troubleshoot surface
  with category cards, exact fix preview, confirm, run, verification/status and app-log records.
  Elevated fixes use the closed helper protocol; declined UAC is reported as
  `SKIPPED_ELEVATION`. Read-only and existing repair actions stay separate from typed commands.
- **Typed troubleshooting helper commands (V8-14b)**: the elevated helper now accepts
  closed `RunSfc`, `RunDism`, `RestartService` and `ChkdskScan` commands. SFC and DISM modes,
  restartable service names and volumes are allow-listed; unknown values are refused before a
  process starts. The helper never receives an executable or free-form command line.
- **Protection rows (V8-14a)**: the Protection page now uses full-width reference-style rows,
  an honest status banner that names the real Defender or Windows Update item, and a Fix button
  routed to Windows Security or Windows Update. Virus & threat protection adds inline indeterminate
  progress, elapsed text and a real `Stop-MpScan` cancellation request with the last five results.
- **Virtual-desktop acceptance runbook (V8-13d)**: a two-monitor, three-desktop procedure now
  defines the real main-window, toolbar and feature-window matrix for both follow settings,
  including failure evidence fields and the rule that the run may not be inferred from unit tests.
- **Toolbar editor (V8-13c)**: the single toolbar editor now shows a live ring/line/tool preview,
  enforces the 1-ring-plus-3-line limit, lists unavailable CPU/GPU/disk/network/sensor choices as
  disabled, and retains the existing reorder, reset, export/import and toolbar-only layout persistence.
  The ellipsis flyout routes to Edit toolbar and Hide toolbar.
- **Vertical toolbar dock (V8-13b)**: left/right edge docking now expands a vertical ring-and-metrics
  toolbar; top/bottom edges keep the horizontal pill. The dock test helper identifies vertical and
  horizontal edges explicitly, while the existing hover/collapse timer and fullscreen hide logic remain
  unchanged.
- **Toolbar pill redesign (V8-13a)**: the floating toolbar now uses a FPM grip-and-pill layout,
  a live memory ring that opens the existing Boost action, two stacked upload/download metric lines,
  a vertical divider, a `…` quick-tools affordance and live ring/toolbar source tooltip copy. Ring
  geometry stays in Core and is covered by pure unit tests. Runtime-verified on HEAD `a370fe6`,
  2026-12-05: the pill
  measured 178×66 DIP, the drawer 178×231 DIP, and a toolbar-only portable process ran Boost from the
  ring (108 working sets trimmed) with no main window present; Light and Dark captures are recorded.
- **AI Tools v2 (V8-12)**: the Toolbox is now the **AI Toolbox** with the O11 settings expander, recorded
  Circle to Act shortcut (reserved-chord check, clear and info), text-selection and desktop-toolbar
  toggles, category chips, a responsive 3/4–6-column grid, and right-click pin/hide with restore. The
  local tools are real: SHA-256/SHA-1/MD5 file hashing, image resize/convert to a new PNG/JPG/BMP,
  offline length/mass/temperature/data/speed conversion, text cleanup, screen color picking (HEX/RGB/HSL),
  Windows OCR, a shared focus timer in the toolbar, and a clipboard-history settings shortcut that never
  monitors the clipboard. Circle to Act opens the region overlay and reads text through the verified
  Windows OCR engine; the Home strip shows the configured shortcut. Translate, Translator, Currency,
  Weather and Image search use the honest browser fallback; QR/barcode is not shown because no decoder
  package is bundled. Provider-key DPAPI configuration, global hotkey registration and the real
  text-selection toolbar remain open. Runtime follow-up 2026-12-05: the Home Circle-to-Act strip,
  Circle tool window and region overlay were captured in Light and Dark; tool cards expose
  `AutomationProperties.Name`/`HelpText` (confirmed through UIA on the built app), and the Dark tab
  body was fixed.
- **Apps v2 (V8-11)**: the Apps page is a six-row hub for Process management, Deep uninstall, Microsoft
  Store, Startup apps, Debloat (shown through its feature flag) and App updates. Deep uninstall reads the
  real Uninstall registry, searches and sorts by size, install date or last used, shows the install date
  and size columns, keeps the existing uninstall → bounded wait → leftover review flow, and adds an app
  details sheet with the real executable icon, publisher, Authenticode signer, install path, size,
  matching startup entries, last-used state and actions. App updates detects winget, reads its real
  upgradable list without changing anything, and updates only the packages the user ticks through typed
  `winget upgrade --id <id> --exact` calls after confirmation; missing or unparseable winget says
  Unavailable instead of showing a false empty list. Last-used and the Rarely-used chip remain disabled
  until the local usage tracker ships (V8-21c).
- **Files page (V8-10c)**: Downloads, Large files and Duplicates now share one in-app page with a single
  selection bar and one Recycle Bin review. Downloads reads real file sizes and modified dates and lists the
  newest first; Large files scans the selected drive, shows its folder and real modified time, and sorts by
  size, name, date or location; Duplicates reuses the exact-size + full SHA-256 finder, keeps the oldest copy,
  shows each group's copy count/size/waste and supports oldest/newest/in-folder keep rules. Moves use the
  existing `IFileRecycler` and `IDuplicateRemovalService` (Recycle Bin only) and a group with one copy is
  refused. The Storage file rows now open the shared page and start its read-only scan.
- **Files page (V8-10c)**: Downloads, Large files, and Duplicates now share one in-app `Files` page (`PageKeys.Files`) with a Pop-out window (`FeatureSurfaces.Files`), one sticky selection bar, and one Recycle Bin review sheet. Storage's three reference rows route to the matching tab, and the old embedded cards were removed.
- **Disk analysis window (V8-10b)**: Storage's Map, Treemap, Growth & forecast and Drive health views now share
  a landscape Disk analysis feature window with lazy tab loading. Map and Growth retain their existing read-only
  services; Treemap uses the existing measured folder service; Drive health uses the existing physical-drive probe.
  The Storage page's old embedded Map/Growth cards now redirect to this window, and the command palette has a
  direct route. No category, forecast or health result is invented.
- **Storage page rows (V8-10a)**: the Storage page now leads with `Storage management`, a real fixed-drive
  dropdown, used/free measurements and an honest unavailable category-breakdown state. Reference-order rows route
  through existing real actions for Disk analysis, Deep cleanup, Downloads, 100 MB large-file scans, duplicate
  scans and Storage Sense. FPM extras keep One-Click Cleanup, Recycle Bin, Growth forecast and the next-scheduled
  preview visible. No duplicate or category size is fabricated.
- **Startup page (V8-09)**: Startup is now a dedicated in-app page reachable from the Home card, Apps route,
  command palette and Pop-out window. It lists real startup entries, enabled/disabled filters, New entries measured
  against a persisted baseline, measured boot time, and the existing Windows startup-settings link. Toggles revert
  on failure and expose an Undo toast for the last successful change. Publisher and signature details stay honestly
  unavailable/unverified until an implementation actually verifies them, and per-app startup impact stays
  “Impact not measured”.
- **Deep cleanup report (V8-08c)**: completed cleanup now leaves a measured report inside the Deep cleanup window instead
  of only a summary line. The executor reads a drive's free space before and after the run; the report keeps each
  drive's before/after/delta and uses that re-measured growth as the freed figure, never the scan estimate or the sum
  of deleted file lengths. Cleaned and skipped rows keep their outcomes and the executor's reasons. Every quarantined
  entry can be restored from the report through the existing `IQuarantineService`, with a refusal reported per file,
  and Markdown/CSV export writes the same report to the app reports folder. Sheet rows fade out as their items finish
  under the shared motion policy. The report remains an exact view of the completed run and does not fabricate a
  freed total.
- **Deep cleanup review sheet and Advanced tab (V8-08b)**: the review is now a grouped sheet. Every approved row keeps
  its stable `#`, category, tier, size and the method it will use, and each row can be unticked right there; the plan
  is rebuilt through the same parser the command box uses, so the sheet and a typed command can never approve different
  items. The sheet names the method (`Quarantine (restorable)`, `Delete permanently`, `Empty Recycle Bin`), offers
  **Keep a restorable copy** (the executor's existing quarantine flag) and **Create a System Restore point first**
  through the elevated helper, and both choices are remembered in settings. The Cleanup Center moved out of the Storage
  page into the window's **Advanced** tab (rule inspector, approval ledger, history, profiles, schedule); Storage keeps a
  card that opens that tab, and every old route still reaches the same window. V8-07's two deviations are closed: the
  tray gained a **Process page** item that navigates the shell, and the Home Process card now reads the live
  `In progress · {n} apps`.
- **Process page (V8-07)**: running processes now live on their own page with **Apps · Background · Memory** tabs.
  The Apps tab follows the reference layout — the heaviest eight under "End these apps if needed", then "All apps" —
  with each row's name, PID, memory usage, CPU chip and outlined **End**; search and sort stay. **End asks the app to
  close first** and only offers a second, explicit **End task** after it is still running. The Background tab lists
  non-system processes without a window, and the Memory tab hosts the existing Memory page, which remains reachable
  from the palette and the Home card (those routes select the tab). The page pops out into its own window and keeps a
  back arrow to Home.
- **Health check Optimize now (V8-06c2)**: actionable result cards now carry a checkbox — only the Space card,
  because it is the only one backed by cleanup rows in this build — and start ticked. The header's primary button
  reads `Optimize now · {n} · {size}` and is disabled with the plain label at zero. Pressing it opens the Deep
  cleanup window in a **From Health check** mode that ticks exactly the rows the card measured (Safe and Caution,
  never Opt-in) and keeps the one review and single Confirm, so nothing is deleted before approval. Apps, Startup
  and usage-trace cards stay informational until their own cards and the history cleaner exist.
- **Deep cleanup window (V8-08a)**: cleanup now has one portrait window (560×760, minimum 460×640) with the
  live drive chip, a mode chooser (One-Click, AI & Developer, Browser & Apps, Windows, Custom) and one
  read-only scan grouped into collapsible categories, each with its own tick-all checkbox, size and tier.
  Rows keep a stable `#`, the first measured path plus how many others they cover, open-folder and copy-path
  actions, and a “Why is it safe?” note. The sticky bar reports `{n} selected · {size} potential recovery`,
  accepts `proceed` / `only 1, 3` / `keep 2`, and its primary button opens an in-window review; **nothing is
  removed before the single Confirm**. Home, the Storage page, the tray, the toolbar and the command palette
  all open this one window; the health check's Optimize handoff follows with V8-06c2.
- **Health check runner (V8-06a)**: FPM can now run the seven read-only health stages — PC information,
  network, space, apps, usage traces, default settings and startup — in order, reporting each result
  with its evidence; cancelling yields an explicitly incomplete report and a stage that cannot read its
  source says Unavailable with the reason.
- **Health check window (V8-06b)**: the seven checks now run in their own landscape window — an icon
  rail with the Summary selected, live stage chips and a seven-row checklist that answers as each stage
  finishes, and a Cancel that always ends in a partial "Check incomplete" report rather than a fake
  result. It opens from the Home health-check tile, the tray and the palette, and reduced motion drops
  the scanning pulse.
- **Health check result (V8-06c1)**: a finished check now replaces the ring with an FPM-worded verdict
  ("Your PC is in good shape", "A few things need attention" or "Check incomplete") and two columns
  of measured result cards — space that can be freed, installed apps, usage traces, startup, network and
  PC information — with an Unavailable stage keeping its reason instead of showing a zero. The Report tab
  shows the score with every deduction explained, the check date, the previous check and a redacted
  Markdown export. The Home health-check card now remembers the last check's date and verdict.
  Selection and **Optimize now** with the consolidated review arrive with V8-06c2.
- **Rocket-in-button Boost and temp-file consent (V8-05)**: Boost is now one control whose fill, flying rocket, `✓ Boosted`, shake and cancel all stay inside the button, on Home and in the floating toolbar, honouring reduced motion. The first Boost asks once whether it may release Safe-tier files from your own temp folder; “Don't ask again” remembers the answer (`SafeOnly`/`Never`) and a Settings card makes it reversible.
- **Feature windows (V8-04)**: one window per surface, opened from the command palette, the tray, or a
  page's new **Pop out** button, with its own remembered size and position, a 140 ms entrance, Esc to
  close and taskbar progress. Health score and Growth watch are the first two surfaces; the page and
  its window share one view model.

### Fixed
- A cleanup row whose folder the safety guard refuses now reports `SkippedProtected` instead of “Nothing matched the rule at execution time”, so a refused protected root is never shown as already clean.
- The health result now actually replaces the running ring and checklist when a check finishes; both panels listen for the change instead of only reading it once.
- A healthy network card is no longer painted as a problem just because its detail line does not begin with “Normal”.
- Screen readers now hear each result card's title instead of its record's `ToString()`.
- The health check checklist titles no longer clip to two letters, and the rail's selection and expanded labels render.
- A finished health stage now shows its answer during the run instead of every row staying on “Scanning…” until the whole run ends.
- The health check service could not be resolved because the cleanup coordinator's concrete scanner and executor were not registered; both now share one instance with their interfaces.
- Boost no longer says “Boost complete.” after a cancelled or failed run, its result state no longer looks disabled, and an in-flight run is cancelled by pressing the button again rather than a separate pill.
- The Boost label stays readable at 360 px and in the floating toolbar (compact labels and scaled text instead of clipping), and the busy rocket no longer covers the label.
- Command-palette rows now expose their title to UI Automation instead of the record's type name.
- Dark mode: section titles had no foreground and ComboBoxes kept the system light template.
- A feature window no longer repeats the page header it frames.

- **Title-bar search icon and a remembered page (V8-03c)**: the palette opens from a search icon in the
  title bar, the back arrow sits left of the emblem and only appears away from Home, feature windows are
  titled "FPM - {Feature}", and Settings gained "Remember last page" (on by default) so FPM reopens the
  page it closed on.

### Fixed
- Pages no longer crash on load from read-only `Run.Text` bindings: the seven affected bindings in
  Settings, Growth watch, Storage map and Storage now bind `Mode=OneWay`.

### Changed
- **System theme follows Windows live (V8-03b)**: a System choice now reacts to the OS app-mode
  change in under a second (measured 760 ms), updating every surface, the DWM dark frame and the
  tray icon, while an explicit Light/Dark pick is left alone. Added the `App.Link` gold token and
  one tinted content panel behind the cards (`Radius.Panel`).

### Fixed
- The Settings page no longer throws at startup: its two read-only `Run.Text` bindings defaulted to
  TwoWay and now bind `Mode=OneWay`.

- **Shell size and navigation (V8-03a)**: the window opens at 460×680 DIP with min 360×520, and the
  rail is 64 DIP with 11 px labels that wrap to two lines instead of clipping. Breakpoints are
  Compact < 440 · Standard 440–640 · Mid 641–959 · Expanded ≥ 960; compact shows a bottom bar
  (Home · Protection · Storage · Apps · More) and expanded shows the 220 DIP sidebar.

- **Repository hygiene (V8-00d)**: `.gitignore` now covers the installer output folder, `artifacts/`,
  `Data/`, `/rea/`, the remaining agent folders, local app-data files, `*.trx` and `coverage/`.
  Agent-only documents are ignored at the repo root only, fixing a tracked-and-ignored file. The
  audit in `docs/dev/REPO_AUDIT.md` records 511 tracked files (6.2 MB, none over 1 MB), a clean
  secret scan of the tree and history, and five owner/machine items in
  `docs/readiness/ACCEPTANCE_RUNS.md` — including the Microsoft installer binary that still sits in
  the history and needs an approved rewrite.

### Added
- **Installer pipeline (V8-02)**: root `installer.iss` (AppId preserved, per-user or all-users,
  Start-menu shortcuts with the FPM AUMID, `install-choices.json` applied by the first launch,
  silent-safe uninstall) and `build-installer.ps1` (clean → version → tests → self-contained
  publish → ISCC → optional portable zip → SHA256SUMS, optional Authenticode signing). A real run
  produced `FPM-Setup-1.0.0.exe` at 51,897,841 bytes from a 174,235,307-byte payload; the old setup
  was 379,895,612 bytes.

### Changed
- **FPM's own version** is `1.0.0`, set once in `app/Directory.Build.props`; the app reads it from
  its assembly, so the binary, the setup and the docs cannot disagree. It no longer carries
  Microsoft PC Manager's `3.23.3`.

### Fixed
- A silent uninstall no longer deletes `%LOCALAPPDATA%\FPM`: the data prompt is only answered by a
  person now, and the setup files written after install (`install-choices.json`/`.applied`) are
  removed with the folder.

- **Reference surface specification and comparison (V8-01)**: `docs/dev/POPUP_SPECS.md` states FPM's
  own target for 14 surfaces — sizes, anatomy, states and the presentation matrix — and §14 compares
  the owner's 12 distinct reference screens with real FPM 460 DIP Light captures, naming each
  difference and the card that fixes it. The 18 screens the screenshots do not cover stay marked
  "REA to confirm" instead of guessed. The REA v2 record identifies `rea-agents` 6.10.1 (MIT); running
  it against the reference app still needs a disposable VM.

- **Docs refresh (V8-00c)**: `PROJECT_SPEC.md` now describes the real build (identity, six
  projects, shipped features, safety contract, gates, and what is not built), `BUILD_STATUS.md` is
  a fresh 2026-11-30 snapshot at `e307b89` with the 2026-11-23 file archived under `docs/archive/`,
  and `docs/readiness/ACCEPTANCE_RUNS.md` is the single ledger for runtime items that need a
  machine, owner action or approval — 26 rows, 3 already proven, the rest open or blocked.
- **Dev instance (`FPM.exe --dev`)**: a second FPM that keeps its own data root
  (`%LOCALAPPDATA%\FPM-dev`), single-instance mutex, hand-off pipe and AppUserModelID, and shows an
  `FPM DEV` title plus a `DEV` badge. `--theme light|dark` is honoured only with `--dev`, so a capture
  can force a theme without writing the owner's settings. Launching it leaves a running normal
  instance and its settings untouched, verified with both processes open at once.
- **`tools/capture-matrix.ps1`** captures the dev window at 360/460/640/1280 in Light and Dark, and
  **`tools/uia-probe.ps1`** dumps the dev window's automation tree for a named view. Both find the
  window by its `FPM DEV` title and the process they started, never by process name alone.
- **Privacy & data card (v8.2 M8 / v7 §18)**: Settings lists every path FPM writes — data root,
  settings, logs, cleanup history, reports, quarantine, protected paths, growth snapshots, debloat
  journal and backups, Android backups/lists/action log, platform-tools and toolbox layout — with
  the real size on disk and the retention rule the owning code applies. Clear logs, growth snapshots
  and cleanup history each ask for confirmation first and never touch user documents. The card also
  states that network calls only happen when the user starts one, and that no telemetry, file
  contents, clipboard or account data is stored.
- **Cleanup history and reports** now default to FPM's own data folder instead of the legacy
  `FarmanullahPCManager` folder, matching every other store; existing files are still migrated.

- **FPM diagnostics (v7 §17)**: Settings now shows FPM's own process counters — CPU (reported only
  from a second sample so the first reading is not a guess), working set, private bytes, threads,
  handles, managed heap, GC collection counts and uptime — refreshed on demand. A failing counter
  read becomes an **Unavailable** state with the reason rather than zeros. Scan-worker queues and
  timers are not instrumented yet and the card says so. 12 focused tests cover the CPU delta on one
  and two cores, the too-short window, clamping, uptime scales, unavailable fields and the throwing
  reader.
- **Growth Watch (v7 §14)**: Storage now keeps optional local free-space snapshots (7/30/90 days or
  unlimited; pause, clear and export to a JSON file inside the data folder) and turns them into a
  low-space forecast with an explicit confidence level, plus text-only unusual-growth and used-space
  budget alerts. Per-volume minimum-free and budget values are stored with the snapshots. A forecast
  appears only after three snapshots spanning at least a day; otherwise the card says what it is still
  waiting for. Nothing in this card deletes files — clearing removes only FPM's own measurements.
  23 focused tests cover every threshold, confidence band, alert, persistence round-trip and the
  failing/corrupt-history paths.
- **Health Score (v7 §9)**: Home now carries a deterministic 0–100 score with every deduction
  explained — drive headroom below 15% free, RAM above 70%, a quarantine backlog, 30+ days since
  the last cleanup, a boot above 60 s and a thermal zone at/above 80 °C. Each check names its own
  reading; a source that cannot answer is listed as **Unavailable** with its reason and costs
  nothing, and when no check answers at all the card shows no number instead of a perfect 100.
  It only reads: no scan, clean or change runs from this card. 29 focused tests cover every band,
  threshold edge, partial input set and the all-failing path.
- **Portable mode (v7 §19)**: a `portable.flag` next to `FPM.exe` or a `--portable` switch makes
  the run keep its settings, logs, quarantine and caches under `.\Data` beside the executable, and
  the Start-with-Windows toggle is disabled with a tooltip because portable mode leaves the
  registry alone (the service refuses a Run value even if asked directly). An unwritable `.\Data`
  falls back to the per-user folder and says so in Settings; existing data is never moved or
  deleted. Ten focused tests cover the flag, the argument (case-insensitive), the fallback, invalid
  paths, the write probe, the service contract and the startup refusal.
- **Undo Center (v7 §16.5)**: Settings now has one card that gathers what FPM can give back — the
  quarantined files with their existing per-file Restore, the protected paths scans skip, the real
  Recycle Bin size with an Open action, and the recent cleanup runs with the reports folder. It calls
  the same quarantine, whitelist, history and recycle-bin services the Storage page already uses, so
  nothing is reimplemented, and it explicitly says Windows owns the Recycle Bin item list. Ten focused
  tests cover refresh, empty states, restore success/refusal/missing id/throwing service, unreadable
  Recycle Bin, history depth and both shell hand-offs.
- **Boot-time tracking (v7 §16.4)**: the Apps page now shows the real boot durations Windows
  records in its diagnostics log (event ID 100), newest first, with the last boot, the average over
  the recent samples and a slower/faster comparison against earlier boots. The read is read-only;
  a missing or restricted log reports why instead of inventing a duration, and per-app startup
  impact is explicitly not shown because Windows does not measure it. Ten focused tests cover
  ordering, history depth, invalid samples, empty/unavailable states, trend text and load/refresh.
- **Quiet/Focus mode (v7 §16.3)**: Settings gains a persisted quiet-hours window (wrap-around
  midnight supported, HH:mm validated before it is applied) and a full-screen/presentation toggle
  that reads the documented `SHQueryUserNotificationState` shell state on demand — no polling timer.
  While quiet, FPM holds its tray notification instead of showing it; the card states plainly which
  signal made it quiet, and in-app status messages still update. Thirteen focused tests cover the
  window edges, midnight wrap, the three full-screen states, invalid and zero-length windows,
  suppression and settings round-trip.
- **Storage Map (v7 §14)**: Storage now shows the largest folders under one path with their real
  measured sizes, category and share of the drive. Drill into a folder, go back up (blocked at the
  drive root), filter by name, or open a folder in Explorer. The map is read-only, measures on
  demand, and reports an honest empty or failure state instead of a placeholder size. Eight focused
  tests cover ordering, drill-down, the drive-root guard, filtering, no-match, empty, failure and the
  Explorer hand-off.
- **First-run onboarding (v7 §16.2)**: a one-page, skippable welcome flow covers theme, coexistence
  with Microsoft PC Manager, floating-toolbar opt-in, scan-only cleanup schedule choice and a
  privacy summary. Finish applies the draft settings, toolbar visibility and theme; Skip or closing
  the window only records completion, so no draft choice is applied accidentally.
- **Cleanup schedule preview (v7 §16.15)**: Storage now persists a local cleanup cadence, time,
  weekly/monthly day, scan-only scope, pause and skip-next state, and calculates the next preview
  run. Pause/Resume, Skip next and Run scan now are wired; Run scan now uses the existing read-only
  Cleanup Center scan. No Windows task is created and scheduler registration remains open.
- **Command palette completion (v7 §16)**: Ctrl+K now reaches Android packages, whitelist,
  quarantine/reports/log folders, settings export/import, protection refresh, the speed test and
  memory relief. Search is case-insensitive and ranks title matches ahead of category matches; an
  empty state replaces a blank list. Four focused tests cover filtering, ranking and no-match.
- **Settings export/import (v7 §19)**: a versioned, allow-listed JSON file moves non-secret
  preferences between copies of FPM. Invalid or future-version files are rejected before any
  setting changes; startup registration, protected paths, window geometry, adb paths and Android
  safety acknowledgement are intentionally excluded. Eight focused tests cover the format,
  validation, round-trip and file path.

### Changed
- **CI actions bump (Dependabot #2)**: `actions/checkout` is pinned at v7 in every job. The merged
  Dependabot PR lost the bump during the line-ending normalization merge and carried a stale-base
  downgrade of `actions/setup-dotnet` from v6 back to v4, so only the checkout bump is applied and
  setup-dotnet stays on v6.
- **Existing-feature sweep U11 (partial)**: startup entries now have an All/Enabled/Disabled filter
  backed by the real startup state, with two focused tests. Build/tests/lint/contrast/IconGen are
  green; live visual verification remains open.

### Changed
- **Memory polish T4 (partial)**: the Memory page now eases the real load progress and staggers
  the first 12 measured process rows. Existing `Icon3D.Memory` surfaces in the header, Home,
  tray and toolbar remain unchanged. No memory-cleaner or relief behavior changed.

### Changed
- **Memory polish T4 (partial)**: the Memory page already uses `Icon3D.Memory`; T4 now eases the real
  load progress bar and staggers the first 12 measured process rows without changing memory/relief
  rules. Live gauge/process captures and Home/tray/toolbar icon matrix remain to be captured.

### Changed
- **Toolbox customization T3 (partial)**: added `toolbox.layout.json` persistence with a typed nine-item
  default layout, enable/disable and move controls, reset, and export/import. The Toolbox editor
  and toolbar visibility are wired to the shared layout service. Live toolbar reorder and a real
  app-driven layout probe remain unverified.

### Changed
- **Application cleanup U12**: package inventory and analyzer verification found no unambiguous unused
  package or dead-code/stub marker to remove safely. `dotnet format` verification and whitespace
  cleanup are green; build, tests and static gates remain unchanged.
- **Application cleanup U12 (partial)**: ran the solution package inventory and verified formatting
  across the solution. `dotnet format --verify-no-changes` found and applied 16 whitespace-only
  fixes in three Android/debloat/window source files. Package references remain unchanged because
  the package inventory showed no clearly unused package to remove safely. Full dead-code, duplicate
  style/converter and obsolete-screen cleanup remains open.

### Changed
- **Existing-feature sweep U11 (partial)**: process management now has real name search, Memory/CPU/Name
  sorting, a visible-row collection and recycling virtualization. Three focused tests cover filtering,
  sorting and empty search behavior. The broader Home/Health/Startup/Storage/Settings/Tray sweep remains open.

### Changed
- **Spacing and localization U10 (partial)**: reduced Settings XAML token violations from 31 to 24,
  ratcheted the lint baseline to 360, and added English/Urdu `.resx` resources with startup culture
  and RTL handling. 360/560/1280 live rendering and complete UI translation remain open.

### Changed
- **Scrolling and navigation U9 (partial)**: the shell now has Back/Forward title controls,
  Alt+Left/Right and mouse Back/Forward navigation, Ctrl+1–7 and Ctrl+, page shortcuts, F5 refresh,
  per-page scroll offset restoration, a Back-to-top button after 600 px, and inertial wheel easing
  that avoids ComboBox/Slider hijacking. A focused navigation-history test covers sequence and
  forward-branch clearing. Live nested-wheel and scroll retention captures remain pending.

### Changed
- **Other motion U8 (partial)**: Storage and Debloat now start motion only while real work is active:
  the Cleanup Scan icon/status shimmer during busy scans, Cleanup rows stagger on collection
  refresh (maximum 12), and the Debloat running card/icon fade/shimmer during apply/detect/undo.
  Reduced/None motion falls back to final states through the existing motion policy. Live scan,
  cleanup-dissolve and toast/dialog capture remain open.

### Changed
- **Boost animation U7 (partial)**: the shared Boost host now exposes Cancel while
  Measuring/Working, both Home and the toolbar bind the same cancel command, and the coordinator
  supports cancellation plus a 2-second return from Completed to Idle. Reduced-motion ring/check
  behavior and failure/cancel UI remain to be captured live.

### Changed
- **Repository metadata R6 (prepared)**: prepared the owner-reviewed description and topic set for
  `farmanullah1/FPM`. External repository metadata was not changed because owner authorization for
  `gh repo edit` was not requested in this card.

### Added
- **Documentation and real screenshots R5 (partial)**: replaced the outdated root README with
  current FPM features, safety model, build/release commands and project structure. Added original
  logo/social SVG and 512 px/1280 px PNG assets plus real running-app captures for Home
  (Light/Dark), Storage, Memory and Windows/Android Debloat. The installer wizard and remaining
  screen/theme matrix are not fabricated and remain unverified.

### Changed
- **Professional installer R3 (partial)**: Inno Setup 6.7.3 now builds the canonical FPM AppId,
  administrator/x64 install layout, modern wizard, desktop/Start-menu shortcuts, start and
  toolbar-only tasks, scan-only scheduled-task option, Run-value cleanup, uninstall data prompt,
  launch option, portable marker/archive and SHA-256 checksums. The self-contained win-x64 app
  and helper publish, the installer and portable ZIP compile, and the app's named-pipe `--exit`
  path was smoke-tested. Clean/silent/upgrade/uninstall and coexistence matrix runs remain
  unverified on the user's machine.

### Added
- **Android test completion (A7)**: the Android suite now includes recorded-device parser fixtures,
  typed-command rejection, state/scanning and batch behavior, denylist and Expert confirmation,
  snapshot/restore, selection round-trips, signed/unsigned platform-tools, private-IP wireless
  checks and multi-device serial isolation. A reference-feature parity test prevents UAD feature
  rows from remaining marked unimplemented. No real phone or package mutation is used.

### Added
- **Android multi-user, multi-device and wireless controls (A6)**: the Android tab now keeps device
  and work-profile selectors, connects each package selection to the selected device/user, exposes
  private-IP-only ADB pairing and connection commands, and disconnects only wireless selections.
  A battery and connection pre-check is shown before apply; unavailable unlock state is reported
  honestly rather than fabricated. No real device or package mutation was used.

### Added
- **Android backup, restore, log and selection portability (A5)**: package application now creates
  an automatic per-device/per-user JSON snapshot, stores it under `%LOCALAPPDATA%\FPM\android\backups`,
  and logs package actions in a rotated `android_actions.log` using a SHA-256 serial hash, model,
  user, action and result. The Android tab can restore a snapshot, select Recommended-tier packages,
  export/import UAD text and FPM JSON selections, ignore unknown imported ids and open the action
  log. No personal serial is written to the log.

### Added
- **Android package engine (A3)**: typed package enumeration now joins UAD metadata with
  enabled/disabled/system state for a device and Android user. The engine exposes uninstall,
  disable, restore and enable actions over the closed ADB argument builder; unsafe/protected
  packages require Expert mode plus the exact package id; disable-instead-of-uninstall is a
  reviewable option. Batches continue after ordinary failures, stop on device disconnect, and
  re-query state after apply. Dependency and needed-by metadata are emitted as review warnings.
  No real phone or package mutation is used by tests.

### Added
- **Android package lists (A2)**: the Debloat → Android tab now loads a typed, validated UAD catalog from the embedded GPL package data (2,400 source rows, 2,394 unique ids, 6 reported duplicates) and shows its source, counts and SHA-256. A user-pressed **Check for list updates** fetches the official upstream JSON over HTTPS, validates it with the same schema, shows an added/removed/changed diff, and writes a cached copy plus SHA-256 sidecar under `%LOCALAPPDATA%\FPM\android\lists`; an absent, invalid or failed update falls back to the embedded list. No package operations are exposed yet.

### Added
- **Android ADB onboarding (A1)**: a new Debloat → Android tab locates a signed `adb` (configured path, FPM tools, Android SDK locations, then PATH), refuses unsigned copies, explains every device state (no device, unauthorized, offline, no USB permission), and reads device identity and Android profiles through a closed typed command set. Google platform-tools **35.0.2** is offered only after an explicit Android SDK license acceptance; the pinned archive is SHA-256 checked before extraction and the staged `adb.exe` must carry a valid Google Authenticode signature. The ADB server starts lazily, is stopped only when FPM started it, and the device list polls every 2 s only while the tab is visible. No platform-tools are bundled.

### Added
- **Windows debloat safety tests (D5)**: the planner now refuses contradictory selections
  (`SkippedConflict`) before elevation — the same registry value with different final data, or one
  optional feature both on and off — so presets cannot silently apply both sides of Spotlight,
  search-box, taskbar, Start-layout or drive-letter choices. Restore-state validation moved into a
  shared Core guard with unknown-path/hive tests, the parity test compares all 106 reference
  features (90 ported + 16 exclusions) with the embedded catalog, and the catalog now records the
  five exclusions the generator previously omitted.

### Added
- **Windows debloat advanced (D4)**: typed user targets for another local profile (live hive or an
  offline `NTUSER.DAT` loaded as `HKU\FPM_*` and always unloaded) and the Default user hive with a
  SYSPREP warning and Windows 10 gate; a target picker plus profile refresh; `fpm-debloat-preset.json`
  export/import with schema validation and unknown-id warnings; a report-only drift check; and a
  `--debloat` CLI with presets/tweaks/user, dry-run and silent/accept-risk gating that shares the
  page's planner, engine and journal. App removal remains refused, so `--apps` is parsed but does
  not execute yet.

### Added
- **Windows debloat page (D3)**: a real Debloat page in the rail with Windows and Apps tabs —
  OS/build header, category counts and search, five documented selection presets, risk and impact
  labels, a typed plan/review, Detect/Apply/Undo over the journaled engine, a restore-point toggle,
  success/declined/partial-rollback reports and journal history. The Apps tab is a searchable
  catalog only; removal stays refused until Appx state can be journaled. Unsupported and protected
  tweaks remain disabled with their planner reason. The Settings preview card was removed.

### Added
- **Windows debloat engine (D2)**: catalog tweaks now plan into an ordered, OS-gated list and run
  only through three typed helper commands (`DetectTweak`, `ApplyTweak`, `RevertTweak`). Every run
  writes a `.reg` backup and a journal of the exact pre-state, tries a restore point (recording a
  skip reason when unavailable), and undoes in reverse order; a failure mid-run rolls the applied
  tweaks back and says so. Settings gained a preview card for picking one tweak and seeing its plan;
  key deletion and Appx removal stay refused until they can be journaled faithfully.

### Added
- **Windows debloat catalog (D1)**: a typed, embedded, versioned port of Win11Debloat's data —
  90 registry/feature tweaks with OS gates, typed actions, detect probes and undo data, plus 161
  preinstalled apps and presets. A validator enforces the hive/path allow-list and FPM's protected
  package denylist at load; `docs/dev/win11debloat-feature-map.md` records all 106 reference
  features as ported or intentionally excluded with a reason.

### Added
- **Temperature sensor (T2, unprivileged)**: the shared sampler now also reads an NVIDIA GPU
  temperature through NVML when present and the ACPI thermal zone otherwise, labelled “System
  thermal zone” and never “CPU”. Thresholds (70/85 °C), °C/°F display and every unavailable reason
  live in one formatting class; Home, the toolbar and Settings show the same reading, including an
  honest “NeedsPermission” state when Windows blocks the zone.

### Added
- **Battery sensor (T1)**: one shared sampler feeds Home, the floating toolbar and Settings —
  battery percent, AC/charging state, time remaining (OS value, or a rate-based “(estimated)” value),
  and design-vs-full battery health, with 5 s sampling while visible and 30 s otherwise. Machines
  without a battery report “No battery detected” instead of a fake percentage.

### Added
- **Boost inside the toolbar (W5)**: Home and the floating toolbar now share one Boost run — the same
  Idle/Measuring/Working/Completed/Failed state machine, the same rule that only an explicit Boost may
  delete temporary files, and the same rocket/flame animation with a count-up result chip (0.6× in the
  toolbar). It works with the main window hidden and in `--toolbar-only` mode, and the result updates
  Home when it next appears.

### Added
- **Toolbar edge docking (W4)**: drag the toolbar to a screen edge and it snaps into a 32 px tab
  showing the RAM metric; hovering or clicking expands it (150 ms) into the full tool drawer, which
  collapses 1.5 s after the pointer leaves unless pinned. Right-click offers docking, an opacity
  slider, always-on-top, reset and hide. It hides itself while a fullscreen app or presentation is
  running, never takes focus, and stores its dock edge, pin, opacity and position per monitor/DPI.

### Added
- **Toolbar survives closing the app (W3)**: closing the main window hides it to the tray while the
  floating toolbar keeps running; the tray asks “Exit everything / exit but keep the toolbar / cancel”
  (with a remember option); `--toolbar-only` runs tray + toolbar without the shell; and a second
  launch hands off over the per-user `FPM.Instance.<SID>` pipe instead of starting a competitor. The
  toolbar’s own × turns the setting off, and sign-in registers `--toolbar-only` when the toolbar was
  left running.
- **Per-monitor, per-DPI window placement (W1)**: size and position are stored per monitor device
  and effective DPI, with a clamp to the visible work area on restore and the legacy values as
  fallback.

### Added
- **Virtual-desktop following (W2)**: the floating toolbar and (opt-in) the main window move to the
  desktop you switch to, using the documented `IVirtualDesktopManager` COM API. Following is a 500 ms
  poll that stops when the window is hidden or minimised, never activates the window, and never
  guesses when the foreground desktop id is unavailable. Windows has no documented “pin to all
  desktops” API, so Settings says so; toolbar follows by default, the main window does not.

### Changed
- **Window chrome (W1)**: every captioned window now derives from `Views/FpmWindow.cs`, which draws real
  DWM rounded corners instead of a layered window, follows the app theme for the system frame, restores
  Alt+Space, and answers `HTMAXBUTTON` so Windows 11 shows Snap Layouts over the custom maximize button.
  The title bar is 40 px with 46×36 caption buttons and automation names; the main window no longer sets
  `AllowsTransparency`, so WPF can compose on the GPU.
- **Settings at narrow widths**: the “Start with Windows” and “Smart Boost” cards use two columns, so
  their toggles no longer overlap the text at 560 px.

### Fixed
- Navigation rail items exposed their CLR type name to screen readers and UI automation; they now
  announce `Home`, `Memory`, `Protection`, `Storage`, `Apps`, `Toolbox` and `Settings`.

### Added
- **CI, secret scanning and a pinned SDK (R4)**: `.github/workflows/ci.yml` builds Release with
  warnings-as-errors, runs the full test suite, the XAML token lint, the contrast check, the icon
  generator check and a full-history secret scan on GitHub-hosted Windows runners.
  `tools/secret-scan.ps1` pins gitleaks 8.30.1, verifies the release checksum before installing it
  into `%LOCALAPPDATA%\FPM\tools`, prints findings redacted and preserves the exit code, so CI and
  a local run execute the identical command. `global.json` pins SDK 8.0.428 (`latestFeature`);
  build, tests, lint, contrast, icon check and a full-history gitleaks scan were all re-run locally
  and pass under the pin (a working-tree scan found only two JWT matches inside the ignored,
  never-committed `investigation.cany/` evidence folder; see `docs/readiness/RISKS.md` R-16).
- **Licence and community files (R2)**: FPM now ships the full GPL-3.0 text in `LICENSE`,
  `THIRD_PARTY_NOTICES.md` (Win11Debloat MIT notice verbatim, the Universal Android Debloater
  GPL reference, the Android platform-tools consent note, and every resolved NuGet dependency with
  its licence), `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, issue templates, a pull
  request checklist, Dependabot for NuGet and Actions, and CODEOWNERS. The README's licence section
  now states GPL-3.0-or-later, the use-at-your-own-risk warning and the non-affiliation disclaimer.
- **Page transitions and cached pages (U6)**: the shell now creates one visual per page on first
  use and reuses it, so revisits keep their list/scroll position (verified: Memory's relief list
  stays at 60 % after leaving and returning) and no longer rebuild the whole page. Page changes
  fade and slide 16 px along the nav direction (incoming 200 ms, outgoing 120 ms), reduced motion
  keeps only the cross-fade, motion-off swaps instantly. The rail draws one selection pill behind
  the items and slides it between them (render transform only), the active icon scales to 1.08 and
  tints gold. Pages are pre-warmed one per idle dispatcher turn after the shell appears, and
  revisit data refreshes start after the 260 ms transition instead of inside it.
- **Splash screen (U5)**: a borderless 480×300 splash now appears before the shell and reports the
  real startup stages (loading settings, preparing services, applying the theme, building the
  shell) on a thin gold progress line. Its four brand petals fly in and assemble, light sweeps the
  emblem and the wordmark fades up; reduced motion shows the assembled emblem with fades only, and
  motion-off paints the final frame. Version is read from `AppInfo`, first run adds a "Welcome"
  chip, and the window is skippable with a click or Esc. It stays visible at least 600 ms, closes
  by 3 s, and fades into the shell; `--no-splash` skips it and Settings → Appearance can turn it
  off permanently. Startup is now staged rather than one synchronous block, so the splash paints
  before the main window is built.
- **Motion kit (U4)**: one `IMotionPolicy` decides between full motion, fades-only and none,
  from the Windows animation switch, a new "Reduce motion" setting, battery saver, a remote
  session, Low Resource Mode and window visibility. Every primitive in the new
  `Motion` namespace consults it: fade, slide, scale, spring, stagger (30 ms, capped at 12
  items), count-up, progress tween, shake, pulse, shimmer, press ripple, hover lift and the
  icon tilt. Only opacity and render transforms are animated, never layout. Page changes and
  the command palette now go through the kit, gold buttons and action cards use the ripple
  and hover-lift behaviours, and `PCMANAGER_FRAME_TRACE=1` logs the page-transition frame
  pacing for the 16 ms budget check.

### Changed
- **Icon3D applied across the shell (U3)**: the navigation rail (compact and expanded, with a
  gold tint for hover and selection), all seven page headers, Home's tip, boost, quick-action,
  one-click-cleanup and capture cards, Protection's status banner and four tool cards, the
  Defender/Update detail cards, Memory's header, relief banner and app-relief card, every
  Storage card heading and the Cleanup Center buttons, the Apps section headings, the Settings
  cards and the floating toolbar (RAM tile, Boost, screenshot, Notepad, calculator, Task Manager
  and Open) now draw the layered `Icon3D` artwork. Icons inside gold primary buttons use the
  neutral tint so they stay readable. The tray menu's Open and Boost-now entries render the same
  artwork through `IconRasterizer`, so the tray no longer uses a second icon style.
- **Removed the superseded icon set**: `Styles/Icons.xaml` now holds only the brand emblem and
  the 12 px title-bar pin glyph; the flat `Icon.*` geometries and the 2.5D `Hero.*` /
  `HeroSmall.*` drawings are gone, along with the unused `IconKeyToGeometryConverter` and its
  `IconKey` model fields. Navigation items and toolbox tiles carry `Icon3DKey` names instead.
- The Apps search box moved below the "App management" heading, so the heading and search field
  no longer overlap at 560 px.
- Settings → Appearance gained "Show splash screen" and "Reduce motion (fades only)" switches next
  to the theme toggle; both are stored in `settings.json` and apply immediately without a restart.
  The shell now starts with `ShutdownMode.OnExplicitShutdown` and switches to
  `OnMainWindowClose` when the main window is shown, so the splash can close independently.

### Added
- **Icon3D system (U2)**: 113 hand-drawn icons on a 24 px grid, each a layered vector built
  from `tools/icons/*.svg` by the `tools/IconGen` console generator into frozen
  `PathGeometry` resources under `Assets/Icons3D/` (one dictionary per category, merged by
  `Assets/Icons3D.xaml`). Every icon has a tinted face and an optional graphite part; the
  `Icon3D` control adds the soft shadow, 1 px-down-right extrusion, gradient face, specular
  highlight clipped to the silhouette and the top-left rim, with one upper-left light source.
  Detail follows size: Small below 28 px (flat gradient, no extrusion), Medium 28-55 px
  (extrusion and specular band), Large from 56 px (shadow, deeper extrusion, crescent and rim).
  `Tint` covers Gold/Neutral/Success/Warning/Critical from the `Icon.*` theme brushes, and the
  optional `Animated` hover tilt (+-3 deg, 160 ms) only runs when Windows animations are on.
  Icons expose an automation name derived from their key and never replace a label.
- **Icon inventory** for brand, navigation, Home, Memory, Protection, Storage, Cleanup, Apps,
  Debloat, toolbox/AI, sensors, window chrome and states, listed in the generated
  `Assets/Icons3D.g.cs` catalog.
- **Dev gallery** `FPM.exe --icon-gallery`: every icon at 20/24/32/56/96 px, all three detail
  levels and five tints, with Light/Dark buttons for review. Not reachable from the normal
  shell.
- `Icon3D` palette tokens (`Icon.Gold/Neutral/Success/Warning/Critical.FaceFrom/FaceTo/Depth`,
  `Icon.Shadow`) in both theme dictionaries.
- `IconMetrics` in Core maps size to detail level and builds geometry/automation keys, covered
  by 20 new unit tests (156 total).

### Changed
- **Design tokens (U1)**: `Styles/Spacing.xaml` adds the 4-px scale (4-40) with `Thickness`
  variants plus page, card, row, button, icon-box, radius, title-bar, focus and motion tokens.
  Both theme dictionaries gained elevation surfaces (`Surface.0-3`), interaction state layers
  (`State.Hover` / `Pressed` / `Selected`), the amber ramp (`Amber.50-900`),
  `Gradient.GoldHero`, semantic fill and text pairs, six chart colours, and accent
  hover/pressed/bar brushes. `Card`, `RowCard`, `PrimaryButton`, `SecondaryButton` and
  `ThinProgress` now consume tokens only.
- **New base components** in `Styles/Controls.xaml`: `HeroCard` (the only gold-gradient surface),
  `ListRow` (48 px, separator), `IconButton` (40x40 hit target), `Chip`, `SectionHeader`.
- **Contrast gate** `tools/contrast-check.ps1` checks 24 documented pairs per theme. It caught the
  light theme's amber and emerald bar fills at 1.84:1 and 2.17:1 against the track, so bars use the
  darkened `App.AccentBar` / `App.Success.Fill` / `App.Warning.Fill` (the correction v7 8.2-D3
  prescribes). All pairs pass in both themes.
- **XAML lint** `tools/lint-xaml.ps1` flags literal `Margin` / `Padding` / `CornerRadius` and hex
  colours outside the token files, with `tools/xaml-lint-baseline.json` as a ratchet: 382 existing
  values across 10 view files, which cards U3/U10 must reduce, and `-Strict` for CI once the
  count reaches zero.


### Added
- **Two-phase Cleanup Center** in Storage: a read-only scan builds a numbered table (exact paths,
  measured bytes, file/subfolder counts, age, tier, confidence, running/elevation state), and a
  typed approval gate (`proceed`, `only 1, 2`, `only 3-7`, `keep 1, 2`) produces a plan that is
  confirmed before anything is removed. Invalid or ambiguous commands return a clarification and
  delete nothing. Plans expire after 15 minutes and are discarded on rescan. A dry-run mode logs
  the plan without deleting.
- **Runtime safety guard** (`ISafetyGuard`): canonical paths, rule allow-list roots, hard deny-list
  trees and name fragments, junction/reparse refusal and whitelist precedence, called before every
  file deletion and every rule-root enumeration.
- **Whitelist service** backed by `%LOCALAPPDATA%\FarmanullahPCManager\whitelist.json`; entries
  are excluded from scans and refused by the guard.
- **Whitelist manager** in Settings: list protected paths, add an existing folder or file, remove
  the selected entry, reload from disk and open the app data folder. Trailing separators are
  normalised so the same folder cannot be added twice.
- **Cleanup audit log** at `logs\cleanup_log.txt`, one line per item with timestamp, number, rule,
  paths, bytes and `DELETED` / `SKIPPED_*` / `DRYRUN` / `FAILED`, rotated at 5 MB.
- **Changed-file approval invalidation**: before deleting a planned row, the executor measures
  it again. A byte change beyond 5% / 64 KB, or a file-count change beyond 5% / 3 files, logs
  `CHANGED_SINCE_SCAN` and leaves that row untouched; the user must scan and approve again.
- **Cleanup profiles**: six presets (Quick Clean, Developer Clean, AI Workspace Clean, Browser
  Clean, Windows Clean, Deep Review) tick rows by family. They never select Opt-in or
  running-application rows, and they do not approve or delete anything. Changing any tick after
  review discards the pending plan, so an approval always describes the current selection.
- **Cleanup history and export**: the last 50 completed/dry-run summaries are kept in
  `cleanup_history.json`, the last five are shown in Storage, and the measured report exports as
  Markdown or CSV under `reports\`. History read/write failures are logged and never block cleanup.
- **Cleanup executor** with per-drive free-space before → after, actual bytes versus estimate,
  re-measurement of each folder, and `SKIPPED_ELEVATION` / `SKIPPED_LOCKED` / `SKIPPED_PROTECTED`
  / `CHANGED_SINCE_SCAN` reporting instead of aborting.
- **Cleanup CLI**: `--scan` (deletes nothing), `--clean --ids 1,2`, `--dry-run`,
  `--restore-point` and `--auto-clean`, using the same catalog, parser and executor as the UI.
- **Elevated helper** `FarmanullahPCManager.Helper.exe`: a separate `requireAdministrator` WinExe
  copied next to the UI. It accepts one typed request per launch over a `CurrentUserOnly` named
  pipe, and only `CleanRule` for five fixed Windows targets or `CreateRestorePoint`. No path,
  executable or shell string crosses the pipe. The update-cache command stops and restarts
  `wuauserv`/`bits`; every target is re-checked for path, age and reparse points. UAC decline is
  reported, not retried.
- **Restore-point offer**: a Storage checkbox (default on for Caution/Opt-In plans) and CLI
  `--restore-point` call the helper's fixed `Checkpoint-Computer` command. Failure is stated in
  the report and cleanup may continue; dry runs never create a point.
- **Helper audit log** at `logs\helper-YYYYMMDD.log`, with no paths beyond the fixed rule ids and
  no credentials.
- **Rule catalog** covering Windows temp/logs/update/WER/shader/Prefetch/`$PatchCache$`/Recycle Bin,
  every detected Edge/Chrome/Brave profile, Firefox `cache2`, npm, NuGet, pip, Yarn, pnpm, and the
  detected caches of Antigravity, Freebuff, Cursor, VS Code and Windsurf. Omnirush is reported as
  having no supported cleanup target.
- **Duplicate recycling**: duplicate groups are now confirmed with **full SHA-256** instead of
  edge samples, and each group names the oldest copy as its keeper. **Recycle extras** asks first,
  re-hashes the keeper and every extra immediately before acting, and refuses whitelisted paths,
  reparse points, Windows/Program Files/ProgramData/app-data/package folders, vanished files and
  anything whose size or hash changed after the scan. The only delete path is the shell's
  `SHFileOperation` + `FOF_ALLOWUNDO` (Recycle Bin), and **Open Recycle Bin** sits next to the
  scan button for restoration. Service behavior is unit-tested; the shell move was verified live
  on one temporary file (no real duplicate group recycled through the UI).
- **Restoreable quarantine**: an approval-gate checkbox moves eligible non-elevated cleanup files
  to `%LOCALAPPDATA%\FarmanullahPCManager\quarantine` instead of deleting them. `manifest.json`
  records the original path, stored path, UTC time, size, rule, reason and a SHA-256 for files up
  to 64 MB. Windows/Program Files, databases, keys, cookies and login/session files are refused,
  and a failed manifest write rolls the move back. Storage lists the entries with a per-file
  Restore that refuses an occupied destination or a hash mismatch, plus Open folder and Delete
  quarantined files; Settings sets retention (3/7/30 days) and the size cap (1/2/5/10 GB),
  applied before each quarantined run. CLI: `--quarantine`. Unit tests cover the batch move,
  manifest,   restore conflict, path traversal, database/credential refusal, rollback when the
  manifest cannot be written, and purge by age and size; no real cache cleanup was run in
  quarantine mode. Duplicate recycling tests cover the re-hash, whitelist refusal, a keeper
  outside the group and a shell refusal.
- **Win32 uninstall completion**: the uninstaller is still started from the registry command
  (`MsiExec /I…` rewritten to `/X`), but the result is now based on evidence: the service waits
  up to 10 minutes for the process (or for the Uninstall entry when the shell returned no wait
  handle), then up to 1 more minute for that app's registry entry to disappear. Only then is the
  app reported removed; the Apps list refreshes and any remaining `InstallLocation` is measured
  and reported read-only, never deleted. Compiled and build-verified; no live uninstall was run.
- **Store/MSIX app list** on Apps via a read-only `Get-AppxPackage` query. Framework, resource,
  system and Microsoft PC Manager packages are hidden and refused. The per-row uninstall asks
  Yes/No first, re-queries the exact package, and runs `Remove-AppxPackage` for the current user
  only; the package list is re-read before success is reported, and failures are stated.
  Parser/filtering tested; the compiled listing was exercised on
  this machine (57 eligible packages); actual removal not exercised.
- **Test project** `app/tests/PCManager.Tests` with 73 passing tests for the approval parser,
  safety guard, elevated command contract, changed-file tolerances, history, report export,
  profile matching, whitelist persistence, Store/MSIX JSON filtering and quarantine.
- Documentation: `PROJECT_SPEC.md`, `BUILD_STATUS.md`, `CHANGELOG.md` for the build audit.
- Shared `CardList` style so the Apps lists no longer repeat the same `ItemsControl` template, and
  a single `NavigationItemTemplate` shared by both rail lists.

### Changed
- The cleanup executor's optional quarantine mode reports quarantined bytes/files separately from
  deleted ones, so a run never claims free space for files that are still on disk. Markdown/CSV
  exports gained the quarantined totals and the history keeps the same honest summary.
- Storage's five-category checkbox list was replaced by the Cleanup Center; the same safe Windows
  and browser categories are now rules in one catalog, plus AI/IDE and developer caches. Large
  files gained a 500 MB filter.
- Cleanup scans use bounded parallelism (2–4 workers) instead of one serial pass; a 16-row,
  4.64 GB scan completed in 18.5–22.8 s across runs on the test machine.
- Machine-wide cleanup rules now route through the helper instead of attempting an unelevated
  delete and reporting `SKIPPED_ELEVATION`. Their roots are shared between the rule catalog and
  the helper via `Core/Elevation/ElevatedCleanTargets.cs`, so the reviewed path and the deleted
  path cannot drift.
- View models now use `CommunityToolkit.Mvvm` source generators (`[ObservableProperty]`) instead of
  hand-written backing fields.
- Settings and Storage open folders through `IToolLauncher.OpenFolder`; `DefaultBrowserService`
  opens Default apps through `IToolLauncher.OpenUri`.
- `RunningAppViewModel` reuses `ProcessInfo.CpuText/MemoryText` rather than re-formatting bytes.
- Root `README.md` rewritten to describe the shipped stack (custom Fluent XAML, no UI framework
  package) and the six screens; `app/README.md` updated for the new project layout.

### Removed
- `DeepCleanupService` and `IDeepCleanupService` (superseded by the rule catalog, scanner and
  executor), plus the unused `CleanupCategory` / `CleanupOutcome` models.
- Dead health-check engine: `Services/HealthCheck/` (service + five scan modules),
  `IHealthCheckService`, `IHealthCheckModule`, `HealthCheckItem`, `HealthCheckSummary`,
  `StatusToBrushConverter`.
- Dead network diagnostics (`INetworkDiagnosticsService`, `NetworkDiagnosticsService`,
  `NetworkAdapterInfo`, `DnsLookupResult`) and taskbar pinning (`ITaskbarPinService`,
  `TaskbarPinService`, `TaskbarPinEntry`).
- Unused storage surface: `ScanFolderAsync`, `RunCleanupAsync`, `EmptyRecycleBinAsync`,
  `GetRecycleBinSize`, `IStorageAnalyzer.ScanFolder`, `FolderSize`.
- Unused model members (`ProcessInfo.Path/MemoryPercent/StartTime/ThreadCount/StartedText/
  ThreadsText/SystemText`, `StartupImpact`, `StartupApp.Path`, `MemorySnapshot.CommitUsedBytes`,
  `DefenderStatus.Available/LastScan`, `UpdateStatus.LastInstalled`, `DriveSpace.Label/DriveType/
  IsReady/UsedPercentText`, `AppInfo.ExecutableName/RegistryRoot/CacheFolder`) and helpers
  (`ByteFormatter.FormatRate`, `ToolboxTool.IsAvailable`, `CleanupCategory.CanClean`,
  `Converters.StatusToBrushConverter`, `Converters.InverseBooleanConverter`).
- Unused styles (`ListView`, `ListViewItem`, `GridViewColumnHeader`, `MetricCard`, `MetricValue`,
  `StatusPill`, `GhostButton`), unused icon geometries, unused converters resources.
- `app/MECHANICS.md` (described the original Microsoft 3.23 build, not this code base).
- Duplicate DPI configuration in `app.manifest` (DPI is set by `ApplicationHighDpiMode`), which
  removes the `WFAC010` build warning.

### Fixed
- Boost no longer claims to have "reclaimed" memory. A working-set trim only asks Windows to page
  out least-recently-used pages, so the result now reports the working sets trimmed, the measured
  before → after available physical memory with its signed delta (negative when the machine is
  busy), and the temp bytes actually deleted. The tray balloon and the log line use the same
  figures, and `MemorySnapshot.ReclaimedBytes` was removed so the old claim cannot come back.
- The Home result caption wraps, so the longer honest sentence is not clipped.
- `ProtectionViewModel` opened Default apps when asked to check Windows Update; it now opens
  `ms-settings:windowsupdate` through the new `ISystemRepairService.OpenWindowsUpdateSettings`.
- Restored `Icon.Storage` and `Icon.Toolbox`, which were pruned during the styles cleanup even
  though they are referenced by string keys from `MainViewModel`.
- Storage settings no longer initialise the large-file threshold twice; the filter pill label is
  derived from the threshold instead of duplicated in a field.
- Home and the floating toolbar share one `ApplySnapshot` helper, so the memory text cannot drift
  between the two surfaces.

### Known gaps carried forward (0.1.0 audit; current state tracked in `docs/readiness/ACCEPTANCE_RUNS.md`)
- **[PARTIAL]** Duplicate recycling is implemented and unit-tested; the shell move to the
  Recycle Bin was verified on one temporary file, but no real duplicate group was recycled from
  the UI and the card was not visually inspected.
- **[MISSING]** Treemap/downloads manager, the new
  AI Tools / Restore / Agents / Feedback / Health Check screens, scheduler, portable mode,
  Urdu RTL, Dark-theme screenshots, installer.
- **[PARTIAL]** Quarantine is implemented and unit-tested with temporary files; the executor's
  quarantine branch has not been run on real cache files, and its cards were not visually
  inspected.
- **[PARTIAL]** Store/MSIX listing and its confirmation-gated current-user removal are implemented;
  no package was actually removed, and the Apps Store list was not visually inspected.
- **[PARTIAL]** Win32 uninstall now waits for the uninstaller, re-checks the Uninstall registry
  entry and reports measured leftovers, but no live uninstall was exercised.
- **[MISSING]** Helper commands for HKLM startup, hosts-file blocking and network reset.
- **[PARTIAL]** The elevated helper was only smoke-tested with `RunAsInvoker` (unknown-rule
  rejection); no UAC-approved run deleted system files, stopped services or created a restore
  point. The scanner and executor share one assembly (no reflection test proves the scanner has
  no delete API); the delete path was only exercised as a dry run; the Cleanup Center, restore-
  point checkbox, profile, history, export and whitelist controls were not visually inspected;
  floating-toolbar position still does not persist; the simultaneous-run test with Microsoft PC
  Manager is still a side-by-side-install check only.

## [0.1.0] - 2026-11-22

First working build of the rebranded application. Commit `8702e7e` ("first commit") was published
to `github.com/farmanullah1/Farmanullah-PC-Manager`; documentation commits `f0bae92` and `9a56711`
followed.

### Added
- **Identity layer** — `app/src/Core/AppInfo.cs` as the single source of `Farmanullah PC Manager`,
  `FarmanullahPCManager` assembly/exe, `3.23.3`, data folder, Run value, protected process names.
  `FarmanullahPCManager.exe` build output; `Global\FarmanullahPCManager_SingleInstance_8A4F2C1E`
  mutex; AppUserModelID `FarmanullahPCManager.Desktop.8A4F2C1E` applied via
  `SetCurrentProcessExplicitAppUserModelID`; tray icon (`NotifyIcon`, tooltip "Farmanullah PC
  Manager", Open / Boost now / Exit).
- **Six-screen shell** — `MainWindow.xaml`: custom title bar, 236 px rail with Home, Protection,
  Storage, Apps, Toolbox and pinned Settings, `DataTemplate`-based view location, shared
  `NavigationService` broker for in-page navigation.
- **Home** — live memory gauge (`GlobalMemoryStatusEx`), temp-size probe, Boost (working-set trim +
  temp purge), Smart Boost with threshold and once-per-minute cap, four quick-action cards.
- **Protection** — Defender status (`MSFT_MpComputerStatus`, fallback `AntiVirusProduct`), Windows
  Update service + reboot-pending detection, four repair cards (notifications, default browser,
  Explorer restart, default apps).
- **Storage** — system-drive bar, deep cleanup over five measured categories, large-file scan with
  10/50/100 MB and 1 GB filters, duplicate detection (size + edge SHA-256, read-only), Storage
  Sense toggle.
- **Apps** — process list with CPU/RAM/End (self and `MSPCManager*` excluded and refused), startup
  entries from Run/RunOnce/Startup folders/Task Scheduler with real toggles, Win32 installed-app
  list with search, version, size and uninstall.
- **Toolbox** — floating always-on-top pill (live RAM, Boost, Screenshot, Notepad, Calculator) and
  six tools: screenshot (all monitors → PNG in Pictures), screen recorder (Game Bar → `psr.exe`
  fallback), calculator, notepad, DNS flush (`ipconfig /flushdns`), quick links.
- **Settings** — Start with Windows through the app's own Run value, Smart Boost enable + 50–95 %
  slider + reset, Light/Dark switch, About block with data folder and log path.
- **Theme** — `Styles/Themes/Light.xaml` / `Dark.xaml` warm palettes, `Styles/Controls.xaml`
  templated cards, buttons, toggle switch, slider, pills; `Styles/Icons.xaml` original vector icons.
- **Services** — `PcBoostService`, `MemoryOptimizer`, `ProcessManager`, `ProcessService`,
  `StartupManager`, `AppStartupService`, `DeepCleanupService`, `StorageAnalyzer`, `StorageService`,
  `StorageSenseService`, `DuplicateFinderService`, `InstalledAppService`, `SystemRepairService`,
  `ToolboxService`, `ToolLauncher`, `DefaultBrowserService`, `DefenderStatusService`,
  `WindowsUpdateStatusService`, `ProtectionService`, `TempFileCleaner`, `BrowserCacheCleaner`,
  `RecycleBinService`, `FolderCleaner`, `SafeFileSystem`, `ProcessRunner`, `AppLogger`,
  `SettingsService`; all registered in `ServiceCollectionExtensions`.
- **Safety** — no writes under `%LOCALAPPDATA%\Microsoft\*` or
  `HKCU\Software\Microsoft\PCManager\*`; no URI protocol registration; temp cleaning limited to
  files older than 48 h; browser cleaning limited to cache folders; failed deletes skipped and
  reported rather than retried blindly.
- **Docs & evidence** — `app/README.md` (architecture + per-page behaviour), root `README.md`
  (stack, architecture, six screens), `app/screenshots/` with one Light-theme capture per screen
  and the floating toolbar.

### Stubbed / placeholder behaviour (intentional)
- Programme-level default-browser changes and pop-up blocking are Windows-blocked from third-party
  apps; the cards open the supported Settings pages instead.
- "Check for updates" reads the local service/reboot state and then opens Windows Update; it does
  not install updates.
- Screen recording is delegated to Game Bar (or Steps Recorder); the app does not capture video
  itself.
- Store/MSIX apps are enumerated and can be removed for the current user after confirmation;
  this removal path was not exercised during verification.
- Duplicate detection reports groups only; there is no delete action.

### Fixed
- Deep-uninstall leftover cleanup exported every registry key to the same `.reg` path, so only the last key was recoverable. Each key now gets its own backup file, and leftover cleanup stops before deleting registry keys when the backup fails.

### Added
- Shell command palette (`Ctrl+K`) with page navigation.
- Maintenance readiness and network diagnostics services with tests.
- v7 theme token aliases in both theme dictionaries.

### Added
- User-started download speed test with configurable endpoint and measured Mbps/bytes/time.
- Pop-up management monitor listing visible windows with a persistent per-app allow list.
- Reversible hosts block through the elevated helper (`# BEGIN FPM` / `# END FPM`) with a timestamped backup before every write.

### Changed
- Home content is capped at 900 DIP and centred on maximized windows, so cards no longer stretch across the whole monitor.

### Added
- Local 30-day sighting counter for the pop-up monitor ("Seen Nx in 30 days"), stored only on this PC.
- Speed-test endpoint is remembered across restarts.

### Changed
- Hosts block apply/remove transforms moved into a shared, tested `HostsFileContent` helper used by both the app and the elevated worker.

### Changed
- Home uses a two-column Bento layout above 760 DIP of content width and caps its content at 1280 DIP, instead of stretching the compact stack across maximized windows.

### Fixed
- Protection no longer clips the update banner heading or the Pop-up management heading at the 560 px window width; the banner text wraps and the section actions moved below the description.

### Added
- Home tips carousel with three built-in tips, dots and previous/next controls.
- One-Click Cleanup entry with live memory and disk status chips linking to Memory and Storage.
