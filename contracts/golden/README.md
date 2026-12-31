# Golden vectors (shared behaviour contracts)

Card V10-R0-02. This directory holds **golden vectors** for the Rust port: C# input → expected
output pairs exported by the C# oracle. The C# app defines correct behaviour until the parity gate
(L31). The same files are run by the C# oracle and by Rust tests (L36); never hand-write expected
values.

## Layout

- `contracts/golden/<component>/<behaviour>.json`
  - `<component>` is the target Rust crate name from `docs/dev/RUST_PORT_NOTES.md`
    (for example `fpm-core`, `fpm-rules`, `fpm-cleanup`).
  - `<behaviour>` is one behaviour group (for example `hosts-file-content`).
  - One file holds the vectors for one behaviour group. Keep each file under 400 lines.
  - All files are UTF-8 without BOM, use LF newlines, and end with one newline.
    `.gitattributes` checks `contracts/golden/**` out with LF on every platform; the CI
    `golden-diff` job exports the C# oracle, compares it with `contracts/golden` and runs
    `cargo test -p fpm-golden -p fpm-core -p fpm-rules -p fpm-settings -p fpm-cleanup -p fpm-system -p fpm-sensors --locked` on the oracle
    files (L36).

## File format

Each file is a JSON array of vector objects. Every vector has exactly these fields:

```json
[
  {
    "schema": 1,
    "name": "apply-block-adds-markers-and-domains",
    "input": {
      "operation": "applyBlock",
      "content": "# Copyright (c) 1993-2009 Microsoft Corp.\r\n127.0.0.1 localhost\r\n::1 localhost\r\n",
      "domains": ["ads.example.com", "tracker.example.net"]
    },
    "expected": {
      "content": "# Copyright (c) 1993-2009 Microsoft Corp.\r\n127.0.0.1 localhost\r\n::1 localhost\r\n\r\n# BEGIN FPM\r\n0.0.0.0 ads.example.com\r\n0.0.0.0 tracker.example.net\r\n# END FPM\r\n",
      "blockedDomains": 2,
      "hasBlock": true
    },
    "source": "HostsFileContentTests.ApplyBlock_AddsMarkersAndDomains_AndPreservesExistingLines"
  }
]
```

| Field | Type | Meaning |
|---|---|---|
| `schema` | integer | Format version. Must be `1`. |
| `name` | string | Stable vector name, unique inside the file. Lower-case kebab-case. |
| `input` | object | Complete input for the behaviour. Its shape is documented by the component's vectors. |
| `expected` | object | Exact C# oracle output for `input`. Never edited by hand. |
| `source` | string | C# test class and method that proves the behaviour, for example `HostsFileContentTests.HasBlock_IsCaseInsensitive`. |

Do not add other fields. Unknown fields, duplicate names, a missing required field, a non-object
`input`/`expected`, or a file of 400 lines or more is an error.

## Exporter

The exporter is a C# test that calls the production C# oracle for the same inputs as the named
C# tests and serializes the outputs. In normal test runs it **verifies** that the committed file
matches the current oracle; a difference fails the test. Set `FPM_EXPORT_GOLDEN=1` to rewrite the
file from the C# tests:

```bash
# From the repo root (Git Bash)
FPM_EXPORT_GOLDEN=1 dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj \
  --filter "FullyQualifiedName~GoldenVectorExporterTests|FullyQualifiedName~CoreGoldenVectorExporterTests|FullyQualifiedName~SafetyGuardGoldenVectorExporterTests|FullyQualifiedName~Cleanup"
```

```powershell
# From the repo root (PowerShell)
$env:FPM_EXPORT_GOLDEN = '1'
dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj `
  --filter "FullyQualifiedName~GoldenVectorExporterTests"
Remove-Item Env:\FPM_EXPORT_GOLDEN
```

Normal check (no environment variable):

```bash
dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj \
  --filter "FullyQualifiedName~GoldenVectorExporterTests|FullyQualifiedName~CoreGoldenVectorExporterTests|FullyQualifiedName~SafetyGuardGoldenVectorExporterTests|FullyQualifiedName~Cleanup"
```

The test-only Rust crate `fpm-golden` (`rust/crates/golden`) loads every file under
`contracts/golden/` and enforces this format in Rust:

```bash
cd rust && cargo test -p fpm-golden
```

Currently exported components:

| Component | Behaviour file | Vectors | Source tests |
|---|---|---:|---|
| `fpm-core` | `fpm-core/hosts-file-content.json` | 7 | `HostsFileContentTests` |
| `fpm-core` | `fpm-core/identity.json` | 9 | `CoreGoldenTests` |
| `fpm-core` | `fpm-core/redaction.json` | 6 | `CoreGoldenTests` |
| `fpm-core` | `fpm-core/domain-validator.json` | 10 | `CoreGoldenTests` |
| `fpm-settings` | `fpm-settings/schema-version.json` | 9 | `SchemaMigrationTests` |
| `fpm-rules` | `fpm-rules/engine-sequences.json` | 4 | `RuleGoldenTests` |
| `fpm-rules` | `fpm-rules/engine-matchers.json` | 4 | `RuleGoldenTests` |
| `fpm-rules` | `fpm-rules/engine-overrides-loader.json` | 5 | `RuleGoldenTests` |
| `fpm-cleanup` | `fpm-cleanup/safety-guard.json` | 15 | `SafetyGuardTests` |
| `fpm-cleanup` | `fpm-cleanup/rule-catalog-empty.json` | 1 | `CleanupCatalogTests` |
| `fpm-cleanup` | `fpm-cleanup/rule-catalog-browsers-ai.json` | 1 | `CleanupCatalogTests` |
| `fpm-cleanup` | `fpm-cleanup/rule-catalog-dev-probable.json` | 1 | `CleanupCatalogTests` |
| `fpm-cleanup` | `fpm-cleanup/scanner-measure.json` | 3 | `CleanupScannerTests` |
| `fpm-cleanup` | `fpm-cleanup/scanner-scan.json` | 1 | `CleanupScannerTests` |
| `fpm-cleanup` | `fpm-cleanup/byte-formatter.json` | 1 | `CleanupByteFormatterTests` |
| `fpm-cleanup` | `fpm-cleanup/cleanup-profiles.json` | 2 | `CleanupLogicTests` |
| `fpm-cleanup` | `fpm-cleanup/cleanup-modes.json` | 1 | `CleanupLogicTests` |
| `fpm-cleanup` | `fpm-cleanup/cleanup-groups.json` | 2 | `CleanupLogicTests` |
| `fpm-cleanup` | `fpm-cleanup/cleanup-health.json` | 2 | `CleanupLogicTests` |
| `fpm-cleanup` | `fpm-cleanup/cleanup-text.json` | 3 | `CleanupLogicTests` |
| `fpm-cleanup` | `fpm-cleanup/elevated-targets.json` | 1 | `CleanupLogicTests` |
| `fpm-cleanup` | `fpm-cleanup/plan-approval.json` | 8 | `CleanupCommandParserTests` |
| `fpm-cleanup` | `fpm-cleanup/plan-clarifications.json` | 12 | `CleanupCommandParserTests` |
| `fpm-cleanup` | `fpm-cleanup/plan-freshness.json` | 6 | `CleanupCommandParserTests` |
| `fpm-cleanup` | `fpm-cleanup/report-model.json` | 3 | `CleanupLogicTests` |
| `fpm-cleanup` | `fpm-cleanup/quarantine-history.json` | 4 | `CleanupQuarantineGoldenVectorExporterTests` |
| `fpm-cleanup` | `fpm-cleanup/deep-cleanup-window.json` | 2 | `DeepCleanupGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/process.json` | 2 | `ProcessGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/startup.json` | 2 | `StartupGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/boot-time.json` | 2 | `BootTimeGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/memory.json` | 3 | `MemoryGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/boost-texts.json` | 1 | `BoostGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/boost-visual.json` | 1 | `BoostGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/boost-consent.json` | 1 | `BoostGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/boost-runs.json` | 1 | `BoostGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/growth-watch.json` | 1 | `GrowthWatchGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/growth-watch-forecasts.json` | 1 | `GrowthWatchGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/growth-watch-texts.json` | 1 | `GrowthWatchGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/storage-map.json` | 1 | `StorageMapGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/storage-map-texts.json` | 1 | `StorageMapGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/files-rules.json` | 1 | `FilesPageGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/files-ordering.json` | 1 | `FilesPageGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/restore-troubleshoot.json` | 1 | `RestoreTroubleshootGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/agents-catalog.json` | 1 | `AgentGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/agents-sandbox.json` | 1 | `AgentGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/agents-models.json` | 1 | `AgentGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/agents-report.json` | 1 | `AgentGoldenVectorExporterTests` |
| `fpm-sensors` | `fpm-sensors/sensors-battery.json` | 1 | `SensorsGoldenVectorExporterTests` |
| `fpm-sensors` | `fpm-sensors/sensors-temperature.json` | 1 | `SensorsGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/apps-hub.json` | 1 | `AppsGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/app-updates.json` | 1 | `AppsGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/deep-uninstall.json` | 1 | `AppsGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/appx.json` | 1 | `AppsGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/app-leftovers.json` | 1 | `AppsGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/app-usage.json` | 1 | `AppsGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/settings-sections.json` | 1 | `SettingsHelpGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/home-tips.json` | 1 | `SettingsHelpGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/feedback-compose.json` | 1 | `SettingsHelpGoldenVectorExporterTests` |
| `fpm-system` | `fpm-system/privacy-report.json` | 1 | `SettingsHelpGoldenVectorExporterTests` |

## Rules for new vectors

1. Add or change the behaviour test in `app/tests/PCManager.Tests` first. The C# build is the
   oracle.
2. Add the case to the exporter's vector builder, with `source` naming that C# test.
3. Run the exporter with `FPM_EXPORT_GOLDEN=1`, then run the normal test and the C# test suite.
4. Keep one behaviour group per file and each file under 400 lines. Split the group when it grows.
5. Never include real user paths, registry data, device data, downloads/torrents, credentials or
   secrets. Use synthetic fixtures only.
6. Do not relax or delete a vector to make Rust pass. Log a difference in
   `docs/dev/PORT_DIFFERENCES.md` and decide it there (L36).


## Card V10-R3-05 health vectors

The health check and score vectors live under `contracts/golden/fpm-system/`:
`health-check.json`, `health-cards.json`, `health-cards-stopped.json`, `health-verdicts.json`,
`health-markdown.json`, `health-score.json`, `health-score-deductions.json`,
`health-score-unavailable.json` and `health-score-edges.json` (9 files / 1 vector each, 9
behaviours total). They come from `HealthCheckGoldenVectorExporterTests` and
`HealthScoreGoldenVectorExporterTests` in `app/tests/PCManager.Tests/`. The score files split
the eight cases and band checks across four files to stay under the 400-line file limit; the
Rust `health_score_golden` test replays all four.

## Card V10-R3-10 apps vectors

The Apps hub, Deep uninstall, App updates, Appx, app leftovers and app usage vectors live under
`contracts/golden/fpm-system/`: `apps-hub.json`, `app-updates.json`, `deep-uninstall.json`,
`appx.json`, `app-leftovers.json`, `app-usage.json` (6 files / 1 vector each, 6 behaviours total,
totals 66 files / 167 vectors). They come from `AppsGoldenVectorExporterTests` in
`app/tests/PCManager.Tests/` and replay in `rust/crates/system/tests/apps_golden.rs`.

## Card V10-R3-11 settings, tips, feedback and privacy vectors

The Settings section catalog, Home tips, Feedback composer and Privacy report vectors live under
`contracts/golden/fpm-system/`: `settings-sections.json`, `home-tips.json`, `feedback-compose.json`,
`privacy-report.json` (4 files / 1 vector each, 4 behaviours total, totals 70 files / 171 vectors).
They come from `SettingsHelpGoldenVectorExporterTests` in `app/tests/PCManager.Tests/` and replay
in `rust/crates/system/tests/settings_help_golden.rs`. The Feedback vectors use CRLF line endings
because the C# oracle uses `StringBuilder.AppendLine` on Windows.

## Card V10-R3-12 Toolbox, notifications and Capture & Act vectors

The Toolbox catalog, shortcut rules, toolbar layout, text cleaner, unit/color values, notification
history and Capture & Act helpers live under `contracts/golden/fpm-system/`:
`toolbox-catalog.json`, `toolbox-shortcuts.json`, `toolbox-layout.json`, `text-cleaner.json`,
`unit-colors.json`, `notifications.json`, `capture-tools.json` (7 files / 1 vector each, 7 behaviours,
totals 77 files / 178 vectors). They come from `ToolboxGoldenVectorExporterTests` and
`CaptureGoldenVectorExporterTests` in `app/tests/PCManager.Tests/` and replay in
`rust/crates/system/tests/{toolbox_golden,text_tools_golden,capture_tools_golden}.rs`.

## Card V10-R4-01 Audio Guard vectors

The Audio Guard controller, ownership journal, versioned list, debouncer and guardian-name vectors live under
`contracts/golden/fpm-audio/`: `controller-blocked-journal.json`, `controller-cap.json`,
`controller-coexistence.json`, `controller-disable-dispose.json`, `controller-failures.json`,
`controller-lifecycle.json`, `controller-mute.json`, `controller-ownership.json`, `controller-pause.json`,
`controller-recovery.json`, `controller-restore.json`, `controller-session-guard.json`,
`controller-session-mute.json`, `controller-session-recovery.json`, `controller-settings.json`,
`debouncer.json`, `guardian-name.json`, `journal-file.json`, `journal-file-blocked.json` and
`versioned-list.json` (20 files / 1 vector each, 20 behaviours; totals then 97 files / 198 vectors). They come from
`AudioGuardGolden*Tests` in `app/tests/PCManager.Tests/` and replay in
`rust/crates/audio/tests/{audio_golden.rs,golden/*.rs}`.

## Card V10-R4-02 Audio Guard power and rule vectors

Battery aggregation, quiet hours, Audio Guard facts and rule coordinator vectors live under
`contracts/golden/fpm-audio/`: `quiet-hours.json`, `battery-reader.json`, `audio-facts.json`,
`audio-rules-power.json` and `audio-rules-actions.json` (5 files / 1 vector each, 5 behaviours;
`fpm-audio` now 25 files / 25 vectors, totals **102 files / 203 vectors**). They come from
`AudioGuardGoldenPowerTests` and `AudioGuardGoldenRuleTests` in `app/tests/PCManager.Tests/` and
replay in `rust/crates/audio/tests/golden/{power,rules}.rs`.

## Card V10-R4-03 Audio Guard UI, tray and auto-start vectors

Hotkey parsing/conflicts, tray tooltip/colour/menu policy and sign-in sync vectors live under
`contracts/golden/fpm-audio/`: `audio-guard-hotkey.json`, `audio-guard-tray.json` and
`audio-guard-autostart.json` (3 files / 1 vector each, 3 behaviours; `fpm-audio` now 28 files /
28 vectors, totals **105 files / 206 vectors**). They come from `AudioGuardGoldenR403Tests` in
`app/tests/PCManager.Tests/` and replay in `rust/crates/audio/tests/golden/r403.rs`.

## Card V10-R4-04 Elevated helper vectors

Helper request/response protocol parsing and serialization plus hosts backup retention live under
`contracts/golden/fpm-helper/`: `helper-protocol.json` and `helper-hosts-backup.json` (2 files /
1 vector each, 2 behaviours; `fpm-helper` now 2 files / 2 vectors, totals **107 files / 208
vectors**). They come from `HelperGoldenR404Tests` in `app/tests/PCManager.Tests/` and replay in
`rust/crates/helper/tests/{golden_protocol.rs,golden_hosts.rs}` (inventory guarded by
`golden_coverage.rs`).

## Card V10-R4-05 Windows debloat engine vectors

The Windows debloat catalog, planner, presets, targets, restore guard, command line, page helpers,
journal, engine orchestration and helper outcomes live under `contracts/golden/fpm-debloat-win/`
(18 files / 1 vector each, 18 behaviours; `fpm-debloat-win` 18 files / 18 vectors, totals
**125 files / 226 vectors**): `debloat-catalog.json`, `debloat-cli.json`, `debloat-journal.json`,
`debloat-page.json`, `debloat-planner-embedded.json`, `debloat-planner-synthetic.json`,
`debloat-presets.json`, `debloat-restore-guard.json`, `debloat-targets.json` and nine
`debloat-engine-*.json` files (`already-applied`, `apply-success-undo`, `detect-cancelled`,
`detect-failed`, `mid-run-failure-rollback`, `nothing-runnable`, `restore-created`,
`restore-skipped-failed`, `restore-skipped-off`). They come from
`DebloatGoldenR405{Core,Ui,Page,Engine}Tests` in `app/tests/PCManager.Tests/` and replay in
`rust/crates/debloat-win/tests/{golden_core.rs,golden_page.rs,golden_engine.rs}` (inventory guarded
by `golden_coverage.rs`).

## Card V10-R4-06 Windows debloat UI and CLI vectors

`contracts/golden/fpm-debloat-win/`: `debloat-view.json` and `debloat-cli-output.json` (2 files /
1 vector each, 2 behaviours; `fpm-debloat-win` now 20 files / 20 vectors, totals **127 files / 228
vectors**). They come from `DebloatGoldenR406Tests` (+ `DebloatCliFormat.cs`) in
`app/tests/PCManager.Tests/` and replay in `rust/crates/debloat-win/tests/golden_r406.rs`
(inventory guarded by `golden_coverage.rs`, expected 20 behaviours / 20 vectors).

## Card V10-R4-07 ADB engine vectors

`contracts/golden/fpm-adb/`: `adb-core.json`, `adb-commands.json`, `adb-packages.json` and
`adb-catalog.json` (4 files / 1 vector each, 4 behaviours; `fpm-adb` 4 files / 4 vectors, totals
**131 files / 232 vectors**). They come from `AndroidGoldenR407Tests` in
`app/tests/PCManager.Tests/` and replay in
`rust/crates/adb/tests/{golden_core.rs,golden_rest.rs}` (inventory guarded by
`golden_coverage.rs`, expected 4 behaviours / 4 vectors).
