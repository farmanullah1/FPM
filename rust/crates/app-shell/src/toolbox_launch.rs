// SPDX-License-Identifier: GPL-3.0-or-later
//! Toolbox tool launches (card V10-R3-12): screenshot, folder open, Game Bar recorder, shell
//! programs, DNS flush, battery report and browser links. Local tools navigate to Capture & Act.

use std::path::PathBuf;
use std::time::SystemTime;

use fpm_system::find_tool;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{ps_run, shell};

const SCREENSHOT_SCRIPT: &str = "Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; $b=[System.Windows.Forms.SystemInformation]::VirtualScreen; $bmp=New-Object System.Drawing.Bitmap $b.Width,$b.Height; $g=[System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($b.X,$b.Y,0,0,$bmp.Size); $bmp.Save($args[0],[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose()";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct IdRequest {
    id: String,
}

fn screenshots_folder() -> Result<PathBuf, String> {
    let profile =
        std::env::var_os("USERPROFILE").ok_or_else(|| "Pictures folder unavailable.".to_owned())?;
    Ok(PathBuf::from(profile)
        .join("Pictures")
        .join("Farmanullah PC Manager Screenshots"))
}

fn take_screenshot() -> Result<PathBuf, String> {
    let folder = screenshots_folder()?;
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let stamp =
        fpm_win::local_timestamp(SystemTime::now()).map_err(|_| "Time unavailable.".to_owned())?;
    let compact: String = stamp
        .chars()
        .take(19)
        .filter(|c| *c != '-' && *c != ':')
        .collect();
    let compact = compact.replace(' ', "_");
    let file = folder.join(format!("Screenshot_{compact}.png"));
    let path = file.to_string_lossy().into_owned();
    ps_run::run_powershell(SCREENSHOT_SCRIPT, &[&path], 20)?;
    Ok(file)
}

fn battery_report(data_dir: &PathBuf) -> Result<String, String> {
    let path = data_dir.join("battery-report.html");
    std::fs::create_dir_all(data_dir).map_err(|error| error.to_string())?;
    let path_text = path.to_string_lossy().into_owned();
    let output = ps_run::run_powershell(
        "& powercfg.exe /batteryreport /output $args[0]",
        &[&path_text],
        35,
    );
    if output.is_err() || !path.exists() {
        return Err("Windows did not write a battery report.".to_owned());
    }
    let _ = ps_run::start_process(&path_text);
    Ok(format!("Battery report saved to {path_text} and opened."))
}

fn open_uri(uri: &str) -> Result<(), String> {
    crate::protection_win::open_uri(uri)
}

/// Launches one tool by id and returns the status payload.
///
/// # Errors
///
/// Returns a message when the request JSON is not valid.
#[allow(clippy::too_many_lines)]
pub fn launch(request: &str) -> Result<String, String> {
    let request: IdRequest =
        serde_json::from_str(request).map_err(|error| format!("bad launch request: {error}"))?;
    let Some(tool) = find_tool(&request.id) else {
        return Ok(json!({
            "status": format!("Unknown tool '{}'.", request.id),
            "navigate": null,
            "tool": null
        })
        .to_string());
    };
    if tool.launch_kind.is_local_window() {
        return Ok(json!({
            "status": format!("{} opened.", tool.title),
            "navigate": "capture",
            "tool": tool.id
        })
        .to_string());
    }
    let store = shell::settings_store();
    let data_dir = store.data_dir();
    let result: Result<Option<String>, String> = match tool.id {
        "screenshot" => take_screenshot()
            .map(|path| Some(format!("Screenshot saved to {}", path.to_string_lossy()))),
        "screenshot-folder" => screenshots_folder().and_then(|folder| {
            std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
            crate::disk::open_folder(&folder.to_string_lossy());
            Ok(Some("Screenshot folder opened.".to_owned()))
        }),
        "screen-recorder" => {
            if open_uri("ms-gamebar:").is_ok() {
                Ok(Some(
                    "Game Bar opened - press the record button (or Win+Alt+R) to start recording."
                        .to_owned(),
                ))
            } else {
                ps_run::start_process("psr.exe")?;
                Ok(Some(
                    "Game Bar is unavailable, so the Windows Steps Recorder was opened instead."
                        .to_owned(),
                ))
            }
        }
        "calculator" | "notepad" | "taskmgr" => {
            ps_run::start_process(tool.target)?;
            let label = match tool.id {
                "calculator" => "Calculator",
                "notepad" => "Notepad",
                _ => "Task Manager",
            };
            Ok(Some(format!("{label} opened.")))
        }
        "dns-flush" => {
            let output = std::process::Command::new("ipconfig.exe")
                .arg("/flushdns")
                .output()
                .map_err(|error| error.to_string())?;
            if output.status.success() {
                Ok(Some("DNS resolver cache flushed.".to_owned()))
            } else {
                Err("The flush command failed.".to_owned())
            }
        }
        "battery-report" => battery_report(&data_dir).map(Some),
        "quick-links" => {
            for link in [
                "https://www.bing.com/",
                "https://github.com/",
                "https://learn.microsoft.com/",
            ] {
                open_uri(link)?;
            }
            Ok(Some("Opened quick links in your browser.".to_owned()))
        }
        "captions" => {
            open_uri("ms-settings:easeofaccess-closedcaptioning")?;
            Ok(Some("Windows captions settings opened.".to_owned()))
        }
        "clipboard-history" => {
            open_uri("ms-settings:clipboard")?;
            Ok(Some(
                "Windows clipboard history settings opened. FPM does not monitor the clipboard."
                    .to_owned(),
            ))
        }
        "calendar" => {
            match ps_run::start_process("outlookcal:") {
                Ok(()) => {}
                Err(_) => open_uri("https://outlook.live.com/calendar/")?,
            }
            Ok(Some("Calendar opened.".to_owned()))
        }
        "translate" | "translator" | "currency" | "weather" | "image-search" => {
            if tool.target.is_empty() {
                Err("No browser address is configured for this tool.".to_owned())
            } else {
                open_uri(tool.target)?;
                Ok(Some(format!(
                    "{} opened in your browser. No provider key is configured, so the browser fallback was used.",
                    tool.title
                )))
            }
        }
        _ => Err(format!("Unknown tool '{}'.", tool.id)),
    };
    let status = match result {
        Ok(Some(message)) | Err(message) => message,
        Ok(None) => "No action was taken.".to_owned(),
    };
    Ok(json!({ "status": status, "navigate": Value::Null, "tool": Value::Null }).to_string())
}
