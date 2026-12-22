#!/usr/bin/env python3
"""Validate golden-vector files under contracts/golden/ (plan v10.2 skill fpm-rust-port-parity).

Each *.json file: {"schema":1,"component":"<dir name>","vectors":[{"name","source","input","expected"}...]}
Checks: valid JSON, schema==1, component equals its folder, unique vector names per file and per component,
every vector has non-empty `source` (the C# test it came from), file < 400 lines.
Usage: python tools/golden-check.py [--root REPO]   Exit 0 clean, 1 problems, 2 layout error.
"""
import argparse, json, os, sys


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    a = ap.parse_args(argv)
    base = os.path.join(a.root, "contracts", "golden")
    if not os.path.isdir(base):
        print("ERROR: no contracts/golden under " + os.path.abspath(a.root))
        return 2
    problems, files, vectors = 0, 0, 0
    for comp in sorted(os.listdir(base)):
        cdir = os.path.join(base, comp)
        if not os.path.isdir(cdir):
            continue
        names = set()
        for f in sorted(os.listdir(cdir)):
            if not f.endswith(".json"):
                continue
            files += 1
            path = os.path.join(cdir, f)
            rel = f"contracts/golden/{comp}/{f}"
            text = open(path, encoding="utf-8").read()
            if text.count("\n") + 1 > 400:
                problems += 1; print(f"ERROR {rel}: over 400 lines")
            try:
                doc = json.loads(text)
            except ValueError as e:
                problems += 1; print(f"ERROR {rel}: invalid JSON: {e}"); continue
            if doc.get("schema") != 1:
                problems += 1; print(f"ERROR {rel}: schema must be 1")
            if doc.get("component") != comp:
                problems += 1; print(f"ERROR {rel}: component must be '{comp}'")
            vs = doc.get("vectors")
            if not isinstance(vs, list) or not vs:
                problems += 1; print(f"ERROR {rel}: vectors must be a non-empty list"); continue
            for i, v in enumerate(vs):
                vectors += 1
                for k in ("name", "source", "input", "expected"):
                    if k not in v or v[k] in ("", None):
                        problems += 1; print(f"ERROR {rel}[{i}]: missing/empty '{k}'")
                n = v.get("name")
                if n in names:
                    problems += 1; print(f"ERROR {rel}[{i}]: duplicate vector name '{n}' in component {comp}")
                names.add(n)
    print(f"golden-check: files={files} vectors={vectors} problems={problems}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
