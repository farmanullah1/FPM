// SPDX-License-Identifier: GPL-3.0-or-later
//! Real-Windows tests for the user-only pipe DACL (card V10-R0-03).
//!
//! The ACL test opens the pipe with an impersonation token whose current-user SID is disabled,
//! which is a non-administrator way to run the access check as a different identity. It must be
//! refused with `ERROR_ACCESS_DENIED`; the signed-in user must still connect and exchange bytes.

#![cfg(windows)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::ffi::OsStr;
use std::io::{Read, Write};
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

use fpm_win::{UserOnlyPipe, WinError};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, GENERIC_READ, GENERIC_WRITE, HANDLE,
};
use windows::Win32::Security::{
    CreateRestrictedToken, DISABLE_MAX_PRIVILEGE, DuplicateTokenEx, GetTokenInformation, PSID,
    SID_AND_ATTRIBUTES, SecurityImpersonation, TOKEN_ALL_ACCESS, TOKEN_DUPLICATE, TOKEN_QUERY,
    TOKEN_USER, TokenImpersonation, TokenUser,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_NONE, OPEN_EXISTING,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken, SetThreadToken};
use windows::core::PCWSTR;

static NEXT: AtomicU32 = AtomicU32::new(0);

fn unique_name() -> String {
    format!(
        r"\\.\pipe\fpm-win-test-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: the wrapper owns a valid handle returned by a Win32 call.
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

struct ImpersonationGuard;

impl Drop for ImpersonationGuard {
    fn drop(&mut self) {
        // SAFETY: reverting the current thread to its own token needs no pointers.
        unsafe {
            let _ = SetThreadToken(None, None);
        }
    }
}

#[test]
fn same_user_client_connects_and_exchanges_bytes() {
    let name = unique_name();
    let mut server = UserOnlyPipe::bind(&name).expect("bind user-only pipe");
    assert_eq!(server.name(), name);

    let client_name = name.clone();
    let client = thread::spawn(move || -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&client_name)?;
        file.write_all(b"ping")?;
        let mut reply = [0_u8; 4];
        file.read_exact(&mut reply)?;
        assert_eq!(&reply, b"pong");
        Ok(())
    });

    let connection = server.accept().expect("accept same-user client");
    assert_eq!(
        connection.client_process_id().expect("client process id"),
        std::process::id()
    );
    let sid = fpm_win::current_user_sid().expect("current user sid");
    assert!(sid.starts_with("S-1-"), "unexpected sid {sid}");
    let image = fpm_win::process_image_path(std::process::id()).expect("client image path");
    assert!(
        image.to_ascii_lowercase().ends_with(".exe"),
        "unexpected image {image}"
    );
    let mut request = [0_u8; 4];
    let mut received = 0;
    while received < request.len() {
        let count = connection
            .read(&mut request[received..])
            .expect("read request");
        assert!(count > 0, "client closed before sending the request");
        received += count;
    }
    assert_eq!(&request, b"ping");
    assert_eq!(connection.write(b"pong").expect("write reply"), 4);

    client.join().expect("client thread").expect("client io");
}

#[test]
fn a_token_without_the_current_user_sid_is_denied() {
    let name = unique_name();
    let _server = UserOnlyPipe::bind(&name).expect("bind user-only pipe");

    let error = open_under_restricted_token(&name).expect_err("restricted token must be denied");
    assert_eq!(
        error.os_code(),
        Some(ERROR_ACCESS_DENIED.0),
        "expected access denied, got {error}"
    );
}

#[test]
fn invalid_pipe_name_is_refused_without_listening() {
    let error = UserOnlyPipe::bind(r"\\.\pipe\").expect_err("empty name");
    assert!(matches!(error, WinError::InvalidPipeName), "{error}");

    let error = UserOnlyPipe::bind(r"\\.\not-a-pipe\fpm").expect_err("bad prefix");
    assert!(matches!(error, WinError::InvalidPipeName), "{error}");
}

/// Opens `pipe_name` on the current thread while impersonating a restricted copy of this process
/// token with the current user SID disabled. This models another identity without needing a
/// second Windows account or administrator rights.
fn open_under_restricted_token(pipe_name: &str) -> Result<(), WinError> {
    let mut process_token = HANDLE::default();
    // SAFETY: GetCurrentProcess returns the pseudo-handle of this process; the out-pointer is
    // valid and the token handle is owned by `_process` afterwards.
    unsafe {
        OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_QUERY | TOKEN_DUPLICATE,
            &raw mut process_token,
        )
    }
    .map_err(WinError::from)?;
    let _process = OwnedHandle(process_token);

    let mut duplicated = HANDLE::default();
    // SAFETY: `process_token` is a valid token handle; DuplicateTokenEx writes an owned
    // impersonation token into `duplicated`.
    unsafe {
        DuplicateTokenEx(
            process_token,
            TOKEN_ALL_ACCESS,
            None,
            SecurityImpersonation,
            TokenImpersonation,
            &raw mut duplicated,
        )
    }
    .map_err(WinError::from)?;
    let _duplicated = OwnedHandle(duplicated);

    let (buffer, sid) = token_user_sid(process_token).map_err(WinError::from)?;
    let disable = [SID_AND_ATTRIBUTES {
        Sid: sid,
        Attributes: 0,
    }];
    let mut restricted = HANDLE::default();
    // SAFETY: `duplicated` is a valid impersonation token; `disable` points to the SID inside
    // `buffer`, which stays alive until after CreateRestrictedToken returns.
    unsafe {
        CreateRestrictedToken(
            duplicated,
            DISABLE_MAX_PRIVILEGE,
            Some(&disable),
            None,
            None,
            &raw mut restricted,
        )
    }
    .map_err(WinError::from)?;
    let _restricted = OwnedHandle(restricted);
    drop(buffer);

    // SAFETY: `restricted` is a valid impersonation token; `ImpersonationGuard` reverts the thread
    // token on every exit path.
    unsafe { SetThreadToken(None, Some(restricted)) }.map_err(WinError::from)?;
    let _guard = ImpersonationGuard;

    let wide: Vec<u16> = OsStr::new(pipe_name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` is a null-terminated UTF-16 pipe path; the call creates an owned handle on
    // success, which `_opened` closes immediately.
    let opened = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            GENERIC_READ.0 | GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
    };
    match opened {
        Ok(handle) => {
            let _opened = OwnedHandle(handle);
            Ok(())
        }
        Err(error) => Err(WinError::from(error)),
    }
}

fn token_user_sid(token: HANDLE) -> Result<(Vec<usize>, PSID), windows::core::Error> {
    let mut needed = 0_u32;
    // SAFETY: a null buffer asks for the required size; ERROR_INSUFFICIENT_BUFFER is expected.
    let _ = unsafe { GetTokenInformation(token, TokenUser, None, 0, &raw mut needed) };
    let bytes = usize::try_from(needed).unwrap_or(0);
    let mut buffer = vec![0_usize; bytes.div_ceil(size_of::<usize>())];
    // SAFETY: `buffer` has at least `needed` bytes with usize alignment; TokenUser writes a
    // TOKEN_USER and its SID there.
    unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            needed,
            &raw mut needed,
        )
    }?;
    // SAFETY: the successful call initialised a TOKEN_USER at the start of `buffer`.
    let sid = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    Ok((buffer, sid))
}
