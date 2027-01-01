#!/usr/bin/env python3
"""Export FPM's own 3D icons (Assets/Icons3D/*.xaml) as SVG, light and dark.

Follows Controls/Icon3DRenderer.cs at the Large size: shadow, extrusion, gradient
face, highlight, rim. Gold tint, graphite secondary parts. Exit 0 ok, 2 bad input.
"""
import argparse, re, sys
from pathlib import Path

def colours(path):
    return dict(re.findall(r'x:Key="([\w.]+)"\s+Color="(#[0-9A-Fa-f]{6})"', path.read_text(encoding="utf-8-sig")))

def path_data(figures):
    m = re.match(r"\s*F([01])\s*", figures)
    rule = "nonzero" if m and m.group(1) == "1" else "evenodd"
    return (figures[m.end():] if m else figures).strip(), rule

def mix(a, b, t):
    pa, pb = (bytes.fromhex(c[1:]) for c in (a, b))
    return "#" + "".join(f"{round(x + (y - x) * t):02X}" for x, y in zip(pa, pb))

def svg(face, neutral, c):
    d, rule = path_data(face)
    parts = [(d, rule)]
    if neutral:
        parts.append(path_data(neutral))
    def flat(x, y, fill, op):
        inner = "".join(f'<path d="{p}" fill-rule="{r}"/>' for p, r in parts)
        return f'<g transform="translate({x:.2f} {y:.2f})" fill="{fill}" fill-opacity="{op}">{inner}</g>'
    def grad(i, a, b):
        return (f'<linearGradient id="{i}" x1=".15" y1="0" x2=".85" y2="1">'
                f'<stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>')
    defs = (grad("f", c["Icon.Gold.FaceFrom"], c["Icon.Gold.FaceTo"])
            + grad("n", c["Icon.Neutral.FaceFrom"], c["Icon.Neutral.FaceTo"])
            + '<linearGradient id="s" gradientUnits="userSpaceOnUse" x1="1.2" y1="0" x2="15.6" y2="24">'
              '<stop offset="0" stop-color="#fff" stop-opacity=".4"/>'
              '<stop offset=".55" stop-color="#fff" stop-opacity=".08"/>'
              '<stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>')
    body = [flat(1.15, 1.95, c["Icon.Shadow"], 0.30), flat(0.5, 0.95, c["Icon.Shadow"], 0.18)]
    body += [flat(0.42 * i, 0.42 * i * 1.15, c["Icon.Gold.Depth"], 1) for i in range(4, 0, -1)]
    fills = ["url(#f)", "url(#n)"]
    body += [f'<path d="{p}" fill-rule="{r}" fill="{fills[i]}"/>' for i, (p, r) in enumerate(parts)]
    body += [f'<path d="{p}" fill-rule="{r}" fill="url(#s)"/>' for p, r in parts]
    rim = mix(c["Icon.Gold.FaceFrom"], "#FFFFFF", 0.55)
    body.append(f'<path d="{parts[0][0]}" fill="none" stroke="{rim}" stroke-opacity=".55" stroke-width=".45"/>')
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 26 26"><defs>{defs}</defs>'
            f'{"".join(body)}</svg>\n')

def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default=".")
    ap.add_argument("--out", required=True)
    a = ap.parse_args(argv)
    base = Path(a.repo) / "app/src/PCManager"
    icons = {}
    for f in sorted((base / "Assets/Icons3D").glob("*.xaml")):
        for name, part, fig in re.findall(
                r'x:Key="Icon3D\.(\w+\.\w+|\w+)\.(Face|Neutral)"[^>]*?Figures="([^"]+)"',
                f.read_text(encoding="utf-8-sig")):
            icons.setdefault((f.stem, name), {})[part] = fig
    if not icons:
        print("ERROR no icons found")
        return 2
    for mode in ("Light", "Dark"):
        theme = colours(base / f"Styles/Themes/{mode}.xaml")
        out = Path(a.out) / mode.lower()
        out.mkdir(parents=True, exist_ok=True)
        for (category, name), parts in icons.items():
            if "Face" in parts:
                (out / f"{category}.{name}.svg".lower()).write_text(
                    svg(parts["Face"], parts.get("Neutral"), theme), encoding="utf-8")
    print(f"wrote {sum('Face' in p for p in icons.values())} icons x 2 themes to {a.out}")
    return 0

if __name__ == "__main__":
    sys.exit(main())
