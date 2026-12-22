# Vendored upstream code

Two upstream crates are vendored: `mdm-engine` and the test-only `mdm-labserver` (see the table below; measured 2026-12-21 at 67 and 23 Rust files). The rules below were fixed before the first copy (cards V9-80, V9-81). **Status (V10-00, 2026-12-22):** vendored = `mdm-engine`, `mdm-labserver`; planned, not copied yet = `mdm-torrent`, `mdm-tools`, `mdm-ipc`, and everything in the planned table below them. The full MDM audit is V10-DL-00.

**Clippy ratchet (V10-02, 2026-12-21):** `cargo clippy -p mdm-engine -p mdm-labserver --all-targets --locked -- -D warnings` → **0 warnings** (both crates, rustc 1.100.1 locally with `RUSTUP_TOOLCHAIN=stable`; CI runs the same command on the pinned toolchain). The baseline is 0 and must not rise; a future vendored update that raises it must be fixed or recorded as an explicit owner decision.

| Crate (in `rust/crates/`) | Upstream project | Upstream commit | Licence | Date vendored | Local changes |
|---|---|---|---|---|---|
| `mdm-engine` | Mister Download Manager, `crates/engine` (`anefzaoui/misterdownloadmanager`) | `0c453708a472f5a30bda022ba1eac683e6f6d` | GPL-3.0-or-later (verified 2026-12-11, `docs/legal/MDM_LICENCE_CHECK.md`) | 2026-12-13 | See "Local changes to `mdm-engine`" below |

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

Upstream is pinned at commit **`0c453708a472f5a30bda022ba1f72eac683e6f6d`** (dated 2026-12-11),
read from the read-only `reference/misterdownloadmanager` clone. Every row below uses that commit
unless a later sync says otherwise.

| Crate | Upstream | Commit | Size looked up 2026-12-13 | Status |
|---|---|---|---|---|
| `mdm-engine` | Mister Download Manager (`crates/engine`) | `0c453708` | 29,635 lines of Rust in `src/` (the 47,874 total included its tests and examples, which are not copied yet) | **VENDORED 2026-12-13** — 40 files, builds in this workspace |
| `mdm-torrent` | Mister Download Manager (`crates/torrent`) | `0c453708` | 13,351 lines of Rust | planned |
| `mdm-labserver` | Mister Download Manager (`crates/labserver`) | `0c453708` | 23 files, 11,175 lines of Rust (+ `assets/` test pages) | **VENDORED 2026-12-13** — loopback test server, test-only |
| `mdm-tools` | Mister Download Manager (`crates/tools`) | `0c453708` | 46,083 lines of Rust | planned |
| `mdm-ipc` | Mister Download Manager (`crates/ipc`) | `0c453708` | 7,381 lines of Rust | planned, adapted to FPM's contract |

### Local changes to `mdm-engine`

1. **SPDX line on all 40 files.** Upstream carried no `SPDX-License-Identifier` and no copyright
   line, so `// SPDX-License-Identifier: GPL-3.0-or-later` was added as line 1 of each file and
   nothing else in those headers was touched.
2. **`craft-atomic` → `fpm-dl-atomic`.** One dependency line and its three calling files; the
   replacement lives in `crates/atomic` and its module docs say what was not reproduced.
3. **Workspace inheritance flattened.** Upstream wrote `dep.workspace = true` against its own
   workspace table; here every entry carries the exact version and feature list that table named,
   because a vendored crate cannot inherit from a workspace it is not part of.
4. **`browser-connection` stays off by default** and no `wreq`/`wreq-util`/`rustls-native-certs`
   feature is enabled, so the browser-emulation path is compiled out. The optional dependencies are
   still declared, as upstream declares them.
5. **Lint posture.** The crate carries its own `[lints]` table (`unsafe_code = "allow"`,
   `missing_docs = "allow"`) instead of FPM's workspace lints, because vendored code is not FPM's
   code: FPM's `cargo fmt --check` and `clippy -D warnings` gates run on FPM's own crates only, and
   the vendored crate must still compile.
6. **Test fixtures came with it.** `crates/engine/tests/` (17 fixture files under `data/`, plus the
   integration tests that `include_str!`/`include_bytes!` them) and `fuzz/seeds/zip_directory/` at
   `rust/fuzz/seeds/` (the one seed `src/remotezip.rs` embeds). Upstream's `examples/` stay behind.
7. **One upstream defect fixed (2026-12-13).** `src/cookies.rs` `header_for` built the `Cookie`
   header with `HeaderValue::from_str`, which accepts visible ASCII only, so a UTF-8 cookie value the
   jar had accepted in `give` was silently dropped — exactly what
   `a_given_cookie_in_utf8_goes_as_it_came` asserts and what the comment in `give` promises. It now
   uses `from_bytes`. This was the single failure of 630 tests on the first full run (338 / 339 in
   the lib target); it is a real defect in the vendored code, not a test to be skipped.
8. **`mdm-labserver` vendored too** (`crates/labserver`, 23 files, 11,175 lines, plus its
   `assets/` test pages): the engine's unit and integration tests drive it over loopback. Its
   `[[bin]] labserver` is kept. Nothing from it ships in the installer.

### What blocks the first copy (found 2026-12-13, not a guess)

1. **A git dependency — RESOLVED 2026-12-13.** `mdm-engine` used `craft-atomic` from
   `git = "https://github.com/storytold/craft-libs", rev = "3eb5b528…"`, one of the git sources
   `docs/legal/MDM_LICENCE_CHECK.md` excluded and `deny.toml`'s `unknown-git = "deny"` forbids.
   Upstream uses exactly seven items from it (`craft_atomic::atomic_write`,
   `craft_atomic::retry_rename`, `RenameRetry::platform()`, `WriteOptions::default()`,
   `with_new_file_permissions`, and `NewFilePermissions::Private`, at `engine/src/download.rs` ×2,
   `engine/src/repair.rs`, `engine/src/state.rs` ×2 and `ipc/src/lib.rs`), so FPM now owns them as
   `crates/atomic` (`fpm-dl-atomic`): `atomic_write` and `retry_rename` with a 20-attempt policy for
   the lock a scanner puts on a fresh file. **Not reproduced:** the private-DACL half of
   `WriteOptions`, because this workspace forbids `unsafe`; FPM's data folders are created with a
   user-only ACL instead, so the folder is the protection. When the engine is vendored, its three
   files call `fpm_dl_atomic` and the dependency disappears.
2. **The dependency graph.** ~45 direct dependencies (tokio, reqwest, rustls, rustls-platform-verifier,
   hickory-resolver, suppaftp, socket2, rquickjs, brotli, zstd, sha1/sha2/md-5, windows-sys, …),
   several of them `workspace = true` and therefore version-less until the workspace table is
   flattened. Building them means a crates.io fetch — the same class of build-time fetch `dotnet
   restore` already does, but it is the first Rust one in this tree.
3. **A C build step — licence read 2026-12-13.** `rquickjs` (proxy auto-config) compiles QuickJS
   from C; `bindgen`/libclang is required only for 32-bit, win7 and Android targets, so the x64
   Windows build avoids it. QuickJS is **MIT** ("Copyright (c) 2017-2021 Fabrice Bellard,
   Copyright (c) 2017-2021 Charlie Gordon", read from `bellard/quickjs` `LICENSE`), and `rquickjs` /
   `rquickjs-sys` are MIT as well, so the check passes; the two copyright lines go into
   `THIRD_PARTY_NOTICES.md` when the crate is vendored. All 53 direct dependencies of `mdm-engine`
   were checked the same way — see `docs/legal/DOWNLOADS_DEPENDENCIES.md` (53/53 resolved,
   two licence-list actions recorded there).

Status note (updated 2026-12-21): the first copy is done — `mdm-engine` and `mdm-labserver` are vendored, built and tested in this workspace (see the table above and `rust/Cargo.lock`); the remaining planned crates are still not copied.

## FPM's own crates

| Crate | What it is |
|---|---|
| `crates/framing` | the sidecar's line framing and token comparison, from `docs/dev/DOWNLOADS_IPC.md`; no dependencies, 9 tests |
| `crates/ipc` | `fpm-dl-ipc`: the contract's client/server messages, its closed error-code list and the `ipc.json` discovery file plus the sidecar's own re-checks on a command (`check_url` schemes, `check_dir` absolute-and-writable with a write probe, `check_checksum` SHA-256); serde + serde_json only, 31 tests |
| `crates/atomic` | `fpm-dl-atomic`: atomic file replace and a rename retry policy, standing in for upstream's git-hosted `craft-atomic`; no dependencies, 9 tests |
| `crates/store` | `fpm-dl-store`: the sidecar's `state.json` with the V9-74 rules — `schemaVersion`, atomic write, version 0 upgraded, a newer FPM's queue read but never overwritten, a corrupt file kept as `.corrupt.bak`; 10 tests |
| `crates/motw` | `fpm-dl-motw`: the `Zone.Identifier` mark on finished downloads — `http`/`https`/`magnet` only, line-injection and over-long URLs refused, absolute paths only, the file's own bytes never touched; no dependencies, 14 tests |
