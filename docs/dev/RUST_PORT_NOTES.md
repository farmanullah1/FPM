# RUST_PORT_NOTES.md — V10-R0-01 inventory and port plan

Date: 2026-12-21 · Card: V10-R0-01 · Branch: `main` (tree measured at commit `678e510`)
Source of method: `docs/readiness/skills/fpm-rust-anything.md`. The external `rust-anything` skill was not present in this session, so the repo procedure was followed directly (plan §7).
This file is an inventory and plan. It changes no code and no law. Behaviour stays in the C# oracle (L31).

## 1. Measured snapshot

All line counts exclude `bin/`, `obj/`, `target/` and are UTF-8 line counts. Commands used: a Python walk over `app/src`, `app/tests/PCManager.Tests`, `rust/crates` and `git ls-files`.

| Area | Files | Lines | Notes |
|---|---:|---:|---|
| Production C# (`app/src`) | 567 | 75,069 | Core 144/14,829 · Services 229/26,397 · ViewModels 93/20,712 · PCManager 96/11,559 · Helper 5/1,572 |
| WPF XAML (`app/src/PCManager`) | 83 | 12,599 | 55 Views 10,454; 7 controls 348; 6 styles 1,377; 14 assets 338; 1 root |
| C# tests (`app/tests/PCManager.Tests`) | 140 | 23,039 | 136 test files: 874 `[Fact]` + 67 `[Theory]` = 941 test methods; runtime result **1215 / 1215 pass** (theories expand) |
| C# total including tests | 707 | 98,108 | Matches plan §1's ≈ 98.4k / 708 statement (plan count includes one extra generated/helper file) |
| Rust workspace (`rust/crates`) | 117 | 64,434 | FPM-own 27 files / 5,480 lines; vendored 90 files / 58,954 lines (`engine` 67/47,756, `labserver` 23/11,198) |
| Shared data/contracts | — | — | 20 JSON contracts (`contracts/v1`), 1 Windows catalog (304,284 B), 2 rule JSON files, 2 Android JSON assets, 2 `.resx` files |
| Native boundaries | 24 files | — | 67 `[DllImport]` (Services 40, PCManager 22, Helper 5) + 12 `[ComImport]` interfaces (Audio, all in Services/Audio); no `[LibraryImport]` yet |

Language totals measured from the current tree (not assumed):
- C# project split: Core `144 files / 14,829 lines`, Services `229 / 26,397`, ViewModels `93 / 20,712`, PCManager `96 / 11,559` (+ 83 XAML / 12,599), Helper `5 / 1,572`, Tests `140 / 23,039`.
- Rust workspace crates: own `atomic` 322, `framing` 210, `ipc` 1,350, `motw` 399, `nmhost` 382, `pipe` 689, `sidecar` 1,701, `store` 427; vendored `engine` 47,756, `labserver` 11,198.
- Tests: 136 test files / 941 test methods / 1215 runtime cases on 2026-12-21; the C# build is the oracle.

## 2. Component table

Component names follow plan §5.2. "C# files/lines" are production C# only (not tests, not XAML). Directory counts are exclusive where a directory is named; display-layer ViewModels (except AudioGuard) and all XAML are counted under the UI shell row. The rows sum to the 75,069 production C# lines.

| Component | C# files / lines | Tests (files / methods) | Natives / data | Target crate | Risk |
|---|---:|---|---|---|---|
| Core primitives, models, settings, theme tokens, persistence, formatting, layout, input, navigation | 72 / 6,196 | Settings/core/i18n group 18 / 81 | No native calls. Settings, defaults, last-page and transfer files | `fpm-core`, `fpm-settings`, `fpm-i18n` | L–M |
| Rule engine, fact catalog, rule files, overrides, hysteresis/hold/cooldown | 12 / 1,712 | Rules group 5 / 31 | `starter.rules.json` (6,138 B), `rules.schema.json` (2,132 B) | `fpm-rules` | M |
| Cleanup safety, scanning, cleaners, plan freshness, quarantine, history/undo, deep cleanup | 21 / 4,246 | Cleanup/safety group 17 / 131 | Filesystem, reparse points, helper restore point; no COM; cleanup rules/JSON | `fpm-cleanup` | **H** |
| System pages: process, boost/memory, startup, storage, health, protection, restore, troubleshoot, apps, network, desktop, activity, feedback, install, shared abstractions/DI | 143 / 10,611 | Mostly in System/UI/other group 44 / 298 | WMI/`System.Management`, services, registry, command-line tools, Win32 desktop/notifications; `data/debloat` for protection? no | `fpm-system` | M–H |
| Sensors: battery, temperature probes | 5 / 710 | Sensors group 2 / 15 | Win32 battery/query APIs; thermal probes (LibreHardwareMonitor issue) | `fpm-sensors` | M |
| Audio Guard: endpoints, sessions, COM, watcher, battery, power, rules, journal, controller, VMs | 31 / 5,706 | Audio group 9 / 79 | 12 COM interfaces (WASAPI/MMDevice), `cfgmgr32` battery, power/session notifications; ownership journal at `%LOCALAPPDATA%\FPM\audio-guard` | `fpm-audio` (+ `fpm-win`) | **H** |
| Windows debloat: catalog, planner, executor, journal, undo, CLI, VM | 18 / 2,121 | Windows debloat 5 / 49 | Registry writes through helper; `data/debloat/windows/catalog.json` (304,284 B) | `fpm-debloat-win` | **H** |
| Android/ADB debloat: ADB service, package engine, backup/snapshot, first-party list, VMs | 22 / 3,062 | ADB/Android group 12 / 56 | ADB process/socket boundary; `fpm_packages.json` (23,592 B); `uad_lists.json` removed by V10-LIC-01 (risk R7 resolved) | `fpm-adb` | M–H |
| Elevated helper executable | 9 / 1,870 | Helper/elevation group 6 / 32 | 5 `[DllImport]` in `Helper/PipeEndpoint.cs`; typed named-pipe command set; `Core/Elevation` included here | `fpm-helper` | **H** |
| Diagnostics, stability, crash/log/watchdog helpers | 5 / 502 | Part of Settings/core and System groups | No native calls | `fpm-diag` | L–M |
| Native interop declarations (the only `unsafe`/P/Invoke boundary in the port) | 5 / 691 in `Services/Interop`; 24 native-bearing files total | Used by tests above through fakes | 67 `[DllImport]` + 12 `[ComImport]`; includes `NativeMethods.cs`, `.Power.cs`, `.Config.cs`, Authenticode helpers | `fpm-win` | **H** |
| Downloads page/supervisor/browser-integration wrappers over existing Rust sidecar | 15 / 2,694 | Downloads group 14 / 134 | Existing Rust crates + 20 JSON contracts; MOTW; named pipe | `fpm-dl` (+ existing `sidecar`, `pipe`, `ipc`, `store`, `motw`, `nmhost`) | M |
| Toolbox: layout, shortcuts, text tools, AI tool window, file/text pages | 14 / 2,054 | Toolbox/files/tools 3 / 25 | Windows.Media.Ocr/WinRT planned; no native in this directory today | `fpm-tools` | M |
| Agents pages/reports | 6 / 1,233 | Agents group 1 / 10 | No native; local report generation | `fpm-system` or split later | M |
| Organizer | 1 / 60 | 0 | Models only; no service or UI | `fpm-organizer` (post-v2) | M (not built) |
| Documents | 1 / 59 | 0 | Placeholder `IDocumentsService`/service only; plan §1.2 says remove/rename until real | `fpm-dochost` (post-v2) | **H** (placeholder) |
| UI shell, shell services, tray, toolbar, dialogs, localization, motion, all XAML, top-level ViewModels (excluding AudioGuard VMs) | 187 / 31,542 C# + 83 / 12,599 XAML | Mainly System/UI/other group 44 / 298 | Win32 window chrome/Snap Layouts/tray/hotkey/DWM, `Strings.resx` (1,270 keys) + `Strings.ur.resx` (26 keys), visuals/icons | `fpm-ui`, `fpm-app` | **H** |

Cross-cutting assets not owned by a C# row: `installer.iss`, `build-installer.ps1`, `.github/workflows/*` (ci, codeql, release), 11 extension files under `extensions/` (chromium/firefox/shared), 20 contracts, `tools/` Python/PowerShell gates and UIA audits, `rust/fuzz`, `docs/`.

## 3. Dependency graph (port bottom-up)

```
existing Rust (keep): framing, ipc, atomic, store, motw, pipe, sidecar, nmhost, vendored engine + labserver
                 |
             fpm-win  (ONLY crate with unsafe; windows bindings, DACL pipe, RegKey fake, COM scope, DWM, tray/hotkey, WASAPI, cfgmgr32, power)
                 |
             fpm-core (models, paths, normalisation, redaction, errors, AuthorInfo/AppInfo, Hosts)
        /        |          |           \
   fpm-rules  fpm-settings  fpm-i18n    fpm-diag
        \        |          /           /
         fpm-cleanup  (ApprovedPlan, SafetyGuard, scanner, quarantine, history/undo, restore point)
                 |
          fpm-system   fpm-sensors   fpm-audio   fpm-debloat-win   fpm-adb   fpm-tools
                 |         |             |              |             |          |
                 +---------+-------------+--------------+-------------+----------+
                                       |
                         fpm-dl (UI/supervisor over existing crates)
                                       |
                         fpm-ui -> fpm-app (shell, pages, tray, toolbar, dialogs)
                                       |
                         fpm-helper (elevated typed commands, user-only pipe)

post-v2 (after parity v2.0.0): fpm-update, fpm-cleaner-ai, fpm-organizer, fpm-dochost, full MDM features
test-only: fpm-golden (runs exported vectors + differential harness)
```

Rules: `fpm-win` is the bottom and the only `unsafe` crate (L30). Feature crates must not depend on UI crates. No crate outside the allow-list may depend on networking crates (L35; card V10-R0-05). Data files (`data/`, rules, packages, cleanup rules) and `contracts/` are shared by C# and Rust (L36).

## 4. Crate plan

Each row lists the public surface to aim for (≤ 15 functions/types; exact signatures come from the card that creates the crate). Every crate: edition 2024, `#![forbid(unsafe_code)]` except `fpm-win`, `missing_docs`, clippy pedantic, typed errors (`thiserror`), no `unwrap`/`expect` outside tests, `tracing` with redaction.

| Crate | Public API sketch (≤ 15 items) | Depends on | First card |
|---|---|---|---|
| `fpm-win` | `RegKey` trait + `FakeRegKey`; `UserOnlyPipe`; `ComScope`; `Dwm`; `WindowChrome`/Snap pointer; `Hotkey`; `Tray`; `ProcessInfo`; `IconExtractor`; `Wasapi`/endpoint; `BluetoothBattery`; `PowerNotifications`; `TokenJob`; `Authenticode`; `FileIdentity` | `windows` bindings only (licence checked in V10-02) | V10-R0-03 |
| `fpm-core` | `AppPaths`, `normalize_path`, `redact_path`, `CoreError`, `AuthorInfo`, `AppInfo`, `DevInstance`, `HostsDomainValidator`, `HostsFileContent`, `HostsBackupRetention`, `MotionPolicy`, `SplashTiming` | `serde`, `thiserror`, `tracing`, `fpm-win` | V10-R1-01 |
| `fpm-rules` | `RuleFile`, `Rule`, `RuleCondition`, `RuleAction`, `RuleFactCatalog`, `FactSnapshot`, `RuleEngine::evaluate`, `OverrideStore`, `RuleLoadError`, `evaluate_with_hysteresis` | `fpm-core`, `serde`, `serde_json` | V10-R1-02 |
| `fpm-settings` | `Settings` (schema version), `load`, `save_atomic`, `migrate`, `SettingsTransfer::export/import`, `Defaults`, `LastPage` | `fpm-core`, `serde`, existing `store`/`atomic` patterns | V10-R1-03 |
| `fpm-i18n` | `StringTable`, `lookup`, `format`, `Direction`/RTL flag, `ResxConverter` (build-time tool, not runtime parsing) | `fpm-core`; standard library/JSON | V10-R1-04 |
| `fpm-diag` | `DiagPaths`, `redact_log_line`, `CrashReport`, `Watchdog`, `LocalLog`, `DiagnosticInfo` | `fpm-core`, `tracing` | V10-R1-05 |
| `fpm-cleanup` | `ApprovedPlan` (review-constructible only), `SafetyGuard::check`, `Scanner::scan`, `PlanDraft`, `PlanFreshness::validate`, `Executor::execute`, `Quarantine::move/restore`, `History::append/undo`, `RestorePoint` (via helper), `CleanupRule`, `CleanupReport` | `fpm-core`, `fpm-rules`, `fpm-settings`, `fpm-win` | V10-R2-01…04 |
| `fpm-system` | `ProcessService`, `BoostService` (working-set trim only), `StartupService`, `StorageService`, `DiskMap`, `GrowthWatch`, `HealthRunner`, `ProtectionService`, `RestoreService`, `TroubleshootService`, `AgentsService`, `AppsService`, `AppUpdateService`, `NetworkInfo` | `fpm-core`, `fpm-rules`, `fpm-settings`, `fpm-win`, `fpm-helper` protocol | V10-R3-01…11 |
| `fpm-sensors` | `BatteryProbe`, `BatteryReading`, `TemperatureProbe`, `SensorReading`, `UnavailableReason` | `fpm-core`, `fpm-win`; thermal decision Q-V10-09 | V10-R3-09 |
| `fpm-audio` | `AudioGuardController`, `AudioEndpoint`, `AudioSession`, `AudioDeviceWatcher`, `AudioGuardJournal`, `BatteryReader`, `PowerWatcher`, `AudioRuleCoordinator`, `QuietHours`, `AudioGuardState`, `AudioGuardError` | `fpm-core`, `fpm-rules`, `fpm-settings`, `fpm-win` | V10-R4-01…03 |
| `fpm-debloat-win` | `DebloatCatalog`, `DebloatEntry`, `DebloatPlanner`, `DebloatExecutor`, `DebloatJournal`, `DebloatUndo`, `RegistryTweak`, `DebloatError` | `fpm-core`, `fpm-win`, `fpm-helper` protocol | V10-R4-05…06 |
| `fpm-adb` | `AdbLocator`, `AdbClient` (typed args only), `PackageEngine`, `FpmPackageCatalog`, `FpmPackageParser`, `AndroidBackup`, `AndroidRestore`, `DeviceSnapshot`, `AdbError` | `fpm-core`, `fpm-settings`, `fpm-win` process boundary | V10-R4-07…08 |
| `fpm-helper` (bin) | `Command` enum (closed set), `PipeServer` (user-only DACL), `ClientImageCheck`, `Execute`, `Response` | `fpm-core`, `fpm-win`, `serde` | V10-R4-04 |
| `fpm-dl` | existing sidecar commands + `SelfTest`, `Supervisor`, `Discovery`, `IpcClient`, `EngineManifest` (post-v2) | existing `sidecar`/`pipe`/`ipc`/`store`/`motw` | V10-R5-01…03 |
| `fpm-tools` | `ToolRegistry`, `HashTool`, `TextTool`, `ImageTool`, `OcrBridge` (WinRT), `FileRenamePreview`, `JsonXmlTool`, `RegexTool`, `ChecksumBatch` | `fpm-core`, `fpm-win`; new pure crates only after licence row | post-parity / V10-F-TB* |
| `fpm-ui` / `fpm-app` | Toolkit per V10-R0-06: `ThemeTokens`, `MotionKit`, `Shell`, `Navigation`, `CommandPalette`, `Page` trait, `Dialog`, `Popup`, `Toolbar`, `TrayState`, `Accessibility`, `ScrollMemory`; toolkit picked by scorecard, not memory | all feature crates | V10-R0-06, V10-R1-06…07 |
| `fpm-update` | post-v2: `Manifest`, `SignatureVerifier`, `UpdaterState`, `Check`, `Download`, `Verify`, `SelfTest`, `Swap`, `Rollback`, `Consent` | `fpm-core`, `fpm-dl`, allow-listed networking only | V10-UP-01…08 |
| `fpm-golden` (test-only) | `Vector`, `VectorSuite::load`, `run_component`, `diff_report` | `serde_json`, component crates | V10-R0-02 |

Not in this port (explicitly deferred/excluded in v10 §8): remote control/pairing, IP geolocation, MDM Android app/server/website tooling, upstream scripts/binaries. New network use requires the allow-list row and owner approval (L26).

## 5. Vector plan (what to export per component)

Vectors live in `contracts/golden/<component>/*.json` with `{schema, name, input, expected, source}`; they are exported by the V10-R0-02 exporter from the named C# tests, never hand-written (L36). Each file stays below 400 lines.

V10-R0-02 exported the first behaviour group: `contracts/golden/fpm-core/hosts-file-content.json` (7 vectors from `HostsFileContentTests`), documented in `contracts/golden/README.md`. The test-only `fpm-golden` crate loads and validates every file (2 tests); differential replay starts with the first component crate. V10-R1-01 added the `fpm-core` crate and three more behaviour groups exported from `CoreGoldenTests` (`identity.json`, `redaction.json`, `domain-validator.json`; 26 new vectors); `cargo test -p fpm-core` replays all four groups.

| Component | Export from (C# tests) | Input → expected |
|---|---|---|
| `fpm-rules` | `RuleEngineTests`, `RuleFactSnapshotTests`, `RuleCatalogServiceTests`, `CoexistenceMatchTests` | Facts + rule set + overrides + time → fired/suppressed actions, reasons, cooldown/hysteresis/hold results |
| `fpm-settings` | `SettingsV2Tests`, `SchemaMigrationTests`, `SettingsTransferTests`, `DefaultSettingsDriftTests`, `LastPageTests`, `PortableModeTests` | Old/new settings JSON fixtures → migrated values, exported/imported JSON, defaults diff |
| `fpm-i18n` | `LocalizationTests`, `LocalizationCompletenessTests` | Key + culture/args → localized string, missing-key fallback, RTL direction; key set from `Strings.resx`/`Strings.ur.resx` |
| `fpm-core` | `HostsFileContentTests`, `HostsBackupRetentionTests`, `PrivacyTests`, `PortableModeTests`, `NavigationHistoryTests` | Paths, hosts bytes/domains, redaction inputs → normalised/validated outputs; never user paths in logs |
| `fpm-cleanup` | `SafetyGuardTests`, `CleanupPlanFreshnessTests`, `CleanupCommandParserTests`, `QuarantineServiceTests`, `CleanupHistoryTests`, `CleanupProfileTests`, `CleanupReportExporterTests`, `DeepCleanupTests`, `DuplicateRemovalServiceTests`, `AppLeftoverScannerTests`, `TempConsentTests` | Candidate paths/rules/plan → deny/allow verdict, plan freshness verdict, quarantine/history round trip, parsed advanced commands; fixture trees only |
| `fpm-system` | `ProcessPageTests`, `BoostCoordinatorTests`, `BootTimeTests`, `StorageIntelligenceTests`, `StorageMapTests`, `StoragePageTests`, `HealthCheckResultTests`, `HealthCheckRunnerTests`, `HealthCheckViewModelTests`, `HealthOptimizeTests`, `HealthScoreTests`, `ProtectionViewModelPopupTests`, `RestoreTimelineTests`, `TroubleshootServiceTests`, `AgentTests`, `AppUpdateTests`, `AppUsageTrackerTests` | Pure facts/rows → scores, grouping, summaries, typed decisions; no real registry/filesystem deletion |
| `fpm-sensors` | `BatterySensorTests`, `TemperatureSensorTests`, `BatteryReportToolTests` | Probe readings/unavailable reasons → `Unavailable — reason` strings and formatted values; fake probes |
| `fpm-audio` | `AudioGuardCoreTests`, `AudioGuardPowerTests`, `AudioGuardRuleTests`, `AudioGuardSessionTests`, `AudioGuardJournalTests`, `AudioGuardDebounceTests`, `AudioGuardV912Tests`, `BatteryReaderTests` | Audio facts/events/power changes + journal + rules → state transitions, mutes only on connected→disconnected, restore-only-owned, journal text, unavailable battery reasons; fakes |
| `fpm-debloat-win` | `DebloatCatalogTests`, `DebloatEngineTests`, `DebloatSafetyTests`, `DebloatAdvancedTests`, `DebloatPageTests` | Catalog/selection/plan/command input → typed plans, refused actions, journal/undo; fake `RegKey`/registry, never real registry |
| `fpm-adb` | `AdbParserTests`, `AdbPackageSourceTests`, `AdbProvisionerTests`, `AdbServiceTests`, `AdbTestDoubles`, `PackageEngineTests`, `PackageCommandTests`, `AppxPackageParserTests`, `FpmPackageListProviderTests`, `AndroidBackupServiceTests`, `AndroidParityTests` | Sampled ADB output + package lists → parsed packages, debloat tiers, backup snapshots; fake adb |
| `fpm-helper` | `HelperThreatModelTests`, `ElevatedHelperTests`, `DebloatSafetyTests`, `ProtectionViewModelPopupTests` | Closed command payloads + client checks → allowed/denied, response/error; pipe DACL test is `fpm-win` |
| `fpm-dl` / Downloads | `DownloadsContractGoldenTests`, `DownloadsCommandsTests`, `DownloadsClientTests`, `DownloadsDiscoveryTests`, `SidecarHandshakeTests`, `SidecarConnectorTests`, `SidecarRestartPolicyTests`, `DownloadsSidecarSupervisorTests`, `DownloadsFeatureGateTests`, `BrowserIntegrationTests`, `V9_85_DownloadsIntegrationsTests` | Existing `contracts/v1` messages + sidecar faults → identical JSON responses/states; labserver/loopback only |
| `fpm-tools` | `ToolboxLayoutTests`, `AiToolTests`, `FilesPageViewModelTests` | Text/rename/checksum/JSON inputs → deterministic outputs; OCR hardware rows stay owner-gated |
| `fpm-ui` / shell | `NavigationHistoryTests`, `CommandPaletteTests`, `ResponsiveLayoutTests`, `ThemeResolutionTests`, `MotionPolicyTests`, `KeyboardShortcutsTests`, `AccessibilityNameTests`, `GlobalHotkeyTests`, `WindowBoundsTableTests`, `ToolbarRingGeometryTests`, `NotificationCenterTests`, `OnboardingTests`, `HelpSheetTests` | Layout/state/string inputs → layout state, palette matches, focus/accessible-name rules, motion policy; UIA audits remain the live gate |
| `fpm-organizer`, `fpm-dochost`, `fpm-update`, `fpm-cleaner-ai` | No current C# implementation/tests | Define vectors in their post-v2 cards before code; do not fake coverage now |
| Existing Rust contracts | `rust/crates/ipc` tests, `store`, `motw`, `sidecar`, `pipe`, `fuzz` seeds | Keep existing tests; add cross-language vectors in V10-R0-02/V10-R0-07 |

Vector exclusions: no real file deletion, real registry writes, real devices, real downloads/torrents or secrets in any vector. Test names above were read from `app/tests/PCManager.Tests`; exact test method names are copied by the exporter, not from this table.

## 6. Risks and unknowns

| ID | Risk / unknown | Impact | Mitigation / next check |
|---|---|---|---|
| R1 | UI toolkit not chosen; egui/Slint/iced/Tauri differ on UIA/AccessKit, Urdu shaping/RTL, Snap Layouts (`HTMAXBUTTON` vs `HTCLIENT`), IME/rich text, 40 Hz animation | Blocks all UI port cards and 83 XAML views | V10-R0-06 scored spike with prototypes; owner decides Q-V10-01; default highest score |
| R2 | `unsafe` isolation and pipe DACL: current C# pipe has process-default DACL; plan L30 requires `fpm-win` only | Security gap and rebuild of Win32 layer | V10-R0-03 first; user-only DACL test; `cargo geiger -p fpm-win` baseline; all other crates `forbid(unsafe_code)` |
| R3 | Test-vector exporter and differential CI do not exist yet (no `contracts/golden/` or `fpm-golden` crate) | Without them the port cannot prove parity | V10-R0-02 exports first component; V10-R0-07 adds two-job CI (L36) |
| R4 | C# tests have 941 methods and 1215 runtime cases; theory/member-data expansion and test order can make exported IDs unstable | Vector names/source mapping may drift; false differences | Export deterministic case IDs and source test names; start with Fact-only pure components; record exporter format |
| R5 | `Services/Sensors` uses the .NET LibreHardwareMonitor path; a Rust app cannot embed it | CPU package temperature unavailable or needs helper | Q-V10-09 default WMI+NVML with `Unavailable — reason`; verify probes with fake hardware first |
| R6 | Windows-only behavior: WMI, Windows Update/Defender, hosts edits, registry, restore points, Authenticode; only `fpm-win` may call Win32 | Port cards may be blocked or subtly differ from oracle | Typed safe wrappers in `fpm-win`; our own tests with fakes; owner hardware/VM matrix for real flows |
| R7 | Tracked `app/src/Core/Assets/android/uad_lists.json` (845 KB) and its README say it is embedded/fallback, but `PCManager.Core.csproj` embeds only `fpm_packages.json` and `starter.rules.json`, and a grep finds no C# reference to `uad_lists`; V9-93 said UAD-derived data was removed after the GPL-3.0-only gate | Possible licence/compliance and stale-asset issue before ADB port | Resolved 2026-12-22 by V10-LIC-01: `uad_lists.json` and `UAD_NOTICE.txt` removed; keep the `fpm_packages.json` first-party path; user-imported UAD files stay only in the user's data folder |
| R8 | Documents area exposes a 1-file / 59-line `DocumentsService` placeholder; Organizer is models only (1 / 60) | "No stubs" rule and misleading feature audit | V10-00/owner decision: remove or rename placeholder until post-v2 real implementation; no fake capability badges |
| R9 | Newer data schemas: C# settings/quarantine/journals/rules must be read by both builds; newer file must never be overwritten | Data loss during migration or rollback | Read C# files unchanged; fixture tests both directions; schema version checks before every write |
| R10 | Supply chain: 386 Rust packages; `cargo deny`, `cargo audit`, `gitleaks` not installed; pinned 1.100.0 toolchain has incomplete local manifest (used installed 1.100.1) | Unproven dependency/licence/security baseline | V10-02 installs tools and records numbers; CI pins 1.100.0; record the 1.100.1 run as a local note only |
| R11 | No installer built from current tree (`ISCC.exe` missing; last verified V8-23 2026-12-10) | Cannot tag/release or prove upgrade/uninstall now | V10-03 proves C# `v1.0.x` installer first |
| R12 | History rewrite V9-01b not done (Microsoft installer blob in history) and recommended before first `rust-port` push; v10 card policy says do not push `main` except owner authorization | Pushing a branch before rewrite expands what must be rewritten; owner must confirm | V10-R0-08 checks V9-01b status; owner confirmation in session; no force-push by agent |
| R13 | ADB: no Google platform-tools bundled; shelling out to user-chosen `adb.exe` needs path/process safety and multi-device mapping | Package/device errors or security boundary risk | Typed args only, no shell string; fake adb tests; owner matrix; no bundled binaries |
| R14 | Existing Rust sidecar/engine platform: vendored crates already handle network/upstream port; allow-list changes for engine updates need owner approval | Network law L26/L35 could be violated by new crates | Keep existing crates untouched; V10-R0-05 planted-crate test; update NETWORK_ALLOWLIST only with approval |
| R15 | Plan and current docs disagree on some state (e.g. `rust/UPSTREAM.md` "Nothing is vendored yet"; "all v9 cards DONE" vs missing waves; `net8` rollback vs `net10` branch) | Next agent can follow stale advice | V10-00 doc-truth card applies §1.2 fixes; this notes file records the measured truth |
| R16 | Effort: ~98k C# lines incl. tests + 12.6k XAML to re-express, plus ~25 unbuilt features and documents absent; full port is hundreds of sessions | Schedule/quality risk; risk of losing the C# baseline | Strangler phases R0–R7 with working alpha builds; C# frozen except fixes; each phase gate leaves a working tested Rust build; parity before new features (L31) |

Unverified until a later card: upstream MDM release-asset format and Helium browser path (V10-DL-00/V10-UP-01); GitHub remote description/topics/tags (V10-01); UI framework scores (V10-R0-06); performance baseline on the owner PC (V10-R0-04).

## 7. Questions for the owner

These are the plan §18 questions that touch this inventory; defaults apply if unanswered, but they are listed so no decision is silently assumed:

1. Q-V10-01 — UI toolkit after the scored spike (default: highest weighted score, tie → egui; egui has reuse value for MDM widgets).
2. Q-V10-02 — order confirmed S3 (convert everything first, then new features); default S3 per 13:00 owner request.
3. Q-V10-05 — who holds the update-signing ed25519 key (default: owner offline or CI secret; agent never sees it).
4. Q-V10-07 — finish V9-01b history rewrite before the first `rust-port` push (recommended/default yes).
5. Q-V10-09 — CPU temperature approach (default WMI+NVML, `Unavailable — reason` otherwise).
6. Q-V10-10 — owner email for About/README (needed only when supplied; About hides row while null).
7. Q-V10-11 — install Inno Setup 6.x, `cargo-deny`, `cargo-audit`, `gitleaks` on the dev PC.
8. Licences for new crates (image/text/document/OCR/update signing) to be checked in their own cards before adding; no versions or licences assumed here.

## 8. Next action

Per plan §16/§19: **V10-00** (doc truth fixes), then **V10-01** (remote state), **V10-02** (supply-chain gates), then **V10-R0-02** onward. Do not start port code before V10-R0-03 (`fpm-win`) and the V10-R0-02 vector exporter; do not push `main` from a port card (owner authorization only).
