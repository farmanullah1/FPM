from pathlib import Path

# AGENTS.md
p = Path("AGENTS.md")
s = p.read_text()
s = s.replace(
    "V10-R2-01…05, V10-R3-01…08. **Current card: V10-R3-09** (Sensors, Q-V10-09; R3-08 Agents DONE; owner chose Tauri 2 + WebView2 for Q-V10-01).",
    "V10-R2-01…05, V10-R3-01…09. **Current card: V10-R3-10** (Apps hub, Deep uninstall, App updates; R3-09 Sensors DONE; owner chose Tauri 2 + WebView2 for Q-V10-01).",
)
p.write_text(s)

# ORDER.md
p = Path("ORDER.md")
s = p.read_text()
s = s.replace(
    "**Current card: V10-R3-09** (Sensors, Q-V10-09; V10-R3-08 Agents DONE; V10-R3-07 Restore and Troubleshoot DONE; V10-R3-06 Protection DONE).",
    "**Current card: V10-R3-10** (Apps hub, Deep uninstall, App updates; V10-R3-09 Sensors DONE; V10-R3-08 Agents DONE; V10-R3-07 Restore and Troubleshoot DONE).",
)
p.write_text(s)

# AGENT_STATE.md
p = Path("AGENT_STATE.md")
s = p.read_text()
entry = (
    "- **V10-R3-09 DONE 2026-12-27 — Sensors**: new crate `fpm-sensors` (`#![forbid(unsafe_code)]`) ports the pure C# sensor logic: models (`SensorStatus`, `BatteryPowerLine`, `TemperatureUnit`, `TemperatureSeverity`, battery/temperature readings and probe results), `BatteryText`, `TemperatureText`, `temperature_from_tenths_kelvin`, `build_battery`, `build_temperatures`, change checks, `BatteryView` and `TemperatureView` derived texts. `fpm-win` adds `power::power_status` (`GetSystemPowerStatus`, new `Win32_System_Power` feature, 3 unit tests). `fpm-settings` adds persisted `TemperatureUnit` (C# 0 Celsius / 1 Fahrenheit; string names accepted). Shell adds `sensors_data.rs` (fixed-script read-only PowerShell `Get-CimInstance` battery/ACPI thermal probes with 8 s timeout, `GetSystemPowerStatus`, fixed-argument `nvidia-smi.exe` GPU query only when feature `speed.sensors` is on; AccessDenied maps to NeedsPermission; capacities cached once) and `sensors.rs` (`sensors_state`, `sensors_refresh`, `sensors_set_unit`), registered in `main.rs`. UI adds `ui/sensors.js`, the Home `sensors-card` (Battery + Temperature tiles with honest Unavailable reasons, CPU-not-claimed note, hardware-off note, Refresh sensors) and the Fahrenheit setting in Settings Appearance; `nav.js` calls `showSensorsCard`; CSS uses tokens. Golden vectors: `contracts/golden/fpm-sensors/sensors-{battery,temperature}.json` (**2 files / 2 vectors**, 301 and 288 lines) from C# `SensorsGoldenVectorExporterTests`; `GoldenVectorExportIo.ExportOrCompare` gained an optional component argument (default `fpm-system`); `sensors_golden.rs` has 3 tests; totals **60 files / 161 vectors**. Gates: C# solution build 0 warnings / 0 errors; full C# tests **1314/1314**; exporter export **1/1** and normal compare **1/1**; `cargo fmt --check` clean; workspace clippy `-D warnings` 0; workspace tests pass; `tools/audit-shell-sensors-uia.ps1` **17/17 PASS** (live battery 100% AC tile, temperature Unavailable with NeedsPermission reason, CPU note, hardware-off note, refresh, Fahrenheit saved 1 then restored 0, Home return); registry-check 64/5; repo-audit 0 errors / 300 warnings; ignore-check 0 errors; unsafe-check 0 errors / 11 vendored warnings; L35 OK **16 guarded crates** (adds `fpm-sensors`). Differences in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-09). **Not checked:** real GPU/NVIDIA reading and the `speed.sensors` enable flow, live temperature value (this PC denies ACPI to standard users), no-battery hidden branch live (this PC has a battery; covered by golden/unit tests), 5 s polling timing, background 30 s cadence (not implemented; no other sensor surface), Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, CI and push (not asked). Next card: **V10-R3-10** (Apps hub, Deep uninstall, App updates).\n\n"
)
marker = "# Agent state\n\n"
if "**V10-R3-09 DONE" not in s:
    s = s.replace(marker, marker + entry, 1)
p.write_text(s)

# CHANGELOG.md
p = Path("CHANGELOG.md")
s = p.read_text()
bullet = (
    "- **Rust port card V10-R3-09 DONE (2026-12-27) — Sensors**: added `fpm-sensors` pure logic for battery and temperature readings/texts/views with C#-exported golden vectors `sensors-{battery,temperature}.json` (2 files / 2 vectors); added `fpm-win::power_status`, persisted `TemperatureUnit`, read-only shell probes (fixed-script WMI battery/thermal, `nvidia-smi` GPU behind `speed.sensors`), `sensors_state`/`sensors_refresh`/`sensors_set_unit` commands, the Home Battery and temperature card and the Settings Appearance Fahrenheit setting. Gates: C# build 0/0 and tests **1314/1314**; exporter **1/1** export and compare; Rust fmt/clippy clean; workspace tests pass; `tools/audit-shell-sensors-uia.ps1` **17/17 PASS**; registry 64/5; repo-audit 0 errors / 300 warnings; ignore-check 0 errors; unsafe-check 0 errors / 11 vendored warnings; L35 OK 16 guarded crates. Differences and not-checked items recorded in `docs/dev/PORT_DIFFERENCES.md`. Next card: V10-R3-10 (Apps hub, Deep uninstall, App updates).\n\n"
)
marker = "## [Unreleased]\n\n"
if "Rust port card V10-R3-09 DONE" not in s:
    s = s.replace(marker, marker + bullet, 1)
p.write_text(s)

# contracts/golden/README.md
p = Path("contracts/golden/README.md")
s = p.read_text()
s = s.replace(
    "`cargo test -p fpm-golden -p fpm-core -p fpm-rules -p fpm-settings -p fpm-cleanup -p fpm-system --locked` on the oracle",
    "`cargo test -p fpm-golden -p fpm-core -p fpm-rules -p fpm-settings -p fpm-cleanup -p fpm-system -p fpm-sensors --locked` on the oracle",
)
marker = "| `fpm-system` | `fpm-system/agents-report.json` | 1 | `AgentGoldenVectorExporterTests` |"
rows = (
    "\n| `fpm-sensors` | `fpm-sensors/sensors-battery.json` | 1 | `SensorsGoldenVectorExporterTests` |\n"
    "| `fpm-sensors` | `fpm-sensors/sensors-temperature.json` | 1 | `SensorsGoldenVectorExporterTests` |"
)
if "sensors-battery.json" not in s:
    assert marker in s
    s = s.replace(marker, marker + rows, 1)
p.write_text(s)

# docs/dev/CRATES.md
p = Path("docs/dev/CRATES.md")
s = p.read_text()
s = s.replace(
    "| fpm-sensors | battery, thermals (typed Unavailable reasons) | no | no |",
    "| fpm-sensors | battery and temperature pure logic, texts, views and golden replay (V10-R3-09) with `fpm-win` power wrapper and fixed-script WMI / `nvidia-smi` shell probes (typed Unavailable reasons) | no | no |",
)
p.write_text(s)

# docs/readiness/PROGRESS_LOG.md
p = Path("docs/readiness/PROGRESS_LOG.md")
s = p.read_text()
log = """

## V10-R3-09 — Sensors (DONE 2026-12-27)

| Item | Command / file | Result |
|---|---|---|
| Pure sensor logic | `rust/crates/sensors/src/{lib,models,texts,service}.rs` | Battery probe build (percent/AC/charging/time/estimated/health/source), ACPI tenths-Kelvin conversion, formatting, thresholds and severity, honest statuses, `BatteryView` and `TemperatureView` texts; crate forbids `unsafe` |
| `fpm-win` power wrapper | `rust/crates/win/src/power.rs`, `Cargo.toml`, `lib.rs` | `power_status` maps `GetSystemPowerStatus`; 3 unit tests, all `unsafe` has `// SAFETY:` |
| Settings | `rust/crates/settings/src/model.rs`, `lib.rs` | `TemperatureUnit` persisted as C# 0/1 (string names accepted); existing settings tests pass |
| Shell probes and commands | `rust/crates/app-shell/src/sensors_data.rs`, `sensors.rs`, `main.rs` | Read-only fixed-script WMI battery/ACPI probes with 8 s timeout, access-denied mapping, cached capacities; fixed-argument `nvidia-smi.exe` GPU probe only when `speed.sensors` is on; `sensors_state`, `sensors_refresh`, `sensors_set_unit`; 6 unit tests pass |
| UI | `rust/crates/app-shell/ui/sensors.js`, `index.html`, `nav.js`, `style.css` | Home `sensors-card` with Battery and Temperature tiles, Unavailable reasons, CPU-not-claimed note, hardware-off note, Refresh sensors; Settings Appearance Fahrenheit toggle; 5 s polling while Home is visible only |
| Golden vectors | `contracts/golden/fpm-sensors/sensors-{battery,temperature}.json` from `app/tests/PCManager.Tests/SensorsGoldenVectorExporterTests.cs`; shared `GoldenVectorExportIo` optional component | 2 files / 2 vectors (301 and 288 lines, LF/no BOM); C# exporter export **1 passed**, normal compare **1 passed**; totals **60 files / 161 vectors** |
| Rust replay | `rust/crates/sensors/tests/sensors_golden.rs` | 3 tests pass (battery, temperature, inventory) |
| C# gates | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore`; full `dotnet test ... --no-build -nodeReuse:false` | Build 0 warnings / 0 errors; tests **1314 passed / 0 failed** |
| Rust gates | `cargo fmt --all -- --check`; workspace clippy `-D warnings --locked --offline`; workspace tests `--locked --offline` | fmt 0; clippy 0; workspace test exit 0 |
| UIA audit | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/audit-shell-sensors-uia.ps1` | **17/17 PASS** (`artifacts/v10-r3-09-sensors-uia.csv`): sampled card, heading, refresh button, live battery tile (`Battery 100%, On AC power`), battery health line, temperature tile `Unavailable, System thermal zone`, CPU note, hardware-off note, sample time, NeedsPermission reason, refresh without error, Fahrenheit saved as 1 and restored to 0, Home return |
| Python gates | `registry-check.py --repo .`; `repo-audit.py`; `ignore-check.py`; `unsafe-check.py`; `rust-no-network-test.py` | registry OK 64 features / 5 core; repo-audit 0 errors / 300 warnings; ignore-check 0 errors; unsafe-check 0 errors / 11 vendored warnings; L35 OK 16 guarded crates (adds `fpm-sensors`) |

Differences are in `docs/dev/PORT_DIFFERENCES.md` (V10-R3-09): the C# shared timer runs 5 s visible
and 30 s background while Rust polls every 5 s only while Home is visible; NVIDIA temperature uses
fixed-argument `nvidia-smi.exe` and runs only when `speed.sensors` is on; WMI uses fixed PowerShell
scripts; the Fahrenheit setting lives in the Appearance card with the two tiles on Home.

**Not checked:** real GPU/NVIDIA reading and the `speed.sensors` enable flow (feature off by
default), live temperature value (this PC denies ACPI thermal-zone access to standard users; the
NeedsPermission reason was shown), no-battery hidden branch live (this PC reports a battery; covered
by golden/unit tests), 5 s polling timing, background 30 s cadence (not implemented; no other sensor
surface), Light/Dark screenshots at 360/460/640/1280, other locales, `cargo geiger`, CI and push (not
asked). **Next card:** V10-R3-10 (Apps hub, Deep uninstall, App updates).
"""
if "## V10-R3-09 — Sensors (DONE" not in s:
    p.write_text(s.rstrip() + log)

# docs/dev/PORT_DIFFERENCES.md
p = Path("docs/dev/PORT_DIFFERENCES.md")
s = p.read_text()
port = """

## fpm-sensors / fpm-app-shell (card V10-R3-09)

| Area | C# oracle | Rust port | Why / proof |
|---|---|---|---|
| Sensor sampling timer | One `SensorService` timer for the app: 5 s while any surface is visible, 30 s in the background | `sensors_state` samples once and caches; `sensors_refresh` samples again; `ui/sensors.js` polls every 5 s while Home is visible and stops when Home is hidden | No floating-toolbar/settings sensor surfaces are built in this shell yet; no background polling was added. The 5 s cadence was not timed |
| NVIDIA GPU temperature | `WindowsTemperatureProbe` loads `nvml.dll` and calls `nvmlDeviceGetTemperature` | `sensors_data` runs fixed-argument `nvidia-smi.exe --query-gpu=temperature.gpu --format=csv,noheader,nounits`; absence returns no GPU reading | No unsafe FFI for NVML; the driver tool uses NVML. Not exercised live (no NVIDIA reading observed; feature off) |
| Hardware sensor switch | C# probes NVML unconditionally | The NVIDIA probe runs only when feature `speed.sensors` is on (default off in `data/features/registry.json`, D-043); ACPI system-zone probing always runs; the Home card notes when the GPU probe is off | Keeps the feature switch effective and hardware sensors off by default. The UIA audit saw the hardware-off note and ACPI NeedsPermission reason |
| WMI battery and thermal zones | `System.Management` `ManagementObjectSearcher` queries on `root\\WMI` | Fixed PowerShell `Get-CimInstance` scripts with an 8 s timeout; AccessDenied text maps to `NeedsPermission` + the C# reason; other failures map to `Unavailable` + the C# no-zone reason; capacities are cached once per process like C# | Same query classes and fields without adding a COM/WMI binding dependency. This PC returned AccessDenied for the thermal zone and matched the reason; live temperature reading was not observed |
| Sensor page placement | C# shows `BatteryTile` and `TemperatureTile` on Home and full Battery/Temperature cards in Settings Appearance with a Fahrenheit toggle | Rust adds one Home card `Battery and temperature` with both tiles and puts the `Show Fahrenheit (°F)` checkbox in the Settings Appearance card | The C# app has no dedicated Sensors page key; the feature id `speed.sensors` and Home page key are unchanged. The UIA audit checked the Home tiles and the Fahrenheit round trip |
| Battery WMI failures | `WindowsBatteryProbe` swallows `ManagementException` and leaves capacity/rate fields null, so the tile shows the kernel32 data and `Health Unavailable` | Fixed-script failures or timeouts return null fields; the same honest texts are produced | Timeout path not exercised |

## Not checked in V10-R3-09

- Real NVIDIA GPU temperature and the `speed.sensors` enable flow.
- A live temperature value: this PC denies ACPI thermal-zone access to standard users, so the
  NeedsPermission reason was checked instead.
- The no-battery hidden tile on a machine without a battery (this PC reports a battery); golden and
  unit tests cover the no-battery branch.
- 5 s polling timing, the missing 30 s background cadence, Light/Dark screenshots at
  360/460/640/1280, other locales, `cargo geiger`, CI and push.
"""
if "## fpm-sensors / fpm-app-shell (card V10-R3-09)" not in s:
    p.write_text(s.rstrip() + port)
