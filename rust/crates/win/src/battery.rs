// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only Bluetooth battery query through cfgmgr32 (card V10-R4-02).
//!
//! Mirrors `Cfgmgr32BluetoothBatteryDeviceSource`: standard-user read-only queries return
//! earphone-like device ids, names and the battery percentage/status properties. Nothing is
//! written and no device state is changed.

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_DevNode_PropertyW, CM_Get_Device_ID_List_SizeW, CM_Get_Device_ID_ListW,
    CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW,
};
use windows::Win32::Devices::Properties::DEVPROPTYPE;
use windows::Win32::Foundation::DEVPROPKEY;
use windows::core::{GUID, PCWSTR};

/// One Bluetooth device with the properties Windows exposes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BluetoothBatteryInfo {
    /// Device instance id (`BTHENUM\...`).
    pub device_id: String,
    /// Friendly device name, empty when Windows exposes none.
    pub name: String,
    /// Battery percentage byte, when reported.
    pub percent: Option<i32>,
    /// Battery status byte, when reported.
    pub status: Option<i32>,
}

const DEVPROP_NAME: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0xb725_f130_47ef_101a_a5f1_0260_8c9e_ebac),
    pid: 10,
};
const DEVPROP_FRIENDLY_NAME: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0xa45c_254e_df1c_4efd_8020_67d1_46a8_50e0),
    pid: 14,
};
const DEVPROP_BATTERY_PERCENT: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104e_a319_6ee2_4701_bd47_8ddb_f425_bbe5),
    pid: 2,
};
const DEVPROP_BATTERY_STATUS: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104e_a319_6ee2_4701_bd47_8ddb_f425_bbe5),
    pid: 3,
};

const EARPHONE_KEYWORDS: &[&str] = &[
    "earphone",
    "headphone",
    "headset",
    "earbud",
    "buds",
    "airpods",
    "freebuds",
    "tws",
];

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_string(buffer: &[u16]) -> String {
    let end = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

fn starts_with_prefix(id: &str) -> bool {
    let lower = id.to_ascii_lowercase();
    ["bthenum\\", "bthle\\", "bth\\"]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
}

fn enumerate_bluetooth_ids() -> Vec<String> {
    let mut length = 0_u32;
    // SAFETY: `length` is a valid writable u32 and the filter is null; no other pointers pass.
    let size_result = unsafe { CM_Get_Device_ID_List_SizeW(&raw mut length, PCWSTR::null(), 0) };
    if size_result.0 != 0 || length <= 1 {
        return Vec::new();
    }
    let mut buffer = vec![0_u16; usize::try_from(length).unwrap_or(0)];
    // SAFETY: `buffer` is a valid writable UTF-16 buffer sized by the preceding size call.
    let list_result = unsafe { CM_Get_Device_ID_ListW(PCWSTR::null(), &mut buffer, 0) };
    if list_result.0 != 0 {
        return Vec::new();
    }

    let mut ids = Vec::new();
    let mut start = 0_usize;
    for index in 0..buffer.len() {
        if buffer[index] != 0 {
            continue;
        }
        if index > start {
            let id = wide_string(&buffer[start..index]);
            if starts_with_prefix(&id) {
                ids.push(id);
            }
        }
        start = index + 1;
        if start >= buffer.len() || buffer[start] == 0 {
            break;
        }
    }
    ids
}

fn read_string_property(node: u32, key: &DEVPROPKEY) -> String {
    let mut buffer = [0_u8; 1024];
    let mut size = u32::try_from(buffer.len()).unwrap_or(1024);
    let mut property_type = DEVPROPTYPE::default();
    // SAFETY: `node` is a located device node; `buffer` and `size` are valid writable memory and
    // `key` is a valid static DEVPROPKEY.
    let result = unsafe {
        CM_Get_DevNode_PropertyW(
            node,
            key,
            &raw mut property_type,
            Some(buffer.as_mut_ptr()),
            &raw mut size,
            0,
        )
    };
    if result.0 != 0 || size == 0 {
        return String::new();
    }
    let length = usize::try_from(size).unwrap_or(0).min(buffer.len()) / 2;
    let units: Vec<u16> = buffer[..length * 2]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    wide_string(&units)
}

fn read_byte_property(node: u32, key: &DEVPROPKEY) -> Option<i32> {
    let mut buffer = [0_u8; 16];
    let mut size = u32::try_from(buffer.len()).unwrap_or(16);
    let mut property_type = DEVPROPTYPE::default();
    // SAFETY: `node` is a located device node; `buffer` and `size` are valid writable memory and
    // `key` is a valid static DEVPROPKEY.
    let result = unsafe {
        CM_Get_DevNode_PropertyW(
            node,
            key,
            &raw mut property_type,
            Some(buffer.as_mut_ptr()),
            &raw mut size,
            0,
        )
    };
    (result.0 == 0 && size >= 1).then(|| i32::from(buffer[0]))
}

/// Enumerates earphone-like Bluetooth devices and their battery properties.
///
/// Read-only, standard-user rights; a failed enumerate returns an empty list.
#[must_use]
pub fn bluetooth_battery_devices() -> Vec<BluetoothBatteryInfo> {
    let mut devices = Vec::new();
    for device_id in enumerate_bluetooth_ids() {
        let wide_id = wide(&device_id);
        let mut node = 0_u32;
        // SAFETY: `wide_id` is a NUL-terminated UTF-16 string and `node` is writable.
        if unsafe {
            CM_Locate_DevNodeW(
                &raw mut node,
                PCWSTR(wide_id.as_ptr()),
                CM_LOCATE_DEVNODE_NORMAL,
            )
        }
        .0 != 0
        {
            continue;
        }

        let mut name = read_string_property(node, &DEVPROP_NAME);
        if name.trim().is_empty() {
            name = read_string_property(node, &DEVPROP_FRIENDLY_NAME);
        }
        let lower_name = name.to_lowercase();
        let lower_id = device_id.to_lowercase();
        if !EARPHONE_KEYWORDS
            .iter()
            .any(|keyword| lower_name.contains(keyword) || lower_id.contains(keyword))
        {
            continue;
        }
        devices.push(BluetoothBatteryInfo {
            device_id,
            name,
            percent: read_byte_property(node, &DEVPROP_BATTERY_PERCENT),
            status: read_byte_property(node, &DEVPROP_BATTERY_STATUS),
        });
    }
    devices
}
