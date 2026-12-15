// SPDX-License-Identifier: GPL-3.0-or-later
//! The transport of `docs/dev/DOWNLOADS_IPC.md`: one named pipe, one connection at a time, one JSON
//! object per line.
//!
//! **What this crate does not do, on purpose.** The contract asks for a protected DACL that admits
//! only the signed-in user. Setting one needs a `SECURITY_ATTRIBUTES` call, and this workspace
//! forbids `unsafe` (law for every FPM-owned crate). The pipe is therefore created through Tokio's
//! safe API, which gives it the process token's default DACL — the creating user, SYSTEM and
//! Administrators — and the token handshake is the second factor. Another *user* of the PC still
//! cannot open it; an administrator can, as they can read any of that user's files anyway. This
//! deviation is written into `docs/dev/DOWNLOADS_IPC.md` and `PROGRESS_LOG.md` rather than hidden.

#[cfg(windows)]
mod handshake;
#[cfg(windows)]
mod server;

#[cfg(windows)]
pub use handshake::{EXIT_PROTOCOL_MISMATCH, HandshakeError, INIT_TIMEOUT, greet, greet_with};
#[cfg(windows)]
pub use server::{PipeConnection, PipeError, PipeServer};
