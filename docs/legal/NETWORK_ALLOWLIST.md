# Network allow-list (law L26)

Only the components below may use the network. A test (`NoNetworkTests`) scans IL member references and `DllImport` names of every
other assembly against a deny-list (`System.Net.*`, `HttpClient`, `Socket`, `WebClient`, `ws2_32`, `wininet`, `winhttp`, `urlmon`) and
fails if any appear outside these entries. Add a row **only** with the owner's approval.

Rust (law L35): `tools/rust-no-network-test.py` runs in the `rust` CI job. It walks `cargo tree` for every
workspace crate outside the Rust allow-list and fails on `reqwest`, `hyper`, `ureq`, `socket2`, `tokio` feature
`net`, or `windows`/`windows-sys` networking features. The Rust allow-list is `fpm-update`, `fpm-ai-local`,
`mdm-engine`, the `fpm-dl` download sidecar crates, and the test-only `mdm-labserver` dev-dependency. Add a
Rust network crate, feature or allow-list entry **only** with the owner's approval.

| Component | Why | Scope | Default |
|---|---|---|---|
| `fpm-dl.exe` (download engine, Rust sidecar) | user-requested downloads | URLs the user or the enabled browser extension provides | feature on, torrents/API/MCP off |
| `fpm-nmhost.exe` | browser native messaging | local pipe only; no Internet | off until installed by the user |
| Manual "Check for updates" / "Update yt-dlp" actions | fetch release info/binaries | fixed GitHub release URLs, checksum verified, on click only | manual |
| Local AI helper | explain/summarise with a model on this PC | `127.0.0.1` only, loopback-bound client | off |

Everything else is network-free: cleaner, rules engine, process manager, Audio Guard, organizer, document host, UI.
