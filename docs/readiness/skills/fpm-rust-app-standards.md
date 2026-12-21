# Skill: fpm-rust-app-standards — how every Rust crate in FPM is written
(Extends `fpm-coding-standards-rust.md`; if they differ, the stricter rule wins.)

**Toolchain:** edition 2024, pinned in `rust/rust-toolchain.toml`; MSRV recorded; `cargo fmt`; `clippy -D warnings` on **all** crates (vendored crates under a ratchet file `rust/clippy-ratchet.json`, never raised).
**Layout:** one crate = one responsibility; public API small and documented; `src/lib.rs` ≤ 200 lines (re-exports); files < 400 lines; tests in `tests/` and `#[cfg(test)]`.
**Safety:** `#![forbid(unsafe_code)]` everywhere except `fpm-win` (L30). No `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!` outside tests. No lossy `as` casts (use `try_from`). Integer overflow checked in release for size/offset math (`checked_*`).
**Errors:** one `enum Error` per crate (thiserror-style), `#[non_exhaustive]`, `source()` chained; user-facing text lives in `fpm-i18n`, not in error `Display`.
**Concurrency:** UI thread never blocks; worker threads with `CancellationToken`-like flags; channels (`std::sync::mpsc`/`crossbeam` if approved); `tokio` only in `fpm-dl` and `fpm-update`; no global mutable state (use `OnceLock` for immutable config).
**Paths:** `PathBuf` only; one normaliser in `fpm-core` (case-insensitive compare, `\\?\` long paths, trailing-dot/space, 8.3 names); junction/symlink/reparse points are **never followed** by cleanup code.
**Logging:** `tracing`; one redaction helper (user name → `%USER%`, paths → env-var form); no secrets, cookies, headers, tokens.
**Serialisation:** `serde`, `deny_unknown_fields` on contracts, explicit `schema`; stable key order for hashes.
**Dependencies:** new crate ⇒ row in `docs/legal/RUST_DEPENDENCIES.md` (licence, purpose, alternatives, `cargo deny` result). GPL-3-compatible only. No git deps; no `build.rs` that downloads; pin via `Cargo.lock`; `cargo deny`, `cargo audit` in CI.
**Data-driven rules:** cleanup rules, debloat catalogs, packages, categories are JSON in `data/` with schema + tests, never hard-coded.
**UI/logic split:** crates other than `fpm-ui`/`fpm-app` must compile without any UI dependency.
**Commands:** `cargo fmt --check` · `cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo test --workspace --locked` · `cargo deny check` · `cargo audit` · `cargo test -p fpm-golden` · `cargo geiger -p fpm-win` (record the count).
**Docs:** every public item documented; `docs/dev/CRATES.md` lists crate, owner card, purpose.
