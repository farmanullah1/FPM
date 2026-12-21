#!/usr/bin/env python3
"""Write a reproducible CycloneDX 1.5 SBOM for the Rust workspace from rust/Cargo.lock.

Uses Python's stdlib only (no network access, no third-party download), matching the
reproducible design of tools/generate-sbom.ps1.
"""

from __future__ import annotations

import hashlib
import json
import sys
import tomllib
from pathlib import Path


def build_sbom(lock_path: Path) -> dict:
    with lock_path.open("rb") as fh:
        data = tomllib.load(fh)

    packages = data.get("package", [])
    if not packages:
        raise ValueError(f"No [[package]] entries found in {lock_path}")

    components = []
    for pkg in packages:
        name = pkg["name"]
        version = pkg["version"]
        source = pkg.get("source", "")
        checksum = pkg.get("checksum")
        purl = f"pkg:cargo/{name}@{version}"
        comp: dict = {
            "type": "library",
            "name": name,
            "version": version,
            "purl": purl,
        }
        if checksum:
            comp["hashes"] = [{"alg": "SHA-256", "content": checksum}]
        if source:
            comp["properties"] = [{"name": "fpm:cargo-source", "value": source}]
        components.append(comp)

    components.sort(key=lambda c: (c["name"], c["version"], c.get("purl", "")))

    fingerprint = "\n".join(
        f"{c['purl']}|{','.join(h['content'] for h in c.get('hashes', []))}"
        for c in components
    )
    digest = hashlib.sha256(fingerprint.encode("utf-8")).hexdigest()[:32]
    serial = (
        f"urn:uuid:{digest[0:8]}-{digest[8:12]}-{digest[12:16]}-"
        f"{digest[16:20]}-{digest[20:32]}"
    )

    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": serial,
        "version": 1,
        "metadata": {
            "tools": [
                {
                    "vendor": "FPM",
                    "name": "tools/generate-rust-sbom.py",
                    "version": "1",
                }
            ],
            "component": {
                "type": "application",
                "name": "FPM-Rust",
                "licenses": [{"license": {"id": "GPL-3.0-or-later"}}],
            },
            "properties": [
                {
                    "name": "fpm:source",
                    "value": "rust/Cargo.lock (locked Rust workspace graph)",
                }
            ],
        },
        "components": components,
    }


def main(argv: list[str]) -> int:
    root = Path(__file__).resolve().parent.parent
    lock_path = Path(argv[1]) if len(argv) > 1 else root / "rust" / "Cargo.lock"
    out_path = (
        Path(argv[2])
        if len(argv) > 2
        else root / "installer-output" / "sbom-rust.cdx.json"
    )

    if not lock_path.is_file():
        print(f"ERROR: Cargo.lock not found: {lock_path}", file=sys.stderr)
        return 1

    bom = build_sbom(lock_path)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(bom, indent=2) + "\n", encoding="utf-8")

    print(f"Rust SBOM written: {out_path}")
    print(f"Components: {len(bom['components'])} (from {lock_path})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
