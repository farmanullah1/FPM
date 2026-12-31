#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Generate docs/dev/DEBLOAT_PARITY.md by comparing data/debloat/windows/catalog.json
and rust/crates/adb/data/fpm_packages.json against read-only reference metadata (card V10-DB-00).

Never executes anything in reference/.
"""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def load_json(path: Path) -> object:
    return json.loads(path.read_text(encoding="utf-8-sig"))


def main() -> None:
    cat = load_json(ROOT / "data/debloat/windows/catalog.json")
    assert isinstance(cat, dict)
    fpm_tweaks = {t["id"].removeprefix("win11debloat.") for t in cat["tweaks"]}
    fpm_excluded_features = {
        (e.get("id") or e.get("featureId") or "")
        for e in cat["excludedFeatures"]
        if isinstance(e, dict)
    }
    fpm_apps = {a["id"] for a in cat["apps"]}
    fpm_excluded_apps = {
        (e.get("id") or e.get("appId") or "")
        for e in cat["excludedApps"]
        if isinstance(e, dict)
    }

    w11_dir = ROOT / "reference/win11debloat/Config"
    w11_features: set[str] = set()
    w11_apps: set[str] = set()
    if (w11_dir / "Features.json").exists():
        raw_feats = load_json(w11_dir / "Features.json")
        items = raw_feats if isinstance(raw_feats, list) else raw_feats.get("Features", [])
        for item in items:
            if isinstance(item, dict) and item.get("FeatureId"):
                w11_features.add(str(item["FeatureId"]))
    if (w11_dir / "Apps.json").exists():
        raw_apps = load_json(w11_dir / "Apps.json")
        items = raw_apps if isinstance(raw_apps, list) else raw_apps.get("Apps", [])
        for item in items:
            if isinstance(item, dict) and item.get("AppId"):
                w11_apps.add(str(item["AppId"]))

    missing_features = sorted(w11_features - fpm_tweaks - fpm_excluded_features)
    stale_tweaks = sorted(fpm_tweaks - w11_features) if w11_features else []
    missing_apps = sorted(w11_apps - fpm_apps - fpm_excluded_apps)

    adb_cat_path = ROOT / "rust/crates/adb/data/fpm_packages.json"
    adb_count = 0
    if adb_cat_path.exists():
        adb_data = load_json(adb_cat_path)
        if isinstance(adb_data, dict) and isinstance(adb_data.get("packages"), list):
            adb_count = len(adb_data["packages"])
        elif isinstance(adb_data, list):
            adb_count = len(adb_data)

    lines = [
        "# Debloat Parity Matrix (`DEBLOAT_PARITY.md`)",
        "",
        "Generated read-only by `tools/generate-debloat-parity.py` for card **V10-DB-00**.",
        "Nothing inside `reference/` was executed.",
        "",
        "## 1. Reference Sources & Licence Policy",
        "",
        "| Project | Licence | State | Policy in FPM |",
        "|---|---|---|---|",
        "| Win11Debloat | MIT | active | Catalog pack with attribution (`data/debloat/windows/catalog.json`) |",
        "| Win-Debloat-Tools | MIT | archived | One-time catalog pack candidate (V10-DB-03) |",
        "| Universal Android Debloater (UAD) | GPL-3.0 (no `or later`) | dormant | Features rebuilt first-party in `fpm-adb`; **no upstream code or list text copied** |",
        "| Mister Download Manager | GPL-3.0-or-later | active | Vendored engine (tracked in `rust/UPSTREAM.md`) |",
        "",
        "## 2. Windows Catalog (`data/debloat/windows/catalog.json`) vs Win11Debloat",
        "",
        f"- **FPM catalog tweaks:** {len(fpm_tweaks)}",
        f"- **FPM excluded features:** {len(cat['excludedFeatures'])}",
        f"- **FPM catalog apps:** {len(fpm_apps)}",
        f"- **FPM excluded apps:** {len(cat['excludedApps'])}",
        f"- **Upstream Win11Debloat features:** {len(w11_features)}",
        f"- **Upstream Win11Debloat apps:** {len(w11_apps)}",
        f"- **Upstream features not in FPM tweaks or excluded:** {len(missing_features)}",
        f"- **FPM tweaks no longer upstream:** {len(stale_tweaks)}",
        f"- **Upstream apps not in FPM apps or excluded:** {len(missing_apps)}",
        "",
    ]

    if missing_features:
        lines += ["### Upstream features not yet in FPM catalog", ""]
        lines += [f"- `{fid}`" for fid in missing_features]
        lines.append("")

    if stale_tweaks:
        lines += ["### FPM tweaks no longer upstream", ""]
        lines += [f"- `{tid}`" for tid in stale_tweaks]
        lines.append("")

    if missing_apps:
        lines += ["### Upstream apps not yet in FPM catalog", ""]
        lines += [f"- `{aid}`" for aid in missing_apps]
        lines.append("")

    lines += [
        "## 3. Android Debloat (`fpm-adb`, first-party)",
        "",
        f"- **Embedded first-party starter list (`rust/crates/adb/data/fpm_packages.json`):** {adb_count} package entries",
        "- **Engine capabilities ported (V10-R4-07 / V10-R4-08):** device list, multi-user profiles, package scan, uninstall-for-user, disable, enable, restore, protected-package denylist, dependency warnings, snapshots, selection import/export, action log, and user-provided UAD JSON file import.",
        "- **Policy:** UAD is GPL-3.0-only; FPM never bundles or downloads UAD lists.",
        "",
        "## 4. Follow-up Cards",
        "",
        "- **V10-DB-01:** Schema + Windows catalog build tool + dedupe/conflict tests.",
        "- **V10-DB-02:** Win11Debloat pack refresh with attribution (review items listed above).",
        "- **V10-DB-03:** Win-Debloat-Tools one-time MIT pack (deferred to post-v2.0.0 parity).",
        "- **V10-DB-04..06:** Android list growth, Easy/Advanced mode polish, `catalog-sync.yml` PR-only watcher.",
        "",
    ]

    out = ROOT / "docs/dev/DEBLOAT_PARITY.md"
    out.write_text("\n".join(lines), encoding="utf-8", newline="\n")
    print(f"Wrote {out} (tweaks={len(fpm_tweaks)}, apps={len(fpm_apps)}, upstream_features={len(w11_features)}, missing_features={len(missing_features)}, stale={len(stale_tweaks)}, missing_apps={len(missing_apps)}, adb={adb_count}).")


if __name__ == "__main__":
    main()
