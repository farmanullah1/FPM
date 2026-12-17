# Third-party notices

FPM is licensed GPL-3.0-or-later. It uses or derives from the components below. **Status "to verify" means the licence text has not yet
been read by the agent; do not ship until every row says "verified" with the date.** Generate the dependency rows from
`sbom.cdx.json` and `dotnet list package --include-transitive` / `cargo tree`.

| Component | Use | Licence (as believed) | Status |
|---|---|---|---|
| Win11Debloat (raphire) | tweak data ported to typed C# | MIT | to verify |
| Universal Android Debloater (0x192) | package lists and logic | GPL-3.0 — **only vs or-later decides keep/drop** (`UAD_LICENCE_CHECK.md`) | to verify |
| Audio Guardian (owner's own repos) | design and logic ported to Audio Guard | MIT (owner) | to verify |
| Mister Download Manager (anefzaoui) | vendored download engine crates | GPL-3.0-or-later | to verify (`MDM_LICENCE_CHECK.md`) |
| librqbit | torrents (via MDM) | Apache-2.0 | to verify |
| yt-dlp | video extraction, run as a separate program | Unlicense | to verify |
| ffmpeg | media processing, run as a separate program | LGPL or GPL **depending on the build** | to verify (`DOWNLOADS_TOOLS.md`) |
| NuGet / Cargo dependencies | see generated sections below | per package | generate |

## Generated: .NET packages
_paste output here (name, version, licence, URL)_

## Generated: Rust crates
_paste `cargo deny list` output here_

## Full licence texts
Place each licence text under `docs/legal/licences/<component>.txt` when its status becomes "verified".
