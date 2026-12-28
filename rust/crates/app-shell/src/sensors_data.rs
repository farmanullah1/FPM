// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only Windows sensor probes for the Sensors card (card V10-R3-09).
//!
//! `GetSystemPowerStatus` comes from `fpm-win`; the WMI battery/thermal queries use fixed
//! PowerShell `Get-CimInstance` scripts with no user input, matching C# `WindowsBatteryProbe`
//! and `WindowsTemperatureProbe`. NVIDIA temperature uses `nvidia-smi.exe` with fixed arguments
//! (the NVML-backed driver tool); absence returns `None` and the page reports the honest reason.

use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use fpm_sensors::{
    BatteryProbeResult, SensorStatus, TemperatureProbeReading, TemperatureProbeResult,
    TemperatureText, temperature_from_tenths_kelvin,
};
use serde_json::Value;

const POWERSHELL_TIMEOUT_SECS: u64 = 8;
const BATTERY_STATUS_SCRIPT: &str = "Get-CimInstance -Namespace root/WMI -ClassName BatteryStatus | Select-Object -First 1 RemainingCapacity,Rate | ConvertTo-Json -Compress";
const BATTERY_DESIGN_SCRIPT: &str = "Get-CimInstance -Namespace root/WMI -ClassName BatteryStaticData | Select-Object -First 1 DesignedCapacity | ConvertTo-Json -Compress";
const BATTERY_FULL_SCRIPT: &str = "Get-CimInstance -Namespace root/WMI -ClassName BatteryFullChargedCapacity | Select-Object -First 1 FullChargedCapacity | ConvertTo-Json -Compress";
const THERMAL_ZONE_SCRIPT: &str = "Get-CimInstance -Namespace root/WMI -ClassName MSAcpi_ThermalZoneTemperature | Select-Object CurrentTemperature | ConvertTo-Json -Compress";

struct CommandOutput {
    success: bool,
    stdout: String,
    stderr: String,
}

fn run_command(program: &str, args: &[&str], timeout_secs: u64) -> CommandOutput {
    let child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            return CommandOutput {
                success: false,
                stdout: String::new(),
                stderr: error.to_string(),
            };
        }
    };
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                return CommandOutput {
                    success: false,
                    stdout: String::new(),
                    stderr: format!("{program} timed out."),
                };
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(error) => {
                return CommandOutput {
                    success: false,
                    stdout: String::new(),
                    stderr: error.to_string(),
                };
            }
        }
    }
    match child.wait_with_output() {
        Ok(output) => CommandOutput {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).trim().to_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        },
        Err(error) => CommandOutput {
            success: false,
            stdout: String::new(),
            stderr: error.to_string(),
        },
    }
}

fn powershell(script: &str) -> CommandOutput {
    run_command(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
        POWERSHELL_TIMEOUT_SECS,
    )
}

fn json_first(output: &CommandOutput) -> Option<Value> {
    if !output.success || output.stdout.trim().is_empty() {
        return None;
    }
    let value: Value = serde_json::from_str(output.stdout.trim()).ok()?;
    match value {
        Value::Array(mut items) => items.drain(..).next(),
        other => Some(other),
    }
}

fn u32_field(value: &Value, key: &str) -> Option<u32> {
    let field = value.get(key)?;
    let number = match field {
        Value::Number(number) => number.as_u64()?,
        Value::String(text) => text.trim().parse::<u64>().ok()?,
        _ => return None,
    };
    u32::try_from(number).ok()
}

/// Cached design/full capacity values (they do not change while the app runs).
fn capacity_cache() -> (Option<u32>, Option<u32>) {
    static CAPACITIES: OnceLock<(Option<u32>, Option<u32>)> = OnceLock::new();
    *CAPACITIES.get_or_init(|| {
        let designed = json_first(&powershell(BATTERY_DESIGN_SCRIPT))
            .and_then(|value| u32_field(&value, "DesignedCapacity"));
        let full = json_first(&powershell(BATTERY_FULL_SCRIPT))
            .and_then(|value| u32_field(&value, "FullChargedCapacity"));
        (designed, full)
    })
}

fn read_battery_status() -> (Option<u32>, Option<u32>) {
    let Some(value) = json_first(&powershell(BATTERY_STATUS_SCRIPT)) else {
        return (None, None);
    };
    (
        u32_field(&value, "RemainingCapacity"),
        u32_field(&value, "Rate"),
    )
}

/// Reads raw battery data from Windows without elevation.
#[must_use]
pub fn sample_battery_raw() -> BatteryProbeResult {
    let power = fpm_win::power_status();
    if !power.has_battery {
        return BatteryProbeResult {
            has_battery: false,
            ..BatteryProbeResult::default()
        };
    }
    let (remaining, rate) = read_battery_status();
    let (designed, full) = capacity_cache();
    BatteryProbeResult {
        has_battery: true,
        ac_online: power.ac_online,
        charging: power.charging,
        percent: power.percent,
        life_remaining_seconds: power.life_remaining_seconds,
        rate_milliwatts: rate,
        remaining_milliwatt_hours: remaining,
        designed_milliwatt_hours: designed,
        full_charged_milliwatt_hours: full,
    }
}

fn read_nvml_gpu() -> Option<f64> {
    let output = run_command(
        "nvidia-smi.exe",
        &[
            "--query-gpu=temperature.gpu",
            "--format=csv,noheader,nounits",
        ],
        5,
    );
    if !output.success {
        return None;
    }
    let line = output.stdout.lines().next()?.trim();
    let value = line.parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

fn is_access_denied(output: &CommandOutput) -> bool {
    let combined = format!("{} {}", output.stdout, output.stderr).to_ascii_lowercase();
    combined.contains("access denied")
        || combined.contains("access is denied")
        || combined.contains("0x80041003")
        || combined.contains("wbem_e_access_denied")
}

fn parse_thermal_output(output: &CommandOutput) -> TemperatureProbeResult {
    if is_access_denied(output) {
        return TemperatureProbeResult {
            status: SensorStatus::NeedsPermission,
            reason: TemperatureText::NEEDS_ADMIN_REASON.to_owned(),
            readings: Vec::new(),
        };
    }
    let unavailable = TemperatureProbeResult {
        status: SensorStatus::Unavailable,
        reason: TemperatureText::NO_ZONE_REASON.to_owned(),
        readings: Vec::new(),
    };
    if !output.success || output.stdout.trim().is_empty() {
        return unavailable;
    }
    let Ok(value) = serde_json::from_str::<Value>(output.stdout.trim()) else {
        return unavailable;
    };
    let items: Vec<&Value> = match &value {
        Value::Array(items) => items.iter().collect(),
        Value::Null => Vec::new(),
        other => vec![other],
    };
    for item in items {
        let Some(raw) = item.get("CurrentTemperature").and_then(Value::as_u64) else {
            continue;
        };
        let Ok(raw) = i32::try_from(raw) else {
            continue;
        };
        let celsius = temperature_from_tenths_kelvin(raw);
        if celsius <= 0.0 || celsius > 150.0 {
            continue;
        }
        return TemperatureProbeResult {
            status: SensorStatus::Ok,
            reason: String::new(),
            readings: vec![TemperatureProbeReading {
                name: TemperatureText::SYSTEM_ZONE_NAME.to_owned(),
                celsius,
                source: TemperatureText::SYSTEM_ZONE_SOURCE.to_owned(),
            }],
        };
    }
    unavailable
}

fn read_acpi_zone() -> TemperatureProbeResult {
    parse_thermal_output(&powershell(THERMAL_ZONE_SCRIPT))
}

/// Reads available temperature sources. The ACPI system zone is always tried; the NVIDIA GPU
/// probe runs only when the `speed.sensors` feature is on (hardware sensors stay off by default).
#[must_use]
pub fn sample_temperature_probe(include_gpu: bool) -> TemperatureProbeResult {
    let mut readings = Vec::new();
    if include_gpu && let Some(gpu) = read_nvml_gpu() {
        readings.push(TemperatureProbeReading {
            name: TemperatureText::GPU_NAME.to_owned(),
            celsius: gpu,
            source: TemperatureText::NVML_SOURCE.to_owned(),
        });
    }
    let zone = read_acpi_zone();
    if zone.status == SensorStatus::Ok {
        readings.extend(zone.readings.clone());
    } else if readings.is_empty() {
        return zone;
    }
    if readings.is_empty() {
        return zone;
    }
    TemperatureProbeResult {
        status: SensorStatus::Ok,
        reason: String::new(),
        readings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(success: bool, stdout: &str, stderr: &str) -> CommandOutput {
        CommandOutput {
            success,
            stdout: stdout.to_owned(),
            stderr: stderr.to_owned(),
        }
    }

    #[test]
    fn thermal_output_parses_list_and_converts_kelvin() {
        let result = parse_thermal_output(&output(
            true,
            r#"[{"CurrentTemperature":3000},{"CurrentTemperature":3200}]"#,
            "",
        ));
        assert_eq!(result.status, SensorStatus::Ok);
        assert_eq!(result.readings.len(), 1);
        assert!((result.readings[0].celsius - 26.85).abs() < 0.01);
        assert_eq!(result.readings[0].name, TemperatureText::SYSTEM_ZONE_NAME);
    }

    #[test]
    fn thermal_output_access_denied_is_needs_permission() {
        let result = parse_thermal_output(&output(
            false,
            "",
            "Get-CimInstance : Access denied (0x80041003)",
        ));
        assert_eq!(result.status, SensorStatus::NeedsPermission);
        assert_eq!(result.reason, TemperatureText::NEEDS_ADMIN_REASON);
        assert_eq!(result.readings.len(), 0);
    }

    #[test]
    fn thermal_output_skips_uninitialized_values_and_reports_no_zone() {
        let result = parse_thermal_output(&output(true, r#"{"CurrentTemperature":0}"#, ""));
        assert_eq!(result.status, SensorStatus::Unavailable);
        assert_eq!(result.reason, TemperatureText::NO_ZONE_REASON);
        let high = parse_thermal_output(&output(true, r#"[{"CurrentTemperature":5000}]"#, ""));
        assert_eq!(high.status, SensorStatus::Unavailable);
    }

    #[test]
    fn battery_status_json_reads_unsigned_values() {
        let value = json_first(&output(
            true,
            r#"{"RemainingCapacity":20000,"Rate":10000}"#,
            "",
        ))
        .expect("json");
        assert_eq!(u32_field(&value, "RemainingCapacity"), Some(20000));
        assert_eq!(u32_field(&value, "Rate"), Some(10000));
        assert_eq!(u32_field(&value, "Missing"), None);
    }
}
