# Rust dependency register (v10.1)

Plan §10 requires a row here for every new direct Rust dependency: licence, purpose, alternatives
and the `cargo deny` / `cargo audit` result. Versions match `rust/Cargo.lock`.

| Crate | Version | Licence | Used by | Purpose | Alternatives | Supply-chain result |
|---|---|---|---|---|---|---|
| `windows` | 0.62.2 | MIT OR Apache-2.0 (from the crate's `Cargo.toml`) | `fpm-win` | Official Microsoft Win32 bindings generated from metadata; used for the user-only named-pipe DACL, token checks and (later) registry/COM/DWM wrappers. Avoids hand-typed GUIDs/IIDs and vtables (law L30, skill `fpm-win-ffi-safety`). | `windows-sys` (raw FFI, no safe wrappers), hand-written `extern` declarations (rejected: unsafe and drift-prone) | Already in `rust/Cargo.lock` before V10-R0-03; `cargo deny check` and `cargo audit` pass (V10-02; rerun V10-R0-03). |
| `criterion` | 0.5.1 | Apache-2.0 OR MIT (from the crate's `Cargo.toml`) | `fpm-bench` (dev-dependency; benchmarks only) | Statistical benchmark harness named by skill `fpm-rust-testing`; measures the walk, scan, SHA-256 and scroll-model hot paths against the C# baseline (V10-R0-04). | `divan` (not already in the workspace); hand-written `Instant` loop (rejected: no statistical analysis and against the skill) | Added in V10-R0-04; pulls 22 new registry packages into the lockfile for the benchmark graph only. `cargo deny check` and `cargo audit` rerun after the lock update (V10-R0-04). |
| `sha2` | 0.11.3 | MIT OR Apache-2.0 (from the crate's `Cargo.toml`) | `fpm-bench` (runtime) | SHA-256 hashing of the 1 MiB fixture in the Rust benchmark harness; already in `rust/Cargo.lock` via `fpm-dl-sidecar`, `mdm-engine` and `mdm-labserver`. | `std::collections::hash_map::DefaultHasher` (not cryptographic and not the product hash) | Already in `rust/Cargo.lock`; V10-R0-04 adds it as a direct dependency of the benchmark crate only. `cargo deny check` and `cargo audit` rerun. |
| `tempfile` | 3.27.0 | MIT OR Apache-2.0 (from the crate's `Cargo.toml`) | `fpm-bench` (dev-dependency; tests and benchmarks only) | Temporary fixture directory that is removed after each test/benchmark; already in `rust/Cargo.lock` as a dev-dependency of `fpm-dl-sidecar`. | `std::env::temp_dir` with manual cleanup (the pattern `fpm-golden` tests use) | Already in `rust/Cargo.lock`; V10-R0-04 adds it as a direct dev-dependency of the benchmark crate only. `cargo deny check` and `cargo audit` rerun. |

Notes:
- V10-R0-04 adds `criterion 0.5.1` as a dev-dependency of `fpm-bench`; its 22 transitive registry
  packages are benchmark-only and are not linked into `fpm-downloads.exe` or `nmhost`. All licences
  are in the `cargo-deny` allow list; `cargo deny check` and `cargo audit` results are recorded in
  `PROGRESS_LOG.md` (V10-R0-04).
- V10-R0-03 added no new registry package to `rust/Cargo.lock`: the only lock change is the new
  workspace package `fpm-win` (depending on the existing `windows 0.62.2`).
- The `windows` feature set is limited to the APIs the crate uses (`Win32_Foundation`,
  `Win32_Security`, `Win32_Security_Authorization`, `Win32_Storage_FileSystem`, `Win32_System_IO`,
  `Win32_System_Pipes`, `Win32_System_Threading`).
- Future crates must add their own row before merging, with licence verified from the crate text,
  not from memory.
