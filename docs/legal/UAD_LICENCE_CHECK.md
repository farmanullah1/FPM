# Universal Android Debloater — licence check

Filled from the files in `reference/universal-android-debloater/` on 2026-12-11 (never from memory).

| Item | Finding |
|---|---|
| `LICENSE` file name and first lines | `LICENSE` — "GNU GENERAL PUBLIC LICENSE / Version 3, 29 June 2007" |
| Licence field in the manifest | `Cargo.toml`: `license = "GPL-3.0"` (SPDX identifier for GPL-3.0-**only**, not `-or-later`) |
| "or (at your option) any later version" present? | `grep -c` over `LICENSE` → **0**. The file also carries no "either version 3 of the License, or (at your option) any later version" boilerplate line |
| README statement | no licence sentence in `README.md` beyond the licence file reference |
| Repo/version read | `name = "uad_gui"`, `version = "0.5.1"` |

**Reading, not a decision:** both signals point at GPL-3.0-only. Under the v9 rule (START_HERE §4),
that means UAD-derived data is **dropped**, not ported with attribution — the decision itself belongs
to card V9-03, and no UAD list will be imported before it is taken.

## What FPM uses today

`app/src/Android/**` loads the UAD **package lists** through `PackageEngine`/`PackageEngineRules`.
That code predates this check; V9-03 must either replace the list data with an FPM-original set or
remove the loader, and record which happened. Nothing here is changed by V9-00.
