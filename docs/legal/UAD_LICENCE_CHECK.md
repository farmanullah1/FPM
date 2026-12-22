# Universal Android Debloater — licence check

Filled from the files in `reference/universal-android-debloater/` on 2026-12-11 (never from memory).
Updated 2026-12-22 by card V10-LIC-01.

| Item | Finding |
|---|---|
| `LICENSE` file name and first lines | `LICENSE` — "GNU GENERAL PUBLIC LICENSE / Version 3, 29 June 2007" |
| Licence field in the manifest | `Cargo.toml`: `license = "GPL-3.0"` (SPDX identifier for GPL-3.0-**only**, not `-or-later`) |
| "or (at your option) any later version" present? | `grep -n "later version" LICENSE` → **4 hits**, all inside the GPL's own text (§5 acceptance note) and the "How to Apply These Terms" appendix (line 640) — the stock boilerplate every GPL-3.0 copy carries, **not** a project grant. Neither `README.md` nor any source header grants "or later", and the manifest states the bare identifier |
| README statement | no licence sentence in `README.md` beyond the licence file reference |
| Repo/version read | `name = "uad_gui"`, `version = "0.5.1"` |

## Decision (owner, 2026-12-11 — card V9-03, superseded 2026-12-21/22)

The first decision was "ask upstream first; keep the current data gated meanwhile". That is
**superseded**: on 2026-12-21 the owner chose to rebuild UAD's **features** first-party with no UAD
code or list text copied. Card V9-93 added FPM's own list (`app/src/Core/Assets/android/fpm_packages.json`)
and its loader/parser/provider, but the old UAD files were still tracked. Card V10-LIC-01 (2026-12-22)
removed them:

- `app/src/Core/Assets/android/uad_lists.json` (2,400 entries, 845,509 bytes, from UAD commit `11f27c6`) — **removed**
- `app/src/Core/Assets/android/UAD_NOTICE.txt` — **removed**

Both paths are added to the V9-01b history-rewrite list in `docs/readiness/HISTORY_REWRITE.md`, because
removing them in a new commit does not purge them from Git history.

**Reading, not a decision:** UAD declares `GPL-3.0` and grants nothing later, so the reading is
**GPL-3.0-only**. FPM is GPL-3.0-or-later. Under the v9 rule (START_HERE §4), "only" means UAD-derived
data is **dropped**, not ported with attribution. FPM ships no UAD data and no UAD code.

## What FPM uses today

- Built-in list: `app/src/Core/Assets/android/fpm_packages.json` (FPM first-party, embedded in
  `PCManager.Core`), loaded by `FpmPackageListProvider` / `FpmPackageCatalogLoader`.
- Optional import: the user picks a JSON file (FPM catalog format or a UAD-format array) through
  Debloat → Android → **Import a UAD list file**. `FpmPackageParser.TryParseUadList` validates it;
  duplicate ids are last-wins, removal tiers map to FPM's ladder (`Recommended` → `Safe`,
  `Unsafe` → `Critical`), and missing descriptions show `No description yet`. A valid copy is stored
  only in the user's FPM data folder (`%LOCALAPPDATA%\FPM\android\lists\imported-uad-list.json`).
- No network fetch path remains: the old `raw.githubusercontent.com` update code was removed in
  V9-93, and FPM never downloads a package list.
