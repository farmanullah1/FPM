#!/usr/bin/env python3
"""L35 Rust no-network dependency test (read-only). Exit 1 on a forbidden dependency.

Walks `cargo tree` for every workspace crate outside the allow-list and fails if the
crate's graph (normal, build and dev edges, host target) contains any of:
  - package reqwest, hyper, ureq or socket2
  - tokio with the `net` feature
  - windows or windows-sys with a Win32_Networking* / Win32_NetworkManagement* feature

Allow-list (FPM_Master_Plan_v10.md §9.5, law L35; add entries only with owner approval):
  - fpm-update, fpm-ai-local: planned update client and loopback-only AI helper
  - mdm-engine: the vendored download engine (plan name `engine`)
  - fpm-dl and the existing `fpm-dl-*` download sidecar crates (framing, ipc, atomic,
    store, motw, pipe, sidecar, nmhost)
  - mdm-labserver: vendored loopback lab server, allowed as a dev-dependency only

Usage: python tools/rust-no-network-test.py [--self-test]
"""
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUST_DIR = ROOT / "rust"

FORBIDDEN_PACKAGES = {"reqwest", "hyper", "ureq", "socket2"}
TOKIO = "tokio"
WINDOWS_CRATES = {"windows", "windows-sys"}
NETWORK_FEATURE_PREFIXES = ("Win32_Networking", "Win32_NetworkManagement")
ALLOW_EXACT = {"fpm-update", "fpm-ai-local", "mdm-engine", "fpm-dl", "mdm-labserver"}
ALLOW_PREFIX = "fpm-dl-"
TEST_ONLY_ALLOW = "mdm-labserver"


def is_allowed(name: str) -> bool:
    """Return True when the crate name is on the L35 allow-list."""
    return name in ALLOW_EXACT or name.startswith(ALLOW_PREFIX)


def cargo(args: list[str]) -> str:
    """Run cargo in rust/ and return stdout; stop with exit 1 on failure."""
    proc = subprocess.run(
        ["cargo", *args], cwd=RUST_DIR, capture_output=True, text=True, encoding="utf-8", errors="replace"
    )
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        raise SystemExit(f"cargo {' '.join(args)} failed with exit code {proc.returncode}")
    return proc.stdout


def scan_tree(tree_text: str) -> list[str]:
    """Return forbidden findings from `cargo tree --format '{p}|{f}'` output."""
    features_by_pkg: dict[str, set[str]] = {}
    for raw in tree_text.splitlines():
        line = raw.strip()
        if not line or "|" not in line:
            continue
        left, feats = line.split("|", 1)
        name = left.split(" ", 1)[0]
        if not name:
            continue
        cleaned = feats.strip().removesuffix("(*)").strip()
        features = {f.strip() for f in cleaned.split(",") if f.strip()}
        features_by_pkg.setdefault(name, set()).update(features)

    findings: list[str] = []
    for name in sorted(features_by_pkg):
        features = features_by_pkg[name]
        if name in FORBIDDEN_PACKAGES:
            findings.append(f"package {name}")
        if name == TOKIO and "net" in features:
            findings.append("package tokio (feature net)")
        if name in WINDOWS_CRATES:
            for feat in sorted(features):
                if feat.startswith(NETWORK_FEATURE_PREFIXES):
                    findings.append(f"package {name} (feature {feat})")
    return findings


def workspace_packages() -> list[dict]:
    """Return the workspace member packages from cargo metadata (no dependency fetch)."""
    data = json.loads(cargo(["metadata", "--format-version", "1", "--no-deps", "--locked"]))
    return data["packages"]


def labserver_dev_only_problems(packages: list[dict]) -> list[str]:
    """mdm-labserver must stay a dev-dependency, never a normal or build dependency."""
    problems: list[str] = []
    for pkg in packages:
        for dep in pkg.get("dependencies", []):
            if dep.get("name") == TEST_ONLY_ALLOW and dep.get("kind") != "dev":
                problems.append(
                    f"{pkg['name']}: {TEST_ONLY_ALLOW} must be a dev-dependency only (kind={dep.get('kind')!r})"
                )
    return problems


def run_check() -> int:
    packages = workspace_packages()
    problems = labserver_dev_only_problems(packages)
    guarded = sorted(p["name"] for p in packages if not is_allowed(p["name"]))
    allowed = sorted(p["name"] for p in packages if is_allowed(p["name"]))

    for name in guarded:
        tree = cargo(
            [
                "tree",
                "-p",
                name,
                "--locked",
                "--edges",
                "normal,build,dev",
                "--prefix",
                "none",
                "--format",
                "{p}|{f}",
            ]
        )
        for finding in scan_tree(tree):
            problems.append(f"{name}: {finding}")

    if problems:
        print("L35 FAIL: forbidden network dependency in guarded Rust crate(s):")
        for problem in sorted(set(problems)):
            print("  - " + problem)
        print(
            "Allow-list (FPM_Master_Plan_v10.md §9.5): fpm-update, fpm-ai-local, mdm-engine, "
            "fpm-dl/fpm-dl-*; mdm-labserver is dev-only."
        )
        print("Add a network crate, feature or allow-list entry only with the owner's approval (law L26).")
        return 1

    print(
        f"L35 OK: {len(guarded)} guarded crates checked ({', '.join(guarded)}); "
        f"allow-listed: {', '.join(allowed)}."
    )
    return 0


def self_test() -> int:
    tree_cases = [
        ("reqwest v0.13.5|rustls", True),
        ("hyper v1.13.1|client", True),
        ("ureq v3.0.0|", True),
        ("socket2 v0.6.7|all", True),
        ("tokio v1.54.2|macros,net,rt", True),
        ("tokio v1.54.2|macros,rt,time", False),
        ("windows v0.62.2|Win32_Foundation,Win32_Networking_WinSock", True),
        ("windows-sys v0.61.2|Win32_NetworkManagement_IpHelper", True),
        ("windows v0.62.2|Win32_Foundation,Win32_Security", False),
        ("windows-sys v0.61.2|Win32_Storage_FileSystem (*)", False),
        ("proc-macro2 v1.0.107|proc-macro (*)", False),
        ("serde v1.0.230|default,derive", False),
    ]
    allow_cases = {
        "fpm-dl": True,
        "fpm-dl-sidecar": True,
        "fpm-dl-pipe": True,
        "fpm-update": True,
        "fpm-ai-local": True,
        "mdm-engine": True,
        "mdm-labserver": True,
        "fpm-golden": False,
        "fpm-core": False,
        "fpm-win": False,
        "fpm-bench": False,
    }
    failed = False
    for line, want_forbidden in tree_cases:
        got = bool(scan_tree(line + "\n"))
        if got != want_forbidden:
            print(f"self-test FAIL: {line!r}: expected forbidden={want_forbidden}, got {got}")
            failed = True
    for name, want_allowed in allow_cases.items():
        got = is_allowed(name)
        if got != want_allowed:
            print(f"self-test FAIL: is_allowed({name!r}) expected {want_allowed}, got {got}")
            failed = True
    if failed:
        print("self-test FAILED")
        return 1
    print(f"self-test OK: {len(tree_cases)} tree cases, {len(allow_cases)} allow-list cases")
    return 0


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        return self_test()
    return run_check()


if __name__ == "__main__":
    sys.exit(main())
