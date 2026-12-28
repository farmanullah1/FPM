// SPDX-License-Identifier: GPL-3.0-or-later
//! Offline text tools ported from `TextCleaner`, `UnitConverter`, `ColorFormats` and
//! `AiToolWindowViewModel` text helpers (card V10-R3-12).

/// Case change option (C# `TextCaseChange`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextCase {
    /// C# `Keep` member.
    Keep,
    /// C# `Lower` member.
    Lower,
    /// C# `Upper` member.
    Upper,
    /// C# `Title` member.
    Title,
}

impl TextCase {
    #[must_use]
    /// Parse helper ported from the C# oracle.
    pub fn parse(text: &str) -> Self {
        match text {
            "Lower" | "lower" => Self::Lower,
            "Upper" | "upper" => Self::Upper,
            "Title" | "title" => Self::Title,
            _ => Self::Keep,
        }
    }
}

fn collapse_whitespace(text: &str) -> String {
    let mut spaced = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character == ' ' || character == '\t' {
            spaced.push(' ');
            while matches!(chars.peek(), Some(' ' | '\t')) {
                chars.next();
            }
        } else {
            spaced.push(character);
        }
    }
    let mut lines: Vec<String> = Vec::new();
    for line in spaced.split('\n') {
        let trimmed = line.trim_matches(' ');
        lines.push(trimmed.to_owned());
    }
    lines.join("\n").trim().to_owned()
}

fn title_case(text: &str) -> String {
    let mut builder = String::with_capacity(text.len());
    let mut start_of_word = true;
    for character in text.chars() {
        if character.is_whitespace() {
            start_of_word = true;
            builder.push(character);
            continue;
        }
        if start_of_word {
            builder.extend(character.to_uppercase());
        } else {
            builder.extend(character.to_lowercase());
        }
        start_of_word = false;
    }
    builder
}

/// Port of `TextCleaner.Clean`.
#[must_use]
pub fn clean_text(
    input: &str,
    remove_line_breaks: bool,
    collapse_spaces: bool,
    case: TextCase,
) -> String {
    let mut text = input.to_owned();
    if remove_line_breaks {
        text = text.replace("\r\n", " ").replace(['\n', '\r'], " ");
    }
    if collapse_spaces {
        text = collapse_whitespace(&text);
    }
    match case {
        TextCase::Keep => text,
        TextCase::Lower => text.to_lowercase(),
        TextCase::Upper => text.to_uppercase(),
        TextCase::Title => title_case(&text),
    }
}

/// Status line after a text clean (C# `CleanText`).
#[must_use]
pub fn clean_text_status(input_chars: usize, output_chars: usize) -> String {
    format!("Cleaned {input_chars} characters into {output_chars}.")
}

/// One unit in a conversion category (C# `UnitDefinition`).
#[derive(Clone, Copy, Debug)]
pub struct UnitDefinition {
    /// C# `pub` member.
    pub id: &'static str,
    /// C# `pub` member.
    pub label: &'static str,
    /// C# `pub` member.
    pub to_base: f64,
}

const fn unit(id: &'static str, label: &'static str, to_base: f64) -> UnitDefinition {
    UnitDefinition { id, label, to_base }
}

/// One conversion category (C# `UnitCategory`).
#[derive(Clone, Copy, Debug)]
pub struct UnitCategory {
    /// C# `pub` member.
    pub id: &'static str,
    /// C# `pub` member.
    pub label: &'static str,
    /// C# `pub` member.
    pub units: &'static [UnitDefinition],
}

const LENGTH: [UnitDefinition; 6] = [
    unit("m", "Metres", 1.0),
    unit("km", "Kilometres", 1000.0),
    unit("cm", "Centimetres", 0.01),
    unit("in", "Inches", 0.0254),
    unit("ft", "Feet", 0.3048),
    unit("mi", "Miles", 1609.344),
];
const MASS: [UnitDefinition; 4] = [
    unit("kg", "Kilograms", 1.0),
    unit("g", "Grams", 0.001),
    unit("lb", "Pounds", 0.453_592_37),
    unit("oz", "Ounces", 0.028_349_523_125),
];
const TEMPERATURE: [UnitDefinition; 3] = [
    unit("c", "Celsius", 1.0),
    unit("f", "Fahrenheit", 1.0),
    unit("k", "Kelvin", 1.0),
];
const DATA: [UnitDefinition; 5] = [
    unit("b", "Bytes", 1.0),
    unit("kb", "Kilobytes", 1024.0),
    unit("mb", "Megabytes", 1024.0 * 1024.0),
    unit("gb", "Gigabytes", 1024.0 * 1024.0 * 1024.0),
    unit("tb", "Terabytes", 1024.0 * 1024.0 * 1024.0 * 1024.0),
];
const SPEED: [UnitDefinition; 4] = [
    unit("ms", "Metres / second", 1.0),
    unit("kmh", "Kilometres / hour", 1.0 / 3.6),
    unit("mph", "Miles / hour", 0.447_04),
    unit("kn", "Knots", 0.514_444_444),
];

/// The five offline conversion categories (C# `UnitConverter.Categories`).
pub const UNIT_CATEGORIES: [UnitCategory; 5] = [
    UnitCategory {
        id: "length",
        label: "Length",
        units: &LENGTH,
    },
    UnitCategory {
        id: "mass",
        label: "Mass",
        units: &MASS,
    },
    UnitCategory {
        id: "temperature",
        label: "Temperature",
        units: &TEMPERATURE,
    },
    UnitCategory {
        id: "data",
        label: "Data size",
        units: &DATA,
    },
    UnitCategory {
        id: "speed",
        label: "Speed",
        units: &SPEED,
    },
];

/// Port of `UnitConverter.TryConvert`.
///
/// # Errors
///
/// Returns the exact C# error text when the value or the units are not usable.
pub fn convert_unit(
    category_id: &str,
    from_id: &str,
    to_id: &str,
    value: f64,
) -> Result<f64, String> {
    if !value.is_finite() {
        return Err("Enter a finite number.".to_owned());
    }
    let category = UNIT_CATEGORIES
        .iter()
        .find(|item| item.id.eq_ignore_ascii_case(category_id));
    let Some(category) = category else {
        return Err("Choose a supported category and both units.".to_owned());
    };
    let from = category
        .units
        .iter()
        .find(|item| item.id.eq_ignore_ascii_case(from_id));
    let to = category
        .units
        .iter()
        .find(|item| item.id.eq_ignore_ascii_case(to_id));
    let (Some(from), Some(to)) = (from, to) else {
        return Err("Choose a supported category and both units.".to_owned());
    };
    if category.id == "temperature" {
        let celsius = match from.id {
            "f" => (value - 32.0) * 5.0 / 9.0,
            "k" => value - 273.15,
            _ => value,
        };
        return Ok(match to.id {
            "f" => (celsius * 9.0 / 5.0) + 32.0,
            "k" => celsius + 273.15,
            _ => celsius,
        });
    }
    Ok(value * from.to_base / to.to_base)
}

/// Formats a converted value like C# `converted.ToString("0.##########")`.
#[must_use]
pub fn format_unit_value(value: f64) -> String {
    let text = format!("{value:.10}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Status line after a successful conversion (C# `ConvertUnit`).
#[must_use]
pub fn unit_status(value: f64, from_label: &str, result: f64, to_label: &str) -> String {
    format!(
        "{} {from_label} = {} {to_label}",
        format_unit_value(value),
        format_unit_value(result)
    )
}

/// Status when the number or units are missing (C# `ConvertUnit`).
pub const UNIT_INPUT_ERROR: &str = "Enter a number and choose both units.";

/// Status before any color is picked (C# `ColorStatus` initial value).
pub const COLOR_PICK_STATUS: &str = "Pick a pixel to read its color.";

/// Status after a pixel is read (C# `ReadColor`).
pub const COLOR_COPIED_STATUS: &str = "Color copied when you press Copy.";

fn round_half_even(value: f64) -> f64 {
    let floor = value.floor();
    let diff = value - floor;
    if (diff - 0.5).abs() < 1e-9 {
        if (floor.rem_euclid(2.0) - 1.0).abs() < 1e-9 {
            floor + 1.0
        } else {
            floor
        }
    } else {
        value.round()
    }
}

/// `#RRGGBB` (C# `ColorFormats.Hex`).
#[must_use]
pub fn color_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// `rgb(r, g, b)` (C# `ColorFormats.Rgb`).
#[must_use]
pub fn color_rgb(r: u8, g: u8, b: u8) -> String {
    format!("rgb({r}, {g}, {b})")
}

/// `hsl(h, s%, l%)` with C# `Math.Round` (banker's rounding) on each part.
#[must_use]
#[allow(clippy::float_cmp)]
pub fn color_hsl(r: u8, g: u8, b: u8) -> String {
    let red = f64::from(r) / 255.0;
    let green = f64::from(g) / 255.0;
    let blue = f64::from(b) / 255.0;
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let lightness = max.midpoint(min);
    let saturation = if max == min {
        0.0
    } else if lightness > 0.5 {
        (max - min) / (2.0 - max - min)
    } else {
        (max - min) / (max + min)
    };
    let mut hue = if max == min {
        0.0
    } else if max == red {
        (green - blue) / (max - min) + if green < blue { 6.0 } else { 0.0 }
    } else if max == green {
        (blue - red) / (max - min) + 2.0
    } else {
        (red - green) / (max - min) + 4.0
    };
    hue *= 60.0;
    format!(
        "hsl({}, {}%, {}%)",
        round_half_even(hue),
        round_half_even(saturation * 100.0),
        round_half_even(lightness * 100.0)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_cleaner_matches_csharp_rules() {
        let input = "  hello   world \n next  line  ";
        assert_eq!(
            clean_text(input, false, true, TextCase::Keep),
            "hello world\nnext line"
        );
        assert_eq!(
            clean_text(input, true, true, TextCase::Title),
            "Hello World Next Line"
        );
        assert_eq!(clean_text("aB", false, false, TextCase::Upper), "AB");
    }

    #[test]
    fn unit_converter_and_colors_work() {
        assert_eq!(convert_unit("length", "km", "m", 1.0).unwrap(), 1000.0);
        assert!((convert_unit("temperature", "c", "f", 0.0).unwrap() - 32.0).abs() < 1e-9);
        assert_eq!(
            convert_unit("length", "m", "m", f64::NAN).unwrap_err(),
            "Enter a finite number."
        );
        assert_eq!(color_hex(255, 128, 0), "#FF8000");
        assert_eq!(color_rgb(1, 2, 3), "rgb(1, 2, 3)");
        assert_eq!(color_hsl(255, 0, 0), "hsl(0, 100%, 50%)");
    }
}
