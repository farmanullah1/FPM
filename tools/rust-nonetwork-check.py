#!/usr/bin/env python3
"""Law L35: only allow-listed crates may (transitively) depend on networking crates.

Input: JSON from `cargo metadata --format-version 1` (file path or '-' for stdin).
Usage: cargo metadata --format-version 1 | python tools/rust-nonetwork-check.py - [--allow fpm-dl,fpm-update,engine,labserver,fpm-ai-local]
Exit 0 = clean, 1 = violation, 2 = bad input.
"""
import argparse, json, sys

DENY = {"reqwest", "hyper", "hyper-util", "ureq", "curl", "isahc", "attohttpc", "surf", "socket2",
        "mio", "tungstenite", "tokio-tungstenite", "h2", "rustls", "native-tls", "openssl", "quinn", "trust-dns-resolver", "hickory-resolver"}


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("metadata")
    ap.add_argument("--allow", default="fpm-dl,fpm-update,fpm-ai-local,mdm-engine,mdm-labserver,fpm-dl-sidecar,fpm-dl-pipe")
    ap.add_argument("--deny-extra", default="")
    a = ap.parse_args(argv)
    try:
        raw = sys.stdin.read() if a.metadata == "-" else open(a.metadata, encoding="utf-8").read()
        meta = json.loads(raw)
        packages = {p["id"]: p for p in meta["packages"]}
        nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
        members = set(meta["workspace_members"])
    except (OSError, ValueError, KeyError) as e:
        print("ERROR: cannot read cargo metadata: " + str(e))
        return 2
    deny = DENY | {d for d in a.deny_extra.split(",") if d}
    allow = {x for x in a.allow.split(",") if x}
    bad = 0
    for mid in sorted(members):
        name = packages[mid]["name"]
        if name in allow:
            continue
        seen, stack, hit = set(), [mid], set()
        while stack:
            cur = stack.pop()
            if cur in seen:
                continue
            seen.add(cur)
            if cur != mid and packages[cur]["name"] in deny:
                hit.add(packages[cur]["name"])
            for d in nodes.get(cur, {}).get("deps", []):
                stack.append(d["pkg"])
        if hit:
            bad += 1
            print(f"ERROR {name} reaches networking crate(s): {', '.join(sorted(hit))} (add to NETWORK_ALLOWLIST.md only with the owner's approval)")
    print(f"rust-nonetwork-check: violations={bad}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
