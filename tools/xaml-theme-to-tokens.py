#!/usr/bin/env python3
"""Rewrite data/design/tokens.json colours from the .NET Light.xaml and Dark.xaml.

Only colour values change; spacing, radius, type and motion are kept.
Exit 0 ok, 1 when --check finds a difference, 2 bad input.
"""
import argparse, json, re, sys
from pathlib import Path

MAP = {"accent": "App.Accent", "surface": "App.Card", "surface_hover": "App.CardHover",
       "surface_active": "App.Selection", "background": "App.Background", "text": "App.Text",
       "text_secondary": "App.Subtle", "border": "App.Border", "danger": "App.Critical",
       "warn": "App.Warning", "ok": "App.Success"}
EXTRA = {"rail": "App.Rail", "accent_soft": "App.AccentSoft", "accent_text": "App.AccentText",
         "link": "App.Link", "track": "App.Track"}

def brushes(path):
    return dict(re.findall(r'x:Key="([\w.]+)"\s+Color="(#[0-9A-Fa-f]{6,8})"', path.read_text(encoding="utf-8-sig")))

def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default=".")
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    repo = Path(a.repo)
    themes = repo / "app/src/PCManager/Styles/Themes"
    target = repo / "data/design/tokens.json"
    if not (target.exists() and (themes / "Light.xaml").exists() and (themes / "Dark.xaml").exists()):
        print("ERROR tokens.json or theme XAML not found")
        return 2
    data = json.loads(target.read_text(encoding="utf-8"))
    diffs = 0
    for mode, file in (("light", "Light.xaml"), ("dark", "Dark.xaml")):
        found = brushes(themes / file)
        for token, key in {**MAP, **EXTRA}.items():
            if key not in found:
                print(f"ERROR {file} has no {key}")
                return 2
            new = found[key].upper()
            if str(data[mode].get(token, "")).upper() != new:
                diffs += 1
                print(f"{mode}.{token}: {data[mode].get(token, '(none)')} -> {new}")
                data[mode][token] = new
        data[mode]["border_focus"] = data[mode]["accent"]
    print(f"{diffs} colour value(s) differ")
    if a.check:
        return 1 if diffs else 0
    target.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    return 0

if __name__ == "__main__":
    sys.exit(main())
