// SPDX-License-Identifier: GPL-3.0-or-later
//! One-shot pipe server for the elevated helper.

#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, SystemTime};

use fpm_win::{UserOnlyPipe, UserOnlyPipeConnection, WinError};

use crate::dispatch::{HelperEnvironment, dispatch};
use crate::hosts::backup_stamp;
use crate::policy::{is_allowed_client_image, resolve_pipe_name};
use crate::process_runner::WindowsServiceControl;
use crate::protocol::{
    CONNECT_TIMEOUT_SECONDS, HelperResponse, MAX_REQUEST_BYTES, parse_request, response_to_wire,
};

/// Runs one helper launch with client arguments (without the program name).
///
/// Returns 0 after a reply or connect timeout, 1 on failure, and 2 on an invalid request line.
#[must_use]
pub fn run(args: &[String]) -> i32 {
    let sid = fpm_win::current_user_sid().ok();
    let user_name = std::env::var("USERNAME").unwrap_or_default();
    let pipe_name = resolve_pipe_name(args, sid.as_deref(), &user_name);
    let full_name = format!(r"\\.\pipe\{pipe_name}");
    let pipe = match UserOnlyPipe::bind(&full_name) {
        Ok(pipe) => pipe,
        Err(error) => {
            log_line(&format!("FATAL could not bind {full_name}: {error}"));
            return 1;
        }
    };
    let connection = match accept_connection(pipe) {
        Ok(Some(connection)) => connection,
        Ok(None) => {
            log_line("No client connected before the timeout.");
            return 0;
        }
        Err(error) => {
            log_line(&format!("FATAL {error}"));
            return 1;
        }
    };
    if let Err(message) = verify_client(&connection) {
        log_line(&message);
        return 1;
    }

    let (line_sender, line_receiver) = mpsc::channel();
    thread::spawn(move || {
        let result = read_request_line(&connection, MAX_REQUEST_BYTES);
        let _ = line_sender.send((connection, result));
    });
    let Ok((connection, line_result)) =
        line_receiver.recv_timeout(Duration::from_secs(CONNECT_TIMEOUT_SECONDS))
    else {
        log_line("No request was received before the timeout.");
        return 2;
    };
    let line = match line_result {
        Ok(Some(line)) => line,
        Ok(None) => {
            log_line("Request was empty or larger than the limit.");
            return 2;
        }
        Err(error) => {
            log_line(&format!("Request read failed: {error}"));
            return 1;
        }
    };
    let Ok(request) = parse_request(&line) else {
        log_line("Request could not be parsed.");
        return 2;
    };

    let mut logger = |message: &str| log_line(message);
    let mut services = WindowsServiceControl;
    let (windows_folder, hosts_path, backups_dir, stamp) = environment_paths(&mut logger);
    let environment = HelperEnvironment {
        windows_folder: &windows_folder,
        hosts_path: &hosts_path,
        backups_dir: &backups_dir,
        stamp: &stamp,
    };
    let response = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        dispatch(
            &request,
            &environment,
            SystemTime::now(),
            &mut services,
            &mut logger,
        )
    }))
    .unwrap_or_else(|_| {
        log_line("FATAL request dispatch panicked.");
        HelperResponse::failure(&request, "The helper failed: internal error.")
    });

    let wire = match response_to_wire(&response) {
        Ok(wire) => wire,
        Err(error) => {
            log_line(&format!("Response could not be serialized: {error}"));
            return 1;
        }
    };
    if let Err(error) = write_line(&connection, &wire) {
        log_line(&format!("Response could not be written: {error}"));
        return 1;
    }
    0
}

fn accept_connection(mut pipe: UserOnlyPipe) -> Result<Option<UserOnlyPipeConnection>, String> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let result = pipe.accept().map_err(|error| error.to_string());
        let _ = sender.send(result);
    });
    match receiver.recv_timeout(Duration::from_secs(CONNECT_TIMEOUT_SECONDS)) {
        Ok(Ok(connection)) => Ok(Some(connection)),
        Ok(Err(error)) => Err(format!("client connection failed: {error}")),
        Err(_) => Ok(None),
    }
}

fn verify_client(connection: &UserOnlyPipeConnection) -> Result<(), String> {
    let process_id = connection
        .client_process_id()
        .map_err(|error| format!("FATAL could not read client process id: {error}"))?;
    let helper_path = std::env::current_exe()
        .map_err(|error| format!("FATAL could not read helper path: {error}"))?;
    let client_image = fpm_win::process_image_path(process_id).map_err(|error| {
        format!("Rejected client process {process_id}: image path unavailable ({error}).")
    })?;
    if !is_allowed_client_image(&helper_path.to_string_lossy(), &client_image) {
        return Err(format!(
            "Rejected client image {client_image} (pid {process_id})."
        ));
    }
    Ok(())
}

fn environment_paths(log: &mut dyn FnMut(&str)) -> (String, PathBuf, PathBuf, String) {
    let windows_folder = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_owned());
    let hosts_path = Path::new(&windows_folder)
        .join("System32")
        .join("drivers")
        .join("etc")
        .join("hosts");
    let backups_dir = std::env::var_os("LOCALAPPDATA")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join("FPM")
        .join("backups");
    let stamp = match fpm_win::local_timestamp(SystemTime::now()) {
        Ok(timestamp) => backup_stamp(&timestamp),
        Err(error) => {
            log(&format!("Could not read local time: {error}"));
            "00000000-000000".to_owned()
        }
    };
    (windows_folder, hosts_path, backups_dir, stamp)
}

fn read_request_line(
    connection: &UserOnlyPipeConnection,
    max_bytes: usize,
) -> Result<Option<String>, WinError> {
    let mut bytes = Vec::new();
    let mut one = [0_u8; 1];
    loop {
        let count = connection.read(&mut one)?;
        if count == 0 {
            break;
        }
        if one[0] == b'\n' {
            break;
        }
        if bytes.len() >= max_bytes {
            return Ok(None);
        }
        bytes.push(one[0]);
    }
    if bytes.len() >= max_bytes {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&bytes);
    let line = text.trim_end_matches('\r');
    if line.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(line.to_owned()))
}

fn write_line(connection: &UserOnlyPipeConnection, text: &str) -> Result<(), WinError> {
    let mut data = text.as_bytes().to_vec();
    data.push(b'\n');
    let mut written = 0_usize;
    while written < data.len() {
        let count = connection.write(&data[written..])?;
        if count == 0 {
            return Err(WinError::InvalidData);
        }
        written += count;
    }
    Ok(())
}

fn log_line(message: &str) {
    let Ok(timestamp) = fpm_win::local_timestamp(SystemTime::now()) else {
        return;
    };
    let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let directory = PathBuf::from(local_app_data)
        .join("FarmanullahPCManager")
        .join("logs");
    if std::fs::create_dir_all(&directory).is_err() {
        return;
    }
    let date: String = timestamp.chars().take(10).collect();
    let time: String = timestamp.chars().skip(11).take(8).collect();
    let path = directory.join(format!("helper-{date}.log"));
    let line = format!("{time} {message}\r\n");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        use std::io::Write;
        let _ = file.write_all(line.as_bytes());
    }
}
