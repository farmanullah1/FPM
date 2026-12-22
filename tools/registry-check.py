#!/usr/bin/env python3
"""Validate data/features/registry.json: JSON schema plus FPM rules.

Rules: ids unique; requires exist and have no cycles; core features default on
and require nothing optional; a default-on feature may not require a default-off
one; debloat and network features that move data off the PC default off unless
listed in ALLOW_ON_NET. Needs the `jsonschema` package.
Exit 0 ok, 1 rule violation, 2 bad input/layout.
"""
import argparse, json, re, sys
from pathlib import Path

# Uses the network only for links the person adds (matches the current app).
ALLOW_ON_NET = {"tools.downloads"}

def load(p):
    try:
        return json.loads(Path(p).read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        print(f"ERROR cannot read {p}: {e}")
        sys.exit(2)

# Pages that are always present and so belong to no switchable feature.
ALWAYS_PAGES = {"home", "settings"}

def repo_coverage(repo, feats):
    """Every C# page key is claimed by a feature; every legacy_setting exists."""
    nav = repo / "app/src/ViewModels/NavigationItem.cs"
    model = repo / "app/src/Core/Models/ToolboxModels.cs"
    if not nav.exists() or not model.exists():
        print("ERROR --repo does not look like the FPM C# tree")
        sys.exit(2)
    keys = set(re.findall(r'const string \w+ = "([a-z0-9-]+)";', nav.read_text(encoding="utf-8-sig")))
    props = set(re.findall(r"public \S+ (\w+) \{ get;", model.read_text(encoding="utf-8-sig")))
    claimed = {p for f in feats.values() for p in f.get("pages", [])}
    out = [f"ERROR page '{k}' exists in the app but no feature claims it" for k in sorted(keys - claimed - ALWAYS_PAGES)]
    out += [f"ERROR unknown page '{k}' in registry" for k in sorted(claimed - keys)]
    out += [f"ERROR {f['id']}: legacy_setting {f['legacy_setting']} not found in C#"
            for f in feats.values() if f.get("legacy_setting") and f["legacy_setting"] not in props]
    return out

def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    ap.add_argument("--repo", help="FPM checkout: check page keys and legacy settings against C#")
    a = ap.parse_args(argv)
    root = Path(a.root)
    reg_p = root / "data/features/registry.json"
    sch_p = root / "data/features/registry.schema.json"
    if not reg_p.exists() or not sch_p.exists():
        print("ERROR registry or schema missing (wrong --root?)")
        return 2
    try:
        import jsonschema
    except ImportError:
        print("ERROR jsonschema is not installed (pip install jsonschema)")
        return 2
    reg, sch = load(reg_p), load(sch_p)
    errs = [f"ERROR schema: {'/'.join(map(str, e.path))}: {e.message}"
            for e in jsonschema.Draft202012Validator(sch).iter_errors(reg)]
    if errs:
        print("\n".join(errs)); return 1
    feats = {}
    for f in reg["features"]:
        if f["id"] in feats:
            errs.append(f"ERROR duplicate id {f['id']}")
        feats[f["id"]] = f
    for f in feats.values():
        for r in f["requires"]:
            if r not in feats:
                errs.append(f"ERROR {f['id']} requires unknown {r}")
            elif f["default_on"] and not feats[r]["default_on"]:
                errs.append(f"ERROR {f['id']} is on by default but requires {r} which is off")
        if f["core"]:
            if not f["default_on"]:
                errs.append(f"ERROR core feature {f['id']} must be on")
            if f["requires"]:
                errs.append(f"ERROR core feature {f['id']} must not require others")
        if f["group"] == "advanced" and f["id"].startswith("advanced.debloat") and f["default_on"]:
            errs.append(f"ERROR {f['id']} debloat must be off by default")
        if f["needs_network"] and f["default_on"] and f["id"] not in ALLOW_ON_NET:
            errs.append(f"ERROR {f['id']} uses the network and is on by default")
    # cycles
    state = {}
    def visit(i, stack):
        if state.get(i) == 2: return
        if state.get(i) == 1:
            errs.append("ERROR dependency cycle: " + " -> ".join(stack + [i])); return
        state[i] = 1
        for r in feats[i]["requires"]:
            if r in feats: visit(r, stack + [i])
        state[i] = 2
    for i in feats: visit(i, [])
    if a.repo:
        errs += repo_coverage(Path(a.repo), feats)
    if errs:
        print("\n".join(errs)); return 1
    print(f"OK {len(feats)} features, {sum(f['core'] for f in feats.values())} core")
    return 0

if __name__ == "__main__":
    sys.exit(main())
