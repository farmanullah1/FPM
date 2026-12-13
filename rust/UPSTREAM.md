# Vendored upstream code

Nothing is vendored yet. The rules below were fixed before the first copy (cards V9-80, V9-81).

| Crate (in `rust/crates/`) | Upstream project | Upstream commit | Licence | Date vendored | Local changes |
|---|---|---|---|---|---|
| _fill per crate_ | Mister Download Manager (`anefzaoui/misterdownloadmanager`) | _full hash_ | GPL-3.0-or-later (verified 2026-12-11, `docs/legal/MDM_LICENCE_CHECK.md`) | _fill_ | _list files changed and why_ |

## Re-sync procedure
1. Compare the upstream commit named above with the new upstream commit (read the diff; do not run upstream binaries).
2. Re-apply local changes, re-run `cargo test`, `cargo clippy -D warnings`, `cargo deny check`, and the loopback download tests.
3. Update this table and `THIRD_PARTY_NOTICES.md`.

Every vendored file keeps its original copyright and licence header. Remove upstream branding where it would mislead, but keep attribution.

## Rules

1. A vendored crate keeps its **original file headers**; an SPDX line is added only where a file has
   none, and never replaces an existing copyright line.
2. Every vendored crate gets a row in the table above with the **exact commit**, the date, the files
   changed after vendoring, and why each was changed.
3. `THIRD_PARTY_NOTICES.md` and the About page's third-party list gain the same entry in the same
   commit.
4. No upstream art, icon, theme, string or screenshot is copied — only code.
5. The vendored code is built from this tree, never downloaded at build time.

## Planned (from `docs/legal/MDM_LICENCE_CHECK.md`)

| Crate | Upstream | Commit | Status |
|---|---|---|---|
| `mdm-engine` | Mister Download Manager (`crates/engine`) | not yet chosen | planned |
| `mdm-torrent` | Mister Download Manager (`crates/torrent`) | not yet chosen | planned |
| `mdm-tools` | Mister Download Manager (`crates/tools`) | not yet chosen | planned |
| `mdm-ipc` | Mister Download Manager (`crates/ipc`) | not yet chosen | planned, adapted to FPM's contract |

## FPM's own crates

| Crate | What it is |
|---|---|
| `crates/framing` | the sidecar's line framing and token comparison, from `docs/dev/DOWNLOADS_IPC.md` |
