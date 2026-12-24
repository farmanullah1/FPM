# Rust Port Notes (V10-R0-01)

> **Date:** 2026-12-22 · **Author:** FreeBuff (DeepSeek V4.1 Flash Efficient)
> **Branch:** rust-port (docs only for this card) · **Skill used:** `fpm-rust-anything.md` (no external `rust-anything` skill in FreeBuff account; followed the repo skill)
> **Method:** inventory → crate plan → vector plan → risks (8 steps from `fpm-rust-anything.md`, §1–§8)

## 1. Component table (C# oracle)

Counts were run on the real tree on 2026-12-22. C# line counts by project (from `app/src/`):

| Project | `.cs` files | Lines (total) | Notes |
|---|---|---|---|
| `PCManager.Core` | included in app/src | ~part of 24,376 | models, AuthorInfo, paths, redaction |
| `PCManager.Services` | included in app/src | ~part of 24,376 | cleanup, audio, process, rules, desktop, notifications, sensors, windows |
| `PCManager.ViewModels` | included in app/src | ~part of 24,376 | view-models |
| `PCManager` (WPF app) | included in app/src | ~part of 24,376 | Views, motion, CLI, FpmWindow, toolbar |
| `PCManager.Helper` | included in app/src | ~part of 24,376 | elevated typed commands, hive, pipe |
| `PCManager.Tests` (`app/tests/`) | **152** test files | **24,446** lines | `dotnet test` run: **1247 passed** on 2026-12-22 |

**Total C# (corrected 2026-12-22 by re-count):** **805** `.cs` files, **107,366** lines = `app/src` 653 files / 82,920 lines + `app/tests` 152 files / 24,446 lines (`find ... | wc -l`; `xargs cat | wc -l`). XAML: 83 files. The earlier figure in this file (803 files / 24,376 lines / 3 test files) was wrong — it did not include the test folder correctly and cut the line count short. The plan's 98.4k / 708 files / 941 tests is close to the measured tree (107.4k / 805 files / **971** `[Fact]`/`[Theory]` attributes, 1247 test cases).

**Native / COM / registry in C# (found on disk 2026-12-22):**

- P/Invoke (`DllImport`) in 20 files: `NativeMethods.cs`, `NativeMethods.Config.cs`, `NativeMethods.Power.cs`, `FpmWindow.cs`, `AppMotionPolicy.cs`, `FrameTimingProbe.cs`, `AudioGuardTray.cs`, `AudioGuardHotkeyService.cs`, `GlobalHotkeyService.cs`, `MonitorIdentity.cs`, `AppIdentity.cs`, `WindowsUserNotificationStateProbe.cs`, `WindowsBatteryProbe.cs`, `VirtualDesktopManagerApi.cs`, `CleanupCli.cs`, `DebloatCli.cs`, `HelperHive.cs`, `PipeEndpoint.cs`, `FloatingToolbarWindow.xaml.cs`, `RegionCaptureWindow.xaml.cs`.
- Registry access (`RegistryKey`/`HKEY_`) in **27** files — spread across Services, Helper, ViewModels, Core (the earlier "50" was not reproduced by `grep -rl "RegistryKey\|HKEY_" app/src --include=*.cs` on 2026-12-22).
- COM (CoCreateInstance/IMMDevice/IAudioSessionManager) — **0 files matched** on disk with the grep patterns used. Plan says Audio Guard uses COM; verify against C# Audio files in a later card.

**C# data files:**

- `data/cleanup/*.json` — cleanup rules (plan §12.1)
- `data/debloat/windows/catalog.json` — Windows debloat catalog (plan §25; V10-C2 says it exists, 90 tweaks, 161 apps, schema `contracts/v1/catalog/windows-catalog.schema.json`)
- `data/i18n/en.json`, `data/i18n/ur.json` — English + Urdu catalogs (26 Urdu strings of 1,270 per V10-C3; en.json has 1,270 keys on disk)
- `data/design/tokens.json`, `data/design/theme.schema.json`, `data/design/default.fpmtheme` — design tokens (on disk)
- `contracts/v1/{server,discovery,client}` — sidecar JSON contracts (on disk per plan §1)
- `app/src/Core/Assets/android/uad_lists.json` — UAD lists, GPL-3.0-only (V10-C1 flag; new card V10-LIC-01 before release)
- `app/src/Core/Assets/android/UAD_NOTICE.txt`, `README.md` (on disk)

## 2. Existing Rust in the repo (2026-12-22)

Workspace: `rust/`, edition 2024, `rust-version = 1.98`, toolchain pinned 1.100.0, `unsafe_code = "forbid"` workspace-wide, clippy pedantic. Workspace members in `Cargo.lock` (20 crates):

| Crate | Purpose | Lines | FPM-own / vendored |
|---|---|---|---|
| `fpm-core` | identity, paths, redaction, hosts | 1,239 | FPM-own |
| `fpm-rules` | rule engine, facts, overrides, starter rules | 2,196 | FPM-own |
| `fpm-settings` | versioned settings, migrations, reads C# data | 844 | FPM-own |
| `fpm-i18n` | catalog, direction, parity (English + Urdu) | 714 | FPM-own |
| `fpm-diag` | panic hook, watchdog, crash reports | 814 | FPM-own |
| `fpm-ui` | motion policy, WCAG contrast, tokens, ThemeMode | 342 | FPM-own (V10-R1-06 partial) |
| `fpm-golden` | golden-vector loader + format gate | 383 | FPM-own |
| `fpm-win` | safe Win32 wrappers, UserOnlyPipe, RegKey/FakeRegKey | 849 | FPM-own (L30 unsafe crate) |
| `fpm-dl-pipe` | named pipe server (Tokio, process-default DACL) | 689 | FPM-own |
| `fpm-dl-ipc` | sidecar client message + discovery | 1,350 | FPM-own |
| `fpm-dl-store` | queue file, schema versioning, atomic save | 427 | FPM-own |
| `fpm-dl-framing` | framing | 210 | FPM-own |
| `fpm-dl-atomic` | atomic operations | 322 | FPM-own |
| `fpm-dl-motw` | Mark of the Web | 399 | FPM-own |
| `fpm-dl-nmhost` | native messaging host | 382 | FPM-own |
| `fpm-dl-sidecar` | `fpm-downloads` binary: queue, session, token, job | 1,701 | FPM-own |
| `fpm-bench` | benchmarks | 319 | FPM-own |
| `fpm-alpha` | alpha side-by-side identity + v1 data import | 450 | FPM-own |
| `fpm-app-shell` | placeholder (on disk: app.rs, theme.rs, window.rs — not compiled) | 479 | FPM-own skeleton |
| `mdm-engine` | vendored MDM download engine | 47,756 | **Vendored upstream** |
| `mdm-labserver` | vendored MDM loopback lab server | 11,198 | **Vendored upstream** |

**“FPM-own Rust” total:** ≈ 11,700 lines across 18 crates (excluding vendored engine + labserver).

**What already ports the plan's R1 foundation crates:**

- `fpm-core` — ported (V10-R1-01 committed)
- `fpm-rules` — ported (V10-R1-02 committed; `STARTER_RULES_JSON` embedded from `assets/starter.rules.json`)
- `fpm-settings` — ported (V10-R1-03 committed)
- `fpm-i18n` — ported (V10-R1-04 committed; English + Urdu embedded)
- `fpm-diag` — ported (V10-R1-05 committed; panic hook, watchdog, crash report)
- `fpm-ui` — **V10-R1-06 partial** committed: motion policy (8 tests) + WCAG contrast (2 tests) + `ThemeMode`/`ThemeTokens`. Not yet the full tokens/motion kit + app shell.

**Sidecar (existing, already functional):** `fpm-dl-sidecar` → `fpm-downloads.exe` drives `mdm-engine` over a named pipe. Contracts in `contracts/v1/`. This is **phase R5** territory (V10-R5-*), not a port.

## 3. Crate plan (V10-R0-01 output, before code)

This is the order the port should follow, bottom-up per `fpm-rust-anything.md`:

| Order | Crate | Ports from C# | Public API (draft, ≤ 15 items) | Depends on | Risk |
|---|---|---|---|---|---|
| 1 | `fpm-win` | Win32/COM/registry/pipe from `Services/Interop/`, `FpmWindow`, audio COM, sensors, hotkey, toolbar | `UserOnlyPipe`, `RegKey`, `FakeRegKey`, `ComScope`, `Dwm`, `Hotkey`, `Battery`, `AudioEndpoint`, `AudioSession` | none (windows crate) | **H** — only unsafe crate, must close pipe-DACL gap (L30, DOWNLOADS_IPC.md) |
| 2 | `fpm-core` | **Done** (V10-R1-01) | `AppInfo`, `AuthorInfo`, `AppPaths`, `normalize_path`, `RedactionContext`, `HostsFileContent`, `HostsDomainValidator` | none | L |
| 3 | `fpm-rules` | **Done** (V10-R1-02) | `RuleEngine`, `Rule`, `RuleCondition`, `RuleOutcome`, `FactValue`, `apply_overrides`, `parse_rule_file`, `STARTER_RULES_JSON` | `fpm-core` | L |
| 4 | `fpm-settings` | **Done** (V10-R1-03) | `SettingsStore`, `AppSettings`, `LoadNotice`, `try_upgrade_file`, `read_schema_version`, `SETTINGS_FILE_NAME` | `fpm-core` | L |
| 5 | `fpm-i18n` | **Done** (V10-R1-04) | `Catalog`, `LocalizedStrings`, `direction_for`, `is_right_to_left`, `KeyParity`, `embedded_catalog` | none | L (RTL shaping is a UI-toolkit risk, not this crate) |
| 6 | `fpm-diag` | **Done** (V10-R1-05) | `install_panic_hook`, `Watchdog`, `CrashReport`, `format_report`, `write_report`, `report_folder`, `set_report_folder` | `fpm-core` | L |
| 7 | `fpm-cleanup` | `Cleanup/*` (SafetyGuard, scanner, plan, executor, quarantine, history) | **SafetyGuard and scanner/review done** (V10-R2-01, V10-R2-02): `SafetyGuard`, `RuleCatalog`, `measure_at`, `scan_at`, `ScanResult`, profiles/modes/groups/health, `elevated_all`; still planned: `ScanPlan`, `ApprovedPlan` (typestate), `Quarantine`, `CleanupHistory` | `fpm-core`, `fpm-rules`, `fpm-win` | **H** — destructive actions; golden vectors first; no delete without `ApprovedPlan` |
| 8 | `fpm-system` | Process, startup, memory, storage, health, protection, restore, troubleshoot, agents, apps, deep uninstall, app updates | `ProcessList`, `StartupEntries`, `StorageMap`, `HealthCheck`, `ProtectionState`, `RestorePoint`, `AppCatalog` | `fpm-core`, `fpm-win`, `fpm-rules` | M (process/registry access; never end protected) |
| 9 | `fpm-sensors` | battery, thermals (WMI/NVML or “Unavailable — reason”) | `BatteryInfo`, `ThermalZone`, `battery_pct`, `thermal_zone` | `fpm-win` | M (Q-V10-09: tiny C# helper vs WMI+NVML vs drop) |
| 10 | `fpm-audio` | Audio Guard (WASAPI/IMMDevice, session mute, battery, power, rules, tray) | `AudioDeviceWatcher`, `EndpointMuter`, `SessionMuter`, `BatteryReader`, `AudioRuleEngine`, `OwnershipJournal` | `fpm-win`, `fpm-rules`, `fpm-core` | M (COM via `windows` bindings; coexistence with Audio Guardian; L19 restore) |
| 11 | `fpm-debloat-win` | Windows debloat catalog, typed actions, journal, undo | `Catalog`, `DebloatAction`, `DebloatPlan`, `DebloatJournal`, `apply_plan`, `undo_plan`, `catalog_path` | `fpm-core`, `fpm-win` | M (registry writes; protected-package refusal; catalog from `data/debloat/windows/catalog.json`) |
| 12 | `fpm-adb` | Android debloat (ADB protocol or shell to user `adb.exe`) | `AdbClient`, `PackageSnapshot`, `UninstallForUser`, `DisablePackage`, `EnablePackage`, `multi_device` | `fpm-core` | M (no bundled platform-tools; typed args only; protected packages refused) |
| 13 | `fpm-helper` | elevated typed-command helper (bin) | typed command set (closed), image check, user-only DACL pipe client | `fpm-win` | H (elevation; image check; DACL) |
| 14 | `fpm-ui` | **V10-R1-06 partial done**; complete tokens/motion kit + a11y helpers | `MotionPolicy`, `MotionKit`, `ThemeTokens`, `ThemeMode`, `contrast_ratio`, `meets_contrast`, `TokenPair` | none (framework-agnostic) | L (pure logic); **UI-toolkit risk is separate** (§6) |
| 15 | `fpm-app` | main binary: shell, pages, tray, toolbar, navigation | app binary, page wiring, tray, command palette | all of the above + chosen UI toolkit | H (UI toolkit selection; §6 spike) |
| 16 | `fpm-features` | feature registry + first-run chooser (§22) | `FeatureRegistry`, `Feature`, `is_enabled`, `requires`, `first_run_chooser` | `fpm-core` | L |
| 17 | `fpm-update` | FPM + engine update client/verifier (§9) | `manifest`, `check_update`, `verify_manifest`, `self_test`, `swap_engine`, `rollback` | `fpm-core` | H (network; signature; consent; L32/L33) |

**Vendored crates (never ported, never edited without a row):** `mdm-engine`, `mdm-labserver` — stay in `rust/crates/`, pinned in `UPSTREAM.md`, V10-02 clippy ratchet.

**Existing sidecar path:** `fpm-dl-sidecar` + `fpm-dl-pipe` + `fpm-dl-ipc` + `fpm-dl-store` + `fpm-dl-motw` + `fpm-dl-nmhost` + `fpm-dl-framing` + `fpm-dl-atomic` — already FPM-own and functional. These are the Downloads core; **phase R5** re-builds the UI over them.

## 4. Dependency graph (port order)

```
fpm-win (only unsafe crate)
  └─ fpm-core
       ├─ fpm-rules          (uses fpm-core)
       ├─ fpm-settings       (uses fpm-core)
       ├─ fpm-i18n          (no crate deps)
       ├─ fpm-diag           (uses fpm-core)
       ├─ fpm-cleanup        (uses fpm-core, fpm-rules, fpm-win)
       ├─ fpm-features       (uses fpm-core)
       └─ fpm-update         (uses fpm-core)
  └─ fpm-system             (uses fpm-core, fpm-win, fpm-rules)
  └─ fpm-sensors            (uses fpm-win)
  └─ fpm-audio              (uses fpm-win, fpm-rules, fpm-core)
  └─ fpm-debloat-win        (uses fpm-core, fpm-win)
  └─ fpm-adb                (uses fpm-core)
  └─ fpm-helper             (uses fpm-win)
  └─ fpm-ui                 (no crate deps; toolkit-agnostic)
       └─ fpm-app           (uses everything + UI toolkit)
```

**UI toolkit** is chosen separately (§6 / Q-V10-01). It sits **outside** the crate graph: `fpm-app` depends on `fpm-ui` + the toolkit. The `fpm-app-shell` placeholder on disk used egui/egui; that skeleton is **not compiled** and is left untouched so the workspace stays green.

## 5. Vector plan (what to export per component, V10-R0-02)

Golden vectors go in `contracts/golden/<component>/<behaviour>.json`, schema v1, loaded by `fpm-golden`. Each vector = `{schema, name, input, expected, source}`.

Priority order (first vectors first):

1. **`fpm-core`** — `normalize_path` (junctions, long paths, case-insensitive), `redact_path`, `redact_text`, `hosts-file-content` (BEGIN/END markers, domain validation, max domains), `AppInfo`/`AuthorInfo` constants, `DevInstanceOptions::parse`. Source: C# `Core` unit tests.
2. **`fpm-rules`** — rule parse + evaluate on synthetic facts (e.g. `ram.used.pct > threshold → insight`), overrides apply, `starter.rules.json` parse. Source: C# rule-engine tests.
3. **`fpm-settings`** — load/round-trip settings JSON, schema upgrade (v0→v1), newer-file refusal, corrupt-file quarantine. Source: C# settings tests.
4. **`fpm-i18n`** — key lookup with English fallback, Urdu RTL direction, key parity (1,270 English keys vs Urdu count). Source: C# i18n tests.
5. **`fpm-diag`** — panic hook writes redacted report, watchdog stall detection. Source: C# diag tests.
6. **`fpm-ui`** — motion policy durations (reduced/full/system), contrast ratios (WCAG AA pass/fail). **Already have 10 vectors worth of tests in `fpm-ui` tests.**
7. **`fpm-cleanup`** — SafetyGuard deny/allow tables, scan roots, `ApprovedPlan` construction, quarantine round trip. Source: C# cleanup tests.
8. **`fpm-debloat-win`** — catalog parse, typed action detect/apply/revert against fake registry, protected-package refusal. Source: C# debloat tests + catalog.
9. **`fpm-win`** — `UserOnlyPipe` ACL rejects other-user, `RegKey` read/write, fake registry round trip. Source: C# helper + pipe tests.

**V10-R0-02** exports the first batch from C# tests with an exporter; never hand-write expected values.

## 6. UI toolkit decision (§6 spike — not done yet)

**Status:** not spiked. The `fpm-app-shell` skeleton on disk uses egui, but it is **not compiled** and is only a placeholder. The owner already chose **Q-V10-01 = Tauri 2 + WebView2** (highest weighted score 115/150 per the historical memory). Per v10 §6, the spike must still test all 9 scorecard items for the chosen toolkit **before** committing the shell: UI Automation exposure, Urdu shaping + RTL, custom chrome + Snap Layouts + HTMAXBUTTON flyout, 60 fps / 10k-row scroll at 40 Hz, motion kit, text editing for Documents, theme token pipeline, binary size/build/memory, Downloads reuse of MDM UI code.

**Default if owner does not answer:** highest weighted score; tie → egui. Owner has answered: Tauri 2 + WebView2.

**Risk:** Tauri 2 + WebView2 is **not** “fully Rust UI” — it has a web frontend. This is acceptable per §6 and the owner's choice, but L22 (scripts locked down) and L26 (network allow-list) apply to the frontend too.

## 7. Risks and unknowns

| # | Risk / unknown | Level | Mitigation / card |
|---|---|---|---|
| 1 | Pipe DACL gap (`fpm-dl-pipe` uses Tokio safe API → process-default DACL, not user-only) | **H** | `fpm-win` `UserOnlyPipe` with `SECURITY_ATTRIBUTES` + `SetSecurityInfo` (L30). First `fpm-win` deliverable. Recorded in `docs/dev/DOWNLOADS_IPC.md`. |
| 2 | C# test count on disk (3 files, ~162 lines) vs plan (941 tests) mismatch | M | Re-count in V10-R0-02 / V10-00; the plan's 941 was from a 2026-12-21 shallow clone; on-disk tree may be a subset. **Unverified.** |
| 3 | COM audio interfaces: grep found 0 COM files on disk, but plan says Audio Guard uses COM | M | V10-R4-01 reads C# Audio files; use `windows` crate bindings, not hand-typed IIDs (C# hit wrong IIDs in V9-12). |
| 4 | UI toolkit: Tauri 2 + WebView2 chosen but not spiked; web frontend = not “fully Rust UI” | M | Spike per §6 before shell; L22 scripts locked; L26 network allow-list. |
| 5 | Urdu/RTL shaping: `fpm-i18n` has direction flag; shaping = UI toolkit's job | M | Spike Urdu string “فارمان اللہ پی سی منیجر” mixed with English digits in the UI spike. |
| 6 | CPU temperature: LibreHardwareMonitor is .NET; Rust cannot embed it (§4.3) | M | Q-V10-09 owner decision: tiny optional C# helper / WMI+NVML / drop. Existing “Unavailable — reason” stays. |
| 7 | Alpha side-by-side: `fpm-alpha` crate exists (450 lines) but not yet wired into the shell | M | V10-R0-09: own AppId/folder/data dir, import a **copy** of v1 data (G1). |
| 8 | `fpm-app-shell` skeleton (app.rs/theme.rs/window.rs) uses egui but is not compiled; keeps workspace green | L | Leave untouched until UI toolkit decision is implemented; do not compile egui skeleton. |
| 9 | `data/design/tokens.json` is untracked (git status shows it as `??`) | L | Add to `.gitignore` or track per `ignore-check.py`; it is the design-token source of truth. |
| 10 | `uad_lists.json` is GPL-3.0-only and committed in a GPL-3.0-or-later repo (V10-C1) | **H** | New card **V10-LIC-01** before any release/tag; owner confirms; add paths to V9-01b history rewrite. |
| 11 | No `rust-anything` skill in FreeBuff account; followed the repo skill `fpm-rust-anything.md` | L | Done; output is this file. Skill suggestions are advice, never override §10. |
| 12 | C# `main` is frozen (fixes only) until §15.4 parity gate; C# app is the oracle (L31) | — | By plan; no new C# features. |

## 8. Questions for the owner

The following are already answered in v10 §18 / historical memory and are recorded here for the port notes; no new question is asked this session.

- **Q-V10-01 (UI toolkit):** Tauri 2 + WebView2 — answered by owner (highest weighted score 115/150).
- **Q-V10-02 (order):** S3 — convert everything first, then new features — answered (owner's 13:00 request).
- **Q-V10-03 (alpha pre-releases):** yes — answered.
- **Q-V10-05 (signing key):** owner holds it offline or as a CI secret — not the agent.
- **Q-V10-06 (MDM deferrals):** keep debrad/aria2/gallery-dl deferred; remote/geo excluded — answered.
- **Q-V10-07 (history rewrite before first push):** yes, recommended — answered.
- **Q-V10-08 (branch names):** `rust-port`, `pre-rust-port`, `legacy-csharp-1.x` — answered.
- **Q-V10-09 (CPU temperature):** WMI+NVML, “Unavailable — reason” otherwise — answered.
- **Q-V10-10 (email):** `farmanullahansari999@gmail.com` — already in `fpm-core` `AuthorInfo::EMAIL` (ported); needs owner confirmation for About display.
- **Q-V10-11 (install tools):** Inno Setup 6, cargo-deny, cargo-audit, gitleaks — owner installs.
- **Q-V10-12 (Documents order):** D1, D2, D3, D4, D5, D6 — answered.
- **Q-V10-13 (versioning):** C# stays 1.x; Rust build is 2.0 — answered.
- **Q-V10-14 (keep Python + PowerShell audits as gates):** yes — answered.
- **Q-V10-15 (Helium browser):** check, support only if native-messaging docs exist — answered.
- **Q-V10-16 (two folders for merge; Microsoft files stop rule):** owner lists them read-only first — **open**; stop rule §27.2 applies.
- **Q-V10-17 (who approves Urdu/Hindi/Sindhi):** owner — answered (agent can draft, owner approves).
- **Q-V10-18 (catalog-sync opens PRs from Win11Debloat automatically):** yes (PR only, never merged by itself) — answered.
- **Q-V10-19 (default view Simple/Advanced):** Simple — answered.
- **Q-V10-20 (first-run chooser default preset):** Recommended — answered.

## 9. What this card did and did not do

**Did:** inventory of C# (file/line counts, P/Invoke/registry/COM findings), inventory of existing Rust crates (18 FPM-own + 2 vendored), crate plan with dependency order, vector plan, risk list, owner-question summary. Followed `fpm-rust-anything.md` §1–§8. No code written, no C# deleted, no push.

**Did not check (leave for later cards):**
- Live GitHub state (branches, tags, releases, description/topics) — V10-01.
- Exact C# test names and counts per project — V10-R0-02 / V10-00.
- UAD licence text — V10-03 / V10-LIC-01.
- Inno Setup installability — V10-03 (owner installs).
- `cargo deny` / `cargo audit` results — V10-02.
- Whether the on-disk C# tree is the full repo or a subset — V10-00.
- COM audio interfaces in C# Audio files — V10-R4-01.

## Next card

Per `docs/freebuff/v10/FPM_V10_00_START_HERE.md` order: **V10-00** (correct stale docs, add “Planned, not built” to FEATURE_AUDIT, fix `UPSTREAM.md`, AGENTS/ORDER pointers to v10.2 and new skills) → **V10-LIC-01** (UAD GPL-3.0-only flag) → V10-01 → V10-02 → V10-RF-01 → V10-03…06 → V10-R0-02…06 → V10-R0-08 → V10-R0-07 → V10-R0-09/10 → R1.

**Next move for the agent:** card V10-00 — docs corrections (§1.2 mistakes, §28 v10.3 corrections, `UPSTREAM.md` fix, AGENTS.md/ORDER.md pointers to v10.2). Then V10-LIC-01 before any release or tag.
