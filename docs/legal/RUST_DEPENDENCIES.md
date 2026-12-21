# Rust dependency register (v10.1)

Plan §10 requires a row here for every new direct Rust dependency: licence, purpose, alternatives
and the `cargo deny` / `cargo audit` result. Versions match `rust/Cargo.lock`.

| Crate | Version | Licence | Used by | Purpose | Alternatives | Supply-chain result |
|---|---|---|---|---|---|---|
| `windows` | 0.62.2 | MIT OR Apache-2.0 (from the crate's `Cargo.toml`) | `fpm-win` | Official Microsoft Win32 bindings generated from metadata; used for the user-only named-pipe DACL, token checks and (later) registry/COM/DWM wrappers. Avoids hand-typed GUIDs/IIDs and vtables (law L30, skill `fpm-win-ffi-safety`). | `windows-sys` (raw FFI, no safe wrappers), hand-written `extern` declarations (rejected: unsafe and drift-prone) | Already in `rust/Cargo.lock` before V10-R0-03; `cargo deny check` and `cargo audit` pass (V10-02; rerun V10-R0-03). |

Notes:
- V10-R0-03 added no new registry package to `rust/Cargo.lock`: the only lock change is the new
  workspace package `fpm-win` (depending on the existing `windows 0.62.2`).
- The `windows` feature set is limited to the APIs the crate uses (`Win32_Foundation`,
  `Win32_Security`, `Win32_Security_Authorization`, `Win32_Storage_FileSystem`, `Win32_System_IO`,
  `Win32_System_Pipes`, `Win32_System_Threading`).
- Future crates must add their own row before merging, with licence verified from the crate text,
  not from memory.
