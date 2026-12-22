# Skill: fpm-supply-chain — dependencies, licences and provenance

- **Before any new crate/NuGet/npm package:** check licence compatibility with GPL-3.0-or-later (MIT, Apache-2.0, BSD, ISC, MPL-2.0 OK; GPL-3.0-only and AGPL not OK without the owner), maintenance (last release, open security advisories), and size of the dependency tree. Record it in `docs/legal/RUST_DEPENDENCIES.md`.
- **Gates in CI:** `cargo deny check` (licences, bans, sources, advisories), `cargo audit`, `python tools/unsafe-check.py`, `python tools/rust-nonetwork-check.py`, `python tools/golden-check.py`. These have **never been run on the repo yet** — the first card runs them and records the result honestly.
- **Pin:** `Cargo.lock` committed, `--locked` in CI, GitHub Actions pinned to a commit SHA, toolchain pinned in `rust-toolchain.toml`.
- **No build scripts that download.** `build.rs` may not use the network; review any new `build.rs`.
- **Third-party snapshots:** `docs/legal/REFERENCE_SNAPSHOTS.md` records each reference repo's URL, commit, date and licence. `reference/` is git-ignored and read-only; nothing from it is run.
- **Upstream sync (L34):** the sync workflow opens a **pull request** with a vetting report; it never pushes. A new network host, new `unsafe`, a licence change or a new crate in the allow-listed set needs the owner's approval.
- **Dormant/archived upstreams:** UAD (last commit 2023-04-10) and Win-Debloat-Tools (archived) produce *alerts*, not PRs.
- **Secrets:** never in the repo, logs or issue text. The update-signing private key belongs to the owner; the agent never sees it.
