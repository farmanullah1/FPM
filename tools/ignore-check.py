#!/usr/bin/env python3
"""Fails if a source-looking file would be ignored by .gitignore (the case-insensitive-folder trap),
or if a file that must stay private is tracked. Prints path + the matching pattern only.
Usage: python tools/ignore-check.py [--root PATH]
"""
import os, subprocess, sys

SRC_EXT = {".cs", ".xaml", ".resx", ".csproj", ".sln", ".props", ".ps1", ".json", ".md", ".iss", ".rs", ".toml", ".yml", ".yaml", ".py", ".png", ".ico", ".svg"}
ROOTS = ("app", "tools", "docs", ".github", "rust", "extension")
# "out" and "installer-output" are build outputs, not sources: they are meant to be ignored.
SKIP_DIRS = {"bin", "obj", "out", "artifacts", "target", "node_modules", ".git", "TestResults", "installer-output"}
EXPECTED_IGNORED_PREFIX = ()  # no source folder is meant to be ignored (docs/freebuff/ is tracked since 2026-12-17)


def main():
    root = "."
    if "--root" in sys.argv:
        root = sys.argv[sys.argv.index("--root") + 1]
    chk = subprocess.run(["git", "-C", root, "rev-parse", "--is-inside-work-tree"], capture_output=True, text=True)
    if chk.returncode != 0 or chk.stdout.strip() != "true":
        print("ERROR: not inside a git work tree: " + os.path.abspath(root))
        sys.exit(2)
    paths = []
    for r in ROOTS:
        base = os.path.join(root, r)
        for dp, dn, fn in os.walk(base):
            dn[:] = [d for d in dn if d not in SKIP_DIRS]
            for n in fn:
                if os.path.splitext(n)[1].lower() in SRC_EXT:
                    paths.append(os.path.relpath(os.path.join(dp, n), root).replace(os.sep, "/"))
    if not paths:
        print("no source files found under", ROOTS)
        return 0
    res = subprocess.run(["git", "-C", root, "check-ignore", "-v", "--no-index", "--stdin"],
                         input="\n".join(paths), capture_output=True, text=True)
    bad = []
    for line in res.stdout.splitlines():
        info, _, path = line.partition("\t")
        # git quotes paths that contain bytes it considers special and this PC writes CRLF,
        # so the raw field can arrive as ""docs/x.md"\r" and defeat the prefix check below.
        path = path.strip().strip('"')
        if info.split(":", 2)[-1].startswith("!"):
            continue
        if path.startswith(EXPECTED_IGNORED_PREFIX):
            continue
        bad.append(f"IGNORED {path}   <- {info}")
    tracked = subprocess.run(["git", "-C", root, "ls-files"], capture_output=True, text=True).stdout.splitlines()
    for t in tracked:
        if t.startswith(("reference/", "rea/", "installer-output/", "Screenshots/")):
            bad.append(f"TRACKED-BUT-PRIVATE {t}")
    for b in bad:
        print(b)
    print(f"source files checked: {len(paths)}  problems: {len(bad)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
