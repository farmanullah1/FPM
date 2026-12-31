#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Validate data/debloat/windows/catalog.json against contracts/v1/catalog/windows-catalog.schema.json
rules without external dependencies (card V10-DB-01).

Checks:
  - required top-level fields and no unexpected keys
  - unique tweak IDs and valid risk / action / revert / detect types
  - unique app IDs, non-empty packageIds, valid recommendation / removalMethod
  - no catalog entry targets Microsoft PC Manager (safety rule)
  - --self-test verifies duplicate/conflict/safety checks fail closed
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATALOG_PATH = ROOT / "data/debloat/windows/catalog.json"

ALLOWED_TOP = {
    "version",
    "source",
    "generatedBy",
    "categories",
    "tweaks",
    "apps",
    "appPresets",
    "excludedFeatures",
    "excludedApps",
}
REQUIRED_TOP = {"version", "source", "generatedBy", "categories", "tweaks", "apps"}
ALLOWED_TWEAK = {
    "id",
    "category",
    "title",
    "description",
    "risk",
    "os",
    "requiresReboot",
    "requiresExplorerRestart",
    "appliesTo",
    "actions",
    "revert",
    "revertNote",
    "detect",
    "tags",
    "referenceFile",
}
REQUIRED_TWEAK = {
    "id",
    "category",
    "title",
    "description",
    "risk",
    "os",
    "requiresReboot",
    "requiresExplorerRestart",
    "appliesTo",
    "actions",
    "revert",
    "detect",
}
ALLOWED_RISKS = {"Low", "Medium", "High"}
ALLOWED_ACTION_TYPES = {
    "RegistrySet",
    "RegistryEquals",
    "RegistryDelete",
    "RegistryAbsent",
    "RegistryKeyDelete",
    "RegistryKeyAbsent",
    "OptionalFeature",
    "AppxRemove",
    "AppxAbsent",
}
ALLOWED_APP = {
    "id",
    "packageIds",
    "recommendation",
    "selectedByDefault",
    "removalMethod",
    "title",
    "referenceFile",
}
REQUIRED_APP = {
    "id",
    "packageIds",
    "recommendation",
    "selectedByDefault",
    "removalMethod",
    "title",
}
ALLOWED_RECS = {"safe", "optional", "unsafe"}
ALLOWED_METHODS = {"Appx", "WinGet"}
PROTECTED_APPS = {"microsoft.pcmanager", "microsoft.microsoftpcmanager"}


def validate(cat: dict) -> list[str]:
    errors: list[str] = []
    keys = set(cat.keys())
    missing = REQUIRED_TOP - keys
    extra = keys - ALLOWED_TOP
    if missing:
        errors.append(f"missing top-level keys: {sorted(missing)}")
    if extra:
        errors.append(f"unexpected top-level keys: {sorted(extra)}")

    seen_tweaks: set[str] = set()
    for i, tweak in enumerate(cat.get("tweaks", [])):
        if not isinstance(tweak, dict):
            errors.append(f"tweaks[{i}] is not an object")
            continue
        tid = tweak.get("id", f"<idx {i}>")
        tkeys = set(tweak.keys())
        if REQUIRED_TWEAK - tkeys:
            errors.append(f"tweak {tid}: missing {sorted(REQUIRED_TWEAK - tkeys)}")
        if tkeys - ALLOWED_TWEAK:
            errors.append(f"tweak {tid}: unexpected {sorted(tkeys - ALLOWED_TWEAK)}")
        if tid in seen_tweaks:
            errors.append(f"duplicate tweak id: {tid}")
        seen_tweaks.add(tid)
        if tweak.get("risk") not in ALLOWED_RISKS:
            errors.append(f"tweak {tid}: invalid risk {tweak.get('risk')!r}")
        actions = tweak.get("actions")
        if not isinstance(actions, list) or len(actions) == 0:
            errors.append(f"tweak {tid}: actions must be a non-empty list")
        for field in ("actions", "revert", "detect"):
            arr = tweak.get(field, [])
            if isinstance(arr, list):
                for j, act in enumerate(arr):
                    if not isinstance(act, dict) or act.get("type") not in ALLOWED_ACTION_TYPES:
                        errors.append(f"tweak {tid}: {field}[{j}] invalid type")

    seen_apps: set[str] = set()
    for i, app in enumerate(cat.get("apps", [])):
        if not isinstance(app, dict):
            errors.append(f"apps[{i}] is not an object")
            continue
        aid = app.get("id", f"<idx {i}>")
        akeys = set(app.keys())
        if REQUIRED_APP - akeys:
            errors.append(f"app {aid}: missing {sorted(REQUIRED_APP - akeys)}")
        if akeys - ALLOWED_APP:
            errors.append(f"app {aid}: unexpected {sorted(akeys - ALLOWED_APP)}")
        if aid in seen_apps:
            errors.append(f"duplicate app id: {aid}")
        seen_apps.add(aid)
        pkgs = app.get("packageIds")
        if not isinstance(pkgs, list) or len(pkgs) == 0:
            errors.append(f"app {aid}: packageIds must be a non-empty list")
        else:
            for pkg in pkgs:
                if str(pkg).lower() in PROTECTED_APPS:
                    errors.append(f"app {aid}: targets protected package {pkg!r}")
        if app.get("recommendation") not in ALLOWED_RECS:
            errors.append(f"app {aid}: invalid recommendation {app.get('recommendation')!r}")
        if app.get("removalMethod") not in ALLOWED_METHODS:
            errors.append(f"app {aid}: invalid removalMethod {app.get('removalMethod')!r}")

    return errors


def self_test() -> int:
    sample_tweak = {
        "id": "test.one",
        "category": "Privacy",
        "title": "Test",
        "description": "Desc",
        "risk": "Low",
        "os": {},
        "requiresReboot": False,
        "requiresExplorerRestart": False,
        "appliesTo": "CurrentUser",
        "actions": [{"type": "RegistrySet"}],
        "revert": [],
        "detect": [],
    }
    bad_dup = {
        "version": "1.0",
        "source": "test",
        "generatedBy": "test",
        "categories": [],
        "tweaks": [sample_tweak, sample_tweak],
        "apps": [
            {
                "id": "bad.app",
                "packageIds": ["Microsoft.PCManager"],
                "recommendation": "safe",
                "selectedByDefault": False,
                "removalMethod": "Appx",
                "title": "Bad",
            }
        ],
    }
    errs = validate(bad_dup)
    assert any("duplicate tweak id" in e for e in errs), errs
    assert any("protected package" in e for e in errs), errs
    print("validate-debloat-catalog self-test: PASS (duplicate and protected checks rejected)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    cat = json.loads(CATALOG_PATH.read_text(encoding="utf-8-sig"))
    errors = validate(cat)
    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1
    print(
        f"OK: {CATALOG_PATH.relative_to(ROOT)} validated "
        f"({len(cat['tweaks'])} tweaks, {len(cat['apps'])} apps, 0 errors)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
