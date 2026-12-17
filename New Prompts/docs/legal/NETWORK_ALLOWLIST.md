# Network allow-list (law L26)

Only the components below may use the network. A test (`NoNetworkTests`) scans IL member references and `DllImport` names of every
other assembly against a deny-list (`System.Net.*`, `HttpClient`, `Socket`, `WebClient`, `ws2_32`, `wininet`, `winhttp`, `urlmon`) and
fails if any appear outside these entries. Add a row **only** with the owner's approval.

| Component | Why | Scope | Default |
|---|---|---|---|
| `fpm-dl.exe` (download engine, Rust sidecar) | user-requested downloads | URLs the user or the enabled browser extension provides | feature on, torrents/API/MCP off |
| `fpm-nmhost.exe` | browser native messaging | local pipe only; no Internet | off until installed by the user |
| Manual "Check for updates" / "Update yt-dlp" actions | fetch release info/binaries | fixed GitHub release URLs, checksum verified, on click only | manual |
| Local AI helper | explain/summarise with a model on this PC | `127.0.0.1` only, loopback-bound client | off |

Everything else is network-free: cleaner, rules engine, process manager, Audio Guard, organizer, document host, UI.
