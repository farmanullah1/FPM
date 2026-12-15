# Mister Download Manager — licence check (card V9-80)

Read on 2026-12-11 from `reference/misterdownloadmanager` (read-only, never committed, never built).
Nothing has been copied into FPM yet; this file records what may be reused and how.

## Verdict

**GPL-3.0-or-later — compatible with FPM's GPL-3.0-or-later.** Reuse is allowed with attribution and
the same licence, which FPM already carries (`LICENSE`, SPDX headers on every source file).

## Evidence

| What | Finding | Where |
|---|---|---|
| Repository licence | GNU GPL **version 3**, full text, no "only" wording in the file itself | `LICENSE` |
| Workspace licence field | `license = "GPL-3.0-or-later"` | `Cargo.toml` `[workspace.package]` |
| Per-crate licence | every crate inherits it: `license.workspace = true` in all 20 `crates/*/Cargo.toml` | checked crate by crate |
| Rust edition / toolchain | edition 2024, `rust-version = "1.98"`; this PC has cargo/rustc **1.100.0**, so it builds here | `Cargo.toml`, `cargo --version` |
| Third-party assets | icons, flags, geo database, fonts — each with its own licence and attribution table | `ATTRIBUTION.md` |

## Crates: what FPM would vendor

| Crate | Package | Why FPM wants it | Reuse |
|---|---|---|---|
| `crates/engine` | `mdm-engine` | the download engine: connections, pieces, resume, checksums | **yes** |
| `crates/torrent` | `mdm-torrent` | BitTorrent (magnet, torrent files) | **yes** |
| `crates/tools` | `mdm-tools` | yt-dlp / gallery-dl / ffmpeg orchestration | **yes** |
| `crates/ipc` | `mdm-ipc` | the token-protected local command channel | **yes**, adapted |
| `crates/nmhost` | `mdm-nmhost` | browser native-messaging host | **later** (not in V9-E) |
| `crates/mcp` | `mdm-mcp` | MCP server for AI assistants | **no** (FPM has its own loopback AI helper) |
| `crates/cli` | `mdm-cli` | MDM's command line | **no** (FPM ships its own CLI surface) |
| `crates/app` | `mdm-app` | the egui desktop application | **no** — FPM is WPF; its UI, themes and art are not reused |
| `crates/adblock`, `debrid`, `geo`, `extract`, `aria2`, `remote`, `cnl`, `crash`, `version`, `android`, `filedialog` | — | features FPM does not plan in V9-E | **no** for now |

## What must come with any vendored crate

1. The crate's source under `rust/` with its **original file headers intact** and an SPDX line added
   only where the file has none.
2. `rust/UPSTREAM.md`: repository URL, the exact commit vendored, the date, and the list of files
   changed after vendoring (each change with its reason).
3. `THIRD_PARTY_NOTICES.md` gains a row: Mister Download Manager, Ahmed Nefzaoui, GPL-3.0-or-later,
   the vendored crates, and the commit.
4. The FPM About page's third-party list gains the same entry (it reads the notices file).
5. **No MDM art, icon, theme, string or screenshot** is copied — the licence allows it, the v8 law
   L12 and the "look like, never copy" rule do not.

## Not reused, and why it matters

- **egui app and its assets** (`crates/app/assets/**`: Lucide, Tango, Silk, Fluent, Adwaita, Breeze
  icons, browser logos, flags, the app icon). Several are MIT/ISC/public-domain, some are LGPL, and
  the browser logos are trademarks. FPM draws its own icons (`tools/icons/*.svg` → `IconGen`), so
  none of this is needed.
- **`craft-libs` git dependencies** (`craft-atomic`, `craft-i18n`, pinned by commit) — FPM does not
  need them; vendoring them would add a second upstream to track.
- **The ffmpeg build recipe** (`tools/ffmpeg/build.sh`) — read for the licence answer only; FPM does
  not build or ship ffmpeg (see `DOWNLOADS_TOOLS.md`).

## Open questions

- The `LICENSE` file is the plain GPL-3.0 text while `Cargo.toml` says `-or-later`; the workspace
  field is the more specific statement and is what this check relies on. If upstream ever changes it
  to `GPL-3.0-only`, vendored code must be removed or the licence renegotiated.
- `crates/engine` has optional features (browser-like connection) whose dependencies were not
  audited here; the audit happens per crate when it is actually vendored (V9-81).
