#!/usr/bin/env python3
"""Writes a CycloneDX 1.5 SBOM for the Rust workspace from rust/Cargo.lock.

Card V10-R0-07. Reads the locked package list (name, version, checksum) without
network access or third-party tools, so the CI artifact lists the same crates
that `cargo --locked` builds. The output is deterministic: components are sorted
by name and version, the serial number is derived from the component list and no
timestamp is written, so two runs over the same lock file are identical.

Usage: python tools/generate-rust-sbom.py [--root PATH] [--output PATH]
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def load_lock(root: Path) -> tuple[list[dict], str]:
    """Return (components, workspace version) from rust/Cargo.lock and Cargo.toml."""
    lock_path = root / "rust" / "Cargo.lock"
    if not lock_path.is_file():
        raise ValueError(f"Cargo.lock not found at {lock_path}")
    with lock_path.open("rb") as handle:
        lock = tomllib.load(handle)

    version = "0.0.0"
    manifest_path = root / "rust" / "Cargo.toml"
    if manifest_path.is_file():
        with manifest_path.open("rb") as handle:
            manifest = tomllib.load(handle)
        workspace = manifest.get("workspace", {}).get("package", {})
        if isinstance(workspace, dict) and workspace.get("version"):
            version = str(workspace["version"])

    packages = lock.get("package")
    if not isinstance(packages, list) or not packages:
        raise ValueError(f"{lock_path} contains no packages")

    seen: set[tuple[str, str]] = set()
    components: list[dict] = []
    for package in packages:
        if not isinstance(package, dict):
            raise ValueError(f"{lock_path} has a non-table [[package]] entry")
        name = str(package.get("name", "")).strip()
        pkg_version = str(package.get("version", "")).strip()
        if not name or not pkg_version:
            raise ValueError(f"{lock_path} has a package without name or version")
        key = (name, pkg_version)
        if key in seen:
            raise ValueError(f"{lock_path} repeats package {name} {pkg_version}")
        seen.add(key)

        component: dict = {
            "type": "library",
            "name": name,
            "version": pkg_version,
            "purl": f"pkg:cargo/{name}@{pkg_version}",
        }
        checksum = package.get("checksum")
        if checksum is not None:
            if (
                not isinstance(checksum, str)
                or len(checksum) != 64
                or any(char not in "0123456789abcdef" for char in checksum)
            ):
                raise ValueError(f"{lock_path} has an invalid checksum for {name} {pkg_version}")
            component["hashes"] = [{"alg": "SHA-256", "content": checksum}]
        components.append(component)

    components.sort(key=lambda item: (item["name"], item["version"]))
    return components, version


def build_bom(components: list[dict], workspace_version: str) -> dict:
    """Build the deterministic CycloneDX 1.5 document."""
    fingerprint = "\n".join(
        "{}|{}|{}".format(
            component["name"],
            component["version"],
            component["hashes"][0]["content"] if "hashes" in component else "",
        )
        for component in components
    )
    digest = hashlib.sha256(fingerprint.encode("utf-8")).hexdigest()
    serial = "urn:uuid:{}-{}-{}-{}-{}".format(
        digest[0:8], digest[8:12], digest[12:16], digest[16:20], digest[20:32]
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
                "name": "FPM Rust workspace",
                "version": workspace_version,
                "licenses": [{"license": {"id": "GPL-3.0-or-later"}}],
            },
            "properties": [
                {
                    "name": "fpm:source",
                    "value": "rust/Cargo.lock (locked Cargo workspace graph)",
                }
            ],
        },
        "components": components,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Write the Rust workspace CycloneDX SBOM.")
    parser.add_argument("--root", type=Path, default=ROOT, help="Repository root")
    parser.add_argument(
        "--output",
        type=Path,
        default=None,
        help="Output path (default: <root>/installer-output/rust-sbom.cdx.json)",
    )
    args = parser.parse_args()
    root = args.root.resolve()
    output = args.output or root / "installer-output" / "rust-sbom.cdx.json"
    try:
        components, workspace_version = load_lock(root)
        bom = build_bom(components, workspace_version)
    except (OSError, ValueError, tomllib.TOMLDecodeError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1

    # UTF-8 without BOM and LF newlines so the artifact is stable on Windows and Linux.
    text = json.dumps(bom, indent=2, ensure_ascii=False) + "\n"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_bytes(text.encode("utf-8"))
    print(f"Rust SBOM written: {output}")
    print(f"Components: {len(components)} (from rust/Cargo.lock)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
