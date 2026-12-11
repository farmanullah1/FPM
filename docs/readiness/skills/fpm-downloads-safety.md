# Skill: Downloads and network safety (apply to every Downloads, browser-integration, video, torrent, API or MCP change)

1. Network use only inside `docs/legal/NETWORK_ALLOWLIST.md`. A new network call elsewhere = stop and ask.
2. Development and CI never download real videos, torrents or third-party files. Use the loopback lab server (`mdm-labserver`) only.
3. Every completed file gets the Mark of the Web; nothing is auto-run or auto-opened; executables show Authenticode status before "Open".
4. Torrents, local API and MCP are **off by default**; API binds 127.0.0.1 with a random per-launch token; MCP exposes an allow-list of safe tools, asks for confirmation in FPM, never runs or deletes files, and logs every call.
5. Browser integration writes only HKCU native-messaging keys, shows them, and removes them cleanly. Extension `allowed_origins` is locked to the FPM extension id.
6. Credentials only in Windows Credential Manager; cookies only from a file the user picks; never read browser cookie stores.
7. Bundled yt-dlp/ffmpeg: pinned, hash-verified at start, manual updates only, hash from the release's published checksum.
8. No DRM circumvention, no built-in torrent search, rights notice on first use.
9. Evidence: negative tests (bad range, redirect loops, oversize headers, hostile file names, path traversal in names, zip-slip on auto-extract).
