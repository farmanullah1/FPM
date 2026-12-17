#!/usr/bin/env python3
"""FPM repo audit (read-only). Exit 1 on any error finding.

Checks tracked files only (git ls-files): oversized files, binaries, forbidden paths,
agent-only files, secret-looking content (path + pattern name printed, NEVER the value),
Microsoft-marketing wording, PowerShell files with non-ASCII text but no UTF-8 BOM,
and C# files without an SPDX licence header (reported as one aggregate warning).
Allow-list: tools/repo-audit.allow.json  {"paths": ["glob", ...], "binary_ok": ["glob", ...]}
Usage: python tools/repo-audit.py [--root PATH]
"""
import fnmatch, json, os, re, subprocess, sys

MAX_BYTES = 5 * 1024 * 1024
BINARY_EXT = {".exe", ".dll", ".msi", ".zip", ".pdb", ".nupkg", ".msix", ".appx", ".7z", ".rar", ".iso", ".dmp"}
IMAGE_EXT = {".png", ".jpg", ".jpeg", ".gif", ".ico", ".bmp", ".webp", ".svg", ".tif", ".tiff"}
# Tracked for handoff since 2026-12-17 (owner reinstall request): ORDER.md, AGENT_STATE.md,
# FPM_Master_Plan_v9.md, FPM_Master_Plan_v8.2.md and docs/freebuff/. Still forbidden: references,
# screenshots, artifacts, local-only status/spec files and the duplicate root FreeBuff notes.
FORBIDDEN_PREFIX = ("reference/", "rea/", "installer-output/", "Screenshots/")
FORBIDDEN_NAME = re.compile(r"(^|/)(BUILD_STATUS|PROJECT_SPEC|REA_REFERENCE_AUDIT)\.md$|^FPM_FreeBuff_.*\.md$")
FORBIDDEN_DIR = re.compile(r"(^|/)(bin|obj)/")
SECRETS = {
    "private-key-block": re.compile(r"-----BEGIN (RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----"),
    "github-token": re.compile(r"\bgh[pousr]_[A-Za-z0-9]{30,}\b"),
    "aws-access-key-id": re.compile(r"\bAKIA[0-9A-Z]{16}\b"),
    "generic-assignment": re.compile(r"(?i)\b(password|passwd|secret|api[_-]?key|token)\b\s*[:=]\s*['\"][^'\"\s]{12,}['\"]"),
}
MS_WORDS = re.compile(r"Microsoft|Windows 11 is|Copilot|Bing|Edge Quick", re.I)
MS_OK = re.compile(r"not affiliated with Microsoft|Microsoft\.Data|Microsoft\.Win32|Microsoft\.Extensions|Microsoft\.NET|Microsoft\.CodeAnalysis|Microsoft Visual|microsoft\.com/dotnet|learn\.microsoft\.com|System\.Windows|Windows Defender|Microsoft Defender|Windows Security", re.I)
TEXT_EXT = {".cs", ".xaml", ".resx", ".md", ".txt", ".json", ".yml", ".yaml", ".ps1", ".iss", ".rs", ".toml", ".csproj", ".props"}


def git(root, *args):
    return subprocess.run(["git", "-C", root, *args], capture_output=True, check=True).stdout


def load_allow(root):
    p = os.path.join(root, "tools", "repo-audit.allow.json")
    if os.path.exists(p):
        with open(p, encoding="utf-8") as f:
            return json.load(f)
    return {"paths": [], "binary_ok": []}


def allowed(path, globs):
    return any(fnmatch.fnmatch(path, g) for g in globs)


def main():
    root = "."
    if "--root" in sys.argv:
        root = sys.argv[sys.argv.index("--root") + 1]
    chk = subprocess.run(["git", "-C", root, "rev-parse", "--is-inside-work-tree"], capture_output=True, text=True)
    if chk.returncode != 0 or chk.stdout.strip() != "true":
        print("ERROR: not inside a git work tree: " + os.path.abspath(root))
        sys.exit(2)
    allow = load_allow(root)
    files = [f for f in git(root, "ls-files", "-z").decode("utf-8", "replace").split("\0") if f]
    errors, warns, missing_spdx = [], [], []
    for f in files:
        full = os.path.join(root, f)
        if not os.path.isfile(full):
            continue
        ext = os.path.splitext(f)[1].lower()
        size = os.path.getsize(full)
        if allowed(f, allow["paths"]):
            continue
        if f.startswith(FORBIDDEN_PREFIX) or FORBIDDEN_NAME.search(f) or FORBIDDEN_DIR.search(f):
            errors.append(f"forbidden-path: {f}")
        if size > MAX_BYTES:
            errors.append(f"oversized(>5MB): {f}")
        if ext in BINARY_EXT and not allowed(f, allow["binary_ok"]):
            errors.append(f"tracked-binary: {f}")
        if ext in IMAGE_EXT and not allowed(f, allow["binary_ok"]):
            warns.append(f"image-needs-provenance-row: {f}")
        if ext in TEXT_EXT and size < 2_000_000:
            raw = open(full, "rb").read()
            try:
                text = raw.decode("utf-8")
            except UnicodeDecodeError:
                warns.append(f"not-utf8: {f}")
                continue
            for name, rx in SECRETS.items():
                if rx.search(text):
                    errors.append(f"secret-pattern[{name}]: {f}")
            if ext == ".ps1" and any(ord(c) > 127 for c in text) and not raw.startswith(b"\xef\xbb\xbf"):
                errors.append(f"ps1-nonascii-without-BOM: {f}")
            generated = f.endswith((".g.cs", ".Designer.cs"))
            if ext == ".cs" and not generated and "SPDX-License-Identifier" not in "\n".join(text.splitlines()[:3]):
                missing_spdx.append(f)
            if ext in {".md", ".xaml", ".resx", ".cs", ".txt"}:
                for line in text.splitlines():
                    if MS_WORDS.search(line) and not MS_OK.search(line):
                        warns.append(f"microsoft-wording-review: {f}")
                        break
    if missing_spdx:
        warns.append(
            f"spdx-header-missing: {len(missing_spdx)} .cs files, e.g. {sorted(missing_spdx)[0]}"
        )
    for w in sorted(set(warns)):
        print("WARN ", w)
    for e in sorted(set(errors)):
        print("ERROR", e)
    print(f"files checked: {len(files)}  errors: {len(set(errors))}  warnings: {len(set(warns))}")
    sys.exit(1 if errors else 0)


if __name__ == "__main__":
    main()
