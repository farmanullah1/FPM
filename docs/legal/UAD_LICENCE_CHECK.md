# Universal Android Debloater — licence check

Filled from the files in `reference/universal-android-debloater/` on 2026-12-11 (never from memory).

| Item | Finding |
|---|---|
| `LICENSE` file name and first lines | `LICENSE` — "GNU GENERAL PUBLIC LICENSE / Version 3, 29 June 2007" |
| Licence field in the manifest | `Cargo.toml`: `license = "GPL-3.0"` (SPDX identifier for GPL-3.0-**only**, not `-or-later`) |
| "or (at your option) any later version" present? | `grep -n "later version" LICENSE` → **4 hits**, all inside the GPL's own text (§5 acceptance note) and the "How to Apply These Terms" appendix (line 640) — the stock boilerplate every GPL-3.0 copy carries, **not** a project grant. Neither `README.md` nor any source header grants "or later", and the manifest states the bare identifier |
| README statement | no licence sentence in `README.md` beyond the licence file reference |
| Repo/version read | `name = "uad_gui"`, `version = "0.5.1"` |

## Decision (owner, 2026-12-11 — card V9-03)

**Ask upstream first; keep the current data gated meanwhile.** Nothing was removed: the embedded
`uad_lists.json` (2,400 entries, 0.81 MB) and `UadListCatalogLoader` stay, Android debloat stays
**off by default and hidden until enabled** (v8 L13) and **experimental** until a real device run, and
no new UAD-derived datum may be added while the question is open. The owner writes to the UAD
maintainers and the outcome lands here before v1.1.0.

Separately open (not part of the licence question): `Services/Android/PackageListProvider.cs` fetches
`uad_lists.json` from `raw.githubusercontent.com`, which is a network path outside the L26 allow-list
(only the Downloads engine, manual update actions and the loopback AI helper may use the network).
That fetch must move behind an explicit manual update action or be removed before release.

**Reading, not a decision:** the project declares `GPL-3.0` and grants nothing later, so the reading is
**GPL-3.0-only**. (An earlier revision of this file said `grep -c` found 0 hits; that was wrong — it
finds the four boilerplate lines above, which is why the quotation matters and the count alone does not.)
Under the v9 rule (START_HERE §4), "only" means UAD-derived data is **dropped**, not ported with
attribution. The decision itself belongs to card V9-03: replacing the package lists with a first-party
set is destructive to a shipped, gated feature, so the owner is asked before anything is removed.

## What FPM uses today

`app/src/Android/**` loads the UAD **package lists** through `PackageEngine`/`PackageEngineRules`.
That code predates this check; V9-03 must either replace the list data with an FPM-original set or
remove the loader, and record which happened. Nothing here is changed by V9-00.
