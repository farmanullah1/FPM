// SPDX-License-Identifier: GPL-3.0-or-later
//! Capture & Act file tools (card V10-R3-12): file hash checker and image resize. Both use
//! fixed PowerShell scripts with user paths passed as arguments, never pasted into the script.

use fpm_system::{HASH_CHOOSE_FILE, hash_status, normalize_hash, resized_status, validate_resize};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{capture_page::app_json, ps_run};

const HASH_SCRIPT: &str = "$p=$args[0]; Write-Output (Get-FileHash -Algorithm SHA256 -LiteralPath $p).Hash; Write-Output (Get-FileHash -Algorithm SHA1 -LiteralPath $p).Hash; Write-Output (Get-FileHash -Algorithm MD5 -LiteralPath $p).Hash";

const RESIZE_SCRIPT: &str = r#"Add-Type -AssemblyName System.Drawing; $src=[System.Drawing.Image]::FromFile($args[0]); $max=[int]$args[2]; $scale=[Math]::Min(1.0, $max/[double][Math]::Max($src.Width,$src.Height)); $w=[Math]::Max(1,[int][Math]::Round($src.Width*$scale)); $h=[Math]::Max(1,[int][Math]::Round($src.Height*$scale)); $dst=New-Object System.Drawing.Bitmap $w,$h; $g=[System.Drawing.Graphics]::FromImage($dst); $g.InterpolationMode=[System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic; $g.DrawImage($src,0,0,$w,$h); $ext=[IO.Path]::GetExtension($args[1]).ToLowerInvariant(); $fmt=if($ext -eq '.png'){[System.Drawing.Imaging.ImageFormat]::Png} elseif($ext -eq '.bmp'){[System.Drawing.Imaging.ImageFormat]::Bmp} else {[System.Drawing.Imaging.ImageFormat]::Jpeg}; $dst.Save($args[1],$fmt); $g.Dispose(); $dst.Dispose(); $src.Dispose(); Write-Output "$w $h""#;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HashRequest {
    path: String,
    expected: String,
}

/// Computes SHA-256, SHA-1 and MD5 with Windows `Get-FileHash` and compares a pasted value.
///
/// # Errors
///
/// Returns a message when the request JSON is not valid.
pub fn capture_hash(request: &str) -> Result<String, String> {
    let request: HashRequest =
        serde_json::from_str(request).map_err(|error| format!("bad hash request: {error}"))?;
    let path = request.path.trim();
    if path.is_empty() || !std::path::Path::new(path).is_file() {
        return app_json(
            json!({ "sha256": "", "sha1": "", "md5": "", "status": HASH_CHOOSE_FILE, "matched": Value::Null }),
        );
    }
    let output = match ps_run::run_powershell(HASH_SCRIPT, &[path], 60) {
        Ok(text) => text,
        Err(error) => {
            return app_json(json!({
                "sha256": "", "sha1": "", "md5": "",
                "status": format!("The file could not be read: {error}"),
                "matched": Value::Null
            }));
        }
    };
    let lines: Vec<&str> = output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let (Some(sha256), Some(sha1), Some(md5)) = (lines.first(), lines.get(1), lines.get(2)) else {
        return app_json(
            json!({ "sha256": "", "sha1": "", "md5": "", "status": "The file could not be read: PowerShell returned no hashes.", "matched": Value::Null }),
        );
    };
    let normalized = normalize_hash(&request.expected);
    let status = hash_status(&normalized, sha256, sha1, md5);
    let matched = if normalized.is_empty() {
        Value::Null
    } else {
        Value::Bool(status == "The pasted hash matches this file.")
    };
    app_json(
        json!({ "sha256": sha256, "sha1": sha1, "md5": md5, "status": status, "matched": matched }),
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ResizeRequest {
    input: String,
    output: String,
    max_side: i32,
    quality: i32,
}

/// Resizes an image to a maximum side and saves it as PNG, JPG or BMP.
///
/// # Errors
///
/// Returns a message when the request JSON is not valid.
pub fn capture_resize(request: &str) -> Result<String, String> {
    let request: ResizeRequest =
        serde_json::from_str(request).map_err(|error| format!("bad resize request: {error}"))?;
    let input = std::path::Path::new(request.input.trim());
    let output = std::path::Path::new(request.output.trim());
    let input_full = std::fs::canonicalize(input).map_or_else(
        |_| request.input.clone(),
        |path| path.to_string_lossy().into_owned(),
    );
    let output_full = request.output.clone();
    let exists = input.is_file();
    let output_exists = output.exists();
    if let Err(message) = validate_resize(
        exists,
        &input_full,
        output_full.trim(),
        output_exists,
        request.max_side,
        request.quality,
    ) {
        return app_json(json!({ "ok": false, "status": message }));
    }
    if let Some(parent) = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        let _ = std::fs::create_dir_all(parent);
    }
    let max_text = request.max_side.to_string();
    let result = ps_run::run_powershell(
        RESIZE_SCRIPT,
        &[
            input.to_string_lossy().as_ref(),
            output.to_string_lossy().as_ref(),
            &max_text,
        ],
        60,
    );
    match result {
        Ok(text) => {
            let dims: Vec<i32> = text
                .split_whitespace()
                .filter_map(|part| part.parse().ok())
                .collect();
            let bytes = std::fs::metadata(output).map_or(0, |meta| meta.len());
            let (width, height) = (
                dims.first().copied().unwrap_or(0),
                dims.get(1).copied().unwrap_or(0),
            );
            let status = resized_status(width, height, output.to_string_lossy().as_ref(), bytes);
            app_json(json!({ "ok": true, "status": status, "width": width, "height": height }))
        }
        Err(error) => app_json(
            json!({ "ok": false, "status": format!("The image could not be converted: {error}") }),
        ),
    }
}

pub(crate) fn temp_source_path() -> PathBuf {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis());
    std::env::temp_dir().join(format!("fpm-capture-{}-{millis}.png", std::process::id()))
}
