// SPDX-License-Identifier: GPL-3.0-or-later
//! Capture & Act pure logic ported from `RegionCaptureWindow`, `FileHashService`,
//! `ImageResizeService` and `FocusTimerService` / `AiToolWindowViewModel` (card V10-R3-12).

/// Pixel rectangle produced by the region overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionRect {
    /// C# `pub` member.
    pub x: i32,
    /// C# `pub` member.
    pub y: i32,
    /// C# `pub` member.
    pub width: i32,
    /// C# `pub` member.
    pub height: i32,
}

/// Hint shown by the overlay for each capture mode (C# `RegionCaptureWindow`).
#[must_use]
pub const fn capture_hint(color_mode: bool) -> &'static str {
    if color_mode {
        "Click a pixel to read its color. Esc cancels."
    } else {
        "Drag a region to read its text. Esc cancels."
    }
}

#[allow(clippy::cast_possible_truncation)]
fn round_half_even(value: f64) -> i32 {
    let floor = value.floor();
    let diff = value - floor;
    let rounded = if (diff - 0.5).abs() < 1e-9 {
        if (floor.rem_euclid(2.0) - 1.0).abs() < 1e-9 {
            floor + 1.0
        } else {
            floor
        }
    } else {
        value.round()
    };
    // C# `(int)Math.Round(...)` truncates toward zero after rounding.
    rounded as i32
}

/// Port of `RegionCaptureWindow.ToRegion`: maps overlay points to source pixels with DPI scaling,
/// banker's rounding and clamping.
#[must_use]
pub fn region_from_points(
    start: (f64, f64),
    end: (f64, f64),
    source_width: i32,
    source_height: i32,
    actual_width: f64,
    actual_height: f64,
) -> RegionRect {
    if actual_width <= 0.0 || actual_height <= 0.0 {
        return RegionRect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
    }
    let scale_x = f64::from(source_width) / actual_width;
    let scale_y = f64::from(source_height) / actual_height;
    let min_x = start.0.min(end.0);
    let min_y = start.1.min(end.1);
    let mut x = round_half_even(min_x * scale_x);
    let mut y = round_half_even(min_y * scale_y);
    let mut width = round_half_even((end.0 - start.0).abs() * scale_x).max(1);
    let mut height = round_half_even((end.1 - start.1).abs() * scale_y).max(1);
    x = x.clamp(0, (source_width - 1).max(0));
    y = y.clamp(0, (source_height - 1).max(0));
    width = width.clamp(1, (source_width - x).max(1));
    height = height.clamp(1, (source_height - y).max(1));
    RegionRect {
        x,
        y,
        width,
        height,
    }
}

/// Region captures smaller than 2 x 2 pixels are ignored (C# `OnMouseLeftButtonUp`).
#[must_use]
pub const fn region_release_is_valid(rect: &RegionRect) -> bool {
    rect.width >= 2 && rect.height >= 2
}

/// Normalizes a pasted hash like C# `FileHashService.Normalize`.
#[must_use]
pub fn normalize_hash(value: &str) -> String {
    let mut without_0x = String::with_capacity(value.len());
    let chars: Vec<char> = value.trim().chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if index + 1 < chars.len()
            && chars[index] == '0'
            && (chars[index + 1] == 'x' || chars[index + 1] == 'X')
        {
            index += 2;
            continue;
        }
        let character = chars[index];
        if character != ' ' && character != '\t' {
            without_0x.push(character);
        }
        index += 1;
    }
    without_0x
}

/// File hash verdict (C# `FileHashService.ComputeAsync` status messages).
#[must_use]
pub fn hash_status(normalized_expected: &str, sha256: &str, sha1: &str, md5: &str) -> &'static str {
    if normalized_expected.is_empty() {
        return "Hashes calculated. Paste a value to compare.";
    }
    if normalized_expected.eq_ignore_ascii_case(sha256)
        || normalized_expected.eq_ignore_ascii_case(sha1)
        || normalized_expected.eq_ignore_ascii_case(md5)
    {
        "The pasted hash matches this file."
    } else {
        "The pasted hash does not match this file."
    }
}

/// Missing-file status (C# `FileHashService.ComputeAsync`).
pub const HASH_CHOOSE_FILE: &str = "Choose an existing file first.";

/// Ready-to-calculate status (C# `BrowseHashFile`).
pub const HASH_READY: &str = "Ready to calculate.";

/// Steps of the image resize validation, in C# order.
///
/// # Errors
///
/// Returns the exact C# validation message for the first failed rule.
pub fn validate_resize(
    input_exists: bool,
    input_full: &str,
    output_full: &str,
    output_exists: bool,
    max_side: i32,
    quality: i32,
) -> Result<(), String> {
    if input_full.trim().is_empty() || !input_exists {
        return Err("Choose an existing image first.".to_owned());
    }
    let extension = output_full
        .rsplit_once('.')
        .map_or(String::new(), |(_, ext)| {
            format!(".{}", ext.to_ascii_lowercase())
        });
    if !matches!(extension.as_str(), ".png" | ".jpg" | ".jpeg" | ".bmp") {
        return Err(
            "Choose PNG, JPG or BMP. WebP is not supported by this Windows codec set.".to_owned(),
        );
    }
    if input_full.eq_ignore_ascii_case(output_full) {
        return Err("Choose a different output file; the source is never overwritten.".to_owned());
    }
    if output_exists {
        return Err("The output file already exists. Choose a new name.".to_owned());
    }
    if !(16..=16000).contains(&max_side) {
        return Err("Max side must be between 16 and 16000 pixels.".to_owned());
    }
    if !(10..=100).contains(&quality) {
        return Err("Quality must be between 10 and 100.".to_owned());
    }
    Ok(())
}

/// Scaled output size: never enlarges, keeps aspect ratio, C# banker's rounding.
#[must_use]
pub fn resized_dimensions(width: i32, height: i32, max_side: i32) -> (i32, i32) {
    let longest = f64::from(width.max(height));
    let scale = (f64::from(max_side) / longest).min(1.0);
    let new_width = round_half_even(f64::from(width) * scale).max(1);
    let new_height = round_half_even(f64::from(height) * scale).max(1);
    (new_width, new_height)
}

/// Success status after a resize (C# `ImageResizeService.ResizeAsync`).
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn resized_status(width: i32, height: i32, output_path: &str, bytes: u64) -> String {
    let kb = bytes as f64 / 1024.0;
    format!("Saved {width} x {height} px to {output_path} ({kb:.1} KB).")
}

/// Focus timer status texts (C# `AiToolWindowViewModel.RefreshFocus`).
pub const FOCUS_READY: &str = "Focus timer is ready.";
/// Focus Running text from the C# oracle.
pub const FOCUS_RUNNING: &str = "Focus is running.";
/// Focus Complete text from the C# oracle.
pub const FOCUS_COMPLETE: &str = "Focus complete.";
/// Focus Complete Quiet text from the C# oracle.
pub const FOCUS_COMPLETE_QUIET: &str =
    "Focus complete. Quiet mode is active, so no notification was raised.";

/// Pure Pomodoro state from `FocusTimerService`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusTimer {
    total_seconds: i32,
    remaining_seconds: i32,
    running: bool,
    complete: bool,
}

impl Default for FocusTimer {
    fn default() -> Self {
        Self {
            total_seconds: 25 * 60,
            remaining_seconds: 25 * 60,
            running: false,
            complete: false,
        }
    }
}

impl FocusTimer {
    /// Starts a timer of `minutes` clamped to 1..=180 (C# `Start`).
    pub fn start(&mut self, minutes: i32) {
        self.total_seconds = minutes.clamp(1, 180) * 60;
        self.remaining_seconds = self.total_seconds;
        self.running = true;
        self.complete = false;
    }

    /// Pauses or resumes; does nothing after completion (C# `TogglePause`).
    pub fn toggle_pause(&mut self) {
        if self.complete {
            return;
        }
        self.running = !self.running;
    }

    /// Resets to the full interval and stops (C# `Reset`).
    pub fn reset(&mut self) {
        self.remaining_seconds = self.total_seconds;
        self.running = false;
        self.complete = false;
    }

    /// Advances one second; returns true when the state changed (C# `Tick`).
    pub fn tick(&mut self) -> bool {
        if !self.running || self.complete {
            return false;
        }
        self.remaining_seconds -= 1;
        if self.remaining_seconds <= 0 {
            self.remaining_seconds = 0;
            self.running = false;
            self.complete = true;
        }
        true
    }

    #[must_use]
    /// Is Running helper ported from the C# oracle.
    pub const fn is_running(self) -> bool {
        self.running
    }

    #[must_use]
    /// Is Complete helper ported from the C# oracle.
    pub const fn is_complete(self) -> bool {
        self.complete
    }

    /// Remaining text using the C# `TimeSpan.Minutes:00` / `Seconds:00` formatting.
    #[must_use]
    pub fn remaining_text(self) -> String {
        let seconds = self.remaining_seconds.max(0);
        format!("{:02}:{:02}", (seconds / 60) % 60, seconds % 60)
    }

    /// Status line; `quiet_active` mirrors C# quiet-mode suppression.
    #[must_use]
    pub const fn status(self, quiet_active: bool) -> &'static str {
        if self.complete {
            if quiet_active {
                FOCUS_COMPLETE_QUIET
            } else {
                FOCUS_COMPLETE
            }
        } else if self.running {
            FOCUS_RUNNING
        } else {
            FOCUS_READY
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_scaling_and_tiny_region_rule() {
        let rect = region_from_points((10.0, 20.0), (110.0, 70.0), 1920, 1080, 960.0, 540.0);
        assert_eq!(
            rect,
            RegionRect {
                x: 20,
                y: 40,
                width: 200,
                height: 100
            }
        );
        assert!(region_release_is_valid(&rect));
        let tiny = region_from_points((0.0, 0.0), (0.5, 0.5), 100, 100, 100.0, 100.0);
        assert!(!region_release_is_valid(&tiny));
        let fallback = region_from_points((0.0, 0.0), (1.0, 1.0), 100, 100, 0.0, 0.0);
        assert_eq!(
            fallback,
            RegionRect {
                x: 0,
                y: 0,
                width: 1,
                height: 1
            }
        );
    }

    #[test]
    fn hash_normalize_and_verdict_match_csharp() {
        assert_eq!(normalize_hash("  0xAB cd\tEF "), "ABcdEF");
        assert_eq!(
            hash_status("", "AA", "BB", "CC"),
            "Hashes calculated. Paste a value to compare."
        );
        assert_eq!(
            hash_status("bb", "AA", "BB", "CC"),
            "The pasted hash matches this file."
        );
        assert_eq!(
            hash_status("dd", "AA", "BB", "CC"),
            "The pasted hash does not match this file."
        );
    }

    #[test]
    fn resize_validation_and_dimensions() {
        assert!(validate_resize(true, "C:\\a.png", "C:\\b.png", false, 1920, 90).is_ok());
        assert_eq!(
            validate_resize(true, "C:\\a.webp", "C:\\b.webp", false, 1920, 90).unwrap_err(),
            "Choose PNG, JPG or BMP. WebP is not supported by this Windows codec set."
        );
        assert!(validate_resize(true, "C:\\A.PNG", "c:\\a.png", false, 1920, 90).is_err());
        assert_eq!(resized_dimensions(4000, 3000, 1920), (1920, 1440));
        assert_eq!(resized_dimensions(800, 600, 1920), (800, 600));
    }

    #[test]
    fn focus_timer_counts_down_and_completes() {
        let mut timer = FocusTimer::default();
        assert_eq!(timer.remaining_text(), "25:00");
        assert_eq!(timer.status(false), FOCUS_READY);
        timer.start(25);
        assert!(timer.tick());
        assert_eq!(timer.remaining_text(), "24:59");
        for _ in 0..1499 {
            timer.tick();
        }
        assert!(timer.is_complete());
        assert_eq!(timer.status(false), FOCUS_COMPLETE);
        assert_eq!(timer.status(true), FOCUS_COMPLETE_QUIET);
        assert!(!timer.tick());
        let mut long = FocusTimer::default();
        long.start(90);
        assert_eq!(long.remaining_text(), "30:00");
        long.start(0);
        assert_eq!(long.remaining_text(), "01:00");
    }
}
