#!/usr/bin/env python3
"""Convert FPM's Strings.resx / Strings.<tag>.resx into data/i18n/<tag>.json.

Values are copied exactly; nothing is translated. Prints coverage per language.
Exit 0 ok, 2 bad input.
"""
import argparse, json, re, sys
import xml.etree.ElementTree as ET
from pathlib import Path

def read(path):
    root = ET.fromstring(path.read_bytes())
    return {d.get("name"): d.findtext("value") or "" for d in root.findall("data")
            if not d.get("type") and not d.get("mimetype")}

def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", required=True)
    ap.add_argument("--out", default="data/i18n")
    a = ap.parse_args(argv)
    props = Path(a.repo) / "app/src/PCManager/Properties"
    base = props / "Strings.resx"
    if not base.exists():
        print("ERROR Strings.resx not found")
        return 2
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    en = read(base)
    files = {"en": en}
    for p in sorted(props.glob("Strings.*.resx")):
        files[p.name.split(".")[1]] = read(p)
    for tag, table in files.items():
        (out / f"{tag}.json").write_text(
            json.dumps(dict(sorted(table.items())), ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        have = sum(1 for k in en if table.get(k))
        extra = len(set(table) - set(en))
        print(f"{tag}: {have}/{len(en)} strings ({100 * have // max(len(en), 1)}%), {extra} keys not in English")
    return 0

if __name__ == "__main__":
    sys.exit(main())
