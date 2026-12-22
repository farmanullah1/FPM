# Building FPM's Rust workspace (`rust/`)

This document records the verified toolchain and native build prerequisites for `rust/` (card V9-88).

## 1. Toolchain

- **Pinned channel:** `1.100.0` in `rust/rust-toolchain.toml` (`rustfmt` and `clippy` components included).
- **Workspace settings (`rust/Cargo.toml`):** resolver `3`, edition `2024`, minimum `rust-version = "1.98"`, licence `GPL-3.0-or-later`.
- **Target verified:** `x86_64-pc-windows-msvc` (Windows 11, MSVC build tools / Windows SDK).

## 2. Native prerequisites

Inspected all `Cargo.toml` manifests in `rust/` (`atomic`, `engine`, `framing`, `ipc`, `labserver`, `motw`, `pipe`, `sidecar`, `store`); none of the workspace crates define a custom `build.rs`.

On `x86_64` Windows (`x86_64-pc-windows-msvc`):
- **Required:** Visual Studio Build Tools (MSVC C/C++ compiler + Windows SDK), used by `cc` to compile `rquickjs` (QuickJS C source) and `aws-lc-sys` / ring-compatible prebuilt objects.
- **Not required on `x86_64` Windows:** `cmake`, `nasm`, and `clang` / `llvm` are **not** installed on the verified build machine and are **not** needed by the current dependency graph.
  - Note: `rust/crates/engine/Cargo.toml` enables `rquickjs` `bindgen` only for `x86`, `win7`, or `android` targets — those non-default targets would require `libclang`, whereas standard `x86_64` Windows does not.

## 3. Commands

Run from `rust/` (after the initial `Cargo.lock` fetch, `--offline` works without network access):

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --offline
cargo build --release --offline -p fpm-dl-sidecar
```

The Windows installer script (`build-installer.ps1`) runs the `3b/6 Rust` stage (`cargo test --offline --workspace` and `cargo build --release --offline -p fpm-dl-sidecar`) and copies `rust/target/release/fpm-downloads.exe` into `publish/app`.

## 4. Licence, advisory, SBOM and coverage tools

`rust/deny.toml` configures `cargo-deny` (including `CDLA-Permissive-2.0` for `webpki-root-certs` / `webpki-roots`). CI installs pinned `cargo-deny@0.22.3` and `cargo-audit@0.23.0` (checksum-verified, no fallback) and runs `cargo deny check` and `cargo audit`; if absent locally, record them as not checked.

CI also generates the Rust workspace SBOM (card V10-R0-07) from the locked `rust/Cargo.lock` and uploads it as the `rust-sbom` artifact:

```powershell
python tools/generate-rust-sbom.py
# default output: installer-output/rust-sbom.cdx.json (CycloneDX 1.5, deterministic)
```

The `golden-diff` CI job regenerates the golden vectors from the C# oracle, checks that they match `contracts/golden`, uploads them, and runs `cargo test -p fpm-golden --locked` against the oracle files (L36). `.gitattributes` keeps `contracts/golden/**` LF on every platform.
