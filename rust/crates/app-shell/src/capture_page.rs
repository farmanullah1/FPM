// SPDX-License-Identifier: GPL-3.0-or-later
//! Capture & Act page commands (card V10-R3-12): offline text cleaner, unit converter, color
//! picker, region capture, file hash checker, image resize and focus timer helpers.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::SystemTime;

use fpm_system::{
    COLOR_COPIED_STATUS, COLOR_PICK_STATUS, FOCUS_COMPLETE, FOCUS_COMPLETE_QUIET, FOCUS_READY,
    FOCUS_RUNNING, HASH_CHOOSE_FILE, HASH_READY, TextCase, UNIT_CATEGORIES, UNIT_INPUT_ERROR,
    capture_hint, clean_text, clean_text_status, color_hex, color_hsl, color_rgb, convert_unit,
    format_unit_value, region_from_points, region_release_is_valid, unit_status,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::capture_files::temp_source_path;
use crate::ps_run;

const CAPTURE_SCRIPT: &str = "Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; $b=[System.Windows.Forms.SystemInformation]::VirtualScreen; $bmp=New-Object System.Drawing.Bitmap $b.Width,$b.Height; $g=[System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($b.X,$b.Y,0,0,$bmp.Size); $g.Dispose(); $bmp.Save($args[0],[System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose(); $b=[System.Windows.Forms.SystemInformation]::VirtualScreen; Write-Output \"$($b.Width) $($b.Height)\"; [Convert]::ToBase64String([IO.File]::ReadAllBytes($args[0]))";

const PIXEL_SCRIPT: &str = "Add-Type -AssemblyName System.Drawing; $img=[System.Drawing.Image]::FromFile($args[0]); $bmp=New-Object System.Drawing.Bitmap $img; $p=$bmp.GetPixel([int]$args[1],[int]$args[2]); Write-Output \"$($p.R) $($p.G) $($p.B)\"; $bmp.Dispose(); $img.Dispose()";

const CROP_SCRIPT: &str = "Add-Type -AssemblyName System.Drawing; $src=[System.Drawing.Image]::FromFile($args[0]); $rect=New-Object System.Drawing.Rectangle ([int]$args[2]),([int]$args[3]),([int]$args[4]),([int]$args[5]); $bmp=New-Object System.Drawing.Bitmap $rect.Width,$rect.Height; $g=[System.Drawing.Graphics]::FromImage($bmp); $dest=New-Object System.Drawing.Rectangle 0,0,$rect.Width,$rect.Height; $g.DrawImage($src,$dest,$rect,[System.Drawing.GraphicsUnit]::Pixel); $bmp.Save($args[1],[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose(); $src.Dispose()";

/// OCR is not bound to Windows in the Rust shell; the page shows this honest reason.
pub const OCR_UNAVAILABLE: &str = "Unavailable — Windows OCR is not bound in the Rust shell yet.";

struct CaptureSession {
    source: PathBuf,
    width: i32,
    height: i32,
}

/// Shared temp screenshot for the overlay in the main window.
#[derive(Default)]
pub struct CaptureState {
    session: Mutex<Option<CaptureSession>>,
}

#[allow(clippy::needless_pass_by_value, clippy::unnecessary_wraps)]
pub(crate) fn app_json(payload: Value) -> Result<String, String> {
    Ok(payload.to_string())
}

/// Static page payload: units, tabs, hints and statuses.
#[must_use]
pub fn capture_state() -> String {
    let categories: Vec<Value> = UNIT_CATEGORIES
        .iter()
        .map(|category| {
            let units: Vec<Value> = category
                .units
                .iter()
                .map(|unit| json!({ "id": unit.id, "label": unit.label }))
                .collect();
            json!({ "id": category.id, "label": category.label, "units": units })
        })
        .collect();
    json!({
        "units": categories,
        "hints": { "color": capture_hint(true), "region": capture_hint(false) },
        "texts": {
            "colorPick": COLOR_PICK_STATUS,
            "colorCopied": COLOR_COPIED_STATUS,
            "unitInputError": UNIT_INPUT_ERROR,
            "hashChooseFile": HASH_CHOOSE_FILE,
            "hashReady": HASH_READY,
            "focusReady": FOCUS_READY,
            "focusRunning": FOCUS_RUNNING,
            "focusComplete": FOCUS_COMPLETE,
            "focusCompleteQuiet": FOCUS_COMPLETE_QUIET,
            "ocrUnavailable": OCR_UNAVAILABLE,
            "textDefault": "Paste text, choose a cleanup and copy the result.",
            "resizeDefault": "Choose an image and a new output path."
        },
        "tabs": [
            { "id": "circle-to-act", "title": "Capture & Act" },
            { "id": "text-cleaner", "title": "Text cleaner" },
            { "id": "unit-converter", "title": "Unit converter" },
            { "id": "color-picker", "title": "Color picker" },
            { "id": "file-hash", "title": "File hash checker" },
            { "id": "image-resize", "title": "Image resize & convert" },
            { "id": "focus-timer", "title": "Focus timer" },
            { "id": "ocr", "title": "OCR text & table" }
        ]
    })
    .to_string()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CleanRequest {
    input: String,
    remove_line_breaks: bool,
    collapse_spaces: bool,
    case: String,
}

/// Cleans pasted text with the offline rules.
///
/// # Errors
///
/// Returns a message when the request JSON is not valid.
pub fn capture_clean_text(request: &str) -> Result<String, String> {
    let request: CleanRequest =
        serde_json::from_str(request).map_err(|error| format!("bad clean request: {error}"))?;
    let output = clean_text(
        &request.input,
        request.remove_line_breaks,
        request.collapse_spaces,
        TextCase::parse(&request.case),
    );
    let status = clean_text_status(request.input.chars().count(), output.chars().count());
    app_json(json!({ "output": output, "status": status }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UnitRequest {
    category: String,
    from: String,
    to: String,
    input: String,
}

/// Converts a typed number and returns the formatted result and status line.
///
/// # Errors
///
/// Returns a message when the request JSON is not valid.
pub fn capture_convert_unit(request: &str) -> Result<String, String> {
    let request: UnitRequest =
        serde_json::from_str(request).map_err(|error| format!("bad unit request: {error}"))?;
    let Ok(value) = request.input.trim().parse::<f64>() else {
        return app_json(json!({ "result": "", "status": UNIT_INPUT_ERROR }));
    };
    let Some(category) = UNIT_CATEGORIES
        .iter()
        .find(|item| item.id == request.category)
    else {
        return app_json(json!({ "result": "", "status": UNIT_INPUT_ERROR }));
    };
    let from = category.units.iter().find(|unit| unit.id == request.from);
    let to = category.units.iter().find(|unit| unit.id == request.to);
    let (Some(from), Some(to)) = (from, to) else {
        return app_json(json!({ "result": "", "status": UNIT_INPUT_ERROR }));
    };
    match convert_unit(category.id, from.id, to.id, value) {
        Ok(result) => {
            let status = unit_status(value, from.label, result, to.label);
            app_json(json!({ "result": format_unit_value(result), "status": status }))
        }
        Err(error) => app_json(json!({ "result": "", "status": error })),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ScreenRequest {
    color_mode: bool,
}

/// Captures the virtual screen into a temp PNG and returns a data URL for the overlay.
///
/// # Errors
///
/// Returns a message when the screen capture fails.
pub fn capture_screen(state: &CaptureState, request: &str) -> Result<String, String> {
    let request: ScreenRequest =
        serde_json::from_str(request).map_err(|error| format!("bad capture request: {error}"))?;
    let source = temp_source_path();
    let path_text = source.to_string_lossy().into_owned();
    let output = ps_run::run_powershell(CAPTURE_SCRIPT, &[&path_text], 25)?;
    let mut lines = output.lines();
    let dims = lines
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>();
    let width = dims.first().and_then(|text| text.parse::<i32>().ok());
    let height = dims.get(1).and_then(|text| text.parse::<i32>().ok());
    let (Some(width), Some(height)) = (width, height) else {
        let _ = std::fs::remove_file(&source);
        return Err("The screenshot could not be captured.".to_owned());
    };
    let base64: String = lines.collect::<Vec<_>>().join("");
    let mut guard = state
        .session
        .lock()
        .map_err(|_| "capture state unavailable".to_owned())?;
    *guard = Some(CaptureSession {
        source,
        width,
        height,
    });
    app_json(json!({
        "width": width,
        "height": height,
        "dataUrl": format!("data:image/png;base64,{base64}"),
        "colorMode": request.color_mode,
        "hint": capture_hint(request.color_mode)
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PointRequest {
    x: i32,
    y: i32,
}

/// Reads one pixel from the captured screen image and formats HEX, RGB and HSL.
///
/// # Errors
///
/// Returns a message when no capture is open or the pixel cannot be read.
pub fn capture_color_at(state: &CaptureState, request: &str) -> Result<String, String> {
    let request: PointRequest =
        serde_json::from_str(request).map_err(|error| format!("bad pixel request: {error}"))?;
    let source = {
        let guard = state
            .session
            .lock()
            .map_err(|_| "capture state unavailable".to_owned())?;
        let Some(session) = guard.as_ref() else {
            return app_json(
                json!({ "hex": "", "rgb": "", "hsl": "", "status": "Capture a screen first." }),
            );
        };
        if request.x < 0
            || request.y < 0
            || request.x >= session.width
            || request.y >= session.height
        {
            return app_json(
                json!({ "hex": "", "rgb": "", "hsl": "", "status": "The pixel is outside the captured screen." }),
            );
        }
        session.source.clone()
    };
    let source_text = source.to_string_lossy().into_owned();
    let xs = request.x.to_string();
    let ys = request.y.to_string();
    let Some(output) = ps_run::run_powershell(PIXEL_SCRIPT, &[&source_text, &xs, &ys], 20).ok()
    else {
        return app_json(
            json!({ "hex": "", "rgb": "", "hsl": "", "status": "The pixel could not be read." }),
        );
    };
    let parts: Vec<u8> = output
        .split_whitespace()
        .filter_map(|part| part.parse::<u8>().ok())
        .collect();
    let (Some(r), Some(g), Some(b)) = (parts.first(), parts.get(1), parts.get(2)) else {
        return app_json(
            json!({ "hex": "", "rgb": "", "hsl": "", "status": "The pixel could not be read." }),
        );
    };
    app_json(json!({
        "hex": color_hex(*r, *g, *b),
        "rgb": color_rgb(*r, *g, *b),
        "hsl": color_hsl(*r, *g, *b),
        "status": COLOR_COPIED_STATUS
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RegionRequest {
    start_x: f64,
    start_y: f64,
    end_x: f64,
    end_y: f64,
    actual_width: f64,
    actual_height: f64,
}

/// Crops the dragged region from the captured screen to `<data>/captures/capture-*.png`.
///
/// # Errors
///
/// Returns a message when no capture is open or the crop cannot be saved.
pub fn capture_save_region(state: &CaptureState, request: &str) -> Result<String, String> {
    let request: RegionRequest =
        serde_json::from_str(request).map_err(|error| format!("bad region request: {error}"))?;
    let session = {
        let mut guard = state
            .session
            .lock()
            .map_err(|_| "capture state unavailable".to_owned())?;
        guard.take()
    };
    let Some(session) = session else {
        return app_json(json!({ "saved": false, "message": "Capture a screen first." }));
    };
    let rect = region_from_points(
        (request.start_x, request.start_y),
        (request.end_x, request.end_y),
        session.width,
        session.height,
        request.actual_width,
        request.actual_height,
    );
    if !region_release_is_valid(&rect) {
        let _ = std::fs::remove_file(&session.source);
        return app_json(json!({ "saved": false, "message": "The selected region is too small." }));
    }
    let store = crate::shell::settings_store();
    let folder = store.data_dir().join("captures");
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let stamp = fpm_win::local_timestamp(SystemTime::now()).unwrap_or_default();
    let compact: String = stamp
        .chars()
        .take(19)
        .filter(|c| *c != '-' && *c != ':')
        .collect();
    let output = folder.join(format!("capture-{}.png", compact.replace(' ', "-")));
    let source_text = session.source.to_string_lossy().into_owned();
    let output_text = output.to_string_lossy().into_owned();
    let (x, y, w, h) = (
        rect.x.to_string(),
        rect.y.to_string(),
        rect.width.to_string(),
        rect.height.to_string(),
    );
    let result = ps_run::run_powershell(
        CROP_SCRIPT,
        &[&source_text, &output_text, &x, &y, &w, &h],
        20,
    );
    let _ = std::fs::remove_file(&session.source);
    match result {
        Ok(_) => {
            let message = format!(
                "Region saved to {}. {OCR_UNAVAILABLE}",
                output.to_string_lossy()
            );
            app_json(json!({
                "saved": true,
                "path": output.to_string_lossy(),
                "width": rect.width,
                "height": rect.height,
                "message": message
            }))
        }
        Err(error) => app_json(
            json!({ "saved": false, "message": format!("The region could not be saved: {error}") }),
        ),
    }
}

/// Drops the temp capture image.
///
/// # Errors
///
/// Returns a message when the capture state lock is poisoned.
pub fn capture_cancel(state: &CaptureState) -> Result<String, String> {
    let mut guard = state
        .session
        .lock()
        .map_err(|_| "capture state unavailable".to_owned())?;
    if let Some(session) = guard.take() {
        let _ = std::fs::remove_file(session.source);
    }
    app_json(json!({ "cancelled": true }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_command_reports_counts() {
        let request =
            r#"{"input":"  a  b ","removeLineBreaks":false,"collapseSpaces":true,"case":"Upper"}"#;
        let result: Value =
            serde_json::from_str(&capture_clean_text(request).expect("clean")).expect("json");
        assert_eq!(result["output"], "A B");
        assert_eq!(result["status"], "Cleaned 7 characters into 3.");
    }

    #[test]
    fn unit_command_handles_bad_numbers_and_conversions() {
        let bad = r#"{"category":"length","from":"m","to":"km","input":"abc"}"#;
        let result: Value =
            serde_json::from_str(&capture_convert_unit(bad).expect("unit")).expect("json");
        assert_eq!(result["status"], UNIT_INPUT_ERROR);
        let good = r#"{"category":"length","from":"km","to":"m","input":"1.5"}"#;
        let result: Value =
            serde_json::from_str(&capture_convert_unit(good).expect("unit")).expect("json");
        assert_eq!(result["result"], "1500");
        assert_eq!(result["status"], "1.5 Kilometres = 1500 Metres");
    }
}
