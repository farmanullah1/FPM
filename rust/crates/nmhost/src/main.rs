// SPDX-License-Identifier: GPL-3.0-or-later
//! Browser Native Messaging host binary (`fpm-nmhost.exe`).

use std::io;
use std::process::ExitCode;

use fpm_dl_nmhost::{
    NativeRequest, NativeResponse, default_ipc_path, handle_request, read_native_frame,
    write_native_frame,
};

fn main() -> ExitCode {
    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    let ipc_path = default_ipc_path();

    while let Ok(Some(bytes)) = read_native_frame(&mut stdin) {
        let response = match serde_json::from_slice::<NativeRequest>(&bytes) {
            Ok(req) => handle_request(&req, &ipc_path),
            Err(_) => NativeResponse::failure("Malformed native messaging request."),
        };

        let Ok(encoded) = serde_json::to_vec(&response) else {
            return ExitCode::FAILURE;
        };
        if write_native_frame(&mut stdout, &encoded).is_err() {
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
