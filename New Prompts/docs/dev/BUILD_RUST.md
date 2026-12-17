# Building the Rust workspace

Status: **template; card V9-49b records what the vendored crates actually need (read each `Cargo.toml` and `build.rs`).**
The owner's summary of MDM mentions CMake, LLVM libclang and NASM. Install a tool only if a build script proves it is needed.

| Item | Value |
|---|---|
| Workspace | `rust/Cargo.toml`, `Cargo.lock` committed |
| Toolchain | `rust/rust-toolchain.toml` (`channel = "stable"`; pin an exact version once the vendored code's minimum is known) |
| Native prerequisites | Unverified until V9-49b |
| Format | `cargo fmt --check` |
| Lint | `cargo clippy --all-targets -- -D warnings` |
| Tests | `cargo test` (downloads use the loopback lab server only) |
| Supply chain | `cargo deny check`, `cargo audit` (`rust/deny.toml`) |
| Output | `fpm-dl.exe`, `fpm-nmhost.exe` copied by the installer's Rust stage |

Failure message when `cargo` is missing: "Rust is required to build the download engine: install rustup from the official site, then re-run."
