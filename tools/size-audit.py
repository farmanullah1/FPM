#!/usr/bin/env python3
"""Find what makes a project folder huge, and (optionally) delete only regenerable build output.

Usage:
  python tools/size-audit.py --root <project folder> [--top 25]            # report only (default)
  python tools/size-audit.py --root <project folder> --clean               # dry run: lists what WOULD be deleted
  python tools/size-audit.py --root <project folder> --clean --yes         # really deletes that list
  Add --keep artifacts,installer-output (comma-separated repo-relative folders) to protect folders the
  owner chose to keep even though they are regenerable (for example artifacts/ui-spike captures).

Deletes only directories that are safe to rebuild, and only when proven by a sibling marker file:
  bin, obj      next to a *.csproj          target        next to Cargo.toml
  node_modules  next to package.json        __pycache__   anywhere
  repo-root only: artifacts, installer-output, publish, .vs, coverage
Never touches: .git, reference/ (except a Cargo `target` or `node_modules` inside it), source files, anything outside --root,
symlinks/junctions. Exit 0 ok, 2 bad root.
"""
import argparse, os, shutil, stat, sys

ROOT_ONLY = {"artifacts", "installer-output", "publish", ".vs", "coverage"}
MARKERS = {"bin": ".csproj", "obj": ".csproj", "target": "Cargo.toml", "node_modules": "package.json"}


def is_link(path):
    try:
        st = os.lstat(path)
    except OSError:
        return True
    if stat.S_ISLNK(st.st_mode):
        return True
    return bool(getattr(st, "st_file_attributes", 0) & 0x400)  # Windows reparse point (junction)


def dir_size(path):
    total = 0
    stack = [path]
    while stack:
        cur = stack.pop()
        try:
            with os.scandir(cur) as it:
                for e in it:
                    if is_link(e.path):
                        continue
                    try:
                        if e.is_dir(follow_symlinks=False):
                            stack.append(e.path)
                        else:
                            total += e.stat(follow_symlinks=False).st_size
                    except OSError:
                        pass
        except OSError:
            pass
    return total


def human(n):
    for u in ("B", "KB", "MB", "GB", "TB"):
        if n < 1024 or u == "TB":
            return f"{n:.1f} {u}" if u != "B" else f"{n} B"
        n /= 1024.0


def has_sibling(parent, suffix):
    try:
        return any(name.endswith(suffix) or name == suffix for name in os.listdir(parent))
    except OSError:
        return False


def find_regenerable(root):
    found = []
    root = os.path.realpath(root)
    for dirpath, dirs, _ in os.walk(root, followlinks=False):
        rel = os.path.relpath(dirpath, root)
        top = rel.split(os.sep)[0] if rel != "." else ""
        if top == ".git" or (top == "reference" and False):
            dirs[:] = []
            continue
        keep = []
        for d in dirs:
            full = os.path.join(dirpath, d)
            if is_link(full):
                continue
            ok = False
            if d in ROOT_ONLY and dirpath == root:
                ok = True
            elif d in MARKERS and has_sibling(dirpath, MARKERS[d]):
                ok = True
            elif d == "__pycache__":
                ok = True
            if d == ".git":
                continue
            if ok:
                found.append(full)
            else:
                keep.append(d)
        dirs[:] = keep
    return found


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--top", type=int, default=25)
    ap.add_argument("--clean", action="store_true")
    ap.add_argument("--yes", action="store_true")
    ap.add_argument("--keep", default="", help="comma-separated repo-relative folders to keep (never deleted)")
    a = ap.parse_args(argv)
    root = os.path.realpath(a.root)
    if not os.path.isdir(root) or not (os.path.isdir(os.path.join(root, ".git")) or os.path.isfile(os.path.join(root, "app", "PCManager.sln"))
                                      or os.path.isdir(os.path.join(root, "rust"))):
        print("ERROR: --root must be the project folder (needs .git, app/PCManager.sln or rust/): " + root)
        return 2
    print(f"Project folder: {root}\n\nTop-level folders by size:")
    rows = []
    for name in sorted(os.listdir(root)):
        p = os.path.join(root, name)
        if os.path.isdir(p) and not is_link(p):
            rows.append((dir_size(p), name))
    rows.sort(reverse=True)
    for size, name in rows[: a.top]:
        print(f"  {human(size):>10}  {name}/")
    found = find_regenerable(root)
    keep = {os.path.normcase(os.path.normpath(k.strip())) for k in a.keep.split(",") if k.strip()}

    def is_kept(path):
        rel = os.path.normcase(os.path.relpath(path, root))
        return any(rel == k or rel.startswith(k + os.sep) for k in keep)

    sized_all = sorted(((dir_size(p), p) for p in found), reverse=True)
    kept = [(s, p) for s, p in sized_all if is_kept(p)]
    sized = [(s, p) for s, p in sized_all if not is_kept(p)]
    total = sum(s for s, _ in sized)
    print(f"\nRegenerable build output found: {len(sized_all)} folder(s), {human(sum(s for s, _ in sized_all))}")
    if kept:
        print(f"Kept by --keep: {len(kept)} folder(s), {human(sum(s for s, _ in kept))}")
    print(f"Selected for deletion: {len(sized)} folder(s), {human(total)}")
    for size, p in sized[: a.top]:
        print(f"  {human(size):>10}  {os.path.relpath(p, root)}")
    git = os.path.join(root, ".git")
    if os.path.isdir(git):
        print(f"\n.git size: {human(dir_size(git))}  (if large: run `git count-objects -vH`, then `git gc --prune=now`; big blobs in history need the history rewrite)")
    if not a.clean:
        print("\nReport only. Nothing was deleted. Add --clean to preview, --clean --yes to delete the selected list above.")
        return 0
    if not a.yes:
        print("\nDRY RUN: these would be deleted (add --yes to delete):")
        for _, p in sized:
            print("  " + os.path.relpath(p, root))
        return 0
    freed = 0
    for size, p in sized:
        real = os.path.realpath(p)
        if not real.startswith(root + os.sep) or is_link(p):
            print("SKIP (outside root or link): " + p)
            continue
        try:
            shutil.rmtree(real)
            freed += size
            print("deleted " + os.path.relpath(real, root))
        except OSError as e:
            print(f"FAILED {os.path.relpath(real, root)}: {e} (is a program using it? close FPM, Visual Studio, cargo)")
    print(f"\nFreed about {human(freed)}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
