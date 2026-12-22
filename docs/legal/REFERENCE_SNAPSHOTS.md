# Reference snapshots (read-only, git-ignored under reference/, never executed)
Local folder names used by existing tools and docs: `reference/universal-android-debloater`, `reference/win11debloat` (lower case), `reference/misterdownloadmanager`, `reference/win-debloat-tools`.
Refreshed 2026-12-22 by card V10-RF-01: pulled the three clean existing clones with `git pull --ff-only` and cloned the missing `reference/win-debloat-tools` with `git clone --depth 1`. All four folders are git-ignored under `reference/`; nothing was built, run or imported.
| Project | URL | Commit | Commit date | Licence | State | Use in FPM |
|---|---|---|---|---|---|---|
| Universal Android Debloater | https://github.com/0x192/universal-android-debloater | 11f27c671cba278d71296cdef4c5a5dba06add5e | 2023-04-10 | GPL-3.0 (no "or later") | dormant | features rebuilt first-party; no code or list text copied |
| Win11Debloat | https://github.com/Raphire/Win11Debloat | ec862c442fb02c0f9bb5c088a9c9add97243b12d | 2026-12-21 | MIT | active | catalog pack with attribution |
| Win-Debloat-Tools | https://github.com/LeDragoX/Win-Debloat-Tools | 9de201e088785e4c94d011e425ff544e92acd092 | 2026-10-29 | MIT | archived | one-time catalog pack |
| Mister Download Manager | https://github.com/anefzaoui/misterdownloadmanager | 384084ebd24737fd529b09fffb64f2dddd976ca7 | 2026-12-22 | GPL-3.0-or-later | active | vendored engine (FPM pin 0c453708…), update via plan §9 |

Refresh record (V10-RF-01, 2026-12-22):
- `reference/win11debloat`: `4e198921…` → `ec862c44…` (2026-12-21, "Require checksum-verified release for launcher download (#947)"); clean; `LICENSE` unchanged (MIT).
- `reference/universal-android-debloater`: unchanged at `11f27c67…` (`Already up to date.`); GPL-3.0 (no "or later").
- `reference/misterdownloadmanager`: `214b135…` → `384084eb…` (2026-12-22, "Browser add-on: Firefox's very large forms are never sent again empty (#3634)"); clean; `Cargo.toml` still declares `GPL-3.0-or-later` (the licence line is unchanged; the table wording is now exact). FPM's vendored engine pin remains `0c453708…`; this card only refreshes the read-only reference.
- `reference/win-debloat-tools`: folder was missing; cloned `--depth 1` at `9de201e0…` (2026-10-29, MIT, archived); clean.
- Licence changes: **none**. Upstream states (GitHub API, 2026-12-22): Win11Debloat active, UAD not archived but dormant (last commit 2023-04-10), Win-Debloat-Tools archived, MDM active.
