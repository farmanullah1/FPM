# Vendored upstream code

| Crate (in `rust/crates/`) | Upstream project | Upstream commit | Licence | Date vendored | Local changes |
|---|---|---|---|---|---|
| _fill per crate_ | Mister Download Manager (`anefzaoui/misterdownloadmanager`) | _full hash_ | GPL-3.0-or-later (verify) | _fill_ | _list files changed and why_ |

## Re-sync procedure
1. Compare the upstream commit named above with the new upstream commit (read the diff; do not run upstream binaries).
2. Re-apply local changes, re-run `cargo test`, `cargo clippy -D warnings`, `cargo deny check`, and the loopback download tests.
3. Update this table and `THIRD_PARTY_NOTICES.md`.

Every vendored file keeps its original copyright and licence header. Remove upstream branding where it would mislead, but keep attribution.
