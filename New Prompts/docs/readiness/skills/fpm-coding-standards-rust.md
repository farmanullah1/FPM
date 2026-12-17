# Skill: Rust standards (download sidecar, native host, optional scan kernel)

- Cargo workspace, pinned toolchain, committed `Cargo.lock`. CI: `cargo fmt --check`, `clippy -D warnings`, `cargo test`, `cargo deny check`, `cargo audit`.
- `#![forbid(unsafe_code)]` in every crate except one audited FFI module. No `unwrap()`, `expect()` or `panic!` outside tests: use `?` with `thiserror` in libraries and `anyhow` only in binaries. `catch_unwind` at any FFI boundary.
- Use the async runtime the vendored upstream uses. Bounded channels, timeouts on every network and IPC operation, cancellation on shutdown, no blocking calls on async threads.
- IPC: `serde` with `#[serde(deny_unknown_fields)]`, explicit `protocol_version`, size limits, authenticated pipe (current user only), golden-JSON contract tests shared with the C# side (`contracts/`).
- Files: preallocate; write to a part file; **atomic rename on completion**; journal for resume; handle Windows long paths and reserved names; never trust server file names (sanitize `Content-Disposition`); never write outside the chosen folder.
- TLS: rustls or the platform verifier as upstream does; never accept invalid certificates silently; system proxy by default.
- Tests: property tests for range/segment math; fault injection with the lab server (loopback only); fuzz targets for header/range/URL parsers.
- Logging with `tracing`; no URLs or paths unless verbose logging is on.
- Vendored code keeps its headers; record upstream commit in `rust/UPSTREAM.md`; read the licence per crate before copying.
