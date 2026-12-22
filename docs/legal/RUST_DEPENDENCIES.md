# Rust dependencies (skill fpm-supply-chain).
| Crate | Version | Licence | Why | May use network | Has unsafe | Reviewed (date) |
|---|---|---|---|---|---|---|
| `tauri` | 2.13.1 | Apache-2.0 OR MIT (read from registry `Cargo.toml`) | app shell window + WebView2 host (owner choice Q-V10-01) | no (Windows normal build has no reqwest/socket2/tokio-net in `cargo tree`) | yes (external crate; not FPM code) | 2026-12-22 |
| `tauri-build` | 2.8.1 | Apache-2.0 OR MIT (read from registry `Cargo.toml`) | build script for the Tauri shell; embeds `fpm.ico` | no | yes (external crate) | 2026-12-22 |
