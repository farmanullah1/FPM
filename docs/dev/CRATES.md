# Rust crates (v10.1)

Checked 2026-12-21. Each FPM-owned crate keeps its workspace lint posture; `fpm-win` is the only
crate allowed `unsafe` (law L30). Vendored crates are listed in `rust/UPSTREAM.md`.

| Crate | Path | Owner card | Purpose |
|---|---|---|---|
| `fpm-dl-framing` | `rust/crates/framing` | V9-81 | 1 MiB line framing for the downloads IPC |
| `fpm-dl-ipc` | `rust/crates/ipc` | V9-81 | Downloads IPC message and discovery contracts |
| `fpm-dl-atomic` | `rust/crates/atomic` | V9-81 | Atomic file write (sibling temp then rename) |
| `fpm-dl-store` | `rust/crates/store` | V9-81 | Versioned download queue file |
| `fpm-dl-motw` | `rust/crates/motw` | V9-81 | Mark of the Web (`Zone.Identifier`) |
| `fpm-dl-pipe` | `rust/crates/pipe` | V9-81 | Downloads named pipe and handshake |
| `fpm-dl-sidecar` | `rust/crates/sidecar` | V9-81 | Download engine sidecar binary |
| `fpm-dl-nmhost` | `rust/crates/nmhost` | V9-89 | Native-messaging host binary |
| `fpm-golden` | `rust/crates/golden` | V10-R0-02 | Golden-vector loader and schema gate (test-only) |
| `fpm-win` | `rust/crates/win` | V10-R0-03 | Audited Windows API wrappers: user-only pipe DACL, read-only `RegKey` trait with `FakeRegKey`; the only crate allowed `unsafe` |
| `fpm-bench` | `rust/crates/bench` | V10-R0-04 | Criterion benchmark harness and fixtures for walk, scan, SHA-256 and the 10,000-row scroll model (not shipped in product binaries) |
| `mdm-engine`, `mdm-labserver` | `rust/crates/engine`, `rust/crates/labserver` | V9-81 | Vendored Mister Download Manager crates (do not edit without an `UPSTREAM.md` row) |

`cargo-geiger 0.14.0` baseline for `fpm-win` (2026-12-21): unsafe functions 0, methods 0, impls 0,
traits 0; unsafe expressions 64 used / 99 total. Dependency `windows 0.62.2` is the only direct
dependency. The baseline is tracked per card and may only fall after the first stable version.
