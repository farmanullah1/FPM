// SPDX-License-Identifier: GPL-3.0-or-later
//! Validation and error text for the typed ADB command builder.

use std::fmt;

use crate::command::AdbCommand;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandError {
    /// Formatted message with the parameter name, matching the C# oracle.
    pub message: String,
}

impl fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for CommandError {}

impl CommandError {
    /// C# `ArgumentException.Message` form without the parameter-name prefix.
    #[must_use]
    pub fn exception_message(&self) -> String {
        self.message
            .split_once(": ")
            .map_or_else(|| self.message.clone(), |(_, rest)| rest.to_owned())
    }
}

fn parameter_error(parameter: &str, message: &str) -> CommandError {
    CommandError {
        message: format!("{parameter}: {message} (Parameter '{parameter}')"),
    }
}

/// Pattern check for an ADB serial.
#[must_use]
pub fn is_valid_serial(serial: &str) -> bool {
    let bytes = serial.as_bytes();
    if serial.trim().is_empty() || bytes.is_empty() || bytes.len() > 128 {
        return false;
    }
    bytes[0].is_ascii_alphanumeric()
        && bytes[1..]
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

/// Pattern check for an Android package id.
#[must_use]
pub fn is_valid_package_id(package_id: &str) -> bool {
    if package_id.trim().is_empty() {
        return false;
    }
    let mut parts = package_id.split('.');
    let Some(first) = parts.next() else {
        return false;
    };
    if first.is_empty()
        || !first.as_bytes()[0].is_ascii_alphabetic()
        || !first
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return false;
    }
    let mut count = 0;
    for part in parts {
        count += 1;
        if part.is_empty()
            || !part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            return false;
        }
    }
    count > 0
}

fn parse_ipv4_like_dotnet(host: &str) -> Option<[u8; 4]> {
    let parts: Vec<&str> = host.split('.').collect();
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }
    let mut values = Vec::with_capacity(parts.len());
    for part in &parts {
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        values.push(part.parse::<u32>().ok()?);
    }
    let last_index = values.len() - 1;
    for value in &values[..last_index] {
        if *value > 255 {
            return None;
        }
    }
    let remaining = 4 - last_index;
    let max_last = if remaining >= 4 {
        u32::MAX
    } else {
        (1_u32 << (8 * remaining)) - 1
    };
    if values[last_index] > max_last {
        return None;
    }
    let mut octets = [0_u8; 4];
    for (index, value) in values[..last_index].iter().enumerate() {
        octets[index] = u8::try_from(*value).ok()?;
    }
    let last = values[last_index];
    for offset in 0..remaining {
        let shift = 8 * (remaining - 1 - offset);
        octets[last_index + offset] = u8::try_from((last >> shift) & 0xff).ok()?;
    }
    Some(octets)
}

/// True for RFC 1918 private IPv4 addresses only (accepts the .NET shorthand forms).
#[must_use]
pub fn is_private_ip_address(host: &str) -> bool {
    let Some([first, second, _, _]) = parse_ipv4_like_dotnet(host) else {
        return false;
    };
    first == 10 || (first == 172 && (16..=31).contains(&second)) || (first == 192 && second == 168)
}

pub(crate) fn require_serial(command: &AdbCommand) -> Result<(), CommandError> {
    if is_valid_serial(&command.serial) {
        Ok(())
    } else {
        Err(parameter_error("serial", "ADB serial is malformed."))
    }
}

pub(crate) fn require_user(user_id: i32) -> Result<(), CommandError> {
    if user_id >= 0 {
        Ok(())
    } else {
        Err(parameter_error(
            "userId",
            "Android user id must be zero or greater.",
        ))
    }
}

pub(crate) fn require_package_command(command: &AdbCommand) -> Result<(), CommandError> {
    require_serial(command)?;
    require_user(command.user_id)?;
    if is_valid_package_id(&command.package_id) {
        Ok(())
    } else {
        Err(parameter_error(
            "command",
            "Android package id is malformed.",
        ))
    }
}

pub(crate) fn require_wireless_target(host: &str, port: i32) -> Result<(), CommandError> {
    if !is_private_ip_address(host) {
        return Err(parameter_error(
            "host",
            "Wireless ADB host must be a private IPv4 address.",
        ));
    }
    if !(1..=65535).contains(&port) {
        return Err(parameter_error(
            "port",
            "Wireless ADB port must be between 1 and 65535.",
        ));
    }
    Ok(())
}

pub(crate) fn require_pairing_code(code: &str) -> Result<(), CommandError> {
    if code.trim().is_empty() || code.len() != 6 || !code.bytes().all(|byte| byte.is_ascii_digit())
    {
        Err(parameter_error(
            "pairingCode",
            "Wireless ADB pairing code must contain exactly 6 digits.",
        ))
    } else {
        Ok(())
    }
}
