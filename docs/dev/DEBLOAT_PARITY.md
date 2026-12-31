# Debloat Parity Matrix (`DEBLOAT_PARITY.md`)

Generated read-only by `tools/generate-debloat-parity.py` for card **V10-DB-00**.
Nothing inside `reference/` was executed.

## 1. Reference Sources & Licence Policy

| Project | Licence | State | Policy in FPM |
|---|---|---|---|
| Win11Debloat | MIT | active | Catalog pack with attribution (`data/debloat/windows/catalog.json`) |
| Win-Debloat-Tools | MIT | archived | One-time catalog pack candidate (V10-DB-03) |
| Universal Android Debloater (UAD) | GPL-3.0 (no `or later`) | dormant | Features rebuilt first-party in `fpm-adb`; **no upstream code or list text copied** |
| Mister Download Manager | GPL-3.0-or-later | active | Vendored engine (tracked in `rust/UPSTREAM.md`) |

## 2. Windows Catalog (`data/debloat/windows/catalog.json`) vs Win11Debloat

- **FPM catalog tweaks:** 90
- **FPM excluded features:** 16
- **FPM catalog apps:** 160
- **FPM excluded apps:** 2
- **Upstream Win11Debloat features:** 111
- **Upstream Win11Debloat apps:** 162
- **Upstream features not in FPM tweaks or excluded:** 6
- **FPM tweaks no longer upstream:** 1
- **Upstream apps not in FPM apps or excluded:** 2

### Upstream features not yet in FPM catalog

- `DisableEdgeStartup`
- `DisableExplorerPreloading`
- `DisableLockScreen`
- `DisableNumLock`
- `EnableNumLock`
- `HideStartUserInformation`

### FPM tweaks no longer upstream

- `DisableClickToDo`

### Upstream apps not yet in FPM catalog

- `['Microsoft.Edge', 'XPFFTQ037JWMHS']`
- `['Microsoft.PCManager', 'Microsoft.MicrosoftPCManager']`

## 3. Android Debloat (`fpm-adb`, first-party)

- **Embedded first-party starter list (`rust/crates/adb/data/fpm_packages.json`):** 102 package entries
- **Engine capabilities ported (V10-R4-07 / V10-R4-08):** device list, multi-user profiles, package scan, uninstall-for-user, disable, enable, restore, protected-package denylist, dependency warnings, snapshots, selection import/export, action log, and user-provided UAD JSON file import.
- **Policy:** UAD is GPL-3.0-only; FPM never bundles or downloads UAD lists.

## 4. Follow-up Cards

- **V10-DB-01:** Schema + Windows catalog build tool + dedupe/conflict tests.
- **V10-DB-02:** Win11Debloat pack refresh with attribution (review items listed above).
- **V10-DB-03:** Win-Debloat-Tools one-time MIT pack (deferred to post-v2.0.0 parity).
- **V10-DB-04..06:** Android list growth, Easy/Advanced mode polish, `catalog-sync.yml` PR-only watcher.
