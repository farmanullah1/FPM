# Download engine dependencies — licence check (card V9-81)

What the vendoring of `mdm-engine` brings with it, checked **before** anything is copied, because the
licence gate comes first (law L4/L12 and `docs/legal/MDM_LICENCE_CHECK.md`).

**Method.** The direct dependencies were read from the upstream pinned tree
(`reference/misterdownloadmanager`, commit `0c453708a472f5a30bda022ba1eac683e6f6d`, 2026-12-11,
`crates/engine/Cargo.toml`, every `[dependencies]`, `[target.*.dependencies]` and dev-dependency
section — 53 entries). Each version comes from that tree's `Cargo.lock`, and each licence from
`cargo info <crate>@<version>` on 2026-12-13, i.e. from the crate's own published metadata rather
than from memory.

**Result:** **53 / 53** resolved, **0** unknown. No crate is proprietary, and no crate carries a
licence that conflicts with FPM's GPL-3.0-or-later.

## Direct dependencies

| Crate | Version | Licence |
|---|---|---|
| `base64` | 0.22.1 | MIT OR Apache-2.0 |
| `brotli` | 8.0.4 | BSD-3-Clause AND MIT |
| `brotli-decompressor` | 5.0.3 | BSD-3-Clause/MIT |
| `bytes` | 1.12.2 | MIT |
| `cap` | 0.1.2 | MIT OR Apache-2.0 |
| `cookie_store` | 0.22.1 | MIT OR Apache-2.0 |
| `core-foundation` | 0.9.4 | MIT OR Apache-2.0 |
| `core-foundation-sys` | 0.8.7 | MIT OR Apache-2.0 |
| `craft-atomic` | 0.1.0 | MIT OR Apache-2.0 |
| `crc32fast` | 1.5.6 | MIT OR Apache-2.0 |
| `flate2` | 1.1.11 | MIT OR Apache-2.0 |
| `futures` | 0.3.34 | MIT OR Apache-2.0 |
| `hex` | 0.4.3 | MIT OR Apache-2.0 |
| `hickory-resolver` | 0.26.4 | MIT OR Apache-2.0 |
| `http` | 1.5.0 | MIT OR Apache-2.0 |
| `httpdate` | 1.0.3 | MIT OR Apache-2.0 |
| `hyper-util` | 0.1.21 | MIT |
| `md-5` | 0.11.0 | MIT OR Apache-2.0 |
| `mdm-labserver` | 0.6.0-pre.1 | GPL-3.0-or-later |
| `network-interface` | 2.0.5 | MIT OR Apache-2.0 |
| `percent-encoding` | 2.3.2 | MIT OR Apache-2.0 |
| `proptest` | 1.12.0 | MIT OR Apache-2.0 |
| `rcgen` | 0.14.10 | MIT OR Apache-2.0 |
| `reqwest` | 0.12.28 | MIT OR Apache-2.0 |
| `rquickjs` | 0.14.0 | MIT |
| `rustix` | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `rustls` | 0.23.46 | Apache-2.0 OR ISC OR MIT |
| `rustls-native-certs` | 0.8.5 | Apache-2.0 OR ISC OR MIT |
| `rustls-platform-verifier` | 0.7.1 | MIT OR Apache-2.0 |
| `serde` | 1.0.229 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.154 | MIT OR Apache-2.0 |
| `sha1` | 0.10.7 | MIT OR Apache-2.0 |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 |
| `socket2` | 0.6.5 | MIT OR Apache-2.0 |
| `suppaftp` | 12.2.1 | MIT OR Apache-2.0 |
| `sysinfo` | 0.40.5 | MIT |
| `tempfile` | 3.27.0 | MIT OR Apache-2.0 |
| `thiserror` | 1.0.69 | MIT OR Apache-2.0 |
| `tokio` | 1.54.1 | MIT |
| `tokio-rustls` | 0.26.6 | MIT OR Apache-2.0 |
| `tokio-socks` | 0.5.3 | MIT |
| `tokio-util` | 0.7.20 | MIT |
| `tower-layer` | 0.3.3 | MIT |
| `tower-service` | 0.3.3 | MIT |
| `unicode-segmentation` | 1.13.3 | MIT OR Apache-2.0 |
| `url` | 2.5.9 | MIT OR Apache-2.0 |
| `webpki-root-certs` | 1.0.12 | CDLA-Permissive-2.0 |
| `webpki-roots` | 1.0.12 | CDLA-Permissive-2.0 |
| `windows-registry` | 0.6.1 | MIT OR Apache-2.0 |
| `windows-sys` | 0.45.0 | MIT OR Apache-2.0 |
| `wreq` | 0.16.5 | Apache-2.0 |
| `wreq-util` | 0.2.1 | Apache-2.0 |
| `zstd` | 0.14.5 | BSD-3-Clause |

## Findings that need a decision

| # | Finding | What it means | Action |
|---|---|---|---|
| 1 | `webpki-root-certs` and `webpki-roots` are **CDLA-Permissive-2.0** | Not code: they carry Mozilla's root-certificate list as embedded data. The licence is permissive (no attribution in the product UI required, redistribution allowed), but it is **not** on `rust/deny.toml`'s allow-list, so `cargo deny check licenses` would fail on it. | Added to the allow-list on 2026-12-13 with the reason written beside it. Not verified by a run (AR-48). |
| 2 | `brotli-decompressor` declares the licence as `BSD-3-Clause/MIT` | That is not a valid SPDX expression (a slash, not `OR`/`AND`), so `cargo deny` reports it as an ambiguity and fails the check. | Needs a `[[licenses.clarify]]` entry naming the crate and its licence-file hash. **Not added**: the hash comes from the crate's own file and `cargo deny` cannot run on this PC (AR-48), so the entry would be invented. Must be done on the first machine that can run the tool. |
| 3 | `brotli` declares `BSD-3-Clause AND MIT` | Both licences are already allowed; an `AND` of two permitted licences is permitted. | None. |
| 4 | `rustls` and `rustls-native-certs` declare `Apache-2.0 OR ISC OR MIT` | An `OR` of three permitted licences: the user may pick any, so this is permitted. | None. |
| 5 | `mdm-labserver` is GPL-3.0-or-later | It is FPM's own vendored test server, and FPM is GPL-3.0-or-later as well. | Covered by the project licence; it is not redistributed in the installer (test only). |
| 6 | `rquickjs` and `rquickjs-sys` are MIT, and they compile **QuickJS from C** | QuickJS' own licence was read on 2026-12-13 from `bellard/quickjs` `LICENSE`: "QuickJS Javascript Engine — Copyright (c) 2017-2021 Fabrice Bellard, Copyright (c) 2017-2021 Charlie Gordon", followed by the standard MIT permission text. | MIT, already allowed. `THIRD_PARTY_NOTICES.md` must carry the two copyright lines when the crate is vendored; it does not today, because nothing is vendored. |

## Not checked here

- **Transitive dependencies** (the lock file's full graph, in the hundreds) were not enumerated.
  Enumerating them by hand would be busywork; `cargo deny check licenses` is the tool for it and it
  cannot run on this PC (AR-48).
- **The optional features FPM will not use** are included in the table above because they are
  declared in `Cargo.toml`; a feature being off does not change what the crate declares.
- **Copyright lines per crate** were not collected; `cargo deny` and the vendored crates' own headers
  are the source for that, and `THIRD_PARTY_NOTICES.md` gains its rows when the code lands.
