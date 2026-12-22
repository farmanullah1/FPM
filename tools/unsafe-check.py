#!/usr/bin/env python3
"""Law L30: `unsafe` may appear only in the `fpm-win` crate (rust/crates/win); every other crate root must forbid it.

Usage: python tools/unsafe-check.py [--root REPO] [--allow crate1,crate2]
Exit 0 = clean, 1 = violations, 2 = usage/layout error.
Vendored crates (listed in --allow, default: engine,labserver) are reported as warnings only because they are upstream code.
Crates are matched by their Cargo.toml package name, so a directory name may differ (win = fpm-win).
"""
import argparse, os, re, sys
import tomllib

UNSAFE = re.compile(r"\bunsafe\b")
FORBID = re.compile(r"#!\[\s*forbid\s*\(\s*unsafe_code\s*\)\s*\]")


def strip_comments_and_strings(src):
    src = re.sub(r"/\*.*?\*/", "", src, flags=re.S)
    out = []
    for line in src.splitlines():
        line = re.sub(r'"(?:\\.|[^"\\])*"', '""', line)
        line = line.split("//", 1)[0]
        out.append(line)
    return out


def crate_roots(crate_dir):
    for name in ("lib.rs", "main.rs"):
        p = os.path.join(crate_dir, "src", name)
        if os.path.isfile(p):
            yield p


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            return fh.read()
    except OSError:
        return ""


def workspace_forbids(root):
    """True when rust/Cargo.toml sets unsafe_code = "forbid" under [workspace.lints.rust]."""
    return bool(re.search(r'\[workspace\.lints\.rust\][^\[]*unsafe_code\s*=\s*"forbid"', read(os.path.join(root, "rust", "Cargo.toml"))))


def crate_inherits_forbid(cdir, ws_forbids):
    """A crate inherits the workspace lint when its Cargo.toml has [lints] with workspace = true."""
    return ws_forbids and bool(re.search(r"\[lints\][^\[]*workspace\s*=\s*true", read(os.path.join(cdir, "Cargo.toml"))))


def package_name(cdir, fallback):
    """Cargo package name from the crate's Cargo.toml (falls back to the directory name)."""
    try:
        with open(os.path.join(cdir, "Cargo.toml"), "rb") as fh:
            name = tomllib.load(fh).get("package", {}).get("name")
        return name if isinstance(name, str) and name else fallback
    except (OSError, tomllib.TOMLDecodeError):
        return fallback


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    ap.add_argument("--allow", default="engine,labserver", help="vendored crates: warn only")
    a = ap.parse_args(argv)
    crates = os.path.join(a.root, "rust", "crates")
    if not os.path.isdir(crates):
        print("ERROR: no rust/crates under " + os.path.abspath(a.root))
        return 2
    vendored = {c for c in a.allow.split(",") if c}
    ws_forbids = workspace_forbids(a.root)
    errors, warns = 0, 0
    for crate in sorted(os.listdir(crates)):
        cdir = os.path.join(crates, crate)
        if not os.path.isdir(cdir):
            continue
        name = package_name(cdir, crate)
        is_win = name == "fpm-win" or crate == "fpm-win"
        is_vendored = crate in vendored or name in vendored
        for dirpath, _, files in os.walk(cdir):
            for f in files:
                if not f.endswith(".rs"):
                    continue
                path = os.path.join(dirpath, f)
                rel = os.path.relpath(path, a.root).replace(os.sep, "/")
                with open(path, encoding="utf-8", errors="replace") as fh:
                    lines = strip_comments_and_strings(fh.read())
                for n, line in enumerate(lines, 1):
                    if UNSAFE.search(line) and not FORBID.search(line):
                        if is_win:
                            continue
                        if is_vendored:
                            warns += 1
                        else:
                            errors += 1
                            print(f"ERROR unsafe outside fpm-win: {rel}:{n}")
        if not is_win and not is_vendored:
            inherits = crate_inherits_forbid(cdir, ws_forbids)
            for root_file in crate_roots(cdir):
                with open(root_file, encoding="utf-8", errors="replace") as fh:
                    if not FORBID.search(fh.read()) and not inherits:
                        errors += 1
                        print("ERROR crate does not forbid unsafe (no #![forbid(unsafe_code)] and no [lints] workspace = true with a forbidding workspace): "
                              + os.path.relpath(root_file, a.root).replace(os.sep, "/"))
    if warns:
        print(f"WARN  vendored crates contain {warns} line(s) with `unsafe` (upstream code; tracked, not an error)")
    print(f"unsafe-check: errors={errors} warnings={warns}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
