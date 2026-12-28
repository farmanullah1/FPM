# V10 plan audit (2026-12-22)

Check of `FPM_Master_Plan_v10.md` (v10.3) against the real tree on branch `rust-port`, after earlier
agents' work. Everything here was read or run on this PC; items not checked are marked.

## 1. Is the plan present and current?

| Check | Evidence | Result |
|---|---|---|
| Root plan exists and is v10.3 | `head -6 FPM_Master_Plan_v10.md` | PASS — v10.3, 864 lines, §1–§28 |
| Root copy matches `New Prompts/FPM_Master_Plan_v10.md` | `diff` | PASS after removing one stray blank line added by an earlier agent |
| `ORDER.md` / `AGENTS.md` point to v10.3 | read + edit | Fixed stale text: v10.1 → v10.3; duplicate §8 removed; invented placeholder words removed |
| §19 "Current position" | read + edit | Was stale (said Rust port not started, v1.0.0 not tagged). Updated to the state below |
| §18 Q-V10-01 row | read + edit | Recorded owner answer: Tauri 2 + WebView2 |

## 2. §28 corrections (v10.3) checked against the repo

| Claim | Check | Result |
|---|---|---|
| C1 UAD list removed | `git ls-files \| grep -i "uad_lists\|UAD_NOTICE"` → empty | PASS (`fpm_packages.json` first-party list stays) |
| C2 Windows catalog schema + file | `contracts/v1/catalog/windows-catalog.schema.json` exists; `data/debloat/windows/catalog.json` validates with `jsonschema` | PASS |
| C3 Urdu 26 of 1,270 strings | `json` count: `en.json` 1270, `ur.json` 26 | PASS |
| C4/C11 64 features, every page key claimed | `python tools/registry-check.py --repo .` → `OK 64 features, 5 core` | PASS |
| C5 Downloads on, update checks off | registry: `tools.downloads default_on=true`; `advanced.update-checks default_on=false`; `advanced.catalog-updates default_on=false` | PASS |
| C6 data folder + density values | `fpm-core` `LEGACY_DATA_FOLDER_NAME = "FarmanullahPCManager"`; `theme.schema.json` density `compact/standard/roomy` | PASS |
| C7 no-network gate | `tools/rust-no-network-test.py` exists; see §4 for the run | see §4 |
| C8 CI workflow for `rust-port` | `.github/workflows/ci-rust-port.yml` exists | PASS (draft; not run on GitHub) |
| C9 card files exist | `docs/freebuff/v10/cards/` has 79 `.md` files | PASS |

## 3. Mistakes found in earlier agent output (fixed here)

| Where | Mistake | Fix |
|---|---|---|
| `.gitignore` | Replaced (169 lines → 2 lines) by a `write_file` call | Restored from `HEAD`; it already had `/rust/fuzz/target/`, `/publish/`, `/artifacts/`, `/installer-output/` |
| `docs/dev/RUST_PORT_NOTES.md` | "803 `.cs` files / 24,376 lines / 3 test files / ~162 lines"; "registry in 50 files" | Re-measured: 805 `.cs` files / 107,366 lines (653 src + 152 test files), 24,446 test lines, 971 `[Fact]`/`[Theory]`, 1247 tests pass; registry in 27 files |
| `docs/readiness/FEATURE_AUDIT.md` | A second §4 "Planned, not built" table was inserted near the top; old §4 said `AuthorInfo.Email` is null | Duplicate removed; email line corrected (`farmanullahansari999@gmail.com`, C# `8cc9ed4` and `fpm-core`) |
| `AGENTS.md` | Invented text about `%APP_ENV%` / `WaitScreen` / `APP_ID` placeholders; said no `v1.0.0` tag | Removed invented text; states tag `v1.0.0` exists (published 2026-12-22) |
| `ORDER.md` | Duplicate §8 block; v10.1 wording; stale email, branch/tag, gates and next-card lines | Fixed all; live position points to `AGENT_STATE.md` |
| `rust/crates/ui/src/tokens_loader.rs` | Untracked file referencing removed `ThemeTokens`; not compiled | Replaced by `design.rs` (strict parse of `data/design/tokens.json` + contrast gate), 15 tests pass |
| `docs/freebuff/v10/cards/` | `V10-R1-06` was partial (egui skeleton on disk, not compiled) | Replaced with a Tauri 2 shell crate (owner's chosen toolkit); see §4 |

## 4. Rust state and gates (2026-12-22)

- Workspace: 21 crates (19 FPM-own + `mdm-engine`, `mdm-labserver`). `fpm-ui` now loads
  `data/design/tokens.json` (tracked), checks the documented WCAG AA pairs, and has the motion kit.
  `fpm-app-shell` is a Tauri 2.13.1 app (custom title bar, theme tokens command, reduced motion,
  `app/src/PCManager/Assets/fpm.ico` as window icon). `cargo check -p fpm-app-shell` result is in
  `artifacts/v10-r1-06-app-shell-check.log` (not committed).
- `fpm-ui`: `cargo fmt --check` clean; `cargo clippy -p fpm-ui --all-targets --locked -- -D warnings`
  exit 0; `cargo test -p fpm-ui` 15 passed.
- C#: `dotnet build` 0 warnings / 0 errors; `dotnet test` 1247 passed / 0 failed.
- Skills: all 29 repo skills exist under `docs/readiness/skills/`, including the 10 v10 Rust skills.
  The account library holds 50 unrelated skills and is full, so per plan §20 the skills are read from
  the repo; no account install was needed or possible.
- Multi-agent: this session has only the `researcher-web` agent; no coding sub-agent was available.
- Not checked: GitHub CI run for this commit, UIA audit of the Tauri window (running app), clean
  machine, 40 Hz display.

## 5. Card evidence — V10-R3-09 Sensors (2026-12-28)

Commands and results recorded when R3-09 was closed out:

| Command | Result |
|---|---|
| `cd rust && cargo test -p fpm-sensors --locked` | 3 passed / 0 failed (`sensors_battery_golden_is_replayed`, `sensors_temperature_golden_is_replayed`, `sensors_golden_inventory_covers_two_behaviours`) |
| `cd rust && cargo fmt --all -- --check` | exit 0 |
| `cd rust && cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` | exit 0, 0 warnings |
| `cd rust && cargo build -p fpm-app-shell --locked` | exit 0 |
| `cd rust && cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` | 117 suites, 448 passed, 0 failed |
| `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | 0 warnings / 0 errors |
| `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | 1314 passed / 0 failed |
| `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-sensors-uia.ps1` | **17/17 PASS** (`artifacts/v10-r3-09-sensors-uia.csv`); live battery tile `Battery 87%, On battery`, temperature `Unavailable, System thermal zone` with NeedsPermission reason, CPU note, hardware-off note, Fahrenheit saved 1 then restored 0 |
| `python tools/registry-check.py --repo .` | OK 64 features, 5 core |
| `python tools/repo-audit.py` | 0 errors / 300 warnings |
| `python tools/ignore-check.py` | 0 problems (after removing generated `rust/crates/app-shell/gen/`) |
| `python tools/unsafe-check.py` | errors 0 / 11 vendored warnings |
| `python tools/rust-no-network-test.py` | L35 OK 16 guarded crates (adds `fpm-sensors`) |

**Not checked:** real NVIDIA GPU reading and the `speed.sensors` enable flow, a live temperature value
(this PC denies ACPI thermal-zone access), the no-battery branch on real hardware, 5 s polling timing,
the 30 s background cadence, Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`,
GitHub CI, push. Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-09).

## 5. Card evidence — V10-R3-10 Apps hub, Deep uninstall, App updates (2026-12-28)

| Command | Result |
|---|---|
| `cd rust && cargo test -p fpm-system --test apps_golden --test golden_coverage --locked` | 6 passed + 1 passed (0 failed) |
| `cd rust && cargo fmt --all -- --check` | exit 0 |
| `cd rust && cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` | exit 0, 0 warnings |
| `cd rust && cargo build -p fpm-app-shell --locked` | exit 0 |
| `cd rust && cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` | 118 suites, 454 passed, 0 failed |
| `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | 0 warnings / 0 errors |
| `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | 1320 passed / 0 failed |
| `FPM_EXPORT_GOLDEN=1 dotnet test ... --filter "FullyQualifiedName~AppsGoldenVectorExporterTests"` | 6 exported / 6 passed |
| `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-apps-uia.ps1` | **23/23 PASS** (`artifacts/v10-r3-10-apps-uia.csv`); hub summary `183 running applications`, Deep uninstall `32 installed` / `24 Store/MSIX package(s)`, Confirm gate for Microsoft Edge cancelled, leftover scan and export none for `ZzzMissingApp9999`, updates `2 upgradable package(s) reported by winget.`, update run disabled with nothing selected |
| `python tools/registry-check.py --repo .` | OK 64 features, 5 core |
| `python tools/repo-audit.py` | 0 errors / 300 warnings |
| `python tools/ignore-check.py` | 0 problems (after removing generated `rust/crates/app-shell/gen/`) |
| `python tools/unsafe-check.py` | errors 0 / 11 vendored warnings |
| `python tools/rust-no-network-test.py` | L35 OK 16 guarded crates |

**Not checked:** real desktop uninstall launch, real Store/MSIX package removal, real winget upgrade,
leftover Clean (registry-key delete and folder recycle not built), Light/Dark screenshots at
360/460/640/1280, other locales, `cargo geiger`, GitHub CI, push. Differences are in
`docs/dev/PORT_DIFFERENCES.md` (V10-R3-10).

## 5. Card evidence — V10-R3-11 Settings, feedback, help, tips, privacy (2026-12-28)

| Command | Result |
|---|---|
| `cd rust && cargo test -p fpm-system --test settings_help_golden --test golden_coverage --locked` | 4 passed + 1 passed (0 failed) |
| `cd rust && cargo fmt --all -- --check` | exit 0 |
| `cd rust && cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` | exit 0, 0 warnings |
| `cd rust && cargo build -p fpm-app-shell --locked` | exit 0 |
| `cd rust && cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` | 119 suites, 469 passed, 0 failed |
| `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | 0 warnings / 0 errors |
| `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | 1324 passed / 0 failed |
| `FPM_EXPORT_GOLDEN=1 dotnet test ... --filter "FullyQualifiedName~SettingsHelpGoldenVectorExporterTests"` | 4 exported / 4 passed; normal compare 4/4 |
| `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-settings-uia.ps1` | **35/35 PASS** (`artifacts/v10-r3-11-settings-uia.csv`); home tips first/next/hide, settings search 1 match and none-match, sections and policy texts, Smart Boost toggle, privacy report 8 locations with real temp root, About 0.1.0, Help sheet topic, Feedback preview and saved bundle file |
| `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-apps-uia.ps1` | re-run **23/23 PASS** after making the script ASCII-only (repo-audit rule) |
| `python tools/registry-check.py --repo .` | OK 64 features, 5 core |
| `python tools/repo-audit.py` | 0 errors / 302 warnings |
| `python tools/ignore-check.py` | 0 problems (after removing generated `rust/crates/app-shell/gen/`) |
| `python tools/unsafe-check.py` | errors 0 / 11 vendored warnings |
| `python tools/rust-no-network-test.py` | L35 OK 16 guarded crates |

**Not checked:** Start with Windows write, quiet mode, floating toolbar, guided tour, readiness check,
Features reset (not built); Open GitHub issue browser launch and the data/log folder open buttons;
a real screenshot attach; Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`,
GitHub CI, push. Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-11).

## 6. Card evidence — V10-R3-12 Home, Toolbox, notifications, Capture & Act (2026-12-28)

| Command | Result |
|---|---|
| `cd rust && cargo test -p fpm-system --test toolbox_golden --test text_tools_golden --test capture_tools_golden --test golden_coverage --locked` | 7 replay tests + coverage, 0 failed |
| `cd rust && cargo fmt --all -- --check` | exit 0 |
| `cd rust && cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` | exit 0, 0 warnings |
| `cd rust && cargo build -p fpm-app-shell --locked` | exit 0 |
| `cd rust && cargo test --workspace --exclude mdm-engine --exclude mdm-labserver --locked` | 121 suites, 494 passed, 0 failed |
| `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | 0 warnings / 0 errors |
| `cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | 1329 passed / 0 failed |
| `FPM_EXPORT_GOLDEN=1 dotnet test ... --filter "FullyQualifiedName~GoldenVectorExporterTests"` | 65 passed, 7 new files exported; normal replay green |
| `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-toolbox-capture-uia.ps1` | **34/34 PASS** (`artifacts/v10-r3-12-toolbox-capture-uia.csv`): Home card, notifications, Toolbox cards/preview/25 tools/preferences/shortcut/pin/hide/restore/filter/layout, Capture cleaner/units/hash/OCR/focus/region overlay |
| `python tools/registry-check.py --repo .` | OK 64 features, 5 core |
| `python tools/repo-audit.py` | 0 errors / 302 warnings |
| `python tools/ignore-check.py` | 0 problems (after removing generated `rust/crates/app-shell/gen/`) |
| `python tools/unsafe-check.py` | errors 0 / 11 vendored warnings |
| `python tools/rust-no-network-test.py` | L35 OK 16 guarded crates |

**Not checked:** floating toolbar window, text selection surface, tray notifications and OCR (not
built); a cleanup-complete notification from a real deep cleanup; real image resize and a real mouse
color pick; Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, GitHub CI,
push. Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-12).
